//! S0.19 — l'émission sur PostgreSQL réel — `#[ignore]` : joué par le gate `integration`, **dans
//! les deux modes d'isolation**, login sans privilège, un test à la fois. Comptes neufs à chaque test.
//! Les refus sont prouvés **par le message du déclencheur** (« ajout seul : … ») quand c'est lui qui
//! refuse : un refus de droit (mode par rôle) est une autre barrière, nommée comme telle. Aucun
//! littéral de pays : les profils sont lus du catalogue et de la fixture.
mod vu;
#[allow(unused_imports)]
use vu::{emettre_vu, pour_vu};
use std::sync::{Arc, Mutex};

use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identite_coeur::identite;
use adaptateurs::proprietaire::{isolation, pro1, transaction_proprietaire, Isolation};
use application::emission::{EmettreDocument, ErreurEmission, LireDocumentEmis};
use application::identite::Contexte;
use coeur::calcul::{LigneSaisie, Parties};
use coeur::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use coeur::emission::{ClientEmis, DateEmission, DemandeEmission, LigneEmise, RefusEmission, TypeDocument};
use coeur::profil::{Brut, CatalogueProfils, Profil, Resolution};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::emission::HorlogeCalendaire;
use domaine::logo::{DepotLogos, Logo};

/// Aucun logo : le logo figé à l'émission est éprouvé par `tests/logo.rs` (S4).
struct SansLogo;
impl DepotLogos for SansLogo {
    async fn lire(&self, _: &str) -> Result<Option<Logo>, domaine::RepoError> {
        Ok(None)
    }
    async fn deposer(&self, _: &str, _: &Logo) -> Result<(), domaine::RepoError> {
        Ok(())
    }
    async fn retirer(&self, _: &str) -> Result<bool, domaine::RepoError> {
        Ok(false)
    }
}
use domaine::identite::Adresse;
use sqlx::PgPool;

const FIXTURE_TEXTE: &str = include_str!("../../profils/fixtures/fr.toml");

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("emission-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn catalogue_avec(fixture: &str) -> CatalogueEmbarque {
    let mut t: Vec<(&str, &str)> = PROFILS_LIVRES.to_vec();
    t.push(("profils/fixtures/fr.toml", fixture));
    CatalogueEmbarque::depuis_textes(&t).unwrap()
}

fn catalogue() -> CatalogueEmbarque {
    catalogue_avec(FIXTURE_TEXTE)
}

fn code_fixture() -> String {
    Profil::depuis_texte(FIXTURE_TEXTE).unwrap().code().to_string()
}

fn nouvel_id() -> Identifiant {
    Identifiant::analyser(&uuid::Uuid::new_v4().to_string()).unwrap()
}

/// Une facture d'essai : un régime qui facture la taxe, le premier traitement à taux.
fn demande(p: &Profil, client: Option<&Identifiant>) -> DemandeEmission {
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    let regime = p
        .ids("P3", "regime")
        .into_iter()
        .find(|r| matches!(p.resoudre("P3", "regime", Some(r), jour), Resolution::Renseignee(v) if v.contenu().champ("facture_taxe").and_then(Brut::booleen) == Some(true)))
        .unwrap()
        .to_string();
    let traitement = p.ids("P4", "traitement").into_iter().find(|t| p.taux(t, jour).is_some()).unwrap().to_string();
    DemandeEmission {
        type_document: TypeDocument::Facture,
        parties: Parties { regime, ..Default::default() },
        emetteur: vec![("nom".into(), "Atelier d'essai".into())],
        client: client.map(|c| ClientEmis { id: c.clone(), champs: vec![("nom".into(), "Client d'essai".into())] }),
        lignes: vec![LigneEmise {
            designation: "Pose".into(),
            saisie: LigneSaisie {
                prix_unitaire: Montant::nouveau(1000, p.monnaie(jour).unwrap()).unwrap(),
                quantite: QuantiteExacte::analyser("2").unwrap(),
                remise: None,
                traitement,
                operation: None,
            },
        }],
        textes: vec![],
        document_origine: None,
        logo: None,
    }
}

async fn emettre_avec(pool: &PgPool, ctx: &Contexte, cat: &CatalogueEmbarque, code: &str, horloge: &impl HorlogeCalendaire) -> Result<coeur::emission::DocumentEmis, ErreurEmission> {
    let depot = DepotDocumentsEmisSqlx::new(pool.clone());
    let p = cat.profil(code).unwrap();
    emettre_vu(&EmettreDocument { documents: &depot, horloge, catalogue: cat, coeur: &identite(), logos: &SansLogo }, ctx, code, &nouvel_id(), &demande(p, None)).await
}

/// Transaction **sans changement de rôle**, compte posé : le déclencheur est alors la seule
/// barrière, dans les deux modes (en mode « sans rôle », c'est la transaction du propriétaire).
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

fn par_le_declencheur(m: &str) -> bool {
    m.contains("ajout seul :")
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — émission sur les deux profils ; relecture : instantané, date, fuseau, durée P11, client
async fn emettre_et_relire_sur_les_deux_profils() {
    let pool = pool().await;
    let cat = catalogue();
    for code in cat.codes() {
        let a = compte(&pool).await;
        let client = nouvel_id();
        let p = cat.profil(code).unwrap();
        let depot = DepotDocumentsEmisSqlx::new(pool.clone());
        let horloge = HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap();
        let doc = emettre_vu(&EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &identite(), logos: &SansLogo }, &a, code, &nouvel_id(), &demande(p, Some(&client)))
            .await
            .unwrap();
        let relu = LireDocumentEmis { documents: &depot }.executer(&a, doc.id().as_str()).await.unwrap();
        assert_eq!(relu.instantane, doc.instantane(), "profil {code}");
        assert_eq!(relu.empreinte_contenu, doc.empreinte_contenu());
        assert_eq!(relu.emis_le, "2026-11-19");
        assert_eq!(relu.conservation_mois, doc.conservation_mois());
        assert!(doc.conservation_mois().is_some());
        assert!(relu.instantane.contains(&format!("\"conservation_mois\":{}", doc.conservation_mois().unwrap())));
        assert!(relu.instantane.contains(&format!("\"fuseau\":\"{}\"", p.fuseau(doc.emis_le()).unwrap())));
        assert_eq!(relu.client.as_deref(), Some(client.as_str()));
        assert_eq!((relu.rang, relu.coeur_empreinte.as_str()), (Some(1), identite().empreinte.as_str()));
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — modification et suppression directes refusées, toujours, dans la transaction du
// propriétaire (par le droit en mode par rôle, par le déclencheur sinon) et sans changement de rôle
// (par le déclencheur, dans les deux modes) ; vidage refusé ; échéance refusée pour un compte actif
async fn modification_et_suppression_refusees() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let doc = emettre_avec(&pool, &a, &catalogue(), &code_fixture(), &HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap()).await.unwrap();
    let id = doc.id().as_str().to_string();
    let modifier = format!("UPDATE document_emis SET total_du = 0 WHERE id = '{id}'");
    let supprimer = format!("DELETE FROM document_emis WHERE id = '{id}'");
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    for q in [&modifier, &supprimer, &"TRUNCATE document_emis CASCADE".to_string()] {
        let m = refus(&mut tx, q).await;
        match isolation() {
            Isolation::Role => assert!(m.contains("permission denied") || par_le_declencheur(&m), "{q} : {m}"),
            Isolation::SansRole => assert!(par_le_declencheur(&m), "{q} : {m}"),
        }
    }
    tx.rollback().await.unwrap();
    let mut tx = sans_role(&pool, &a.compte_id).await;
    for q in [&modifier, &supprimer, &"TRUNCATE document_emis CASCADE".to_string(), &"TRUNCATE certification".to_string()] {
        let m = refus(&mut tx, q).await;
        assert!(par_le_declencheur(&m), "{q} : {m}");
    }
    let m = refus(&mut tx, &format!(
        "INSERT INTO echeance_conservation (id, compte_id, document_id, echeance, duree_mois, depart, profil_code, profil_revision, calculee_le) \
         VALUES (gen_random_uuid(), '{}', '{id}', DATE '2099-01-01', 1, DATE '2026-11-19', 'x', 1, DATE '2026-11-19')", a.compte_id)).await;
    assert!(par_le_declencheur(&m) && m.contains("pas fermé"), "{m}");
    tx.rollback().await.unwrap();
    let relu = LireDocumentEmis { documents: &DepotDocumentsEmisSqlx::new(pool.clone()) }.executer(&a, &id).await.unwrap();
    assert_eq!(relu.instantane, doc.instantane(), "le document est inchangé");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — émission incomplète : refusée, aucune référence consommée
async fn emission_refusee_sans_reference_consommee() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let cat = catalogue();
    let code = code_fixture();
    let depot = DepotDocumentsEmisSqlx::new(pool.clone());
    let horloge = HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap();
    let mut incomplet = demande(cat.profil(&code).unwrap(), None);
    incomplet.lignes.clear();
    let e = emettre_vu(&EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &identite(), logos: &SansLogo }, &a, &code, &nouvel_id(), &incomplet).await.unwrap_err();
    assert!(matches!(e, ErreurEmission::Refusee(RefusEmission::Incomplet(_))), "{e:?}");
    let ok = emettre_avec(&pool, &a, &cat, &code, &horloge).await.unwrap();
    assert_eq!(ok.numero().unwrap().rang, 1);
}

/// Horloge d'essai pour la rafale : la date avance d'un jour tous les vingt appels.
struct HorlogeQuiAvance(Mutex<u32>);
impl HorlogeCalendaire for HorlogeQuiAvance {
    fn date_d_emission(&self, profil: &Profil) -> Result<DateEmission, String> {
        let mut n = self.0.lock().unwrap();
        *n += 1;
        let date = DateCalendaire::analyser(&format!("2026-11-{:02}", 1 + *n / 20)).unwrap();
        Ok(DateEmission { date, fuseau: profil.fuseau(date).ok_or("P14")?.into(), base_des_fuseaux: adaptateurs::horloge::base_des_fuseaux() })
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "base réelle : gate integration"]
// @edge — cent émissions simultanées pour un même émetteur et un même type : références uniques,
// continues, dans l'ordre des dates
async fn cent_emissions_simultanees() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let cat = Arc::new(catalogue());
    let horloge = Arc::new(HorlogeQuiAvance(Mutex::new(0)));
    let code = code_fixture();
    let mut taches = Vec::new();
    for _ in 0..100 {
        let (pool, a, cat, horloge, code) = (pool.clone(), a.clone(), cat.clone(), horloge.clone(), code.clone());
        taches.push(tokio::spawn(async move { emettre_avec(&pool, &a, &cat, &code, horloge.as_ref()).await.unwrap() }));
    }
    for t in taches {
        t.await.unwrap();
    }
    let lignes: Vec<(i64, chrono::NaiveDate)> = {
        let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
        let l = sqlx::query_as("SELECT rang, emis_le FROM document_emis WHERE compte_id = $1::uuid ORDER BY rang")
            .bind(&a.compte_id)
            .fetch_all(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        l
    };
    assert_eq!(lignes.iter().map(|(r, _)| *r).collect::<Vec<_>>(), (1..=100).collect::<Vec<i64>>());
    assert!(lignes.windows(2).all(|w| w[0].1 <= w[1].1), "références dans l'ordre des dates");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — changement d'année : la suite continue ; 23 h 30 à l'heure du fuseau de la fixture, le
// soir du changement d'heure : emis_le est la date du fuseau, pas celle de la base
async fn changement_d_annee_et_d_heure() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let cat = catalogue();
    let code = code_fixture();
    let x = emettre_avec(&pool, &a, &cat, &code, &HorlogeDuFuseau::a_l_instant("2026-10-24T21:30:00Z").unwrap()).await.unwrap();
    let y = emettre_avec(&pool, &a, &cat, &code, &HorlogeDuFuseau::a_l_instant("2026-10-24T22:30:00Z").unwrap()).await.unwrap();
    assert_eq!((x.emis_le().to_string().as_str(), y.emis_le().to_string().as_str()), ("2026-10-24", "2026-10-25"));
    let z = emettre_avec(&pool, &a, &cat, &code, &HorlogeDuFuseau::a_l_instant("2027-01-01T10:00:00Z").unwrap()).await.unwrap();
    assert_eq!(z.numero().unwrap().rang, 3, "aucune remise à zéro au changement d'année");
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let base: chrono::NaiveDate = sqlx::query_scalar("SELECT emis_le FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid")
        .bind(&a.compte_id)
        .bind(y.id().as_str())
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(base.to_string(), "2026-10-25");
    tx.commit().await.unwrap();
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — P11 « non renseigné » : conservation_mois vide, et aucune échéance ne peut être écrite,
// même pour un compte fermé ; et le seul chemin, sur des données antidatées : après le lendemain de
// l'échéance d'un compte fermé, la suppression passe (forme finale des déclencheurs), dans l'ordre
async fn p11_non_renseigne_et_seul_chemin() {
    let pool = pool().await;
    let code = code_fixture();
    // P11 non renseigné : la fixture, sa valeur de durée marquée « non renseigné ».
    let debut = FIXTURE_TEXTE.find("cle = \"conservation\"").unwrap();
    let mut sans_duree = FIXTURE_TEXTE.to_string();
    let bloc = &FIXTURE_TEXTE[debut..];
    let fin = debut + bloc.find("etat_adr").unwrap();
    sans_duree.replace_range(debut..fin, &FIXTURE_TEXTE[debut..fin].replace("confiance = \"etabli\"", "confiance = \"non_renseigne\""));
    let cat_sans = catalogue_avec(&sans_duree);
    let a = compte(&pool).await;
    let doc = emettre_avec(&pool, &a, &cat_sans, &code, &HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap()).await.unwrap();
    assert_eq!(doc.conservation_mois(), None);
    let relu = LireDocumentEmis { documents: &DepotDocumentsEmisSqlx::new(pool.clone()) }.executer(&a, doc.id().as_str()).await.unwrap();
    assert_eq!(relu.conservation_mois, None);
    // Compte fermé (l'état existe dans le schéma, 1.6 y conduira) : l'échéance reste impossible.
    sqlx::query("UPDATE compte SET etat = 'ferme' WHERE id = $1::uuid").bind(&a.compte_id).execute(&pool).await.unwrap();
    let mut tx = sans_role(&pool, &a.compte_id).await;
    let inserer = |compte: &str, doc: &str, echeance: &str| format!(
        "INSERT INTO echeance_conservation (id, compte_id, document_id, echeance, duree_mois, depart, profil_code, profil_revision, calculee_le) \
         VALUES (gen_random_uuid(), '{compte}', '{doc}', DATE '{echeance}', 120, DATE '2010-01-01', 'x', 1, DATE '2026-11-19')");
    let m = refus(&mut tx, &inserer(&a.compte_id, doc.id().as_str(), "2099-01-01")).await;
    assert!(m.contains("non renseignée"), "{m}");
    tx.rollback().await.unwrap();

    // Données antidatées (ADR-017, point 4, « Preuve ») : émis en 2010, durée de la fixture.
    let b = compte(&pool).await;
    let vieux = emettre_avec(&pool, &b, &catalogue(), &code, &HorlogeDuFuseau::a_l_instant("2010-01-04T10:00:00Z").unwrap()).await.unwrap();
    let mois = vieux.conservation_mois().expect("durée de la fixture");
    let echeance = (chrono::NaiveDate::from_ymd_opt(2010, 1, 4).unwrap() + chrono::Months::new(mois)).to_string();
    let supprimer = format!("DELETE FROM document_emis WHERE id = '{}'", vieux.id().as_str());
    let mut tx = sans_role(&pool, &b.compte_id).await;
    assert!(refus(&mut tx, &supprimer).await.contains("pas fermé"));
    tx.rollback().await.unwrap();
    sqlx::query("UPDATE compte SET etat = 'ferme' WHERE id = $1::uuid").bind(&b.compte_id).execute(&pool).await.unwrap();
    let mut tx = sans_role(&pool, &b.compte_id).await;
    assert!(refus(&mut tx, &supprimer).await.contains("avant le lendemain"), "sans échéance écrite");
    let m = refus(&mut tx, &inserer(&b.compte_id, vieux.id().as_str(), "2019-12-31")).await;
    assert!(m.contains("augmentée de la durée"), "{m}");
    sqlx::query(&inserer(&b.compte_id, vieux.id().as_str(), &echeance)).execute(&mut *tx).await.unwrap();
    sqlx::query(&inserer(&b.compte_id, vieux.id().as_str(), "2021-01-01")).execute(&mut *tx).await.unwrap();
    assert!(refus(&mut tx, &inserer(&b.compte_id, vieux.id().as_str(), "2020-06-01")).await.contains("ne recule jamais"));
    let echeance_seule = format!("DELETE FROM echeance_conservation WHERE document_id = '{}'", vieux.id().as_str());
    assert!(refus(&mut tx, &echeance_seule).await.contains("encore conservé"));
    sqlx::query(&supprimer).execute(&mut *tx).await.expect("compte fermé, lendemain de l'échéance : le seul chemin passe");
    sqlx::query(&echeance_seule).execute(&mut *tx).await.expect("puis son échéance");
    tx.rollback().await.unwrap(); // rien n'est effacé pour de vrai : 1.7 portera la tâche
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — aucun réglage de session ni aucune horloge ne lève le refus ; le login ne peut pas
// couper les déclencheurs par la réplication ; en mode par rôle, le rôle ne peut pas les désactiver
async fn aucun_reglage_ne_leve_le_refus() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let doc = emettre_avec(&pool, &a, &catalogue(), &code_fixture(), &HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap()).await.unwrap();
    let id = doc.id().as_str().to_string();
    let mut tx = sans_role(&pool, &a.compte_id).await;
    for reglage in [
        "SET LOCAL TimeZone = 'Pacific/Kiritimati'",
        "SELECT set_config('df.plateforme', 'effacement', true)",
        "SELECT set_config('df.effacement', 'oui', true)",
        "SET LOCAL DateStyle = 'SQL, DMY'",
    ] {
        sqlx::query(reglage).execute(&mut *tx).await.unwrap();
    }
    for q in [format!("UPDATE document_emis SET etat = 'emis' WHERE id = '{id}'"), format!("DELETE FROM document_emis WHERE id = '{id}'")] {
        assert!(par_le_declencheur(&refus(&mut tx, &q).await), "{q}");
    }
    let m = refus(&mut tx, "SET LOCAL session_replication_role = replica").await;
    assert!(m.contains("permission denied"), "{m}");
    tx.rollback().await.unwrap();
    if isolation() == Isolation::Role {
        let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
        let m = refus(&mut tx, "ALTER TABLE document_emis DISABLE TRIGGER ajout_seul_ligne").await;
        assert!(m.contains("must be owner") || m.contains("propriétaire") || m.contains("permission denied"), "{m}");
        tx.rollback().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy (v0.6) — la colonne client porte l'identifiant d'une vraie fiche, sans clé étrangère : la
// fiche se modifie puis se supprime sans refus venu du document, et la colonne ne change pas ; et un
// document se relit identique, octet pour octet, après une révision du profil
async fn colonne_client_et_relecture_apres_revision() {
    use adaptateurs::clients::DepotClientsSqlx;
    use application::clients::{CreerClient, ModifierClient};
    use domaine::clients::{SaisieClient, TypeDeClient};
    let pool = pool().await;
    let a = compte(&pool).await;
    let fiche = uuid::Uuid::new_v4().to_string();
    let clients = DepotClientsSqlx::new(pool.clone());
    let saisie = |nom: &str| SaisieClient { nom: nom.into(), type_client: Some(TypeDeClient::Particulier), ..Default::default() };
    CreerClient { clients: &clients }.executer(&a, &fiche, &saisie("Client cité")).await.unwrap();
    let cat = catalogue();
    let code = code_fixture();
    let client = Identifiant::analyser(&fiche).unwrap();
    let depot = DepotDocumentsEmisSqlx::new(pool.clone());
    let horloge = HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap();
    let doc = emettre_vu(&EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &identite(), logos: &SansLogo }, &a, &code, &nouvel_id(), &demande(cat.profil(&code).unwrap(), Some(&client)))
        .await
        .unwrap();
    ModifierClient { clients: &clients }.executer(&a, &fiche, Some(1), &saisie("Client renommé")).await.unwrap();
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let n = sqlx::query("DELETE FROM client WHERE compte_id = $1::uuid AND id = $2::uuid").bind(&a.compte_id).bind(&fiche).execute(&mut *tx).await.unwrap();
    assert_eq!(n.rows_affected(), 1, "la fiche citée par un document émis se supprime");
    tx.commit().await.unwrap();
    // Révision du profil (la fixture, révision suivante) : une émission nouvelle la porte.
    let revise = FIXTURE_TEXTE.replacen("revision = 4", "revision = 5", 1);
    let cat_revise = catalogue_avec(&revise);
    let apres = emettre_avec(&pool, &a, &cat_revise, &code, &horloge).await.unwrap();
    assert_eq!(apres.profil_revision(), 5);
    let relu = LireDocumentEmis { documents: &depot }.executer(&a, doc.id().as_str()).await.unwrap();
    assert_eq!(relu.instantane, doc.instantane(), "relu identique, octet pour octet");
    assert_eq!(relu.empreinte_contenu, doc.empreinte_contenu());
    assert_eq!(relu.client.as_deref(), Some(fiche.as_str()), "la colonne client ne change pas");
    assert!(relu.instantane.contains("\"revision\":4") && relu.instantane.contains("Client d'essai"));
}

/// Les tables en ajout seul (celles qui portent le déclencheur `ajout_seul_ligne`) et les clés
/// étrangères qui en partent vers une table effaçable : une ligne par manquement.
async fn cles_vers_des_tables_effacables(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "WITH ajout_seul AS (SELECT DISTINCT tgrelid FROM pg_trigger WHERE tgname = 'ajout_seul_ligne' AND NOT tgisinternal) \
         SELECT c.relname::text || ' → ' || r.relname::text FROM pg_constraint k \
         JOIN pg_class c ON c.oid = k.conrelid JOIN pg_class r ON r.oid = k.confrelid \
         WHERE k.contype = 'f' AND k.conrelid IN (SELECT tgrelid FROM ajout_seul) \
           AND r.relname <> 'compte' AND k.confrelid NOT IN (SELECT tgrelid FROM ajout_seul) ORDER BY 1",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — règle de structure : aucune table en ajout seul ne cite une table effaçable ; la
// colonne client n'a aucune clé étrangère ; une table d'essai qui citerait client est vue ; PRO1 ;
// le document d'un autre compte est introuvable, et sa suite n'est pas partagée
async fn structure_pro1_et_cloisonnement() {
    let pool = pool().await;
    assert_eq!(cles_vers_des_tables_effacables(&pool).await, Vec::<String>::new());
    let tables: Vec<String> = sqlx::query_scalar("SELECT DISTINCT c.relname::text FROM pg_trigger t JOIN pg_class c ON c.oid = t.tgrelid WHERE t.tgname = 'ajout_seul_ligne' ORDER BY 1")
        .fetch_all(&pool)
        .await
        .unwrap();
    for t in ["certification", "document_emis", "echeance_conservation"] {
        assert!(tables.iter().any(|x| x == t), "{t} sans déclencheur");
    }
    let cle_client: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pg_constraint k JOIN pg_class c ON c.oid = k.conrelid JOIN pg_attribute a ON a.attrelid = k.conrelid \
         AND a.attnum = ANY (k.conkey) WHERE k.contype = 'f' AND c.relname = 'document_emis' AND a.attname = 'client')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!cle_client, "document_emis.client ne porte aucune clé étrangère");
    // Témoin : une table d'essai en ajout seul qui cite client est vue par le contrôle.
    for q in [
        "DROP TABLE IF EXISTS essai_ajout_seul",
        "CREATE TABLE essai_ajout_seul (compte_id UUID NOT NULL REFERENCES compte (id), client_id UUID NOT NULL, \
         FOREIGN KEY (compte_id, client_id) REFERENCES client (compte_id, id))",
        "CREATE TRIGGER ajout_seul_ligne BEFORE INSERT OR UPDATE OR DELETE ON essai_ajout_seul FOR EACH ROW EXECUTE FUNCTION ajout_seul('rattachee')",
    ] {
        sqlx::query(q).execute(&pool).await.unwrap();
    }
    let vu = cles_vers_des_tables_effacables(&pool).await;
    sqlx::query("DROP TABLE essai_ajout_seul").execute(&pool).await.unwrap();
    assert_eq!(vu, vec!["essai_ajout_seul → client".to_string()]);
    // PRO1 sur les tables de l'émission.
    let mut c = pool.acquire().await.unwrap();
    let manques = pro1(&mut c).await.unwrap();
    assert!(manques.is_empty(), "{manques:?}");
    // Cloisonnement.
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let cat = catalogue();
    let horloge = HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap();
    let doc = emettre_avec(&pool, &a, &cat, &code_fixture(), &horloge).await.unwrap();
    let lire = LireDocumentEmis { documents: &DepotDocumentsEmisSqlx::new(pool.clone()) };
    assert_eq!(lire.executer(&b, doc.id().as_str()).await.unwrap_err(), application::ErreurApplication::Introuvable);
    let de_b = emettre_avec(&pool, &b, &cat, &code_fixture(), &horloge).await.unwrap();
    assert_eq!(de_b.numero().unwrap().rang, 1, "la suite de B ne doit rien à A");
    let mut tx = transaction_proprietaire(&pool, &b.compte_id).await.unwrap();
    let vus: i64 = sqlx::query_scalar("SELECT count(*) FROM document_emis").fetch_one(&mut *tx).await.unwrap();
    assert_eq!(vus, 1, "B ne voit que son document");
    tx.commit().await.unwrap();
}
