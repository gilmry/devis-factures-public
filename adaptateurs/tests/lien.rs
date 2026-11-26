//! Story 5.5 — le lien d'un devis remis au client sur PostgreSQL réel — `#[ignore]` : joué par le
//! gate `integration`, **dans les deux modes d'isolation**, login sans privilège. Comptes neufs à
//! chaque test, devis envoyés par le vrai cas d'usage et le profil livré (aucun littéral de pays).
//! `lien_document` est globale : lue par l'empreinte ; la lecture du devis se fait dans la
//! transaction du propriétaire.
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::identite_coeur::identite;
use adaptateurs::lien::LiensDocumentSqlx;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use adaptateurs::reponse::DepotSuiviSqlx;
use application::chiffrage::regle_pour;
use application::clients::CreerClient;
use application::entreprise::EnregistrerEntreprise;
use application::envoi::{EnvoyerDevis, ErreurEnvoi};
use application::identite::Contexte;
use application::reglage::{profil_offert, ChoisirPaysEtRegime, SaisieReglage};
use coeur::commun::{DateCalendaire, QuantiteExacte};
use coeur::emission::DocumentEmis;
use coeur::profil::{CatalogueProfils, Profil};
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, LigneDevis, MontantDeLigne};
use domaine::ecriture::DepotVersionne;
use domaine::entreprise::SaisieEntreprise;
use domaine::envoi::EtatDuDevis;
use domaine::identite::Adresse;
use domaine::lien::{IssueLien, LiensDocument, UsageDuLien};
use domaine::reponse::SuiviDevis;
use domaine::version::Version;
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


const A: UsageDuLien = UsageDuLien::Acceptation;

/// Un devis envoyé d'un compte neuf : (contexte, devis).
async fn devis_envoye(pool: &PgPool) -> (Contexte, String) {
    let (ctx, client) = compte(pool).await;
    let id = brouillon(pool, &ctx, &client).await;
    envoyer(pool, &ctx, &id, 1).await.unwrap();
    (ctx, id)
}

async fn tirer(pool: &PgPool, ctx: &Contexte, id: &str) -> String {
    match LiensDocumentSqlx::new(pool.clone()).tirer(&ctx.compte_id, id, A, 1_800_000_000).await.unwrap() {
        IssueLien::Tire(j) => j,
        IssueLien::Absent => panic!("aucun lien tiré"),
    }
}

/// Les lignes de `lien_document` d'un compte (table globale : lisible sans transaction du propriétaire).
async fn lignes(pool: &PgPool, compte: &str) -> Vec<(String, String, String)> {
    sqlx::query_as("SELECT id::text, usage, empreinte FROM lien_document WHERE compte_id = $1::uuid").bind(compte).fetch_all(pool).await.unwrap()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — lien tiré pour un devis envoyé, puis lu par son jeton : ce devis, de ce compte, envoyé,
// référencé ; en base une ligne `acceptation` qui ne garde que l'empreinte du jeton
async fn l55_happy_tire_et_lu() {
    let pool = pool().await;
    let (ctx, id) = devis_envoye(&pool).await;
    let jeton = tirer(&pool, &ctx, &id).await;
    assert!(adaptateurs::jetons::forme_valide(&jeton));
    let lu = LiensDocumentSqlx::new(pool.clone()).lire(&jeton, A).await.unwrap().expect("devis lu par le lien");
    assert_eq!((lu.compte.as_str(), lu.etat), (ctx.compte_id.as_str(), EtatDuDevis::Envoye));
    assert!(lu.reference.is_some() && lu.instantane.contains("Pose de carrelage"), "{lu:?}");
    let l = lignes(&pool, &ctx.compte_id).await;
    assert_eq!(l.len(), 1);
    assert_eq!(l[0].1, "acceptation");
    assert_eq!(l[0].2, adaptateurs::jetons::empreinte(&jeton), "seule l'empreinte est gardée");
    let ailleurs: i64 = sqlx::query_scalar("SELECT count(*) FROM lien_document WHERE empreinte = $1 OR id::text = $1").bind(&jeton).fetch_one(&pool).await.unwrap();
    assert_eq!(ailleurs, 0, "le jeton n'est écrit nulle part");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — jeton inconnu, faux, de forme étrangère : rien ; un brouillon, ou le devis d'un autre
// compte : aucun lien tiré ; devis annulé : le lien le montre annulé
async fn l55_negative_inconnu_brouillon_autre_annule() {
    let pool = pool().await;
    let liens = LiensDocumentSqlx::new(pool.clone());
    for faux in ["", "pas-un-jeton", &"0".repeat(64), &"g".repeat(64)] {
        assert!(liens.lire(faux, A).await.unwrap().is_none(), "{faux}");
    }
    let (ctx, client) = compte(&pool).await;
    let b = brouillon(&pool, &ctx, &client).await;
    assert_eq!(liens.tirer(&ctx.compte_id, &b, A, 0).await.unwrap(), IssueLien::Absent, "un brouillon n'a pas de lien");
    let (autre, id_autre) = devis_envoye(&pool).await;
    assert_eq!(liens.tirer(&ctx.compte_id, &id_autre, A, 0).await.unwrap(), IssueLien::Absent, "devis d'un autre compte");
    assert!(lignes(&pool, &ctx.compte_id).await.is_empty() && lignes(&pool, &autre.compte_id).await.is_empty());
    let jeton = tirer(&pool, &autre, &id_autre).await;
    DepotSuiviSqlx::new(pool.clone()).annuler(&autre.compte_id, &id_autre, Version::depuis(2).unwrap()).await.unwrap();
    assert_eq!(liens.lire(&jeton, A).await.unwrap().unwrap().etat, EtatDuDevis::Annule);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — lien demandé deux fois : un nouveau jeton, l'ancien cesse de valoir ; la même ligne, son
// empreinte remplacée
async fn l55_edge_redemande_remplace() {
    let pool = pool().await;
    let (ctx, id) = devis_envoye(&pool).await;
    let ancien = tirer(&pool, &ctx, &id).await;
    let avant = lignes(&pool, &ctx.compte_id).await;
    let nouveau = tirer(&pool, &ctx, &id).await;
    assert_ne!(ancien, nouveau);
    let apres = lignes(&pool, &ctx.compte_id).await;
    assert_eq!(apres.len(), 1, "un lien par document et par usage");
    assert_eq!(apres[0].0, avant[0].0, "la même ligne");
    assert_eq!(apres[0].2, adaptateurs::jetons::empreinte(&nouveau));
    let liens = LiensDocumentSqlx::new(pool.clone());
    assert!(liens.lire(&ancien, A).await.unwrap().is_none(), "l'ancien cesse de valoir");
    assert!(liens.lire(&nouveau, A).await.unwrap().is_some());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — PRO1 accepte `lien_document` comme globale ; un lien ne cite jamais le document d'un
// autre compte (clé étrangère composée) ; l'usage est fermé ; le jeton d'un compte ne lit que son devis
async fn l55_security_globale_et_cloisonnee() {
    let pool = pool().await;
    let mut c = pool.acquire().await.unwrap();
    let manques = adaptateurs::proprietaire::pro1(&mut c).await.unwrap();
    assert!(manques.iter().all(|m| !m.starts_with("lien_document")), "{manques:?}");
    let (a, id_a) = devis_envoye(&pool).await;
    let (b, id_b) = devis_envoye(&pool).await;
    let document_b: String = {
        let mut tx = adaptateurs::proprietaire::transaction_proprietaire(&pool, &b.compte_id).await.unwrap();
        sqlx::query_scalar("SELECT document_id::text FROM devis WHERE id = $1::uuid").bind(&id_b).fetch_one(&mut *tx).await.unwrap()
    };
    let r = sqlx::query("INSERT INTO lien_document (id, compte_id, document_id, usage, empreinte, cree_le) VALUES ($1::uuid, $2::uuid, $3::uuid, 'acceptation', $4, now())")
        .bind(uuid::Uuid::new_v4().to_string())
        .bind(&a.compte_id)
        .bind(&document_b)
        .bind("a".repeat(64))
        .execute(&pool)
        .await;
    assert!(r.is_err(), "un lien de A vers le document de B est refusé par la base");
    let (ja, jb) = (tirer(&pool, &a, &id_a).await, tirer(&pool, &b, &id_b).await);
    let liens = LiensDocumentSqlx::new(pool.clone());
    assert_eq!(liens.lire(&ja, A).await.unwrap().unwrap().compte, a.compte_id);
    assert_eq!(liens.lire(&jb, A).await.unwrap().unwrap().compte, b.compte_id);
    let r = sqlx::query("UPDATE lien_document SET usage = 'tout' WHERE compte_id = $1::uuid").bind(&a.compte_id).execute(&pool).await;
    assert!(r.is_err(), "usage hors de la liste fermée refusé");
}
