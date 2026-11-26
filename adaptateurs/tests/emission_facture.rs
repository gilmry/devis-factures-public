//! Story 6.3 — émettre une facture, sur PostgreSQL réel — `#[ignore]` : joué par le gate
//! `integration`, dans les deux modes d'isolation. Le chemin du service entier : demande lue comme
//! celle d'un devis (type « facture »), avertissement montré puis relu de sa trace (6.10), série et
//! compteur de la facture, scellement par le cœur sous le verrou, facture « émise » citant son
//! document ; puis « marquer envoyée ». La base refuse ensuite toute modification. Comptes neufs à
//! chaque test : les tests partagent la base. Aides reprises de `transformation.rs`.
use adaptateurs::avertissement::DepotAvertissementsSqlx;
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::factures::emission::DepotFacturesSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::identite_coeur::identite;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::proprietaire::transaction_proprietaire;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::avertissement::PresenterAvertissement;
use application::chiffrage::regle_pour;
use application::clients::CreerClient;
use application::entreprise::EnregistrerEntreprise;
use application::envoi::{EnvoyerDevis, ErreurEnvoi};
use application::factures::emission::{EmettreFacture, MarquerEnvoyee};
use application::identite::Contexte;
use application::reglage::{profil_offert, ChoisirPaysEtRegime, SaisieReglage};
use coeur::commun::{DateCalendaire, QuantiteExacte};
use coeur::emission::{avertissement_d_emission, DocumentEmis, TypeDocument};
use coeur::profil::{CatalogueProfils, Profil};
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, LigneDevis, MontantDeLigne};
use domaine::ecriture::DepotVersionne;
use domaine::entreprise::SaisieEntreprise;
use domaine::factures::{EmissionFactures, EtatDeLaFacture, IssueMarquage, MESSAGE_DEJA_EMISE};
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
    let a = Adresse::new(&format!("emission-facture-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    let ctx = Contexte { compte_id: id, session_id: nouvel_id() };
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(&ctx, None, &SaisieEntreprise { nom: "Atelier de la facture".into(), ..Default::default() })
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

/// Un brouillon de facture complet du compte (client facultatif), posé par le dépôt ; rend son identifiant.
async fn brouillon(pool: &PgPool, ctx: &Contexte, client: Option<&str>) -> String {
    let (p, regime) = profil();
    let regle = regle_pour(p, &regime, date()).unwrap();
    let traitement = if regle.impose.is_some() { None } else { regle.traitements.first().map(|t| t.id.clone()) };
    let ligne = LigneDevis::relue("Pose de carrelage".into(), QuantiteExacte::analyser("2.5").unwrap(), Some("m²".into()))
        .avec_prix(Some(MontantDeLigne::relu(150_000, regle.monnaie.code.clone())), None)
        .avec_traitement(traitement, None);
    let b = BrouillonDeDevis::relu(client.map(str::to_string), vec![ligne], Some(DateCalendaire::analyser("2026-12-31").unwrap()), Some("Accès par la cour".into()), None);
    let id = nouvel_id();
    DepotDevisSqlx::factures(pool.clone()).inserer_si_absente(&ctx.compte_id, &id, &b).await.unwrap();
    id
}

/// Montre l'avertissement de la facture (6.10) : sa trace est gardée ; rend le texte (ou `None`).
async fn avertir(pool: &PgPool, ctx: &Contexte, id: &str) -> Option<String> {
    let (reglages, avertissements) = (DepotReglagesSqlx::new(pool.clone()), DepotAvertissementsSqlx::new(pool.clone()));
    PresenterAvertissement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), reglages: &reglages, avertissements: &avertissements }
        .executer(ctx, id, TypeDocument::Facture)
        .await
        .unwrap()
}

/// Le profil livré exige-t-il un avertissement avant une facture, aujourd'hui ?
fn avertissement_exige() -> bool {
    let (p, _) = profil();
    avertissement_d_emission(p, TypeDocument::Facture, date()).unwrap().is_some()
}

async fn emettre(pool: &PgPool, ctx: &Contexte, id: &str, depuis: u64) -> Result<DocumentEmis, ErreurEnvoi> {
    let (devis, envoi, logos, reglages) = (DepotDevisSqlx::factures(pool.clone()), DepotEnvoiSqlx::new(pool.clone()), DepotLogosSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let (numerotations, entreprises, identifiants, clients) =
        (DepotNumerotationSqlx::new(pool.clone()), DepotEntreprisesSqlx::new(pool.clone()), DepotIdentifiantsSqlx::new(pool.clone()), DepotClientsSqlx::new(pool.clone()));
    let (factures, avertissements) = (DepotFacturesSqlx::new(pool.clone()), DepotAvertissementsSqlx::new(pool.clone()));
    let (horloge, coeur) = (HorlogeDuFuseau::systeme(), identite());
    let lecture = EnvoyerDevis {
        devis: &devis,
        envoi: &envoi,
        horloge: &horloge,
        catalogue: catalogue_livre(),
        coeur: &coeur,
        logos: &logos,
        reglages: &reglages,
        numerotations: &numerotations,
        entreprises: &entreprises,
        identifiants: &identifiants,
        clients: &clients,
    };
    EmettreFacture { lecture: &lecture, factures: &factures, avertissements: &avertissements }.executer(ctx, id, Some(depuis), &nouvel_id()).await
}

async fn etat(pool: &PgPool, ctx: &Contexte, id: &str) -> (EtatDeLaFacture, u64, Option<String>) {
    let e = DepotFacturesSqlx::new(pool.clone()).etat(&ctx.compte_id, id).await.unwrap().unwrap();
    (e.etat, e.version.valeur(), e.document)
}

async fn documents(pool: &PgPool, ctx: &Contexte) -> i64 {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM document_emis WHERE compte_id = $1::uuid").bind(&ctx.compte_id).fetch_one(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    n
}

/// Une écriture directe sur la base, sous le rôle du propriétaire ; rend son issue.
async fn ecrire(pool: &PgPool, ctx: &Contexte, sql: &str, id: &str) -> Result<u64, sqlx::Error> {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let r = sqlx::query(sql).bind(&ctx.compte_id).bind(id).execute(&mut *tx).await;
    match r {
        Ok(r) => {
            tx.commit().await.unwrap();
            Ok(r.rows_affected())
        }
        Err(e) => {
            tx.rollback().await.ok();
            Err(e)
        }
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — avertissement montré, puis émise : document de type facture, numéroté (rang 1), citée par
// la facture « émise », version 2 ; la liste des états porte sa référence ; puis « envoyée », version 3
async fn facture_emise_puis_envoyee() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = brouillon(&pool, &a, Some(&client)).await;
    let montre = avertir(&pool, &a, &f).await;
    assert_eq!(montre.is_some(), avertissement_exige());
    let doc = emettre(&pool, &a, &f, 1).await.unwrap();
    assert_eq!(doc.type_document(), TypeDocument::Facture);
    assert_eq!(doc.numero().map(|n| n.rang), Some(1), "premier rang de la série des factures");
    let (e, v, d) = etat(&pool, &a, &f).await;
    assert_eq!((e, v, d.as_deref()), (EtatDeLaFacture::Emise, 2, Some(doc.id().as_str())));
    let i: serde_json::Value = serde_json::from_str(doc.instantane()).unwrap();
    if let Some(t) = &montre {
        assert_eq!(i["avertissement_vu"]["texte"].as_str(), Some(t.as_str()), "le texte montré est scellé");
    }
    let etats = DepotFacturesSqlx::new(pool.clone()).etats(&a.compte_id).await.unwrap();
    assert!(etats.iter().any(|(id, e, r)| id == &f && *e == EtatDeLaFacture::Emise && r.is_some()), "{etats:?}");
    let factures = DepotFacturesSqlx::new(pool.clone());
    let v = MarquerEnvoyee { factures: &factures }.executer(&a, &f, Some(2)).await.unwrap();
    assert_eq!(v.valeur(), 3);
    assert_eq!(etat(&pool, &a, &f).await.0, EtatDeLaFacture::Envoyee);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — avertissement exigé jamais montré (appel direct) : refusé, rien d'émis, aucune
// référence consommée ; montré ensuite, la facture prend le premier rang
async fn sans_avertissement_refusee() {
    if !avertissement_exige() {
        return;
    }
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = brouillon(&pool, &a, Some(&client)).await;
    let avant = documents(&pool, &a).await;
    match emettre(&pool, &a, &f, 1).await {
        Err(ErreurEnvoi::Refusee(r)) => assert!(!r.to_string().is_empty()),
        autre => panic!("attendu : refus, obtenu {autre:?}"),
    }
    assert_eq!(documents(&pool, &a).await, avant);
    assert_eq!(etat(&pool, &a, &f).await.0, EtatDeLaFacture::Brouillon);
    avertir(&pool, &a, &f).await;
    assert_eq!(emettre(&pool, &a, &f, 1).await.unwrap().numero().map(|n| n.rang), Some(1));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — brouillon incomplet (client à rattacher) : chaque manque nommé, rien n'est émis
async fn incomplete_refusee() {
    let pool = pool().await;
    let (a, _) = compte(&pool).await;
    let f = brouillon(&pool, &a, None).await;
    avertir(&pool, &a, &f).await;
    match emettre(&pool, &a, &f, 1).await {
        Err(ErreurEnvoi::Incomplet(m)) => assert!(!m.is_empty()),
        autre => panic!("attendu : incomplet, obtenu {autre:?}"),
    }
    assert_eq!(etat(&pool, &a, &f).await, (EtatDeLaFacture::Brouillon, 1, None));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — version passée : rien n'est émis ; émise deux fois : la seconde refusée (« déjà émise ») ;
// « marquer envoyée » un brouillon : refusé
async fn version_passee_et_double_emission() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = brouillon(&pool, &a, Some(&client)).await;
    avertir(&pool, &a, &f).await;
    let factures = DepotFacturesSqlx::new(pool.clone());
    assert!(matches!(MarquerEnvoyee { factures: &factures }.executer(&a, &f, Some(1)).await, Err(ErreurEnvoi::Perime(_))));
    assert!(matches!(emettre(&pool, &a, &f, 7).await, Err(ErreurEnvoi::Perime(_))));
    emettre(&pool, &a, &f, 1).await.unwrap();
    match emettre(&pool, &a, &f, 2).await {
        Err(ErreurEnvoi::Perime(m)) => assert_eq!(m, MESSAGE_DEJA_EMISE),
        autre => panic!("attendu : déjà émise, obtenu {autre:?}"),
    }
    assert_eq!(factures.marquer_envoyee(&a.compte_id, &f, domaine::version::Version::depuis(9).unwrap()).await.unwrap(), IssueMarquage::Perime);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — deux émissions simultanées de la même facture : une seule réussit, un seul document
async fn emissions_simultanees() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = brouillon(&pool, &a, Some(&client)).await;
    avertir(&pool, &a, &f).await;
    let avant = documents(&pool, &a).await;
    let (x, y) = tokio::join!(emettre(&pool, &a, &f, 1), emettre(&pool, &a, &f, 1));
    assert_eq!([x.is_ok(), y.is_ok()].iter().filter(|o| **o).count(), 1, "{x:?} / {y:?}");
    assert_eq!(documents(&pool, &a).await, avant + 1);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — émise, la base refuse : contenu modifié, retour en brouillon, suppression, ligne
// ajoutée, modifiée ou retirée ; le dépôt des brouillons ne la modifie pas non plus
async fn facture_emise_figee_par_la_base() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = brouillon(&pool, &a, Some(&client)).await;
    avertir(&pool, &a, &f).await;
    emettre(&pool, &a, &f, 1).await.unwrap();
    for sql in [
        "UPDATE brouillon_facture SET notes = 'autre' WHERE compte_id = $1::uuid AND id = $2::uuid",
        "UPDATE brouillon_facture SET etat = 'brouillon', document_id = NULL WHERE compte_id = $1::uuid AND id = $2::uuid",
        "DELETE FROM brouillon_facture WHERE compte_id = $1::uuid AND id = $2::uuid",
        "UPDATE ligne_brouillon_facture SET designation = 'autre' WHERE compte_id = $1::uuid AND facture_id = $2::uuid",
        "DELETE FROM ligne_brouillon_facture WHERE compte_id = $1::uuid AND facture_id = $2::uuid",
    ] {
        assert!(ecrire(&pool, &a, sql, &f).await.is_err(), "la base a laissé passer : {sql}");
    }
    let lue = DepotDevisSqlx::factures(pool.clone());
    let b = BrouillonDeDevis::relu(Some(client.clone()), vec![], None, None, None);
    let r = lue.remplacer_si_version(&a.compte_id, &f, domaine::version::Version::depuis(2).unwrap(), &b).await;
    assert!(!matches!(r, Ok(domaine::ecriture::Remplacement::Remplacee(_))), "le dépôt des brouillons a remplacé une facture émise");
    assert_eq!(etat(&pool, &a, &f).await.1, 2, "rien n'a bougé");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — un autre compte : ni avertissement, ni émission, ni « envoyée » (introuvable, comme
// une facture absente) ; rien n'est écrit
async fn autre_compte_introuvable() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let (b, _) = compte(&pool).await;
    let f = brouillon(&pool, &a, Some(&client)).await;
    avertir(&pool, &a, &f).await;
    assert!(matches!(emettre(&pool, &b, &f, 1).await, Err(ErreurEnvoi::Application(application::ErreurApplication::Introuvable))));
    let factures = DepotFacturesSqlx::new(pool.clone());
    assert!(matches!(MarquerEnvoyee { factures: &factures }.executer(&b, &f, Some(1)).await, Err(ErreurEnvoi::Application(application::ErreurApplication::Introuvable))));
    assert!(factures.etat(&b.compte_id, &f).await.unwrap().is_none());
    assert_eq!(etat(&pool, &a, &f).await, (EtatDeLaFacture::Brouillon, 1, None));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// Fusion du Sprint 8 (voie A dans V8), croisement de 6.3 avec 5.1 et 5.4, revu par 6.11 : une facture
// émise n'est ni rendue ni remise par les routes **du devis** (sous l'identifiant de la facture comme
// sous celui de son document, elle y est introuvable, à l'identique d'un devis absent ; rien n'est
// déposé). Depuis 6.11, elle a ses voies et son gabarit : la tâche d'envoi la rend avec le gabarit de
// la facture, jamais celui du devis.
async fn fusion_s8_facture_emise_ni_rendue_ni_remise_comme_un_devis() {
    use adaptateurs::remise::DepotRemisesSqlx;
    use adaptateurs::rendu::{rendre_maintenant, DocumentsARemettreSqlx, RenduTypst};
    use application::remise::{ErreurRemise, ListerRemisesDevis, RemettreDevisParCourriel};
    use application::rendu::{ErreurFichier, ObtenirFichierDevis};
    use application::ErreurApplication;
    use domaine::rendu::{DevisARemettre, DocumentsARemettre, FICHIER_OCTETS_MAX_DEFAUT};
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    sqlx::query("UPDATE client SET adresse_electronique = 'awa@client.invalid' WHERE id = $1::uuid").bind(&client).execute(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    let f = brouillon(&pool, &a, Some(&client)).await;
    avertir(&pool, &a, &f).await;
    let doc = emettre(&pool, &a, &f, 1).await.unwrap();
    assert_eq!(doc.type_document(), TypeDocument::Facture);

    let (documents, remises) = (DocumentsARemettreSqlx::new(pool.clone()), DepotRemisesSqlx::new(pool.clone()));
    let obtenir = ObtenirFichierDevis { documents: &documents, rendu: &RenduTypst, octets_max: FICHIER_OCTETS_MAX_DEFAUT };
    let remettre = RemettreDevisParCourriel { documents: &documents, rendu: &RenduTypst, remises: &remises, octets_max: FICHIER_OCTETS_MAX_DEFAUT };
    for id in [f.as_str(), doc.id().as_str()] {
        assert_eq!(documents.du_devis(&a.compte_id, id).await.unwrap(), DevisARemettre::Absent, "{id}");
        assert_eq!(obtenir.executer(&a, id).await, Err(ErreurFichier::Application(ErreurApplication::Introuvable)), "{id}");
        assert!(matches!(remettre.executer(&a, id).await, Err(ErreurRemise::Application(ErreurApplication::Introuvable))), "{id}");
        assert_eq!(ListerRemisesDevis { documents: &documents, remises: &remises }.executer(&a, id).await, Err(ErreurApplication::Introuvable), "{id}");
    }
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM courriel_sortant WHERE sorte = 'remise_document'").fetch_one(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(n, 0, "rien n'est déposé");
    // Le document de la facture, lu comme le lirait la tâche d'envoi : rendu par le gabarit de la facture.
    let d = documents.document(&a.compte_id, doc.id().as_str()).await.unwrap().expect("document émis du compte");
    let pdf = rendre_maintenant(&d, catalogue_livre()).expect("le gabarit de la facture (6.11)");
    assert!(pdf.starts_with(b"%PDF-"));
    assert_ne!(adaptateurs::rendu::donnees(&d, catalogue_livre()).unwrap()["titre"], "Devis");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// Story 6.11 : les voies d'une facture. Émise : le fichier (le même, au bit près, que celui de la
// tâche d'envoi), la remise déposée, listée ; brouillon : refusé, rien ne part ; un autre compte : introuvable.
async fn facture_remise_par_ses_voies() {
    use adaptateurs::remise::DepotRemisesSqlx;
    use adaptateurs::rendu::{rendre_maintenant, DocumentsARemettreSqlx, RenduTypst};
    use application::remise::{ErreurRemise, ListerRemisesDevis, RemettreDevisParCourriel};
    use application::rendu::{ErreurFichier, ObtenirFichierFacture, Source};
    use application::ErreurApplication;
    use domaine::rendu::{DocumentsARemettre, FICHIER_OCTETS_MAX_DEFAUT, REFUS_BROUILLON_FACTURE};
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let (b, _) = compte(&pool).await;
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    sqlx::query("UPDATE client SET adresse_electronique = 'awa@client.invalid' WHERE id = $1::uuid").bind(&client).execute(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    let f = brouillon(&pool, &a, Some(&client)).await;
    let (documents, remises) = (DocumentsARemettreSqlx::new(pool.clone()), DepotRemisesSqlx::new(pool.clone()));
    let obtenir = ObtenirFichierFacture { documents: &documents, rendu: &RenduTypst, octets_max: FICHIER_OCTETS_MAX_DEFAUT };
    let remettre = RemettreDevisParCourriel { documents: &documents, rendu: &RenduTypst, remises: &remises, octets_max: FICHIER_OCTETS_MAX_DEFAUT };
    let lister = ListerRemisesDevis { documents: &documents, remises: &remises };
    // Brouillon : refusé, rien ne part.
    assert_eq!(obtenir.executer(&a, &f).await, Err(ErreurFichier::Refusee(REFUS_BROUILLON_FACTURE.into())));
    assert!(matches!(remettre.executer_pour(&a, Source::Facture, &f).await, Err(ErreurRemise::Etat(m)) if m == REFUS_BROUILLON_FACTURE));
    assert_eq!(lister.executer_pour(&a, Source::Facture, &f).await, Ok(vec![]));
    avertir(&pool, &a, &f).await;
    let doc = emettre(&pool, &a, &f, 1).await.unwrap();
    // Émise : le fichier, nommé par la référence, identique à celui de la tâche d'envoi.
    let fichier = obtenir.executer(&a, &f).await.expect("fichier de la facture");
    assert!(fichier.octets.starts_with(b"%PDF-") && fichier.nom.starts_with("facture-"), "{}", fichier.nom);
    let d = documents.document(&a.compte_id, doc.id().as_str()).await.unwrap().unwrap();
    assert_eq!(fichier.octets, rendre_maintenant(&d, catalogue_livre()).unwrap());
    // Un autre compte : introuvable, par les trois voies ; un identifiant illisible aussi.
    for (ctx, id) in [(&b, f.as_str()), (&a, "pas-un-uuid"), (&a, doc.id().as_str())] {
        assert_eq!(obtenir.executer(ctx, id).await, Err(ErreurFichier::Application(ErreurApplication::Introuvable)), "{id}");
        assert!(matches!(remettre.executer_pour(ctx, Source::Facture, id).await, Err(ErreurRemise::Application(ErreurApplication::Introuvable))), "{id}");
        assert_eq!(lister.executer_pour(ctx, Source::Facture, id).await, Err(ErreurApplication::Introuvable), "{id}");
    }
    // La remise : déposée, listée.
    remettre.executer_pour(&a, Source::Facture, &f).await.expect("remise déposée");
    let l = lister.executer_pour(&a, Source::Facture, &f).await.unwrap();
    assert_eq!(l.len(), 1);
    assert_eq!(l[0].destinataire, "awa@client.invalid");
}
