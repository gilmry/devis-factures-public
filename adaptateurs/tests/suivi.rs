//! L'accueil sur PostgreSQL réel (story 7.1) — `#[ignore]` : joué par le gate `integration`, **dans
//! les deux modes d'isolation**, login sans privilège. Comptes neufs à chaque test.
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::suivi::AccueilSqlx;
use application::clients::{CreerClient, ModifierClient};
use application::devis::{CreerBrouillon, SupprimerBrouillon};
use application::entreprise::EnregistrerEntreprise;
use application::identite::Contexte;
use application::suivi::LireAccueil;
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{SaisieBrouillon, SaisieLigne};
use domaine::entreprise::SaisieEntreprise;
use domaine::identite::Adresse;
use domaine::suivi::RECENTS;
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("accueil-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn fiche(nom: &str) -> SaisieClient {
    SaisieClient { nom: nom.into(), type_client: Some(TypeDeClient::Particulier), ..Default::default() }
}

async fn client(pool: &PgPool, ctx: &Contexte, nom: &str) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }.executer(ctx, &id, &fiche(nom)).await.unwrap();
    id
}

async fn brouillon(pool: &PgPool, ctx: &Contexte, client: Option<String>, lignes: usize) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    let s = SaisieBrouillon { client, lignes: (0..lignes).map(|n| SaisieLigne { designation: format!("L{n}"), quantite: "1".into(), ..Default::default() }).collect(), ..Default::default() };
    CreerBrouillon { devis: &DepotDevisSqlx::new(pool.clone()), clients: &DepotClientsSqlx::new(pool.clone()), regle: None }.executer(ctx, &id, &s).await.unwrap();
    id
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy et @edge — compte vide (neuf) ; puis brouillons et clients, le plus récent d'abord, au plus
// RECENTS de chaque ; un brouillon « à rattacher » ; client modifié : il remonte ; entreprise décrite
async fn accueil_vide_puis_fourni() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let lire = || async { LireAccueil { lectures: &AccueilSqlx::new(pool.clone()), aujourd_hui: adaptateurs::profils::date_du_jour() }.executer(&a).await.unwrap() };
    assert!(lire().await.est_neuf(), "compte vide : neuf");
    let awa = client(&pool, &a, "Awa").await;
    let seul = lire().await;
    assert_eq!((seul.clients.len(), seul.brouillons.len(), seul.est_neuf()), (1, 0, false), "un seul élément");
    let mut ids = Vec::new();
    for n in 0..RECENTS + 2 {
        ids.push(brouillon(&pool, &a, if n % 2 == 0 { Some(awa.clone()) } else { None }, n).await);
    }
    for n in 0..RECENTS + 1 {
        client(&pool, &a, &format!("Client {n}")).await;
    }
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    ModifierClient { clients: &DepotClientsSqlx::new(pool.clone()) }.executer(&a, &awa, Some(1), &fiche("Awa Diallo")).await.unwrap();
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(&a, None, &SaisieEntreprise { nom: "Atelier".into(), ..Default::default() })
        .await
        .unwrap();
    let acc = lire().await;
    assert!(acc.entreprise_decrite && !acc.pays_choisi, "entreprise décrite, pays pas encore choisi");
    assert_eq!(acc.brouillons.len(), RECENTS);
    let attendus: Vec<String> = ids.iter().rev().take(RECENTS).cloned().collect();
    assert_eq!(acc.brouillons.iter().map(|b| b.id.clone()).collect::<Vec<_>>(), attendus, "le plus récent d'abord");
    assert_eq!(acc.brouillons[0].lignes, RECENTS + 1);
    assert!(acc.brouillons.iter().any(|b| b.client.is_none()), "un « à rattacher »");
    assert!(acc.brouillons.iter().any(|b| b.client.as_ref().is_some_and(|c| c.nom == "Awa Diallo")), "client à jour");
    assert_eq!(acc.clients.len(), RECENTS);
    assert_eq!(acc.clients[0].nom, "Awa Diallo", "le client modifié remonte");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — un brouillon supprimé entre-temps n'apparaît plus
async fn brouillon_supprime() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let x = brouillon(&pool, &a, None, 1).await;
    let y = brouillon(&pool, &a, None, 0).await;
    SupprimerBrouillon { devis: &DepotDevisSqlx::new(pool.clone()) }.executer(&a, &x, Some(1)).await.unwrap();
    let acc = LireAccueil { lectures: &AccueilSqlx::new(pool.clone()), aujourd_hui: adaptateurs::profils::date_du_jour() }.executer(&a).await.unwrap();
    assert_eq!(acc.brouillons.iter().map(|b| b.id.clone()).collect::<Vec<_>>(), [y]);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — uniquement mes données (contrôles de 1.4) : l'accueil de A ne montre rien de B, ni ses
// brouillons, ni ses clients, ni son entreprise ; même nom de client des deux côtés : chacun le sien
async fn uniquement_mes_donnees() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let c_b = client(&pool, &b, "Atelier partagé").await;
    let x_b = brouillon(&pool, &b, Some(c_b.clone()), 2).await;
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(&b, None, &SaisieEntreprise { nom: "Entreprise de B".into(), ..Default::default() })
        .await
        .unwrap();
    let acc_a = LireAccueil { lectures: &AccueilSqlx::new(pool.clone()), aujourd_hui: adaptateurs::profils::date_du_jour() }.executer(&a).await.unwrap();
    assert!(acc_a.est_neuf(), "rien de B chez A : {acc_a:?}");
    let c_a = client(&pool, &a, "Atelier partagé").await;
    let acc_a = LireAccueil { lectures: &AccueilSqlx::new(pool.clone()), aujourd_hui: adaptateurs::profils::date_du_jour() }.executer(&a).await.unwrap();
    assert_eq!(acc_a.clients.iter().map(|c| c.id.clone()).collect::<Vec<_>>(), [c_a]);
    let texte = format!("{acc_a:?}");
    assert!(!texte.contains(&c_b) && !texte.contains(&x_b), "aucun identifiant de B");
}
