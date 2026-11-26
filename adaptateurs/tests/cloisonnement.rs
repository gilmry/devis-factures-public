//! Story 1.4 — chacun ne voit que ses données (FR-004, NF-04), couche des adaptateurs : **test
//! croisé par dépôt**, sur PostgreSQL réel, `#[ignore]` : joué par le gate `integration` **dans les
//! deux modes d'isolation**, login sans privilège. Deux professionnels A et B, chacun avec ses
//! données dans **toutes** les tables du propriétaire qui en ont une (fiches client, identité de
//! l'entreprise) ; chaque table du propriétaire est relue depuis la transaction de l'autre, sans
//! clause (la politique seule décide). Les scénarios croisés par route sont produits par le
//! générateur du gate `contrat` (`http/tests/contrat.rs`).
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::proprietaire::{tables_globales, transaction_proprietaire};
use application::clients::{CreerClient, LireClient, ListerClients, ModifierClient};
use application::ecriture::RefusEcriture;
use application::entreprise::{EnregistrerEntreprise, LireEntreprise};
use application::identite::Contexte;
use application::ErreurApplication;
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::entreprise::SaisieEntreprise;
use domaine::identite::Adresse;
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("cloison-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn client(nom: &str) -> SaisieClient {
    SaisieClient { nom: nom.into(), type_client: Some(TypeDeClient::Entreprise), telephone: Some("00 11 22 33".into()), ..Default::default() }
}

fn entreprise(nom: &str) -> SaisieEntreprise {
    SaisieEntreprise { nom: nom.into(), ..Default::default() }
}

fn nouvel_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Un professionnel et ses données : deux fiches client (l'une au nom partagé) et son entreprise.
async fn peupler(pool: &PgPool, ctx: &Contexte, propre: &str) -> Vec<String> {
    let d = DepotClientsSqlx::new(pool.clone());
    let mut ids = Vec::new();
    for nom in ["Nom partagé", propre] {
        let id = nouvel_id();
        CreerClient { clients: &d }.executer(ctx, &id, &client(nom)).await.unwrap();
        ids.push(id);
    }
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }.executer(ctx, None, &entreprise(propre)).await.unwrap();
    ids
}

/// Tables du propriétaire : toutes celles qui ne sont pas globales (PRO1 garantit qu'elles portent
/// `compte_id` et une politique forcée).
async fn tables_du_proprietaire(pool: &PgPool) -> Vec<String> {
    let toutes: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE n.nspname = current_schema() AND c.relkind = 'r' ORDER BY 1",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let globales = tables_globales();
    toutes.into_iter().filter(|t| !globales.iter().any(|(g, _)| g == t)).collect()
}

#[tokio::test]
#[ignore = "base réelle : gate integration, deux modes"]
// @happy — A ne voit que ses données, dans chaque liste et chaque fiche : ses clients (le nom partagé
// avec B compris, une seule fois), son entreprise
async fn a_ne_voit_que_ses_donnees() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let ids_a = peupler(&pool, &a, "Client de A").await;
    let ids_b = peupler(&pool, &b, "Client de B").await;
    let d = DepotClientsSqlx::new(pool.clone());
    let liste: Vec<String> = ListerClients { clients: &d }.executer(&a, false).await.unwrap().into_iter().map(|c| c.id).collect();
    let mut attendue = ids_a.clone();
    attendue.sort();
    let mut vue = liste.clone();
    vue.sort();
    assert_eq!(vue, attendue, "la liste de A n'est faite que de ses fiches");
    assert!(ids_b.iter().all(|x| !liste.contains(x)), "une fiche de B dans la liste de A");
    for x in &ids_a {
        LireClient { clients: &d }.executer(&a, x).await.unwrap();
    }
    let e = LireEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }.executer(&a).await.unwrap();
    assert_eq!(e.donnee.nom(), "Client de A", "A lit l'entreprise de A");
}

#[tokio::test]
#[ignore = "base réelle : gate integration, deux modes"]
// @negative — A demande une fiche de B par son identifiant : introuvable, exactement comme une fiche
// absente ; en modification aussi, et rien n'est changé
async fn fiche_de_b_introuvable_pour_a() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let ids_b = peupler(&pool, &b, "Client de B").await;
    let d = DepotClientsSqlx::new(pool.clone());
    for x in &ids_b {
        assert_eq!(LireClient { clients: &d }.executer(&a, x).await, Err(ErreurApplication::Introuvable));
        assert_eq!(LireClient { clients: &d }.executer(&a, x).await, LireClient { clients: &d }.executer(&a, &nouvel_id()).await);
        let tente = ModifierClient { clients: &d }.executer(&a, x, Some(1), &client("Pris par A")).await;
        assert_eq!(tente, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
        let fiche = LireClient { clients: &d }.executer(&b, x).await.unwrap();
        assert_eq!(fiche.fiche.version.valeur(), 1, "la fiche de B a changé");
        assert_ne!(fiche.fiche.donnee.nom(), "Pris par A");
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration, deux modes"]
// @edge — compte vide (aucune liste, aucune entreprise) ; fiche tout juste créée par B, cherchée par A
// dans la foulée ; même nom de client chez A et chez B : deux fiches, chacune chez son propriétaire
async fn compte_vide_fiche_neuve_meme_nom() {
    let pool = pool().await;
    let (a, b, vide) = (compte(&pool).await, compte(&pool).await, compte(&pool).await);
    let d = DepotClientsSqlx::new(pool.clone());
    assert!(ListerClients { clients: &d }.executer(&vide, false).await.unwrap().is_empty());
    assert_eq!(LireEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }.executer(&vide).await, Err(ErreurApplication::Introuvable));
    let x = nouvel_id();
    CreerClient { clients: &d }.executer(&b, &x, &client("Nom partagé")).await.unwrap();
    assert_eq!(LireClient { clients: &d }.executer(&a, &x).await, Err(ErreurApplication::Introuvable), "fiche tout juste créée par B");
    let y = nouvel_id();
    CreerClient { clients: &d }.executer(&a, &y, &client("Nom partagé")).await.unwrap();
    let de_a = ListerClients { clients: &d }.executer(&a, false).await.unwrap();
    let de_b = ListerClients { clients: &d }.executer(&b, false).await.unwrap();
    assert_eq!(de_a.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), [y.as_str()]);
    assert_eq!(de_b.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), [x.as_str()]);
}

#[tokio::test]
#[ignore = "base réelle : gate integration, deux modes"]
// @security — test croisé par dépôt, sur **toutes** les tables du propriétaire : relue sans clause
// depuis la transaction de B, aucune ne montre une ligne de A ; A y voit les siennes ; une table du
// propriétaire neuve entre dans le contrôle sans qu'on l'écrive ici
async fn aucune_table_du_proprietaire_ne_montre_a_b() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    peupler(&pool, &a, "Client de A").await;
    peupler(&pool, &b, "Client de B").await;
    let tables = tables_du_proprietaire(&pool).await;
    for attendue in ["client", "entreprise"] {
        assert!(tables.iter().any(|t| t == attendue), "{attendue} absente des tables du propriétaire : {tables:?}");
    }
    let mut peuplees = 0;
    for t in &tables {
        // Le nom vient du catalogue de la base, jamais d'une entrée : `format!` est sûr ici.
        let mut tx = transaction_proprietaire(&pool, &b.compte_id).await.unwrap();
        let d_autrui: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {t} WHERE compte_id <> $1::uuid"))
            .bind(&b.compte_id)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        tx.rollback().await.unwrap();
        assert_eq!(d_autrui, 0, "{t} : B voit des lignes d'un autre compte");
        let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
        let siennes: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {t} WHERE compte_id = $1::uuid"))
            .bind(&a.compte_id)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        tx.rollback().await.unwrap();
        if siennes > 0 {
            peuplees += 1;
        }
    }
    assert!(peuplees >= 2, "le contrôle doit porter sur des tables peuplées ({peuplees})");
}
