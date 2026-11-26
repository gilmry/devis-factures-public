//! Prix et remises des lignes sur PostgreSQL réel (story 4.4) — `#[ignore]` : joué par le gate
//! `integration`, dans les deux modes d'isolation. La monnaie est lue du catalogue livré (FIS1).
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::proprietaire::transaction_proprietaire;
use adaptateurs::reglage::catalogue_livre;
use application::devis::{CreerBrouillon, LireBrouillon, ModifierBrouillon};
use application::identite::Contexte;
use coeur::profil::CatalogueProfils;
use domaine::devis::{MonnaieDuCompte, RegleDeSaisie, SaisieBrouillon, SaisieLigne, SaisieMontant};
use domaine::identite::Adresse;
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("prix-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn monnaie() -> MonnaieDuCompte {
    let code = catalogue_livre().codes()[0].to_string();
    application::chiffrage::monnaie(catalogue_livre().profil(&code).unwrap(), adaptateurs::profils::date_du_jour()).unwrap()
}

fn saisie(prix: Option<&str>, remise: Option<&str>, m: &MonnaieDuCompte) -> SaisieBrouillon {
    let x = |v: &str| SaisieMontant { montant: v.into(), monnaie: m.code.clone() };
    SaisieBrouillon {
        lignes: vec![
            SaisieLigne { designation: "Pose".into(), quantite: "2,5".into(), prix_unitaire: prix.map(x), remise: remise.map(x), ..Default::default() },
            SaisieLigne { designation: "Sans prix".into(), quantite: "1".into(), ..Default::default() },
        ],
        ..Default::default()
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy @edge @security — prix et remise gardés en entiers d'unités mineures avec leur monnaie, relus ;
// une ligne sans prix reste « non renseignée » (NULL, jamais zéro) ; aucune colonne d'argent n'est un
// flottant ni un décimal ; un autre compte ne lit pas le brouillon
async fn prix_relus_en_entiers() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    let m = monnaie();
    let (d, c) = (DepotDevisSqlx::new(pool.clone()), DepotClientsSqlx::new(pool.clone()));
    let id = uuid::Uuid::new_v4().to_string();
    CreerBrouillon { devis: &d, clients: &c, regle: Some(RegleDeSaisie::monnaie_seule(m.clone())) }.executer(&a, &id, &saisie(Some("1500"), Some("0"), &m)).await.unwrap();
    let lu = LireBrouillon { devis: &DepotDevisSqlx::new(adaptateurs::connect_pool().await.unwrap()) }.executer(&a, &id).await.unwrap();
    let l = lu.brouillon.donnee.lignes();
    let unite = 10i64.pow(m.decimales as u32);
    assert_eq!((l[0].prix().unwrap().unites(), l[0].prix().unwrap().monnaie(), l[0].remise().unwrap().unites()), (1500 * unite, m.code.as_str(), 0));
    assert!(l[1].prix().is_none() && l[1].remise().is_none());
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let types: Vec<String> = sqlx::query_scalar("SELECT data_type FROM information_schema.columns WHERE table_name = 'ligne_devis' AND column_name IN ('prix_unitaire', 'remise') ORDER BY column_name")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    assert_eq!(types, ["bigint", "bigint"]);
    assert!(LireBrouillon { devis: &d }.executer(&b, &id).await.is_err());
    // @negative — la base refuse une remise sans prix, même écrite à côté du domaine.
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let r = sqlx::query("UPDATE ligne_devis SET prix_unitaire = NULL, monnaie = NULL WHERE compte_id = $1::uuid AND devis_id = $2::uuid AND rang = 0")
        .bind(&a.compte_id)
        .bind(&id)
        .execute(&mut *tx)
        .await;
    assert!(r.is_err(), "une remise sans prix");
    tx.rollback().await.unwrap();
    // Modifier : le prix retiré redevient « non renseigné ».
    ModifierBrouillon { devis: &d, clients: &c, regle: Some(RegleDeSaisie::monnaie_seule(m.clone())) }.executer(&a, &id, Some(1), &saisie(None, None, &m)).await.unwrap();
    assert!(LireBrouillon { devis: &d }.executer(&a, &id).await.unwrap().brouillon.donnee.lignes()[0].prix().is_none());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// 4.11 @happy @edge — une exclusion déclarée et son motif gardés avec le brouillon, relus ; retirée par
// une modification ; la base refuse des tableaux non alignés
async fn exclusions_gardees() {
    use domaine::devis::Exclusion;
    let pool = pool().await;
    let a = compte(&pool).await;
    let mut regle = RegleDeSaisie::monnaie_seule(monnaie());
    regle.exclusions = vec![("prelevement_a".into(), "exclusion".into())];
    let (d, c) = (DepotDevisSqlx::new(pool.clone()), DepotClientsSqlx::new(pool.clone()));
    let id = uuid::Uuid::new_v4().to_string();
    let s = SaisieBrouillon { exclusions: vec![Exclusion { prelevement: "prelevement_a".into(), sorte: "exclusion".into(), motif: "Attestation présentée".into() }], ..Default::default() };
    CreerBrouillon { devis: &d, clients: &c, regle: Some(regle.clone()) }.executer(&a, &id, &s).await.unwrap();
    let lu = LireBrouillon { devis: &d }.executer(&a, &id).await.unwrap();
    assert_eq!(lu.brouillon.donnee.exclusions(), s.exclusions.as_slice());
    ModifierBrouillon { devis: &d, clients: &c, regle: Some(regle) }.executer(&a, &id, Some(1), &SaisieBrouillon::default()).await.unwrap();
    assert!(LireBrouillon { devis: &d }.executer(&a, &id).await.unwrap().brouillon.donnee.exclusions().is_empty());
    let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap();
    let r = sqlx::query("UPDATE devis SET exclusions_prelevement = ARRAY['x'] WHERE compte_id = $1::uuid AND id = $2::uuid").bind(&a.compte_id).bind(&id).execute(&mut *tx).await;
    assert!(r.is_err(), "tableaux non alignés");
    tx.rollback().await.unwrap();
}
