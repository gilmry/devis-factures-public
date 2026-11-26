//! Brouillons de devis sur PostgreSQL réel (stories 4.1 et 4.2) — `#[ignore]` : joué par le gate
//! `integration`, **dans les deux modes d'isolation**, login sans privilège. Comptes neufs à chaque
//! test : les tests partagent la base. Contrôles hérités de 1.4 (test croisé par dépôt, PRO1) et
//! barrière en base (clé étrangère composée vers le client du même compte).
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::proprietaire::{pro1, transaction_proprietaire};
use application::clients::{CreerClient, ModifierClient};
use application::devis::{CreerBrouillon, LireBrouillon, ListerBrouillons, ModifierBrouillon, SupprimerBrouillon};
use application::ecriture::RefusEcriture;
use application::identite::Contexte;
use application::ErreurApplication;
use coeur::commun::QuantiteExacte;
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, LecturesDevis, LigneDevis, SaisieBrouillon, SaisieLigne};
use domaine::ecriture::DepotVersionne;
use domaine::identite::Adresse;
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("devis-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn nouvel_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn fiche(nom: &str) -> SaisieClient {
    SaisieClient { nom: nom.into(), type_client: Some(TypeDeClient::Entreprise), ..Default::default() }
}

async fn client(pool: &PgPool, ctx: &Contexte, nom: &str) -> String {
    let id = nouvel_id();
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }.executer(ctx, &id, &fiche(nom)).await.unwrap();
    id
}

fn ligne(d: &str, q: &str) -> SaisieLigne {
    SaisieLigne { designation: d.into(), quantite: q.into(), ..Default::default() }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — brouillon avec client, deux lignes, validité, notes, conditions, relu par un autre pool
// (comme un autre appareil) dans l'ordre saisi ; sans client : à rattacher ; la fiche du client
// modifiée, le brouillon la montre à jour
async fn creer_et_relire() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let c = client(&pool, &a, "Atelier du Fleuve").await;
    let d = DepotDevisSqlx::new(pool.clone());
    let clients = DepotClientsSqlx::new(pool.clone());
    let s = SaisieBrouillon {
        client: Some(c.clone()),
        lignes: vec![SaisieLigne { unite: Some("m²".into()), ..ligne("Pose de carrelage", "12,50") }, ligne("Fourniture", "3")],
        validite: Some("2026-12-31".into()),
        notes: Some("Accès par la cour.\nSonner deux fois.".into()),
        conditions: Some("Acompte à la commande.".into()),
        exclusions: Vec::new(),
    };
    let x = nouvel_id();
    let cree = CreerBrouillon { devis: &d, clients: &clients, regle: None }.executer(&a, &x, &s).await.unwrap();
    assert_eq!(cree.brouillon.version.valeur(), 1);
    let autre = DepotDevisSqlx::new(adaptateurs::connect_pool().await.unwrap());
    let lu = LireBrouillon { devis: &autre }.executer(&a, &x).await.unwrap();
    assert_eq!(lu.brouillon.donnee, cree.brouillon.donnee, "relu à l'identique");
    let l = lu.brouillon.donnee.lignes();
    assert_eq!((l[0].designation(), l[0].quantite().to_string().as_str(), l[0].unite()), ("Pose de carrelage", "12.50", Some("m²")), "chiffre pour chiffre");
    assert_eq!(l[1].designation(), "Fourniture");
    assert_eq!(lu.client.as_ref().map(|c| c.nom.as_str()), Some("Atelier du Fleuve"));
    let y = nouvel_id();
    let sans = CreerBrouillon { devis: &d, clients: &clients, regle: None }.executer(&a, &y, &SaisieBrouillon { lignes: vec![ligne("Conseil", "1")], ..Default::default() }).await.unwrap();
    assert!(sans.brouillon.donnee.a_rattacher() && sans.client.is_none());
    ModifierClient { clients: &clients }.executer(&a, &c, Some(1), &fiche("Atelier du Fleuve et fils")).await.unwrap();
    assert_eq!(LireBrouillon { devis: &d }.executer(&a, &x).await.unwrap().client.unwrap().nom, "Atelier du Fleuve et fils", "fiche à jour");
    let liste = d.lister(&a.compte_id).await.unwrap();
    assert_eq!(liste.iter().map(|b| b.id.as_str()).collect::<Vec<_>>(), [y.as_str(), x.as_str()], "le plus récent d'abord");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — quantité nulle : rien n'est écrit ; client inexistant : introuvable, rien n'est écrit ;
// brouillon inconnu : introuvable
async fn refus() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotDevisSqlx::new(pool.clone());
    let clients = DepotClientsSqlx::new(pool.clone());
    let creer = CreerBrouillon { devis: &d, clients: &clients, regle: None };
    assert!(matches!(creer.executer(&a, &nouvel_id(), &SaisieBrouillon { lignes: vec![ligne("A", "0")], ..Default::default() }).await, Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
    let r = creer.executer(&a, &nouvel_id(), &SaisieBrouillon { client: Some(nouvel_id()), ..Default::default() }).await;
    assert_eq!(r, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
    assert!(d.lister(&a.compte_id).await.unwrap().is_empty(), "rien n'est écrit");
    assert_eq!(LireBrouillon { devis: &d }.executer(&a, &nouvel_id()).await, Err(ErreurApplication::Introuvable));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — cinquante lignes, relues dans l'ordre ; plus petite quantité ; deux créations simultanées
// sous le même identifiant (double appui) : un seul brouillon ; brouillon et lignes ensemble ou pas du
// tout (une ligne que la base refuse annule l'en-tête) ; un client cité ne se supprime pas
async fn bornes_rejeu_et_atomicite() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotDevisSqlx::new(pool.clone());
    let clients = DepotClientsSqlx::new(pool.clone());
    let creer = CreerBrouillon { devis: &d, clients: &clients, regle: None };
    let mut lignes: Vec<SaisieLigne> = (1..=50).map(|n| ligne(&format!("Article {n:02}"), &n.to_string())).collect();
    lignes[0].quantite = "0.000001".into();
    let x = nouvel_id();
    let s = SaisieBrouillon { lignes, ..Default::default() };
    let (p, q) = tokio::join!(creer.executer(&a, &x, &s), creer.executer(&a, &x, &s));
    assert_eq!(p.unwrap(), q.unwrap(), "double appui : la même réponse");
    let lu = LireBrouillon { devis: &d }.executer(&a, &x).await.unwrap();
    assert_eq!(lu.brouillon.donnee.lignes().len(), 50);
    assert_eq!(lu.brouillon.donnee.lignes()[0].quantite().to_string(), "0.000001");
    assert_eq!(lu.brouillon.donnee.lignes()[49].designation(), "Article 50");
    assert_eq!(d.lister(&a.compte_id).await.unwrap().len(), 1, "un seul brouillon");
    // Une désignation qu'aucun texte de la base n'accepte (caractère nul) : l'en-tête est annulé avec elle.
    let y = nouvel_id();
    let fautif = BrouillonDeDevis::relu(None, vec![LigneDevis::relue("bonne".into(), QuantiteExacte::analyser("1").unwrap(), None), LigneDevis::relue("mau\0vaise".into(), QuantiteExacte::analyser("1").unwrap(), None)], None, None, None);
    assert!(d.inserer_si_absente(&a.compte_id, &y, &fautif).await.is_err());
    assert!(LireBrouillon { devis: &d }.executer(&a, &y).await.is_err(), "ensemble ou pas du tout");
    let c = client(&pool, &a, "Cité").await;
    creer.executer(&a, &nouvel_id(), &SaisieBrouillon { client: Some(c.clone()), ..Default::default() }).await.unwrap();
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let suppr = sqlx::query("DELETE FROM client WHERE compte_id = $1::uuid AND id = $2::uuid").bind(&a.compte_id).bind(&c).execute(&mut *tx).await;
    assert!(suppr.is_err(), "la base refuse de supprimer un client cité par un brouillon");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — test croisé par dépôt (contrôles de 1.4) : le brouillon de B est introuvable pour A ;
// le client de B ne se rattache pas à un brouillon de A, refusé par le service et par la base (clé
// composée, même en écrivant directement dans la transaction de A) ; texte piégé gardé tel quel ;
// rien n'est lisible sans le compte posé ; PRO1 vert pour `devis` et `ligne_devis`
async fn cloisonnement() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let d = DepotDevisSqlx::new(pool.clone());
    let clients = DepotClientsSqlx::new(pool.clone());
    let creer = CreerBrouillon { devis: &d, clients: &clients, regle: None };
    let c_b = client(&pool, &b, "Client de B").await;
    let x = nouvel_id();
    creer.executer(&b, &x, &SaisieBrouillon { client: Some(c_b.clone()), lignes: vec![ligne("<script>alert(1)</script>", "1")], ..Default::default() }).await.unwrap();
    assert_eq!(LireBrouillon { devis: &d }.executer(&a, &x).await, LireBrouillon { devis: &d }.executer(&a, &nouvel_id()).await);
    assert!(d.lister(&a.compte_id).await.unwrap().is_empty());
    let r = creer.executer(&a, &nouvel_id(), &SaisieBrouillon { client: Some(c_b.clone()), ..Default::default() }).await;
    assert_eq!(r, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)), "refusé par le service");
    let par_la_base = BrouillonDeDevis::relu(Some(c_b.clone()), vec![], None, None, None);
    assert!(d.inserer_si_absente(&a.compte_id, &nouvel_id(), &par_la_base).await.is_err(), "refusé par la base (clé composée)");
    assert!(d.lister(&a.compte_id).await.unwrap().is_empty());
    let de_b = LireBrouillon { devis: &d }.executer(&b, &x).await.unwrap();
    assert_eq!(de_b.brouillon.donnee.lignes()[0].designation(), "<script>alert(1)</script>", "texte piégé gardé tel quel");
    for table in ["devis", "ligne_devis"] {
        let n: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {table}")).fetch_one(&pool).await.unwrap();
        assert_eq!(n, 0, "{table} : aucune ligne lisible hors de la transaction du propriétaire");
    }
    let mut conn = pool.acquire().await.unwrap();
    let manques = pro1(&mut conn).await.unwrap();
    assert!(!manques.iter().any(|m| m.starts_with("devis ") || m.starts_with("ligne_devis ")), "PRO1 : {manques:?}");
}

// --- Story 4.2 ---------------------------------------------------------------------------------

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — 4.2 : liste ; lignes déplacées et une retirée, relues dans leur nouvel ordre ; brouillon
// « à rattacher » rattaché à un client ; suppression : le brouillon et ses lignes partent
async fn modifier_rattacher_supprimer() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let c = client(&pool, &a, "Atelier du Fleuve").await;
    let d = DepotDevisSqlx::new(pool.clone());
    let clients = DepotClientsSqlx::new(pool.clone());
    let (x, y) = (nouvel_id(), nouvel_id());
    CreerBrouillon { devis: &d, clients: &clients, regle: None }.executer(&a, &x, &SaisieBrouillon { lignes: vec![ligne("Un", "1"), ligne("Deux", "2"), ligne("Trois", "3")], ..Default::default() }).await.unwrap();
    CreerBrouillon { devis: &d, clients: &clients, regle: None }.executer(&a, &y, &SaisieBrouillon::default()).await.unwrap();
    assert_eq!(ListerBrouillons { devis: &d }.executer(&a).await.unwrap().len(), 2);
    let modifier = ModifierBrouillon { devis: &d, clients: &clients, regle: None };
    let m = modifier.executer(&a, &x, Some(1), &SaisieBrouillon { client: Some(c.clone()), lignes: vec![ligne("Trois", "3"), ligne("Un", "1,0")], ..Default::default() }).await.unwrap();
    assert_eq!(m.brouillon.version.valeur(), 2);
    let lu = LireBrouillon { devis: &d }.executer(&a, &x).await.unwrap();
    assert_eq!(lu.brouillon.donnee.lignes().iter().map(|l| l.designation()).collect::<Vec<_>>(), ["Trois", "Un"], "nouvel ordre");
    assert_eq!((lu.brouillon.donnee.lignes()[1].quantite().to_string(), lu.client.unwrap().nom), ("1.0".to_string(), "Atelier du Fleuve".to_string()), "rattaché");
    SupprimerBrouillon { devis: &d }.executer(&a, &y, Some(1)).await.unwrap();
    assert_eq!(LireBrouillon { devis: &d }.executer(&a, &y).await, Err(ErreurApplication::Introuvable));
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let restantes: i64 = sqlx::query_scalar("SELECT count(*) FROM ligne_devis WHERE devis_id = $1::uuid").bind(&y).fetch_one(&mut *tx).await.unwrap();
    assert_eq!(restantes, 0);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative et @edge — brouillon absent : modifier et supprimer répondent introuvable ; toutes les
// lignes retirées ; suppression depuis une version périmée (modifié ailleurs) : conflit, rien n'est
// supprimé ; deux modifications au même instant depuis la même version : une seule passe ; aucun
// brouillon : liste vide
async fn absent_perime_et_concurrence() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotDevisSqlx::new(pool.clone());
    let clients = DepotClientsSqlx::new(pool.clone());
    assert!(ListerBrouillons { devis: &d }.executer(&a).await.unwrap().is_empty());
    let modifier = ModifierBrouillon { devis: &d, clients: &clients, regle: None };
    assert_eq!(modifier.executer(&a, &nouvel_id(), Some(1), &SaisieBrouillon::default()).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
    assert_eq!(SupprimerBrouillon { devis: &d }.executer(&a, &nouvel_id(), Some(1)).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
    let x = nouvel_id();
    CreerBrouillon { devis: &d, clients: &clients, regle: None }.executer(&a, &x, &SaisieBrouillon { lignes: vec![ligne("Un", "1")], ..Default::default() }).await.unwrap();
    let vide = modifier.executer(&a, &x, Some(1), &SaisieBrouillon::default()).await.unwrap();
    assert!(vide.brouillon.donnee.lignes().is_empty(), "toutes les lignes retirées");
    let perime = SupprimerBrouillon { devis: &d }.executer(&a, &x, Some(1)).await.unwrap_err();
    assert!(matches!(perime, RefusEcriture::Conflit(ref v) if v.version.valeur() == 2), "{perime:?}");
    assert!(LireBrouillon { devis: &d }.executer(&a, &x).await.is_ok(), "rien n'est supprimé");
    let (p, q) = (SaisieBrouillon { lignes: vec![ligne("P", "1")], ..Default::default() }, SaisieBrouillon { lignes: vec![ligne("Q", "1")], ..Default::default() });
    let (r1, r2) = tokio::join!(modifier.executer(&a, &x, Some(2), &p), modifier.executer(&a, &x, Some(2), &q));
    let (gagnant, perdant) = match (r1, r2) {
        (Ok(g), Err(p)) | (Err(p), Ok(g)) => (g, p),
        autre => panic!("une seule modification doit passer : {autre:?}"),
    };
    assert!(matches!(perdant, RefusEcriture::Conflit(ref v) if v.version.valeur() == 3), "{perdant:?}");
    assert_eq!(LireBrouillon { devis: &d }.executer(&a, &x).await.unwrap().brouillon, gagnant.brouillon, "rien n'est écrasé");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — 4.2 : le brouillon de B n'est ni modifiable ni supprimable par A (même réponse qu'un
// brouillon absent), et reste intact ; A ne rattache pas son brouillon au client de B : refusé par
// le service, et par la base (même par une écriture directe dans la transaction de A)
async fn cloisonnement_4_2() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let d = DepotDevisSqlx::new(pool.clone());
    let clients = DepotClientsSqlx::new(pool.clone());
    let c_b = client(&pool, &b, "Client de B").await;
    let (x_b, x_a) = (nouvel_id(), nouvel_id());
    CreerBrouillon { devis: &d, clients: &clients, regle: None }.executer(&b, &x_b, &SaisieBrouillon { lignes: vec![ligne("De B", "1")], ..Default::default() }).await.unwrap();
    CreerBrouillon { devis: &d, clients: &clients, regle: None }.executer(&a, &x_a, &SaisieBrouillon::default()).await.unwrap();
    let modifier = ModifierBrouillon { devis: &d, clients: &clients, regle: None };
    assert_eq!(modifier.executer(&a, &x_b, Some(1), &SaisieBrouillon::default()).await, modifier.executer(&a, &nouvel_id(), Some(1), &SaisieBrouillon::default()).await);
    assert_eq!(SupprimerBrouillon { devis: &d }.executer(&a, &x_b, Some(1)).await, SupprimerBrouillon { devis: &d }.executer(&a, &nouvel_id(), Some(1)).await);
    assert_eq!(modifier.executer(&a, &x_a, Some(1), &SaisieBrouillon { client: Some(c_b.clone()), ..Default::default() }).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
    let par_la_base = BrouillonDeDevis::relu(Some(c_b.clone()), vec![], None, None, None);
    assert!(d.remplacer_si_version(&a.compte_id, &x_a, domaine::version::Version::initiale(), &par_la_base).await.is_err(), "refusé par la base");
    assert!(LireBrouillon { devis: &d }.executer(&a, &x_a).await.unwrap().brouillon.donnee.a_rattacher());
    let de_b = LireBrouillon { devis: &d }.executer(&b, &x_b).await.unwrap();
    assert_eq!((de_b.brouillon.version.valeur(), de_b.brouillon.donnee.lignes().len()), (1, 1), "intact");
}
