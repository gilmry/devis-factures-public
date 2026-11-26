//! Fiches client sur PostgreSQL réel (stories 3.1 à 3.3) — `#[ignore]` : joué par le gate
//! `integration`, **dans les deux modes d'isolation**, login sans privilège. Comptes neufs à chaque
//! test : les tests partagent la base. Les contrôles hérités de 1.4 sont joués ici à la main (test
//! croisé par dépôt) ; PRO1 est vérifié pour la table `client` comme pour toute table du propriétaire.
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::proprietaire::pro1;
use application::clients::{CreerClient, LireClient, ListerClients, ModifierClient};
use application::ecriture::RefusEcriture;
use application::identite::Contexte;
use application::ErreurApplication;
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::identite::Adresse;
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("clients-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn saisie(nom: &str) -> SaisieClient {
    SaisieClient { nom: nom.into(), type_client: Some(TypeDeClient::Particulier), ..Default::default() }
}

fn nouvel_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — créer (particulier, entreprise, fiche complète), relire après un nouveau pool (comme un
// autre appareil), lister dans l'ordre des noms, modifier le téléphone
async fn creer_lire_lister_modifier() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotClientsSqlx::new(pool.clone());
    let complete = SaisieClient {
        nom: "Atelier du Fleuve".into(),
        type_client: Some(TypeDeClient::Entreprise),
        adresse: Some("Rue 12\nQuartier du marché".into()),
        ville: Some("Ville d'essai".into()),
        telephone: Some("00 11 22 33".into()),
        adresse_electronique: Some("contact@atelier.invalid".into()),
        notes: Some("Paie à la livraison.".into()),
    };
    let x = nouvel_id();
    CreerClient { clients: &d }.executer(&a, &x, &complete).await.unwrap();
    CreerClient { clients: &d }.executer(&a, &nouvel_id(), &saisie("Zakari")).await.unwrap();
    CreerClient { clients: &d }.executer(&a, &nouvel_id(), &saisie("awa")).await.unwrap();
    let autre_appareil = DepotClientsSqlx::new(adaptateurs::connect_pool().await.unwrap());
    let lu = LireClient { clients: &autre_appareil }.executer(&a, &x).await.unwrap();
    assert_eq!(lu.fiche.donnee.adresse(), Some("Rue 12\nQuartier du marché"));
    assert_eq!(lu.fiche.donnee.adresse_electronique(), Some("contact@atelier.invalid"));
    let noms: Vec<String> = ListerClients { clients: &d }.executer(&a, false).await.unwrap().iter().map(|c| c.fiche.donnee.nom().to_string()).collect();
    assert_eq!(noms, ["Atelier du Fleuve", "awa", "Zakari"], "ordre stable, par nom");
    let modif = SaisieClient { telephone: Some("44 55 66 77".into()), ..complete };
    let m = ModifierClient { clients: &d }.executer(&a, &x, Some(1), &modif).await.unwrap();
    assert_eq!(m.fiche.version.valeur(), 2);
    assert_eq!(LireClient { clients: &d }.executer(&a, &x).await.unwrap().fiche.donnee.telephone(), Some("44 55 66 77"));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — nom vide : rien n'est écrit ; fiche qui n'existe pas : introuvable (lecture,
// modification) ; modification refusée : la fiche garde son contenu
async fn refus() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotClientsSqlx::new(pool.clone());
    assert!(CreerClient { clients: &d }.executer(&a, &nouvel_id(), &saisie(" ")).await.is_err());
    assert!(ListerClients { clients: &d }.executer(&a, false).await.unwrap().is_empty());
    assert_eq!(LireClient { clients: &d }.executer(&a, &nouvel_id()).await, Err(ErreurApplication::Introuvable));
    assert_eq!(ModifierClient { clients: &d }.executer(&a, &nouvel_id(), Some(1), &saisie("x")).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
    let x = nouvel_id();
    CreerClient { clients: &d }.executer(&a, &x, &saisie("Awa")).await.unwrap();
    assert!(ModifierClient { clients: &d }.executer(&a, &x, Some(1), &saisie("")).await.is_err());
    let lu = LireClient { clients: &d }.executer(&a, &x).await.unwrap();
    assert_eq!((lu.fiche.donnee.nom(), lu.fiche.version.valeur()), ("Awa", 1));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — même création rejouée après une coupure, et deux fois au même instant : une seule fiche ;
// deux clients du même nom : deux fiches ; textes très longs (aux bornes) ; deux enregistrements au
// même instant depuis la même version : un seul passe, l'autre reçoit la version en ligne
async fn rejeu_et_concurrence() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotClientsSqlx::new(pool.clone());
    let x = nouvel_id();
    let creer = CreerClient { clients: &d };
    let (s1, s2) = (saisie("Awa"), saisie("Awa"));
    let (p, q) = tokio::join!(creer.executer(&a, &x, &s1), creer.executer(&a, &x, &s2));
    assert_eq!(p.unwrap(), q.unwrap(), "deux créations simultanées : la même réponse");
    assert_eq!(creer.executer(&a, &x.to_uppercase(), &saisie("Awa")).await.unwrap().fiche.version.valeur(), 1, "rejouée");
    assert!(matches!(creer.executer(&a, &x, &saisie("Autre contenu")).await, Err(RefusEcriture::Conflit(_))), "même identifiant, autre contenu");
    creer.executer(&a, &nouvel_id(), &saisie("Awa")).await.unwrap();
    let longue = SaisieClient { notes: Some("é".repeat(2000)), adresse: Some("a".repeat(200)), ..saisie(&"n".repeat(100)) };
    creer.executer(&a, &nouvel_id(), &longue).await.unwrap();
    assert_eq!(ListerClients { clients: &d }.executer(&a, false).await.unwrap().len(), 3, "une fiche rejouée, deux du même nom, une longue");
    let modifier = ModifierClient { clients: &d };
    let (b, c) = (saisie("Awa B"), saisie("Awa C"));
    let (m, n) = tokio::join!(modifier.executer(&a, &x, Some(1), &b), modifier.executer(&a, &x, Some(1), &c));
    let (gagnant, perdant) = match (m, n) {
        (Ok(g), Err(p)) | (Err(p), Ok(g)) => (g, p),
        autre => panic!("un seul enregistrement doit passer : {autre:?}"),
    };
    assert_eq!(perdant, RefusEcriture::Conflit(gagnant.fiche.clone()), "le perdant reçoit la version en ligne");
    assert_eq!(LireClient { clients: &d }.executer(&a, &x).await.unwrap().fiche, gagnant.fiche, "rien n'est écrasé");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — test croisé par dépôt (contrôles de 1.4) : la fiche de B est introuvable pour A, à
// l'identique d'une fiche absente, en lecture et en modification, et rien n'est changé ; la liste de
// A ne montre rien de B ; l'identifiant de B tiré par l'écran de A crée la fiche de A ; la base
// elle-même refuse de lire ou d'écrire une fiche sans le compte posé ; PRO1 vert pour `client`
async fn cloisonnement() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let d = DepotClientsSqlx::new(pool.clone());
    let x = nouvel_id();
    CreerClient { clients: &d }.executer(&b, &x, &saisie("Client de B")).await.unwrap();
    assert!(ListerClients { clients: &d }.executer(&a, false).await.unwrap().is_empty());
    assert_eq!(LireClient { clients: &d }.executer(&a, &x).await, LireClient { clients: &d }.executer(&a, &nouvel_id()).await);
    assert_eq!(ModifierClient { clients: &d }.executer(&a, &x, Some(1), &saisie("pris")).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
    let de_a = CreerClient { clients: &d }.executer(&a, &x, &saisie("Client de A")).await.unwrap();
    assert_eq!(de_a.fiche.donnee.nom(), "Client de A");
    let de_b = LireClient { clients: &d }.executer(&b, &x).await.unwrap();
    assert_eq!((de_b.fiche.donnee.nom(), de_b.fiche.version.valeur()), ("Client de B", 1), "la fiche de B est intacte");
    // Sans le compte posé, la politique forcée ne laisse rien passer, même au propriétaire des tables.
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM client").fetch_one(&pool).await.unwrap();
    assert_eq!(n, 0, "aucune ligne lisible hors de la transaction du propriétaire");
    let ecrit = sqlx::query("INSERT INTO client (id, compte_id, nom, type_client, version, cree_le, modifie_le) VALUES ($1::uuid, $2::uuid, 'x', 'particulier', 1, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')")
        .bind(nouvel_id())
        .bind(&b.compte_id)
        .execute(&pool)
        .await;
    assert!(ecrit.is_err(), "aucune écriture hors de la transaction du propriétaire");
    let mut conn = pool.acquire().await.unwrap();
    let manques = pro1(&mut conn).await.unwrap();
    assert!(!manques.iter().any(|m| m.starts_with("client ")), "PRO1 : {manques:?}");
}
