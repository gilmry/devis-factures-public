//! Story 2.3 — la numérotation sur PostgreSQL réel — `#[ignore]` : joué par le gate `integration`,
//! **dans les deux modes d'isolation**, login sans privilège, un test à la fois. Comptes neufs à
//! chaque test. Le pays de l'entreprise est écrit par le dépôt du réglage (0201) : la fixture, qui
//! n'est pas au catalogue livré, y est posée pour éprouver un profil réglable (aucun littéral de
//! pays : son code est lu de son fichier). Hors `#[ignore]` (gate `unit`) : la borne de
//! `document_emis.profil_code` face aux codes des profils et du pays de l'entreprise (écart E85).
mod vu;
#[allow(unused_imports)]
use vu::{emettre_vu, pour_vu};
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identite_coeur::identite;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::reglage::DepotReglagesSqlx;
use application::emission::{EmettreDocument, EmettrePourLEntreprise, ErreurEmission, LireDocumentEmis, MESSAGE_SANS_PAYS};
use application::entreprise::EnregistrerEntreprise;
use application::identite::Contexte;
use coeur::calcul::{LigneSaisie, Parties};
use coeur::commun::{DateCalendaire, Identifiant, Montant, QuantiteExacte};
use coeur::emission::{DemandeEmission, LigneEmise, RefusEmission, TypeDocument};
use coeur::profil::{Brut, CatalogueProfils, Profil, Resolution};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::ecriture::Remplacement;
use domaine::entreprise::SaisieEntreprise;
use domaine::identite::Adresse;
use domaine::logo::{DepotLogos, Logo};
use domaine::numerotation::{DepotNumerotation, ReglageNumerotation};
use domaine::reglage::{DepotReglages, ReglageFiscal};
use domaine::version::Version;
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
    let a = Adresse::new(&format!("numerotation-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn catalogue() -> CatalogueEmbarque {
    let mut t: Vec<(&str, &str)> = PROFILS_LIVRES.to_vec();
    t.push(("profils/fixtures/fr.toml", FIXTURE_TEXTE));
    CatalogueEmbarque::depuis_textes(&t).unwrap()
}

fn jour() -> DateCalendaire {
    DateCalendaire::analyser("2026-11-19").unwrap()
}

/// Un régime du profil qui facture la taxe.
fn regime(p: &Profil) -> String {
    p.ids("P3", "regime")
        .into_iter()
        .find(|r| matches!(p.resoudre("P3", "regime", Some(r), jour()), Resolution::Renseignee(v) if v.contenu().champ("facture_taxe").and_then(Brut::booleen) == Some(true)))
        .unwrap()
        .to_string()
}

/// Une facture d'essai, **sans régime** : l'émission pour l'entreprise le prend de l'entreprise.
fn demande(p: &Profil) -> DemandeEmission {
    let traitement = p.ids("P4", "traitement").into_iter().find(|t| p.taux(t, jour()).is_some()).unwrap().to_string();
    DemandeEmission {
        type_document: TypeDocument::Facture,
        parties: Parties::default(),
        emetteur: vec![("nom".into(), "Atelier d'essai".into())],
        client: None,
        lignes: vec![LigneEmise {
            designation: "Pose".into(),
            saisie: LigneSaisie { prix_unitaire: Montant::nouveau(1000, p.monnaie(jour()).unwrap()).unwrap(), quantite: QuantiteExacte::analyser("2").unwrap(), remise: None, traitement, operation: None },
        }],
        textes: vec![],
        document_origine: None,
        logo: None,
    }
}

/// L'entreprise du compte, décrite, sous le pays `p` (écrit par le dépôt du réglage).
async fn entreprise_sous(pool: &PgPool, ctx: &Contexte, p: &Profil) {
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(ctx, None, &SaisieEntreprise { nom: "Atelier d'essai".into(), ..Default::default() })
        .await
        .unwrap();
    let r = ReglageFiscal::new(p.code(), &regime(p), &[]).unwrap();
    let issue = DepotReglagesSqlx::new(pool.clone()).remplacer_si_version(&ctx.compte_id, Version::initiale(), &r).await.unwrap();
    assert!(matches!(issue, Remplacement::Remplacee(_)));
}

fn reglage(paires: &[(&str, &str)]) -> ReglageNumerotation {
    ReglageNumerotation::relu(&paires.iter().map(|(t, p)| ((*t).to_string(), (*p).to_string())).collect::<Vec<_>>())
}

async fn emettre(pool: &PgPool, ctx: &Contexte, cat: &CatalogueEmbarque, p: &Profil) -> Result<coeur::emission::DocumentEmis, ErreurEmission> {
    let (depot, reglages, numerotations) = (DepotDocumentsEmisSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()), DepotNumerotationSqlx::new(pool.clone()));
    let horloge = HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap();
    pour_vu(&EmettrePourLEntreprise {
        emission: EmettreDocument { documents: &depot, horloge: &horloge, catalogue: cat, coeur: &identite(), logos: &SansLogo },
        reglages: &reglages,
        numerotations: &numerotations,
    }, ctx, &Identifiant::analyser(&uuid::Uuid::new_v4().to_string()).unwrap(), &demande(p))
    .await
}

fn reglable(cat: &CatalogueEmbarque) -> &Profil {
    cat.codes().into_iter().filter_map(|c| cat.profil(c)).find(|p| domaine::numerotation::reglage_permis(p, jour())).expect("un profil réglable au catalogue d'essai")
}

#[test] // @security (écart E85) — `document_emis.profil_code` est un VARCHAR(8) ; le pays de l'entreprise (TEXT) n'admet que des codes de profil, qui y tiennent
fn borne_du_code_de_profil() {
    let migration = include_str!("../../database/migrations/pending/0300_emission.up.sql");
    let borne: usize = migration
        .lines()
        .find_map(|l| l.trim().strip_prefix("profil_code VARCHAR(").and_then(|r| r.split(')').next()).and_then(|n| n.parse().ok()))
        .expect("profil_code VARCHAR(n) dans 0300");
    assert_eq!(borne, 8);
    for code in catalogue().codes() {
        assert!(code.chars().count() <= borne, "le code de profil « {code} » ne tient pas dans profil_code");
        assert!(ReglageFiscal::new(code, "r", &[]).is_ok(), "le pays de l'entreprise refuse le code de profil « {code} »");
    }
    // Le pays de l'entreprise n'admet rien qui déborderait la colonne : la saisie le refuse avant la base.
    for trop in ["ABCDEFGHI", "ABC", "zz", "Z"] {
        assert!(ReglageFiscal::new(trop, "r", &[]).is_err(), "« {trop} » accepté comme pays");
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — réglage relu ; premier réglage depuis la version 1, puis 2 → 3 ; émission sous le préfixe, sur la base
async fn regler_relire_et_emettre() {
    let pool = pool().await;
    let cat = catalogue();
    let p = reglable(&cat);
    let a = compte(&pool).await;
    entreprise_sous(&pool, &a, p).await;
    let d = DepotNumerotationSqlx::new(pool.clone());
    let vide = d.lire(&a.compte_id).await.unwrap();
    assert!(vide.donnee.est_vide() && vide.version == Version::initiale());
    assert!(matches!(d.remplacer_si_version(&a.compte_id, Version::initiale(), &reglage(&[("facture", "Q-")])).await.unwrap(), Remplacement::Remplacee(v) if v.version.valeur() == 2));
    assert_eq!(d.lire(&a.compte_id).await.unwrap().donnee, reglage(&[("facture", "Q-")]));
    let doc = emettre(&pool, &a, &cat, p).await.unwrap();
    assert_eq!(doc.numero().unwrap().reference(), "Q-1");
    let relu = LireDocumentEmis { documents: &DepotDocumentsEmisSqlx::new(pool.clone()) }.executer(&a, doc.id().as_str()).await.unwrap();
    assert_eq!((relu.serie.as_deref(), relu.rang), (Some("facture:Q-"), Some(1)));
    assert_eq!(relu.instantane, doc.instantane());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — version périmée : rien n'est écrit, la version en ligne est rendue ; deux premiers réglages concurrents : un seul passe ; sans pays : l'émission est refusée, rien n'est consommé
async fn version_perimee_et_sans_pays() {
    let pool = pool().await;
    let cat = catalogue();
    let p = reglable(&cat);
    let a = compte(&pool).await;
    entreprise_sous(&pool, &a, p).await;
    let d = DepotNumerotationSqlx::new(pool.clone());
    d.remplacer_si_version(&a.compte_id, Version::initiale(), &reglage(&[("facture", "A-")])).await.unwrap();
    match d.remplacer_si_version(&a.compte_id, Version::initiale(), &reglage(&[("facture", "B-")])).await.unwrap() {
        Remplacement::Perimee(en_ligne) => assert_eq!((en_ligne.version.valeur(), en_ligne.donnee), (2, reglage(&[("facture", "A-")]))),
        autre => panic!("attendu : périmée, obtenu {autre:?}"),
    }
    let sans_pays = compte(&pool).await;
    let e = emettre(&pool, &sans_pays, &cat, p).await.unwrap_err();
    assert_eq!(e, ErreurEmission::Refusee(RefusEmission::Incomplet(MESSAGE_SANS_PAYS.into())));
    let compteurs: i64 = {
        let mut tx = adaptateurs::proprietaire::transaction_proprietaire(&pool, &sans_pays.compte_id).await.unwrap();
        let n = sqlx::query_scalar("SELECT count(*) FROM compteur_numero WHERE compte_id = $1::uuid").bind(&sans_pays.compte_id).fetch_one(&mut *tx).await.unwrap();
        tx.rollback().await.unwrap();
        n
    };
    assert_eq!(compteurs, 0, "un refus a ouvert un compteur");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — préfixe changé entre deux émissions : A-1, puis B-1, puis A-2 ; les documents émis ne changent pas ; profil sans réglage : la série du socle, sans préfixe
async fn prefixe_change_entre_deux_emissions() {
    let pool = pool().await;
    let cat = catalogue();
    let p = reglable(&cat);
    let a = compte(&pool).await;
    entreprise_sous(&pool, &a, p).await;
    let d = DepotNumerotationSqlx::new(pool.clone());
    let mut version = Version::initiale();
    let mut references = Vec::new();
    let mut docs = Vec::new();
    for prefixe in ["A-", "B-", "A-"] {
        match d.remplacer_si_version(&a.compte_id, version, &reglage(&[("facture", prefixe)])).await.unwrap() {
            Remplacement::Remplacee(v) => version = v.version,
            autre => panic!("{autre:?}"),
        }
        let doc = emettre(&pool, &a, &cat, p).await.unwrap();
        references.push(doc.numero().unwrap().reference());
        docs.push(doc);
    }
    assert_eq!(references, ["A-1", "B-1", "A-2"]);
    let lire = LireDocumentEmis { documents: &DepotDocumentsEmisSqlx::new(pool.clone()) };
    for doc in &docs {
        assert_eq!(lire.executer(&a, doc.id().as_str()).await.unwrap().instantane, doc.instantane(), "un document émis a changé");
    }
    // Un profil sans réglage : la forme du socle.
    let fixe = cat.codes().into_iter().filter_map(|c| cat.profil(c)).find(|p| !domaine::numerotation::reglage_permis(p, jour())).unwrap();
    let b = compte(&pool).await;
    entreprise_sous(&pool, &b, fixe).await;
    let doc = emettre(&pool, &b, &cat, fixe).await.unwrap();
    assert_eq!((doc.numero().unwrap().serie.as_str(), doc.numero().unwrap().reference()), ("facture", "1".to_string()));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — réglage lu sous le verrou de l'émission : une série dont le préfixe n'est plus celui en ligne est refusée, sans rang consommé ; le réglage de A n'est ni lu ni écrit par B
async fn reglage_sous_le_verrou_et_proprietaire() {
    let pool = pool().await;
    let cat = catalogue();
    let p = reglable(&cat);
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    entreprise_sous(&pool, &a, p).await;
    let d = DepotNumerotationSqlx::new(pool.clone());
    d.remplacer_si_version(&a.compte_id, Version::initiale(), &reglage(&[("facture", "A-")])).await.unwrap();
    // L'émission a lu « B- » avant que le réglage ne revienne à « A- » : refusée sous le verrou.
    let depot = DepotDocumentsEmisSqlx::new(pool.clone());
    let horloge = HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap();
    let mut dem = demande(p);
    dem.parties.regime = regime(p);
    let cas = EmettreDocument { documents: &depot, horloge: &horloge, catalogue: &cat, coeur: &identite(), logos: &SansLogo };
    let id = || Identifiant::analyser(&uuid::Uuid::new_v4().to_string()).unwrap();
    let e = cas.executer_regle(&a, p.code(), Some("B-"), &id(), &dem).await.unwrap_err();
    assert!(matches!(e, ErreurEmission::Refusee(RefusEmission::Profil(ref m)) if m.contains("réglage de la numérotation a changé")), "{e:?}");
    // Sans préfixe alors qu'un préfixe est en ligne : refusé de même.
    assert!(cas.executer_regle(&a, p.code(), None, &id(), &dem).await.is_err());
    assert_eq!(emettre(&pool, &a, &cat, p).await.unwrap().numero().unwrap().reference(), "A-1", "un refus a consommé un rang");
    // Propriétaire : B ne lit que son propre réglage (vide), et le sien n'atteint pas A.
    let de_b = d.lire(&b.compte_id).await.unwrap();
    assert!(de_b.donnee.est_vide() && de_b.version == Version::initiale(), "B voit le réglage de A");
    d.remplacer_si_version(&b.compte_id, Version::initiale(), &reglage(&[("facture", "Z-")])).await.unwrap();
    assert_eq!(d.lire(&a.compte_id).await.unwrap().donnee, reglage(&[("facture", "A-")]));
}
