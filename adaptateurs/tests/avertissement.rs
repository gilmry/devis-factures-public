//! Story 6.10 — la trace « avertissement montré » sur PostgreSQL réel (table 0800) — `#[ignore]` :
//! joué par le gate `integration`, **dans les deux modes d'isolation**, login sans privilège. Comptes
//! neufs à chaque test. Ce que le faux dépôt ne prouve pas : la trace écrite puis relue d'une autre
//! connexion, remplacée par le dernier texte montré, cloisonnée par la politique du propriétaire
//! (PRO1), et l'émission d'une facture conditionnée à elle sur la base réelle.
use adaptateurs::avertissement::DepotAvertissementsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identite_coeur::identite;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::proprietaire::{pro1, transaction_proprietaire};
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::avertissement::PresenterAvertissement;
use application::emission::{EmettreDocument, EmettrePourLEntreprise, ErreurEmission};
use application::entreprise::EnregistrerEntreprise;
use application::identite::Contexte;
use coeur::calcul::{LigneSaisie, Parties};
use coeur::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use coeur::emission::{avertissement_d_emission, Complements, DemandeEmission, LigneEmise, RefusEmission, TypeDocument};
use coeur::profil::{Brut, CatalogueProfils, Profil, Resolution};
use domaine::avertissement::DepotAvertissements;
use domaine::entreprise::SaisieEntreprise;
use domaine::identite::Adresse;
use domaine::logo::{DepotLogos, Logo};
use domaine::reglage::{DepotReglages, ReglageFiscal};
use domaine::version::Version;
use sqlx::PgPool;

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

const INSTANT: &str = "2026-11-19T10:00:00Z";

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("avertissement-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn jour() -> DateCalendaire {
    DateCalendaire::analyser(&INSTANT[..10]).unwrap()
}

fn profil() -> &'static Profil {
    let cat = catalogue_livre();
    cat.profil(cat.codes()[0]).unwrap()
}

fn regime(p: &Profil) -> String {
    p.ids("P3", "regime")
        .into_iter()
        .find(|r| matches!(p.resoudre("P3", "regime", Some(r), jour()), Resolution::Renseignee(v) if v.contenu().champ("facture_taxe").and_then(Brut::booleen) == Some(true)))
        .unwrap()
        .into()
}

/// Une entreprise décrite, au pays du premier profil livré.
async fn entreprise(pool: &PgPool, ctx: &Contexte) {
    let e = DepotEntreprisesSqlx::new(pool.clone());
    EnregistrerEntreprise { depot: &e }.executer(ctx, None, &SaisieEntreprise { nom: "Atelier d'essai".into(), ..Default::default() }).await.unwrap();
    let p = profil();
    DepotReglagesSqlx::new(pool.clone()).remplacer_si_version(&ctx.compte_id, Version::initiale(), &ReglageFiscal::new(p.code(), &regime(p), &[]).unwrap()).await.unwrap();
}

fn facture(p: &Profil) -> DemandeEmission {
    let traitement = p.ids("P4", "traitement").into_iter().find(|t| p.taux(t, jour()).is_some()).unwrap().to_string();
    DemandeEmission {
        type_document: TypeDocument::Facture,
        parties: Parties { regime: regime(p), ..Default::default() },
        emetteur: vec![("nom".into(), "Atelier d'essai".into())],
        client: None,
        lignes: vec![LigneEmise {
            designation: "Pose".into(),
            saisie: LigneSaisie {
                prix_unitaire: Montant::nouveau(1000, p.monnaie(jour()).unwrap()).unwrap(),
                quantite: QuantiteExacte::analyser("1").unwrap(),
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

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy @negative — montré par le service (trace en base), puis la facture s'émet et garde le texte ;
// sans trace (appel direct) : refusée, rien n'est émis
async fn montre_puis_emis_appel_direct_refuse() {
    let pool = pool().await;
    let a = compte(&pool).await;
    entreprise(&pool, &a).await;
    let traces = DepotAvertissementsSqlx::new(pool.clone());
    let (docs, reglages, num) = (DepotDocumentsEmisSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()), DepotNumerotationSqlx::new(pool.clone()));
    let horloge = HorlogeDuFuseau::a_l_instant(INSTANT).unwrap();
    let cas = EmettrePourLEntreprise {
        emission: EmettreDocument { documents: &docs, horloge: &horloge, catalogue: catalogue_livre(), coeur: &identite(), logos: &SansLogo },
        reglages: &reglages,
        numerotations: &num,
    };
    let sujet = uuid::Uuid::new_v4().to_string();
    let id = Identifiant::analyser(&uuid::Uuid::new_v4().to_string()).unwrap();
    let e = cas.executer_avertie(&a, &id, &facture(profil()), &traces, &sujet, &Complements::default()).await.unwrap_err();
    assert_eq!(e, ErreurEmission::Refusee(RefusEmission::AvertissementNonVu("facture".into())));
    let presenter = PresenterAvertissement { catalogue: catalogue_livre(), horloge: &horloge, reglages: &reglages, avertissements: &traces };
    let montre = presenter.executer(&a, &sujet, TypeDocument::Facture).await.unwrap().expect("profil requis, non raccordé");
    assert_eq!(Some(montre.clone()), avertissement_d_emission(profil(), TypeDocument::Facture, jour()).unwrap().map(|t| t.texte));
    let ailleurs = DepotAvertissementsSqlx::new(adaptateurs::connect_pool().await.unwrap());
    assert_eq!(ailleurs.lire(&a.compte_id, &sujet).await.unwrap(), Some(montre.clone()), "relu d'une autre connexion");
    let doc = cas.executer_avertie(&a, &id, &facture(profil()), &traces, &sujet, &Complements::default()).await.unwrap();
    assert!(doc.instantane().contains(&montre));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — montré deux fois : le dernier texte vaut (une ligne) ; un sujet qui n'est pas un identifiant :
// jamais montré
async fn dernier_montre_et_sujet_illisible() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let traces = DepotAvertissementsSqlx::new(pool.clone());
    let sujet = uuid::Uuid::new_v4().to_string();
    traces.presenter(&a.compte_id, &sujet, "premier").await.unwrap();
    traces.presenter(&a.compte_id, &sujet, "second").await.unwrap();
    assert_eq!(traces.lire(&a.compte_id, &sujet).await.unwrap().as_deref(), Some("second"));
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM avertissement_presente").fetch_one(&mut *tx).await.unwrap();
    assert_eq!(n, 1);
    tx.commit().await.unwrap();
    assert_eq!(traces.lire(&a.compte_id, "pas-un-identifiant").await.unwrap(), None);
    assert!(traces.presenter(&a.compte_id, "pas-un-identifiant", "x").await.is_err());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — la trace d'un compte ne se lit ni ne vaut pour un autre (politique du propriétaire) ; la
// table est sous politique forcée (PRO1)
async fn trace_cloisonnee() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let traces = DepotAvertissementsSqlx::new(pool.clone());
    let sujet = uuid::Uuid::new_v4().to_string();
    traces.presenter(&a.compte_id, &sujet, "montré à A").await.unwrap();
    assert_eq!(traces.lire(&b.compte_id, &sujet).await.unwrap(), None);
    let mut tx = transaction_proprietaire(&pool, &b.compte_id).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM avertissement_presente").fetch_one(&mut *tx).await.unwrap();
    assert_eq!(n, 0, "B ne voit aucune trace de A");
    tx.commit().await.unwrap();
    let mut conn = pool.acquire().await.unwrap();
    assert!(pro1(&mut conn).await.unwrap().is_empty());
}
