//! Identité de l'entreprise sur PostgreSQL réel (story 2.1) — `#[ignore]` : jouée par le gate
//! `integration` **dans les deux modes d'isolation**, un test à la fois. Quatre classes : création,
//! relecture et modification ; refus d'un compte absent ; deux enregistrements au même instant depuis
//! la même version (un seul passe) ; table du propriétaire, une par compte, garantie par la base.
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::proprietaire::transaction_proprietaire;
use application::ecriture::RefusEcriture;
use application::entreprise::{EnregistrerEntreprise, LireEntreprise};
use application::identite::Contexte;
use application::ErreurApplication;
use domaine::ecriture::{Insertion, Remplacement};
use domaine::entreprise::{DepotEntreprises, Entreprise, SaisieEntreprise};
use domaine::identite::Adresse;
use domaine::version::Version;
use sqlx::PgPool;

const T: i64 = 1_800_000_000;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> String {
    let a = Adresse::new(&format!("entreprise-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", T).await.unwrap()
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: "s".into() }
}

fn saisie(nom: &str) -> SaisieEntreprise {
    SaisieEntreprise {
        nom: nom.into(),
        forme: "Entreprise individuelle".into(),
        activite: "Couture et retouches".into(),
        adresse: "Rue des essais\nPorte 4".into(),
        ville: "Ville d'essai".into(),
        telephone: "+000 00 00 00 00".into(),
        courriel: "atelier@exemple.invalid".into(),
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration, deux modes"]
// @happy — saisie complète, relue telle quelle par une autre connexion ; modifiée, la version monte
async fn creer_relire_modifier() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotEntreprisesSqlx::new(pool.clone());
    let enr = EnregistrerEntreprise { depot: &d };
    let v1 = enr.executer(&ctx(&a), None, &saisie("Atelier « Élégance »")).await.unwrap();
    assert_eq!(v1.version, Version::initiale());
    let autre = DepotEntreprisesSqlx::new(adaptateurs::connect_pool().await.unwrap());
    let lu = LireEntreprise { depot: &autre }.executer(&ctx(&a)).await.unwrap();
    assert_eq!(lu, v1);
    assert_eq!(lu.donnee.adresse(), "Rue des essais\nPorte 4");
    let v2 = enr.executer(&ctx(&a), Some(1), &SaisieEntreprise { ville: String::new(), ..saisie("Atelier") }).await.unwrap();
    assert_eq!((v2.version.valeur(), v2.donnee.nom(), v2.donnee.ville()), (2, "Atelier", ""));
    assert_eq!(enr.executer(&ctx(&a), Some(2), &SaisieEntreprise { ville: String::new(), ..saisie("Atelier") }).await.unwrap().version.valeur(), 2, "sans changement");
}

#[tokio::test]
#[ignore = "base réelle : gate integration, deux modes"]
// @negative — rien en ligne : lecture introuvable, modification introuvable ; aucune ligne écrite
async fn compte_sans_identite() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotEntreprisesSqlx::new(pool.clone());
    assert_eq!(LireEntreprise { depot: &d }.executer(&ctx(&a)).await, Err(ErreurApplication::Introuvable));
    let e = Entreprise::new(&saisie("x")).unwrap();
    assert_eq!(d.remplacer_si_version(&a, Version::initiale(), &e).await.unwrap(), Remplacement::Absente);
    assert!(d.lire(&a).await.unwrap().is_none());
}

#[tokio::test]
#[ignore = "base réelle : gate integration, deux modes"]
// @edge — deux enregistrements au même instant depuis la même version : un seul passe, l'autre est
// refusé avec la version en ligne ; de même pour deux premières saisies simultanées
async fn deux_enregistrements_simultanes() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let (d1, d2) = (DepotEntreprisesSqlx::new(pool.clone()), DepotEntreprisesSqlx::new(pool.clone()));
    let (x, y) = (Entreprise::new(&saisie("Premier")).unwrap(), Entreprise::new(&saisie("Second")).unwrap());
    let (r1, r2) = tokio::join!(d1.inserer_si_absente(&a, &x), d2.inserer_si_absente(&a, &y));
    let creees = [&r1, &r2].iter().filter(|r| matches!(r, Ok(Insertion::Inseree(_)))).count();
    assert_eq!(creees, 1, "{r1:?} {r2:?}");
    let enr1 = EnregistrerEntreprise { depot: &d1 };
    let enr2 = EnregistrerEntreprise { depot: &d2 };
    let (c, s1, s2) = (ctx(&a), saisie("Modifié sur le premier"), saisie("Modifié sur le second"));
    let (m1, m2) = tokio::join!(enr1.executer(&c, Some(1), &s1), enr2.executer(&c, Some(1), &s2));
    let passees: Vec<_> = [&m1, &m2].into_iter().filter_map(|r| r.as_ref().ok()).collect();
    assert_eq!(passees.len(), 1, "{m1:?} {m2:?}");
    let refusee = [&m1, &m2].into_iter().find_map(|r| r.as_ref().err()).unwrap();
    match refusee {
        RefusEcriture::Conflit(en_ligne) => assert_eq!(en_ligne, passees[0], "le refus porte la version en ligne"),
        autre => panic!("{autre:?}"),
    }
    assert_eq!(d1.lire(&a).await.unwrap().unwrap().version.valeur(), 2);
}

#[tokio::test]
#[ignore = "base réelle : gate integration, deux modes"]
// @security — l'identité de A n'existe pas pour B (ni lue, ni modifiée) ; une entreprise par compte,
// garantie par la base ; la table porte son propriétaire et sa politique forcée
async fn identite_du_seul_proprietaire() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let d = DepotEntreprisesSqlx::new(pool.clone());
    let e = Entreprise::new(&saisie("Entreprise de A")).unwrap();
    assert!(matches!(d.inserer_si_absente(&a, &e).await.unwrap(), Insertion::Inseree(_)));
    assert!(d.lire(&b).await.unwrap().is_none(), "B lit l'identité de A");
    assert_eq!(d.remplacer_si_version(&b, Version::initiale(), &e).await.unwrap(), Remplacement::Absente);
    // B ne voit ni ne touche la ligne de A, même par une requête sans clause (politique forcée).
    let mut tx = transaction_proprietaire(&pool, &b).await.unwrap();
    let vues: i64 = sqlx::query_scalar("SELECT count(*) FROM entreprise").fetch_one(&mut *tx).await.unwrap();
    let touchees = sqlx::query("UPDATE entreprise SET nom = 'pris'").execute(&mut *tx).await.unwrap().rows_affected();
    let glissee = sqlx::query("INSERT INTO entreprise (compte_id, nom, forme, activite, adresse, ville, telephone, courriel, version, cree_le, modifie_le) \
                               VALUES ($1::uuid, 'x', '', '', '', '', '', '', 1, now(), now())")
        .bind(&a)
        .execute(&mut *tx)
        .await;
    tx.rollback().await.unwrap();
    assert_eq!((vues, touchees), (0, 0));
    assert!(glissee.is_err(), "B écrit une ligne au nom de A");
    // Une seule entreprise par compte : la base refuse une seconde ligne pour A, même à A.
    let mut tx = transaction_proprietaire(&pool, &a).await.unwrap();
    let seconde = sqlx::query("INSERT INTO entreprise (compte_id, nom, forme, activite, adresse, ville, telephone, courriel, version, cree_le, modifie_le) \
                               VALUES ($1::uuid, 'y', '', '', '', '', '', '', 1, now(), now())")
        .bind(&a)
        .execute(&mut *tx)
        .await;
    tx.rollback().await.unwrap();
    assert!(seconde.is_err(), "deux entreprises pour un compte");
    let (force, politique): (bool, i64) = sqlx::query_as(
        "SELECT c.relforcerowsecurity, (SELECT count(*) FROM pg_policies p WHERE p.tablename = 'entreprise') FROM pg_class c WHERE c.relname = 'entreprise'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(force && politique >= 1, "table sans politique forcée");
    let mut c = pool.acquire().await.unwrap();
    assert!(adaptateurs::proprietaire::pro1(&mut c).await.unwrap().is_empty(), "PRO1");
}
