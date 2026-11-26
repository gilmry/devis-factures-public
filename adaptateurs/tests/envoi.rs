//! Story 4.7 — l'envoi d'un devis sur PostgreSQL réel — `#[ignore]` : joué par le gate
//! `integration`, **dans les deux modes d'isolation**, login sans privilège. Comptes neufs à chaque
//! test. Le cas d'usage joue sur les vrais dépôts et le **profil livré** (aucun littéral de pays) ;
//! les refus de la base sont prouvés par le message du déclencheur (« devis figé : … »), dans une
//! transaction sans changement de rôle (le déclencheur y est la seule barrière).
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::identite_coeur::identite;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::chiffrage::regle_pour;
use application::clients::CreerClient;
use application::devis::{ModifierBrouillon, SupprimerBrouillon};
use application::ecriture::RefusEcriture;
use application::entreprise::EnregistrerEntreprise;
use application::envoi::{EnvoyerDevis, ErreurEnvoi};
use application::identite::Contexte;
use application::reglage::{profil_offert, ChoisirPaysEtRegime, SaisieReglage, MESSAGE_PAYS_FIGE};
use application::ErreurApplication;
use coeur::commun::{DateCalendaire, QuantiteExacte};
use coeur::emission::{DocumentEmis, TypeDocument};
use coeur::profil::{CatalogueProfils, Profil};
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, LigneDevis, MontantDeLigne, SaisieBrouillon};
use domaine::ecriture::DepotVersionne;
use domaine::entreprise::SaisieEntreprise;
use domaine::envoi::{DocumentsDuCompte, EnvoiDevis, EtatDuDevis};
use domaine::identite::Adresse;
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

fn date() -> DateCalendaire {
    adaptateurs::profils::date_du_jour()
}

fn nouvel_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Le premier profil livré, et un régime sous lequel une ligne porte un traitement.
fn profil() -> (&'static Profil, String) {
    let cat = catalogue_livre();
    let code = cat.codes()[0];
    let p = cat.profil(code).unwrap();
    let regime = profil_offert(p, date())
        .regimes
        .into_iter()
        .map(|r| r.id)
        .find(|r| regle_pour(p, r, date()).is_some_and(|g| g.impose.is_some() || !g.traitements.is_empty()))
        .expect("un régime envoyable au profil livré");
    (p, regime)
}

/// Un compte neuf : entreprise nommée, pays et régime du profil livré choisis, un client.
async fn compte(pool: &PgPool) -> (Contexte, String) {
    let a = Adresse::new(&format!("envoi-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    let ctx = Contexte { compte_id: id, session_id: nouvel_id() };
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(&ctx, None, &SaisieEntreprise { nom: "Atelier de l'envoi".into(), ..Default::default() })
        .await
        .unwrap();
    let (p, regime) = profil();
    ChoisirPaysEtRegime { depot: &DepotReglagesSqlx::new(pool.clone()), catalogue: catalogue_livre(), date: date(), documents: &DepotDocumentsEmisSqlx::new(pool.clone()) }
        .executer(&ctx, Some(1), &SaisieReglage { pays: p.code().into(), regime, declarations: vec![] })
        .await
        .unwrap();
    let client = nouvel_id();
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }
        .executer(&ctx, &client, &SaisieClient { nom: "Awa Essai".into(), type_client: Some(TypeDeClient::Entreprise), ..Default::default() })
        .await
        .unwrap();
    (ctx, client)
}

/// Un brouillon complet du compte, posé par le dépôt ; rend son identifiant.
async fn brouillon(pool: &PgPool, ctx: &Contexte, client: &str) -> String {
    let (p, regime) = profil();
    let regle = regle_pour(p, &regime, date()).unwrap();
    let traitement = if regle.impose.is_some() { None } else { regle.traitements.first().map(|t| t.id.clone()) };
    let ligne = LigneDevis::relue("Pose de carrelage".into(), QuantiteExacte::analyser("2.5").unwrap(), Some("m²".into()))
        .avec_prix(Some(MontantDeLigne::relu(150_000, regle.monnaie.code.clone())), None)
        .avec_traitement(traitement, None);
    let b = BrouillonDeDevis::relu(Some(client.into()), vec![ligne], Some(DateCalendaire::analyser("2026-12-31").unwrap()), Some("Accès par la cour".into()), None);
    let id = nouvel_id();
    DepotDevisSqlx::new(pool.clone()).inserer_si_absente(&ctx.compte_id, &id, &b).await.unwrap();
    id
}

async fn envoyer(pool: &PgPool, ctx: &Contexte, id: &str, depuis: u64) -> Result<DocumentEmis, ErreurEnvoi> {
    let (devis, envoi, logos, reglages) = (DepotDevisSqlx::new(pool.clone()), DepotEnvoiSqlx::new(pool.clone()), DepotLogosSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let (numerotations, entreprises, identifiants, clients) =
        (DepotNumerotationSqlx::new(pool.clone()), DepotEntreprisesSqlx::new(pool.clone()), DepotIdentifiantsSqlx::new(pool.clone()), DepotClientsSqlx::new(pool.clone()));
    let document = nouvel_id();
    EnvoyerDevis {
        devis: &devis,
        envoi: &envoi,
        horloge: &HorlogeDuFuseau::systeme(),
        catalogue: catalogue_livre(),
        coeur: &identite(),
        logos: &logos,
        reglages: &reglages,
        numerotations: &numerotations,
        entreprises: &entreprises,
        identifiants: &identifiants,
        clients: &clients,
    }
    .executer(ctx, id, Some(depuis), &document)
    .await
}

async fn sans_role(pool: &PgPool, compte: &str) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('df.compte', $1, true)").bind(compte).execute(&mut *tx).await.unwrap();
    tx
}

async fn refus(tx: &mut sqlx::PgConnection, q: &str) -> String {
    sqlx::query("SAVEPOINT essai").execute(&mut *tx).await.unwrap();
    let e = sqlx::query(q).execute(&mut *tx).await.err().unwrap_or_else(|| panic!("accepté : {q}"));
    sqlx::query("ROLLBACK TO SAVEPOINT essai").execute(&mut *tx).await.unwrap();
    e.to_string()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — envoi d'un brouillon complet : le devis est « envoyé », cite son document émis (un devis,
// référencé), sa version monte ; relu par un autre pool ; le compte a émis (R6 : son pays ne se change
// plus, son régime si)
async fn envoyer_et_relire() {
    let pool = pool().await;
    let (a, c) = compte(&pool).await;
    let id = brouillon(&pool, &a, &c).await;
    let doc = envoyer(&pool, &a, &id, 1).await.unwrap();
    assert_eq!((doc.type_document(), doc.numero().map(|n| n.rang)), (TypeDocument::Devis, Some(1)));
    assert!(doc.instantane().contains("\"Awa Essai\"") && doc.instantane().contains("\"unite\":\"m²\""));
    let autre = pool_neuf().await;
    let e = DepotEnvoiSqlx::new(autre.clone()).etat(&a.compte_id, &id).await.unwrap().unwrap();
    assert_eq!((e.etat, e.version.valeur(), e.document.as_deref()), (EtatDuDevis::Envoye, 2, Some(doc.id().as_str())));
    assert!(DepotEnvoiSqlx::new(autre.clone()).etats(&a.compte_id).await.unwrap().iter().any(|(i, e, r)| (i, *e) == (&id, EtatDuDevis::Envoye) && r.as_deref() == doc.numero().map(|n| n.reference()).as_deref()));
    assert!(DepotDocumentsEmisSqlx::new(autre.clone()).a_emis(&a.compte_id).await.unwrap());
    // R6 sur la base réelle : un autre pays est refusé, nommé.
    let cat = catalogue_livre();
    let (p, regime) = profil();
    let documents = DepotDocumentsEmisSqlx::new(pool.clone());
    let choisir = ChoisirPaysEtRegime { depot: &DepotReglagesSqlx::new(pool.clone()), catalogue: cat, date: date(), documents: &documents };
    if let Some(autre_pays) = cat.codes().into_iter().find(|x| *x != p.code()) {
        let r2 = profil_offert(cat.profil(autre_pays).unwrap(), date()).regimes[0].id.clone();
        let r = choisir.executer(&a, Some(2), &SaisieReglage { pays: autre_pays.into(), regime: r2, declarations: vec![] }).await.unwrap_err();
        assert_eq!(r, RefusEcriture::Autre(ErreurApplication::Validation(vec![MESSAGE_PAYS_FIGE.into()])));
    }
    choisir.executer(&a, Some(2), &SaisieReglage { pays: p.code().into(), regime, declarations: vec![] }).await.unwrap();
}

async fn pool_neuf() -> PgPool {
    adaptateurs::connect_pool().await.unwrap()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — un devis envoyé ne se modifie plus, ne se supprime plus, ses lignes ne s'écrivent plus :
// par le cas d'usage (périmé, rien n'est écrit) et par la base (déclencheur, dans les deux modes) ;
// il ne revient pas au brouillon
async fn devis_envoye_fige() {
    let pool = pool().await;
    let (a, c) = compte(&pool).await;
    let id = brouillon(&pool, &a, &c).await;
    envoyer(&pool, &a, &id, 1).await.unwrap();
    let d = DepotDevisSqlx::new(pool.clone());
    let clients = DepotClientsSqlx::new(pool.clone());
    let s = SaisieBrouillon { client: Some(c.clone()), ..Default::default() };
    assert!(matches!(ModifierBrouillon { devis: &d, clients: &clients, regle: None }.executer(&a, &id, Some(2), &s).await, Err(RefusEcriture::Conflit(_))));
    assert!(matches!(SupprimerBrouillon { devis: &d }.executer(&a, &id, Some(2)).await, Err(RefusEcriture::Conflit(_))));
    let mut tx = sans_role(&pool, &a.compte_id).await;
    for (q, attendu) in [
        (format!("UPDATE devis SET notes = 'autre' WHERE id = '{id}'"), "devis figé : le contenu"),
        (format!("UPDATE devis SET etat = 'brouillon', document_id = NULL WHERE id = '{id}'"), "devis figé : le contenu"),
        (format!("UPDATE devis SET etat = 'brouillon' WHERE id = '{id}'"), "devis figé : transition envoye → brouillon"),
        (format!("DELETE FROM devis WHERE id = '{id}'"), "devis figé : un devis"),
        (format!("UPDATE ligne_devis SET designation = 'autre' WHERE devis_id = '{id}'"), "devis figé : les lignes"),
        (format!("DELETE FROM ligne_devis WHERE devis_id = '{id}'"), "devis figé : un devis envoye ne se supprime pas (ligne_devis)"),
        (format!("INSERT INTO ligne_devis (compte_id, devis_id, rang, designation, quantite) SELECT compte_id, devis_id, 99, 'ajout', quantite FROM ligne_devis WHERE devis_id = '{id}' LIMIT 1"), "devis figé : les lignes"),
    ] {
        let e = refus(&mut tx, &q).await;
        assert!(e.contains(attendu), "{q} : {e}");
    }
    tx.rollback().await.unwrap();
    let e = DepotEnvoiSqlx::new(pool.clone()).etat(&a.compte_id, &id).await.unwrap().unwrap();
    assert_eq!((e.etat, e.version.valeur()), (EtatDuDevis::Envoye, 2), "rien n'a bougé");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — deux envois concurrents du même brouillon : un seul passe, l'autre est périmé, un seul
// document ; deux brouillons envoyés en même temps : deux références consécutives, distinctes ; une
// version périmée ne consomme aucune référence
async fn concurrence_et_suite() {
    let pool = pool().await;
    let (a, c) = compte(&pool).await;
    let id = brouillon(&pool, &a, &c).await;
    assert!(matches!(envoyer(&pool, &a, &id, 7).await, Err(ErreurEnvoi::Perime(_))));
    let (x, y) = tokio::join!(envoyer(&pool, &a, &id, 1), envoyer(&pool, &a, &id, 1));
    assert_eq!([x.is_ok(), y.is_ok()].iter().filter(|o| **o).count(), 1, "{x:?} {y:?}");
    assert!(matches!(x.as_ref().err().or(y.as_ref().err()), Some(ErreurEnvoi::Perime(_))));
    let premier = x.or(y).unwrap().numero().unwrap().rang;
    assert_eq!(premier, 1, "la version périmée n'a rien consommé");
    let (i, j) = (brouillon(&pool, &a, &c).await, brouillon(&pool, &a, &c).await);
    let (x, y) = tokio::join!(envoyer(&pool, &a, &i, 1), envoyer(&pool, &a, &j, 1));
    let mut rangs = vec![x.unwrap().numero().unwrap().rang, y.unwrap().numero().unwrap().rang];
    rangs.sort();
    assert_eq!(rangs, vec![2, 3]);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — le brouillon de A n'est pas envoyable par B (introuvable, comme un absent), son état
// n'est pas lisible par B ; rien n'est émis pour l'un ni l'autre
async fn cloisonnement() {
    let pool = pool().await;
    let (a, c) = compte(&pool).await;
    let (b, _) = compte(&pool).await;
    let id = brouillon(&pool, &a, &c).await;
    assert_eq!(envoyer(&pool, &b, &id, 1).await.unwrap_err(), ErreurEnvoi::Application(ErreurApplication::Introuvable));
    assert_eq!(DepotEnvoiSqlx::new(pool.clone()).etat(&b.compte_id, &id).await.unwrap(), None);
    assert!(DepotEnvoiSqlx::new(pool.clone()).etats(&b.compte_id).await.unwrap().is_empty());
    let docs = DepotDocumentsEmisSqlx::new(pool.clone());
    assert!(!docs.a_emis(&a.compte_id).await.unwrap() && !docs.a_emis(&b.compte_id).await.unwrap());
    let e = DepotEnvoiSqlx::new(pool.clone()).etat(&a.compte_id, &id).await.unwrap().unwrap();
    assert_eq!((e.etat, e.version.valeur()), (EtatDuDevis::Brouillon, 1));
}

// --- Stories 4.8 et 4.9 : suivre un devis envoyé -----------------------------------------------

async fn noter(pool: &PgPool, ctx: &Contexte, id: &str, depuis: u64, sens: &str) -> Result<domaine::version::Version, application::reponse::ErreurSuivi> {
    let (devis, etats, suivi) = (DepotDevisSqlx::new(pool.clone()), DepotEnvoiSqlx::new(pool.clone()), adaptateurs::reponse::DepotSuiviSqlx::new(pool.clone()));
    application::reponse::NoterReponse { devis: &devis, etats: &etats, suivi: &suivi, aujourd_hui: date() }.executer(ctx, id, Some(depuis), sens).await
}

async fn annuler(pool: &PgPool, ctx: &Contexte, id: &str, depuis: u64) -> Result<domaine::version::Version, application::reponse::ErreurSuivi> {
    let (etats, suivi) = (DepotEnvoiSqlx::new(pool.clone()), adaptateurs::reponse::DepotSuiviSqlx::new(pool.clone()));
    application::reponse::AnnulerDevis { etats: &etats, suivi: &suivi }.executer(ctx, id, Some(depuis), true).await
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy (4.8) — la réponse notée : l'état passe à « accepté », la trace est relue dans
// `reponse_devis` (réponse, horodatage, « professionnel », document émis du devis) ; le contenu et la
// référence ne changent pas
async fn r48_reponse_notee_et_relue() {
    use domaine::reponse::{SensReponse, SuiviDevis};
    let pool = pool().await;
    let (a, c) = compte(&pool).await;
    let id = brouillon(&pool, &a, &c).await;
    let doc = envoyer(&pool, &a, &id, 1).await.unwrap();
    assert_eq!(noter(&pool, &a, &id, 2, "accepte").await.unwrap().valeur(), 3);
    let e = DepotEnvoiSqlx::new(pool.clone()).etat(&a.compte_id, &id).await.unwrap().unwrap();
    assert_eq!((e.etat, e.document.as_deref()), (EtatDuDevis::Accepte, Some(doc.id().as_str())));
    let r = adaptateurs::reponse::DepotSuiviSqlx::new(pool.clone()).reponse(&a.compte_id, doc.id().as_str()).await.unwrap().unwrap();
    assert_eq!(r.sens, SensReponse::Accepte);
    let mut tx = adaptateurs::proprietaire::transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let (par,): (String,) = sqlx::query_as("SELECT notee_par FROM reponse_devis WHERE document_id = $1::uuid").bind(doc.id().as_str()).fetch_one(&mut *tx).await.unwrap();
    assert_eq!(par, "professionnel");
    tx.commit().await.unwrap();
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative (4.8, 4.9) — une ligne de `reponse_devis` ne se modifie ni ne se supprime, la table ne se
// vide pas (déclencheur d'ajout seul, dans les deux modes) ; une seconde réponse est refusée ; un
// brouillon n'a pas de réponse et ne s'annule pas
async fn r48_ajout_seul_et_transitions() {
    let pool = pool().await;
    let (a, c) = compte(&pool).await;
    let id = brouillon(&pool, &a, &c).await;
    assert!(matches!(noter(&pool, &a, &id, 1, "accepte").await, Err(application::reponse::ErreurSuivi::Refusee(_))));
    assert!(matches!(annuler(&pool, &a, &id, 1).await, Err(application::reponse::ErreurSuivi::Refusee(_))));
    let doc = envoyer(&pool, &a, &id, 1).await.unwrap();
    noter(&pool, &a, &id, 2, "refuse").await.unwrap();
    assert!(matches!(noter(&pool, &a, &id, 3, "accepte").await, Err(application::reponse::ErreurSuivi::Refusee(_))));
    let mut tx = sans_role(&pool, &a.compte_id).await;
    let d = doc.id().as_str().to_string();
    for (q, attendu) in [
        (format!("UPDATE reponse_devis SET reponse = 'accepte' WHERE document_id = '{d}'"), "ajout seul"),
        (format!("DELETE FROM reponse_devis WHERE document_id = '{d}'"), "ajout seul"),
        ("TRUNCATE reponse_devis".to_string(), "ajout seul"),
        (format!("INSERT INTO reponse_devis (compte_id, document_id, reponse, notee_le, notee_par) VALUES ('{}', '{d}', 'accepte', '2026-11-19T10:00:00Z', 'professionnel')", a.compte_id), "reponse_devis_pkey"),
        (format!("UPDATE devis SET etat = 'annule' WHERE id = '{id}'"), "devis figé : transition refuse → annule"),
    ] {
        let e = refus(&mut tx, &q).await;
        assert!(e.contains(attendu), "{q} : {e}");
    }
    tx.rollback().await.unwrap();
    // Par la transaction du propriétaire : en mode « par rôle », le droit est retiré (REVOKE) ;
    // sinon le déclencheur refuse.
    let mut tx = adaptateurs::proprietaire::transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    for q in [format!("UPDATE reponse_devis SET reponse = 'accepte' WHERE document_id = '{d}'"), format!("DELETE FROM reponse_devis WHERE document_id = '{d}'"), "TRUNCATE reponse_devis".to_string()] {
        let e = refus(&mut tx, &q).await;
        assert!(e.contains("permission denied") || e.contains("ajout seul"), "{q} : {e}");
    }
    tx.rollback().await.unwrap();
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge @happy (4.9) — un devis envoyé s'annule : « annulé », sa référence et son document gardés,
// toujours lisible ; une version périmée n'annule rien ; deux annulations concurrentes : une seule passe
async fn r49_annuler() {
    let pool = pool().await;
    let (a, c) = compte(&pool).await;
    let id = brouillon(&pool, &a, &c).await;
    let doc = envoyer(&pool, &a, &id, 1).await.unwrap();
    assert!(matches!(annuler(&pool, &a, &id, 1).await, Err(application::reponse::ErreurSuivi::Refusee(_))));
    let (x, y) = tokio::join!(annuler(&pool, &a, &id, 2), annuler(&pool, &a, &id, 2));
    assert_eq!([x.is_ok(), y.is_ok()].iter().filter(|o| **o).count(), 1, "{x:?} {y:?}");
    let e = DepotEnvoiSqlx::new(pool.clone()).etat(&a.compte_id, &id).await.unwrap().unwrap();
    assert_eq!((e.etat, e.version.valeur(), e.document.as_deref()), (EtatDuDevis::Annule, 3, Some(doc.id().as_str())));
    let etats = DepotEnvoiSqlx::new(pool.clone()).etats(&a.compte_id).await.unwrap();
    assert!(etats.iter().any(|(i, e, r)| (i, *e) == (&id, EtatDuDevis::Annule) && r.as_deref() == doc.numero().map(|n| n.reference()).as_deref()), "référence gardée");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security (4.8, 4.9) — le devis envoyé de A : B ne note pas sa réponse, ne l'annule pas (introuvable) ;
// la réponse de A n'est pas lisible par B (politique du propriétaire)
async fn r48_r49_cloisonnement() {
    use domaine::reponse::SuiviDevis;
    let pool = pool().await;
    let (a, c) = compte(&pool).await;
    let (b, _) = compte(&pool).await;
    let id = brouillon(&pool, &a, &c).await;
    let doc = envoyer(&pool, &a, &id, 1).await.unwrap();
    let introuvable = Err(application::reponse::ErreurSuivi::Application(ErreurApplication::Introuvable));
    assert_eq!(noter(&pool, &b, &id, 2, "accepte").await, introuvable);
    assert_eq!(annuler(&pool, &b, &id, 2).await, introuvable);
    noter(&pool, &a, &id, 2, "accepte").await.unwrap();
    assert_eq!(adaptateurs::reponse::DepotSuiviSqlx::new(pool.clone()).reponse(&b.compte_id, doc.id().as_str()).await.unwrap(), None);
}

// --- Story 7.2 : suivre ses documents émis et leurs états ---------------------------------------

async fn suivi(pool: &PgPool, ctx: &Contexte, jour: &str, type_document: Option<&str>, etat: Option<&str>) -> Vec<domaine::suivi::DocumentSuivi> {
    let filtre = application::suivi::FiltreSuivi { type_document: type_document.map(Into::into), etat: etat.map(Into::into) };
    application::suivi::ListerDocuments { documents: &adaptateurs::suivi::AccueilSqlx::new(pool.clone()), aujourd_hui: DateCalendaire::analyser(jour).unwrap() }
        .executer(ctx, &filtre)
        .await
        .unwrap()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy (7.2) — envoyé, accepté, refusé, annulé : chacun avec son type, sa référence, son client tel
// que l'instantané le porte (la fiche renommée depuis n'y change rien) et son état ; filtre par type
// et par état ; @negative — aucun document émis : une liste vide
async fn r72_suivi_des_documents_emis() {
    use domaine::suivi::EtatSuivi;
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    assert!(suivi(&pool, &a, "2026-11-19", None, None).await.is_empty(), "aucun document émis");
    let mut ids = Vec::new();
    for _ in 0..4 {
        let id = brouillon(&pool, &a, &client).await;
        envoyer(&pool, &a, &id, 1).await.unwrap();
        ids.push(id);
    }
    noter(&pool, &a, &ids[1], 2, "accepte").await.unwrap();
    noter(&pool, &a, &ids[2], 2, "refuse").await.unwrap();
    annuler(&pool, &a, &ids[3], 2).await.unwrap();
    let saisie = SaisieClient { nom: "Nom changé depuis".into(), type_client: Some(TypeDeClient::Entreprise), ..Default::default() };
    application::clients::ModifierClient { clients: &DepotClientsSqlx::new(pool.clone()) }.executer(&a, &client, Some(1), &saisie).await.unwrap();

    let tous = suivi(&pool, &a, "2026-11-19", None, None).await;
    assert_eq!(tous.len(), 4);
    assert!(tous.iter().all(|d| d.document.type_document == "devis" && d.document.reference.is_some() && d.document.client.as_deref() == Some("Awa Essai")), "client de l'instantané");
    let etat_de = |id: &str| tous.iter().find(|d| d.document.devis.as_ref().is_some_and(|x| x.id == id)).map(|d| d.etat);
    assert_eq!(
        [etat_de(&ids[0]), etat_de(&ids[1]), etat_de(&ids[2]), etat_de(&ids[3])],
        [Some(EtatSuivi::Envoye), Some(EtatSuivi::Accepte), Some(EtatSuivi::Refuse), Some(EtatSuivi::Annule)]
    );
    for (etat, attendu) in [("envoye", 1), ("accepte", 1), ("refuse", 1), ("annule", 1), ("expire", 0)] {
        assert_eq!(suivi(&pool, &a, "2026-11-19", Some("devis"), Some(etat)).await.len(), attendu, "devis {etat}");
    }
    assert!(suivi(&pool, &a, "2026-11-19", Some("facture"), None).await.is_empty(), "aucune facture");
    let lus = application::suivi::ListerDocuments { documents: &adaptateurs::suivi::AccueilSqlx::new(pool.clone()), aujourd_hui: date() }
        .executer(&a, &application::suivi::FiltreSuivi { type_document: None, etat: Some("brouillon".into()) })
        .await;
    assert!(matches!(lus, Err(ErreurApplication::Validation(_))), "un brouillon n'est pas un état du suivi");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge (7.2) — la validité (31/12/2026) : envoyé le jour même, expiré le lendemain (lu, jamais
// gardé) ; un expiré n'est plus « envoyé » ; nombreux documents, le plus récent d'abord
async fn r72_validite_passee_et_nombreux() {
    use domaine::suivi::EtatSuivi;
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let mut refs = Vec::new();
    for _ in 0..30 {
        let id = brouillon(&pool, &a, &client).await;
        refs.push(envoyer(&pool, &a, &id, 1).await.unwrap().id().as_str().to_string());
    }
    let le_jour = suivi(&pool, &a, "2026-12-31", None, None).await;
    assert_eq!(le_jour.len(), 30);
    assert!(le_jour.iter().all(|d| d.etat == EtatSuivi::Envoye), "le jour même : pas expiré");
    refs.reverse();
    assert_eq!(le_jour.iter().map(|d| d.document.id.clone()).collect::<Vec<_>>(), refs, "le plus récent d'abord");
    assert_eq!(suivi(&pool, &a, "2027-01-01", None, Some("expire")).await.len(), 30, "le lendemain : expirés");
    assert!(suivi(&pool, &a, "2027-01-01", None, Some("envoye")).await.is_empty(), "un expiré n'est plus « envoyé »");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security (7.2) — uniquement mes documents : le compte B, qui a émis aussi, ne voit rien de A, et A
// rien de B
async fn r72_uniquement_mes_documents() {
    let pool = pool().await;
    let ((a, ca), (b, cb)) = (compte(&pool).await, compte(&pool).await);
    let (da, db) = (brouillon(&pool, &a, &ca).await, brouillon(&pool, &b, &cb).await);
    let doc_a = envoyer(&pool, &a, &da, 1).await.unwrap();
    let doc_b = envoyer(&pool, &b, &db, 1).await.unwrap();
    let de_a = suivi(&pool, &a, "2026-11-19", None, None).await;
    let de_b = suivi(&pool, &b, "2026-11-19", None, None).await;
    assert_eq!(de_a.iter().map(|d| d.document.id.as_str()).collect::<Vec<_>>(), [doc_a.id().as_str()]);
    assert_eq!(de_b.iter().map(|d| d.document.id.as_str()).collect::<Vec<_>>(), [doc_b.id().as_str()]);
}

// --- Story 7.4 : l'accueil, ce qui attend une action et les documents récents -------------------

async fn accueil(pool: &PgPool, ctx: &Contexte, jour: &str) -> domaine::suivi::Accueil {
    application::suivi::LireAccueil { lectures: &adaptateurs::suivi::AccueilSqlx::new(pool.clone()), aujourd_hui: DateCalendaire::analyser(jour).unwrap() }
        .executer(ctx)
        .await
        .unwrap()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy (7.4) — deux devis envoyés sans réponse : ce qui attend, avec référence, client de
// l'instantané et validité ; les documents récents ; un devis envoyé n'est plus un brouillon de
// l'accueil (défaut de 7.1 corrigé) ; @negative — accepté entre-temps : il n'attend plus
async fn r74_accueil_attente_et_recents() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let (x, y, z) = (brouillon(&pool, &a, &client).await, brouillon(&pool, &a, &client).await, brouillon(&pool, &a, &client).await);
    envoyer(&pool, &a, &x, 1).await.unwrap();
    envoyer(&pool, &a, &y, 1).await.unwrap();
    let acc = accueil(&pool, &a, "2026-11-19").await;
    assert_eq!(acc.brouillons.iter().map(|b| b.id.clone()).collect::<Vec<_>>(), [z.clone()], "un devis envoyé n'est plus un brouillon de l'accueil");
    let attente: Vec<String> = acc.en_attente.iter().filter_map(|d| d.document.devis.as_ref().map(|v| v.id.clone())).collect();
    assert_eq!((attente.len(), acc.en_attente_total), (2, 2));
    assert!(attente.contains(&x) && attente.contains(&y));
    assert!(acc.en_attente.iter().all(|d| d.document.reference.is_some() && d.document.client.as_deref() == Some("Awa Essai") && d.document.devis.as_ref().is_some_and(|v| v.validite.is_some())));
    assert_eq!(acc.documents_recents.len(), 2);
    noter(&pool, &a, &x, 2, "accepte").await.unwrap();
    let acc = accueil(&pool, &a, "2026-11-19").await;
    assert_eq!(acc.en_attente.iter().filter_map(|d| d.document.devis.as_ref().map(|v| v.id.clone())).collect::<Vec<_>>(), [y], "accepté : il n'attend plus");
    assert_eq!(acc.documents_recents.len(), 2, "il reste parmi les documents récents");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge (7.4) — compte sans document émis : l'accueil de 7.1 (rien qui attend, rien de récent) ;
// validité du jour même : attend encore, le lendemain : n'attend plus ; nombreux devis sans réponse :
// cinq au plus, le total dit
async fn r74_accueil_bords() {
    use domaine::suivi::RECENTS;
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let id = brouillon(&pool, &a, &client).await;
    let vide = accueil(&pool, &a, "2026-11-19").await;
    assert!(vide.en_attente.is_empty() && vide.en_attente_total == 0 && vide.documents_recents.is_empty(), "rien d'émis : l'accueil de 7.1");
    assert_eq!(vide.brouillons.len(), 1);
    envoyer(&pool, &a, &id, 1).await.unwrap();
    assert_eq!(accueil(&pool, &a, "2026-12-31").await.en_attente_total, 1, "le jour même de la validité : attend");
    assert_eq!(accueil(&pool, &a, "2027-01-01").await.en_attente_total, 0, "le lendemain : expiré, n'attend plus");
    for _ in 0..11 {
        let id = brouillon(&pool, &a, &client).await;
        envoyer(&pool, &a, &id, 1).await.unwrap();
    }
    let plein = accueil(&pool, &a, "2026-11-19").await;
    assert_eq!((plein.en_attente.len(), plein.en_attente_total, plein.documents_recents.len()), (RECENTS, 12, RECENTS));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security (7.4) — uniquement mes documents : ce qui attend chez B n'apparaît pas chez A
async fn r74_accueil_uniquement_les_miens() {
    let pool = pool().await;
    let ((a, ca), (b, cb)) = (compte(&pool).await, compte(&pool).await);
    let (da, db) = (brouillon(&pool, &a, &ca).await, brouillon(&pool, &b, &cb).await);
    let doc_a = envoyer(&pool, &a, &da, 1).await.unwrap();
    let doc_b = envoyer(&pool, &b, &db, 1).await.unwrap();
    let acc_a = accueil(&pool, &a, "2026-11-19").await;
    let texte = format!("{acc_a:?}");
    assert!(texte.contains(doc_a.id().as_str()));
    assert!(!texte.contains(doc_b.id().as_str()) && !texte.contains(&db), "rien de B chez A");
}
