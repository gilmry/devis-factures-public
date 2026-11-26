//! Pays, régime et déclarations sur PostgreSQL réel (story 2.2) — `#[ignore]` : joué par le gate
//! `integration`, **dans les deux modes d'isolation**, login sans privilège. Aucun code de pays ni
//! aucune clé n'est écrit ici (FIS1) : tout est lu du catalogue livré.
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::ecriture::RefusEcriture;
use application::entreprise::{EnregistrerEntreprise, LireEntreprise};
use application::identite::Contexte;
use application::reglage::{profils_offerts, ChoisirPaysEtRegime, LireReglage, ProfilOffert, SaisieReglage};
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use domaine::entreprise::SaisieEntreprise;
use domaine::identite::Adresse;
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

async fn compte(pool: &PgPool) -> Contexte {
    let a = Adresse::new(&format!("reglage-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    Contexte { compte_id: id, session_id: uuid::Uuid::new_v4().to_string() }
}

fn date() -> DateCalendaire {
    adaptateurs::profils::date_du_jour()
}

fn offert() -> ProfilOffert {
    profils_offerts(catalogue_livre(), date()).into_iter().next().expect("au moins un profil livré")
}

fn saisie(p: &ProfilOffert, regime: usize) -> SaisieReglage {
    SaisieReglage { pays: p.code.clone(), regime: p.regimes[regime].id.clone(), declarations: p.declarations.iter().map(|d| d.id.clone()).collect() }
}

async fn entreprise(pool: &PgPool, ctx: &Contexte, nom: &str) {
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(ctx, None, &SaisieEntreprise { nom: nom.into(), ..Default::default() })
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — l'entreprise décrite, pays, régime et déclarations du profil livré choisis, relus par un
// autre pool ; la version du réglage monte
async fn choisir_et_relire() {
    let pool = pool().await;
    let a = compte(&pool).await;
    entreprise(&pool, &a, "Atelier").await;
    let d = DepotReglagesSqlx::new(pool.clone());
    let p = offert();
    let v = ChoisirPaysEtRegime { depot: &d, catalogue: catalogue_livre(), date: date(), documents: &adaptateurs::emission::DepotDocumentsEmisSqlx::new(pool.clone()) }.executer(&a, Some(1), &saisie(&p, 0)).await.unwrap();
    assert_eq!(v.version.valeur(), 2);
    let lu = LireReglage { depot: &DepotReglagesSqlx::new(adaptateurs::connect_pool().await.unwrap()) }.executer(&a).await.unwrap();
    let r = lu.donnee.unwrap();
    assert_eq!((r.pays(), r.regime(), r.declarations().len()), (p.code.as_str(), p.regimes[0].id.as_str(), p.declarations.len()));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — aucune entreprise décrite : introuvable (lecture, choix) ; régime hors du profil : rien
// n'est écrit ; version périmée : conflit avec la version en ligne
async fn refus() {
    let pool = pool().await;
    let a = compte(&pool).await;
    let d = DepotReglagesSqlx::new(pool.clone());
    let choisir = ChoisirPaysEtRegime { depot: &d, catalogue: catalogue_livre(), date: date(), documents: &adaptateurs::emission::DepotDocumentsEmisSqlx::new(pool.clone()) };
    let p = offert();
    assert_eq!(LireReglage { depot: &d }.executer(&a).await, Err(ErreurApplication::Introuvable));
    assert_eq!(choisir.executer(&a, Some(1), &saisie(&p, 0)).await, Err(RefusEcriture::Autre(ErreurApplication::Introuvable)));
    entreprise(&pool, &a, "Atelier").await;
    let hors = SaisieReglage { regime: "regime_hors_du_profil".into(), ..saisie(&p, 0) };
    assert!(matches!(choisir.executer(&a, Some(1), &hors).await, Err(RefusEcriture::Autre(ErreurApplication::Validation(_)))));
    assert_eq!(LireReglage { depot: &d }.executer(&a).await.unwrap().donnee, None, "rien n'est écrit");
    choisir.executer(&a, Some(1), &saisie(&p, 0)).await.unwrap();
    assert!(matches!(choisir.executer(&a, Some(1), &saisie(&p, 0)).await, Err(RefusEcriture::Conflit(v)) if v.version.valeur() == 2));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — enregistrer l'identité (2.1) n'efface pas le pays ni le régime ; choisir le régime ne touche
// pas l'identité ; régime changé avant tout document : le nouveau vaut
async fn identite_et_reglage_independants() {
    let pool = pool().await;
    let a = compte(&pool).await;
    entreprise(&pool, &a, "Atelier").await;
    let d = DepotReglagesSqlx::new(pool.clone());
    let choisir = ChoisirPaysEtRegime { depot: &d, catalogue: catalogue_livre(), date: date(), documents: &adaptateurs::emission::DepotDocumentsEmisSqlx::new(pool.clone()) };
    let p = offert();
    choisir.executer(&a, Some(1), &saisie(&p, 0)).await.unwrap();
    let e = DepotEntreprisesSqlx::new(pool.clone());
    let v = EnregistrerEntreprise { depot: &e }.executer(&a, Some(1), &SaisieEntreprise { nom: "Atelier et fils".into(), ..Default::default() }).await.unwrap();
    assert_eq!(v.version.valeur(), 2, "le réglage n'a pas fait monter la version de l'identité");
    assert_eq!(LireReglage { depot: &d }.executer(&a).await.unwrap().donnee.unwrap().pays(), p.code, "l'identité n'efface pas le pays");
    let dernier = p.regimes.len() - 1;
    let r = choisir.executer(&a, Some(2), &saisie(&p, dernier)).await.unwrap();
    assert_eq!(r.donnee.unwrap().regime(), p.regimes[dernier].id);
    assert_eq!(LireEntreprise { depot: &e }.executer(&a).await.unwrap().donnee.nom(), "Atelier et fils", "le régime ne touche pas l'identité");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — réglages réservés au propriétaire (contrôles de 1.4) : le réglage de B n'apparaît pas
// chez A ; écrire depuis A ne touche que la ligne de A
async fn cloisonnement() {
    let pool = pool().await;
    let (a, b) = (compte(&pool).await, compte(&pool).await);
    entreprise(&pool, &a, "A").await;
    entreprise(&pool, &b, "B").await;
    let d = DepotReglagesSqlx::new(pool.clone());
    let choisir = ChoisirPaysEtRegime { depot: &d, catalogue: catalogue_livre(), date: date(), documents: &adaptateurs::emission::DepotDocumentsEmisSqlx::new(pool.clone()) };
    let p = offert();
    choisir.executer(&b, Some(1), &saisie(&p, 0)).await.unwrap();
    assert_eq!(LireReglage { depot: &d }.executer(&a).await.unwrap().donnee, None, "rien de B chez A");
    choisir.executer(&a, Some(1), &saisie(&p, p.regimes.len() - 1)).await.unwrap();
    let de_b = LireReglage { depot: &d }.executer(&b).await.unwrap();
    assert_eq!((de_b.version.valeur(), de_b.donnee.unwrap().regime().to_string()), (2, p.regimes[0].id.clone()), "B intact");
}
