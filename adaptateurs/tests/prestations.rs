//! Prestations habituelles sur PostgreSQL réel (story 4.13) — `#[ignore]` : joué par le gate
//! `integration`, **dans les deux modes d'isolation**, login sans privilège. Comptes neufs à chaque
//! test. Quatre classes : enregistrer, relire d'un autre appareil, chercher, modifier, supprimer ;
//! ajouter à un brouillon (copie, non renvoi) ; refus de la base ; cloisonnement (PRO1).
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::prestations::DepotPrestationsSqlx;
use adaptateurs::proprietaire::pro1;
use adaptateurs::reglage::catalogue_livre;
use application::devis::{CreerBrouillon, LireBrouillon};
use application::ecriture::RefusEcriture;
use application::identite::Contexte;
use application::prestations::{AjouterPrestation, ChercherPrestations, CreerPrestation, LirePrestation, ModifierPrestation, SupprimerPrestation};
use application::ErreurApplication;
use coeur::profil::CatalogueProfils;
use domaine::devis::{MonnaieDuCompte, RegleDeSaisie, SaisieBrouillon, SaisieLigne};
use domaine::identite::Adresse;
use domaine::prestations::SaisiePrestation;
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("prestations-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

/// La règle d'essai : la monnaie du premier profil livré (lue du catalogue : FIS1), sans traitement.
fn regle() -> RegleDeSaisie {
    let code = catalogue_livre().codes()[0].to_string();
    let m: MonnaieDuCompte = application::chiffrage::monnaie(catalogue_livre().profil(&code).unwrap(), adaptateurs::profils::date_du_jour()).unwrap();
    RegleDeSaisie::monnaie_seule(m)
}

fn saisie(d: &str, prix: Option<&str>) -> SaisiePrestation {
    SaisiePrestation { designation: d.into(), unite: Some("m²".into()), prix_unitaire: prix.map(str::to_string), ..Default::default() }
}

fn nouvel_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy @edge — enregistrer avec ou sans prix (monnaie posée du profil), relire d'un autre appareil,
// chercher sans accents ni casse, modifier, ajouter à un brouillon (une ligne copiée en fin), puis
// modifier et supprimer la prestation : la ligne du brouillon ne change pas (copie, pas renvoi)
async fn enregistrer_chercher_ajouter_copie() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let r = regle();
    let p = DepotPrestationsSqlx::new(pool.clone());
    let x = nouvel_id();
    let cree = CreerPrestation { prestations: &p, regle: Some(r.clone()) }.executer(&a, &x, &saisie("Pose de Carrelage", Some("1500"))).await.unwrap();
    assert_eq!(cree.prestation.donnee.prix().map(|m| m.monnaie().to_string()), Some(r.monnaie.code.clone()));
    CreerPrestation { prestations: &p, regle: None }.executer(&a, &nouvel_id(), &saisie("Plinthes", None)).await.unwrap();
    let ailleurs = DepotPrestationsSqlx::new(adaptateurs::connect_pool().await.unwrap());
    let lu = LirePrestation { prestations: &ailleurs }.executer(&a, &x).await.unwrap();
    assert_eq!(lu.prestation.donnee, cree.prestation.donnee);
    let trouvees = ChercherPrestations { prestations: &p }.executer(&a, " CARRELAGE ").await.unwrap();
    assert_eq!(trouvees.prestations.iter().map(|q| q.id.as_str()).collect::<Vec<_>>(), vec![x.as_str()]);
    assert_eq!(ChercherPrestations { prestations: &p }.executer(&a, "").await.unwrap().prestations.len(), 2);

    let d = DepotDevisSqlx::new(pool.clone());
    let devis = nouvel_id();
    let s = SaisieBrouillon { lignes: vec![SaisieLigne { designation: "Ligne d'avant".into(), quantite: "1".into(), ..Default::default() }], ..Default::default() };
    CreerBrouillon { devis: &d, clients: &adaptateurs::clients::DepotClientsSqlx::new(pool.clone()), regle: Some(r.clone()) }.executer(&a, &devis, &s).await.unwrap();
    let ajout = AjouterPrestation { devis: &d, prestations: &p, regle: Some(r.clone()) }.executer(&a, &devis, Some(1), &x, "2,5").await.unwrap();
    let lignes = ajout.brouillon.brouillon.donnee.lignes();
    assert_eq!((lignes.len(), ajout.brouillon.brouillon.version.valeur()), (2, 2));
    assert_eq!((lignes[1].designation(), lignes[1].quantite().to_string(), lignes[1].prix().map(|m| m.unites())), ("Pose de Carrelage", "2.5".to_string(), cree.prestation.donnee.prix().map(|m| m.unites())));

    ModifierPrestation { prestations: &p, regle: Some(r.clone()) }.executer(&a, &x, Some(1), &saisie("Autre désignation", Some("9"))).await.unwrap();
    SupprimerPrestation { prestations: &p }.executer(&a, &x, Some(2)).await.unwrap();
    assert_eq!(LirePrestation { prestations: &p }.executer(&a, &x).await, Err(ErreurApplication::Introuvable));
    let relu = LireBrouillon { devis: &d }.executer(&a, &devis).await.unwrap();
    assert_eq!(relu.brouillon.donnee.lignes()[1].designation(), "Pose de Carrelage", "la ligne est une copie");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative @edge — double appui sur « ajouter » (une seule ligne : le second part d'une version
// dépassée) ; suppression depuis une version dépassée (rien n'est supprimé) ; la base refuse un prix
// sans monnaie, même écrit à côté du domaine
async fn version_et_refus_de_la_base() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let r = regle();
    let p = DepotPrestationsSqlx::new(pool.clone());
    let d = DepotDevisSqlx::new(pool.clone());
    let x = nouvel_id();
    CreerPrestation { prestations: &p, regle: Some(r.clone()) }.executer(&a, &x, &saisie("Pose", Some("10"))).await.unwrap();
    let devis = nouvel_id();
    CreerBrouillon { devis: &d, clients: &adaptateurs::clients::DepotClientsSqlx::new(pool.clone()), regle: Some(r.clone()) }.executer(&a, &devis, &SaisieBrouillon::default()).await.unwrap();
    let ajouter = AjouterPrestation { devis: &d, prestations: &p, regle: Some(r.clone()) };
    let (un, deux) = tokio::join!(ajouter.executer(&a, &devis, Some(1), &x, "1"), ajouter.executer(&a, &devis, Some(1), &x, "1"));
    assert_eq!([un.is_ok(), deux.is_ok()].iter().filter(|o| **o).count(), 1, "un seul ajout passe");
    assert!(matches!(un.err().or(deux.err()), Some(RefusEcriture::Conflit(_))));
    assert_eq!(LireBrouillon { devis: &d }.executer(&a, &devis).await.unwrap().brouillon.donnee.lignes().len(), 1);
    assert!(matches!(SupprimerPrestation { prestations: &p }.executer(&a, &x, Some(7)).await, Err(RefusEcriture::Conflit(_))));
    assert!(LirePrestation { prestations: &p }.executer(&a, &x).await.is_ok());
    let mut tx = adaptateurs::proprietaire::transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let ecrit = sqlx::query("INSERT INTO prestation (id, compte_id, designation, designation_cle, prix_unitaire, version, cree_le, modifie_le) VALUES ($1::uuid, $2::uuid, 'x', 'x', 5, 1, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')")
        .bind(nouvel_id())
        .bind(&a.compte_id)
        .execute(&mut *tx)
        .await;
    assert!(ecrit.is_err(), "un prix sans monnaie est refusé par la base");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — PRO1 : la prestation de B est introuvable pour A, à l'identique d'une absente (lecture,
// modification, suppression, ajout à un brouillon de A), et rien ne change ; la liste et la recherche
// de A ne montrent rien de B ; la base refuse toute lecture ou écriture sans le compte posé
async fn cloisonnement() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let p = DepotPrestationsSqlx::new(pool.clone());
    let d = DepotDevisSqlx::new(pool.clone());
    let x = nouvel_id();
    CreerPrestation { prestations: &p, regle: None }.executer(&b, &x, &saisie("Prestation de B", None)).await.unwrap();
    assert!(ChercherPrestations { prestations: &p }.executer(&a, "").await.unwrap().prestations.is_empty());
    assert!(ChercherPrestations { prestations: &p }.executer(&a, "B").await.unwrap().prestations.is_empty());
    assert_eq!(LirePrestation { prestations: &p }.executer(&a, &x).await, LirePrestation { prestations: &p }.executer(&a, &nouvel_id()).await);
    assert_eq!(ModifierPrestation { prestations: &p, regle: None }.executer(&a, &x, Some(1), &saisie("pris", None)).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
    assert_eq!(SupprimerPrestation { prestations: &p }.executer(&a, &x, Some(1)).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
    let devis = nouvel_id();
    CreerBrouillon { devis: &d, clients: &adaptateurs::clients::DepotClientsSqlx::new(pool.clone()), regle: None }.executer(&a, &devis, &SaisieBrouillon::default()).await.unwrap();
    assert!(matches!(AjouterPrestation { devis: &d, prestations: &p, regle: None }.executer(&a, &devis, Some(1), &x, "1").await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable))));
    let de_b = LirePrestation { prestations: &p }.executer(&b, &x).await.unwrap();
    assert_eq!((de_b.prestation.donnee.designation(), de_b.prestation.version.valeur()), ("Prestation de B", 1));
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM prestation").fetch_one(&pool).await.unwrap();
    assert_eq!(n, 0, "aucune ligne lisible hors de la transaction du propriétaire");
    let mut conn = pool.acquire().await.unwrap();
    let manques = pro1(&mut conn).await.unwrap();
    assert!(!manques.iter().any(|m| m.starts_with("prestation ")), "PRO1 : {manques:?}");
}
