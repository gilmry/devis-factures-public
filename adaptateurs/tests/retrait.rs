//! Story 3.7 — retirer un client sur PostgreSQL réel — `#[ignore]` : joué par le gate `integration`,
//! **dans les deux modes d'isolation**, login sans privilège. Comptes neufs à chaque test. Ce que le
//! faux adaptateur ne prouve pas : « cité » lu sur `devis` **et** sur `document_emis` (un document émis
//! sans devis), la fiche et ses identifiants effacés ensemble, la clé étrangère qui refuse la
//! suppression directe d'un client cité, et un retrait au même instant qu'un rattachement.
mod vu;
#[allow(unused_imports)]
use vu::{emettre_vu, pour_vu};
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identite_coeur::identite;
use adaptateurs::proprietaire::transaction_proprietaire;
use adaptateurs::suivi::AccueilSqlx;
use application::clients::{ChercherClients, CreerClient, IssueRetrait, LireClient, ListerClients, RefusRetrait, RetablirClient, RetirerClient};
use application::devis::{CreerBrouillon, LireBrouillon, ModifierBrouillon};
use application::ecriture::RefusEcriture;
use application::emission::EmettreDocument;
use application::identite::Contexte;
use application::ErreurApplication;
use coeur::calcul::{LigneSaisie, Parties};
use coeur::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use coeur::emission::{ClientEmis, DemandeEmission, LigneEmise, TypeDocument};
use coeur::profil::{Brut, CatalogueProfils, Profil, Resolution};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::clients::{SaisieClient, TypeDeClient, CODE_CLIENT_ARCHIVE};
use domaine::devis::{SaisieBrouillon, SaisieLigne};
use domaine::identite::Adresse;
use domaine::logo::{DepotLogos, Logo};
use domaine::suivi::LecturesAccueil;
use sqlx::PgPool;

const FIXTURE_TEXTE: &str = include_str!("../../profils/fixtures/fr.toml");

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

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("retrait-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

async fn client(d: &DepotClientsSqlx, ctx: &Contexte, nom: &str) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    CreerClient { clients: d }.executer(ctx, &id, &SaisieClient { nom: nom.into(), type_client: Some(TypeDeClient::Particulier), ..Default::default() }).await.unwrap();
    id
}

fn brouillon(client: Option<&str>) -> SaisieBrouillon {
    SaisieBrouillon { client: client.map(str::to_string), lignes: vec![SaisieLigne { designation: "Pose".into(), quantite: "1".into(), ..Default::default() }], ..Default::default() }
}

/// Un identifiant légal posé à la main sur la fiche (la déclaration par le profil est éprouvée par
/// `tests/identifiants.rs`) : seul compte ici qu'il soit effacé avec elle.
async fn poser_identifiant(pool: &PgPool, ctx: &Contexte, client: &str) {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    sqlx::query("INSERT INTO identifiant_legal (compte_id, client_id, type_identifiant, valeur, rang) VALUES ($1::uuid, $2::uuid, 'essai', '123', 0)")
        .bind(&ctx.compte_id)
        .bind(client)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

async fn identifiants(pool: &PgPool, ctx: &Contexte, client: &str) -> i64 {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    sqlx::query_scalar("SELECT count(*) FROM identifiant_legal WHERE client_id = $1::uuid").bind(client).fetch_one(&mut *tx).await.unwrap()
}

/// Une facture émise qui cite le client, **sans aucun devis** (S0.19).
async fn emettre_pour(pool: &PgPool, ctx: &Contexte, client: &str) {
    let mut t: Vec<(&str, &str)> = PROFILS_LIVRES.to_vec();
    t.push(("profils/fixtures/fr.toml", FIXTURE_TEXTE));
    let cat = CatalogueEmbarque::depuis_textes(&t).unwrap();
    let code = Profil::depuis_texte(FIXTURE_TEXTE).unwrap().code().to_string();
    let p = cat.profil(&code).unwrap();
    let jour = DateCalendaire::analyser("2026-11-19").unwrap();
    let regime = p
        .ids("P3", "regime")
        .into_iter()
        .find(|r| matches!(p.resoudre("P3", "regime", Some(r), jour), Resolution::Renseignee(v) if v.contenu().champ("facture_taxe").and_then(Brut::booleen) == Some(true)))
        .unwrap()
        .to_string();
    let traitement = p.ids("P4", "traitement").into_iter().find(|t| p.taux(t, jour).is_some()).unwrap().to_string();
    let demande = DemandeEmission {
        type_document: TypeDocument::Facture,
        parties: Parties { regime, ..Default::default() },
        emetteur: vec![("nom".into(), "Atelier d'essai".into())],
        client: Some(ClientEmis { id: Identifiant::analyser(client).unwrap(), champs: vec![("nom".into(), "Client d'essai".into())] }),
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
    };
    let depot = DepotDocumentsEmisSqlx::new(pool.clone());
    let horloge = HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap();
    let id = Identifiant::analyser(&uuid::Uuid::new_v4().to_string()).unwrap();
    emettre_vu(&EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &identite(), logos: &SansLogo }, ctx, &code, &id, &demande).await.unwrap();
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — cité par un brouillon : archivé (hors de la liste courante et de l'accueil, dans celle des
// archivés, cherchable, lisible) ; non cité : supprimé avec ses identifiants ; rétabli : courant
async fn archiver_supprimer_retablir() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotClientsSqlx::new(pool.clone());
    let devis = DepotDevisSqlx::new(pool.clone());
    let (cite, libre) = (client(&d, &a, "Awa Diallo").await, client(&d, &a, "Moussa").await);
    CreerBrouillon { devis: &devis, clients: &d, regle: None }.executer(&a, &uuid::Uuid::new_v4().to_string(), &brouillon(Some(&cite))).await.unwrap();
    poser_identifiant(&pool, &a, &libre).await;

    let IssueRetrait::Archive(c) = RetirerClient { clients: &d }.executer(&a, &cite, Some(1), true).await.unwrap() else { panic!("cité : archivé") };
    assert!(c.est_archive() && c.fiche.version.valeur() == 2);
    let courants: Vec<String> = ListerClients { clients: &d }.executer(&a, false).await.unwrap().into_iter().map(|c| c.id).collect();
    assert_eq!(courants, [libre.clone()], "hors de la liste courante");
    assert_eq!(ListerClients { clients: &d }.executer(&a, true).await.unwrap().len(), 1, "dans la liste des archivés");
    assert_eq!(ChercherClients { clients: &d }.executer(&a, "diallo", true).await.unwrap().clients.len(), 1);
    assert!(ChercherClients { clients: &d }.executer(&a, "diallo", false).await.unwrap().clients.is_empty());
    assert!(LireClient { clients: &d }.executer(&a, &cite).await.unwrap().est_archive(), "lisible");
    let accueil = AccueilSqlx::new(pool.clone()).accueil(&a.compte_id, 5).await.unwrap();
    assert!(accueil.clients.iter().all(|c| c.id != cite), "l'accueil ne le propose plus");

    assert_eq!(RetirerClient { clients: &d }.executer(&a, &libre, Some(1), true).await.unwrap(), IssueRetrait::Supprime);
    assert!(LireClient { clients: &d }.executer(&a, &libre).await.is_err());
    assert_eq!(identifiants(&pool, &a, &libre).await, 0, "ses identifiants avec lui");

    let r = RetablirClient { clients: &d }.executer(&a, &cite, Some(2)).await.unwrap();
    assert!(!r.est_archive() && r.fiche.version.valeur() == 3);
    assert_eq!(ListerClients { clients: &d }.executer(&a, false).await.unwrap().len(), 1, "de nouveau courant");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — un client cité ne se supprime jamais : ni par le retrait (archivé), ni par une
// suppression directe en base (la clé étrangère refuse) ; version périmée : conflit, rien n'est fait ;
// archivé : ne se rattache à aucun nouveau brouillon
async fn cite_jamais_supprime() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotClientsSqlx::new(pool.clone());
    let devis = DepotDevisSqlx::new(pool.clone());
    let cite = client(&d, &a, "Awa").await;
    CreerBrouillon { devis: &devis, clients: &d, regle: None }.executer(&a, &uuid::Uuid::new_v4().to_string(), &brouillon(Some(&cite))).await.unwrap();
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let refus = sqlx::query("DELETE FROM client WHERE id = $1::uuid").bind(&cite).execute(&mut *tx).await;
    assert!(refus.is_err(), "la clé étrangère de devis refuse la suppression d'un client cité");
    drop(tx);
    assert!(matches!(RetirerClient { clients: &d }.executer(&a, &cite, Some(5), true).await, Err(RefusRetrait::Conflit { .. })));
    assert!(!LireClient { clients: &d }.executer(&a, &cite).await.unwrap().est_archive(), "rien n'est fait");
    RetirerClient { clients: &d }.executer(&a, &cite, Some(1), true).await.unwrap();
    let r = CreerBrouillon { devis: &devis, clients: &d, regle: None }.executer(&a, &uuid::Uuid::new_v4().to_string(), &brouillon(Some(&cite))).await;
    assert!(matches!(r, Err(RefusEcriture::Autre(ErreurApplication::Refusee { code, .. })) if code == CODE_CLIENT_ARCHIVE));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — cité par un document émis seul (aucun devis) : archivé, pas supprimé
async fn cite_par_un_document_emis_seul() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotClientsSqlx::new(pool.clone());
    let c = client(&d, &a, "Client facturé").await;
    emettre_pour(&pool, &a, &c).await;
    assert!(matches!(RetirerClient { clients: &d }.executer(&a, &c, Some(1), true).await.unwrap(), IssueRetrait::Archive(_)));
    assert!(LireClient { clients: &d }.executer(&a, &c).await.is_ok(), "la fiche reste");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — retirer et rattacher au même instant : ou le rattachement passe et le client est archivé,
// ou le client est supprimé et le rattachement répond « introuvable », le brouillon inchangé ; jamais
// un brouillon qui cite un client effacé
async fn retrait_et_rattachement_simultanes() {
    let pool = pool().await;
    let a = compte(&pool).await;
    for _ in 0..8 {
        let d = DepotClientsSqlx::new(pool.clone());
        let devis = DepotDevisSqlx::new(pool.clone());
        let c = client(&d, &a, "Course").await;
        let b = uuid::Uuid::new_v4().to_string();
        CreerBrouillon { devis: &devis, clients: &d, regle: None }.executer(&a, &b, &brouillon(None)).await.unwrap();
        let (retirer, rattacher, saisie) = (RetirerClient { clients: &d }, ModifierBrouillon { devis: &devis, clients: &d, regle: None }, brouillon(Some(&c)));
        let (retrait, rattachement) = tokio::join!(retirer.executer(&a, &c, Some(1), true), rattacher.executer(&a, &b, Some(1), &saisie));
        let relu = LireBrouillon { devis: &devis }.executer(&a, &b).await.unwrap();
        match retrait.unwrap() {
            IssueRetrait::Archive(_) => {
                assert!(rattachement.is_ok(), "archivé parce que rattaché");
                assert_eq!(relu.brouillon.donnee.client(), Some(c.as_str()));
            }
            IssueRetrait::Supprime => {
                assert_eq!(rattachement.map(|_| ()), Err(RefusEcriture::Autre(ErreurApplication::Introuvable)), "client supprimé : introuvable");
                assert_eq!((relu.brouillon.donnee.client(), relu.brouillon.version.valeur()), (None, 1), "brouillon inchangé");
            }
        }
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — B ne retire ni ne rétablit le client de A (introuvable, à l'identique d'un absent) ;
// la liste des archivés de B ne montre rien de A
async fn cloisonnement_du_retrait() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let d = DepotClientsSqlx::new(pool.clone());
    let devis = DepotDevisSqlx::new(pool.clone());
    let c = client(&d, &a, "Client de A").await;
    CreerBrouillon { devis: &devis, clients: &d, regle: None }.executer(&a, &uuid::Uuid::new_v4().to_string(), &brouillon(Some(&c))).await.unwrap();
    let absent = RetirerClient { clients: &d }.executer(&b, &uuid::Uuid::new_v4().to_string(), Some(1), true).await;
    assert_eq!(RetirerClient { clients: &d }.executer(&b, &c, Some(1), true).await, absent);
    assert_eq!(absent, Err(RefusRetrait::Autre(ErreurApplication::Introuvable)));
    RetirerClient { clients: &d }.executer(&a, &c, Some(1), true).await.unwrap();
    assert_eq!(RetablirClient { clients: &d }.executer(&b, &c, Some(2)).await, Err(RefusRetrait::Autre(ErreurApplication::Introuvable)));
    assert!(ListerClients { clients: &d }.executer(&b, true).await.unwrap().is_empty());
    assert!(LireClient { clients: &d }.executer(&a, &c).await.unwrap().est_archive(), "la fiche de A est intacte");
}
