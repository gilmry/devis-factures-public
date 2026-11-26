//! Story 5.7 — le lien de consultation d'un document émis, sur PostgreSQL réel — `#[ignore]` : joué
//! par le gate `integration`, **dans les deux modes d'isolation**, login sans privilège. Une facture
//! émise par le chemin du service entier et ses avoirs (aides reprises de `avoirs.rs`), puis leurs
//! liens : `lien_document` est globale, lue par l'empreinte ; le document se lit dans la transaction
//! du propriétaire ; chaque lien créé laisse une ligne `trace_remise` de voie « lien » ; le compteur
//! des fichiers s'incrémente sous le verrou de la ligne.
#![allow(dead_code, unused_imports)]
use adaptateurs::avertissement::DepotAvertissementsSqlx;
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::factures::emission::DepotFacturesSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::identite_coeur::identite;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::proprietaire::transaction_proprietaire;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::avertissement::PresenterAvertissement;
use application::chiffrage::regle_pour;
use application::clients::CreerClient;
use application::entreprise::EnregistrerEntreprise;
use application::envoi::{EnvoyerDevis, ErreurEnvoi};
use application::factures::emission::EmettreFacture;
use application::identite::Contexte;
use application::reglage::{profil_offert, ChoisirPaysEtRegime, SaisieReglage};
use coeur::commun::{DateCalendaire, QuantiteExacte};
use coeur::emission::{avertissement_d_emission, DocumentEmis, TypeDocument};
use coeur::profil::{CatalogueProfils, Profil};
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, LigneDevis, MontantDeLigne};
use domaine::ecriture::DepotVersionne;
use domaine::entreprise::SaisieEntreprise;
use domaine::factures::{EmissionFactures, EtatDeLaFacture};
use domaine::identite::Adresse;
use application::ErreurApplication;
use adaptateurs::avoirs::DepotAvoirsSqlx;
use application::avoirs::{AvoirEmis, Credit, EmettreAvoir, ErreurAvoir, LireAvoirs, CODE_ANNULEE, CODE_PAS_EMISE};
use coeur::emission::{regle_avoir, RefusEmission};
use domaine::avoirs::{FactureACorriger, SaisieAvoir};
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

fn date() -> DateCalendaire {
    adaptateurs::profils::date_du_jour()
}

fn nouvel_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Le premier profil livré, et un régime sous lequel une ligne porte un traitement.
fn profil() -> (&'static Profil, String) {
    let cat = catalogue_livre();
    let code = cat.codes()[0];
    let p = cat.profil(code).unwrap();
    let regime = profil_offert(p, date())
        .regimes
        .into_iter()
        .map(|r| r.id)
        .find(|r| regle_pour(p, r, date()).is_some_and(|g| g.impose.is_some() || !g.traitements.is_empty()))
        .expect("un régime envoyable au profil livré");
    (p, regime)
}

/// Un compte neuf : entreprise nommée, pays et régime du profil livré choisis, un client.
async fn compte(pool: &PgPool) -> (Contexte, String) {
    let a = Adresse::new(&format!("avoir-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    let ctx = Contexte { compte_id: id, session_id: nouvel_id() };
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(&ctx, None, &SaisieEntreprise { nom: "Atelier de la facture".into(), ..Default::default() })
        .await
        .unwrap();
    let (p, regime) = profil();
    ChoisirPaysEtRegime { depot: &DepotReglagesSqlx::new(pool.clone()), catalogue: catalogue_livre(), date: date(), documents: &DepotDocumentsEmisSqlx::new(pool.clone()) }
        .executer(&ctx, Some(1), &SaisieReglage { pays: p.code().into(), regime, declarations: vec![] })
        .await
        .unwrap();
    let client = nouvel_id();
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }
        .executer(&ctx, &client, &SaisieClient { nom: "Awa Essai".into(), type_client: Some(TypeDeClient::Entreprise), ..Default::default() })
        .await
        .unwrap();
    (ctx, client)
}

/// Un brouillon de facture complet du compte (client facultatif), posé par le dépôt ; rend son identifiant.
async fn brouillon(pool: &PgPool, ctx: &Contexte, client: Option<&str>) -> String {
    let (p, regime) = profil();
    let regle = regle_pour(p, &regime, date()).unwrap();
    let traitement = if regle.impose.is_some() { None } else { regle.traitements.first().map(|t| t.id.clone()) };
    let ligne = LigneDevis::relue("Pose de carrelage".into(), QuantiteExacte::analyser("2.5").unwrap(), Some("m²".into()))
        .avec_prix(Some(MontantDeLigne::relu(150_000, regle.monnaie.code.clone())), None)
        .avec_traitement(traitement, None);
    let b = BrouillonDeDevis::relu(client.map(str::to_string), vec![ligne], Some(DateCalendaire::analyser("2026-12-31").unwrap()), Some("Accès par la cour".into()), None);
    let id = nouvel_id();
    DepotDevisSqlx::factures(pool.clone()).inserer_si_absente(&ctx.compte_id, &id, &b).await.unwrap();
    id
}

/// Montre l'avertissement de la facture (6.10) : sa trace est gardée ; rend le texte (ou `None`).
async fn avertir(pool: &PgPool, ctx: &Contexte, id: &str) -> Option<String> {
    let (reglages, avertissements) = (DepotReglagesSqlx::new(pool.clone()), DepotAvertissementsSqlx::new(pool.clone()));
    PresenterAvertissement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), reglages: &reglages, avertissements: &avertissements }
        .executer(ctx, id, TypeDocument::Facture)
        .await
        .unwrap()
}

/// Le profil livré exige-t-il un avertissement avant une facture, aujourd'hui ?
fn avertissement_exige() -> bool {
    let (p, _) = profil();
    avertissement_d_emission(p, TypeDocument::Facture, date()).unwrap().is_some()
}

async fn emettre(pool: &PgPool, ctx: &Contexte, id: &str, depuis: u64) -> Result<DocumentEmis, ErreurEnvoi> {
    let (devis, envoi, logos, reglages) = (DepotDevisSqlx::factures(pool.clone()), DepotEnvoiSqlx::new(pool.clone()), DepotLogosSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let (numerotations, entreprises, identifiants, clients) =
        (DepotNumerotationSqlx::new(pool.clone()), DepotEntreprisesSqlx::new(pool.clone()), DepotIdentifiantsSqlx::new(pool.clone()), DepotClientsSqlx::new(pool.clone()));
    let (factures, avertissements) = (DepotFacturesSqlx::new(pool.clone()), DepotAvertissementsSqlx::new(pool.clone()));
    let (horloge, coeur) = (HorlogeDuFuseau::systeme(), identite());
    let lecture = EnvoyerDevis {
        devis: &devis,
        envoi: &envoi,
        horloge: &horloge,
        catalogue: catalogue_livre(),
        coeur: &coeur,
        logos: &logos,
        reglages: &reglages,
        numerotations: &numerotations,
        entreprises: &entreprises,
        identifiants: &identifiants,
        clients: &clients,
    };
    EmettreFacture { lecture: &lecture, factures: &factures, avertissements: &avertissements }.executer(ctx, id, Some(depuis), &nouvel_id()).await
}

async fn etat(pool: &PgPool, ctx: &Contexte, id: &str) -> (EtatDeLaFacture, u64, Option<String>) {
    let e = DepotFacturesSqlx::new(pool.clone()).etat(&ctx.compte_id, id).await.unwrap().unwrap();
    (e.etat, e.version.valeur(), e.document)
}

async fn documents(pool: &PgPool, ctx: &Contexte) -> i64 {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM document_emis WHERE compte_id = $1::uuid").bind(&ctx.compte_id).fetch_one(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    n
}

/// Une écriture directe sur la base, sous le rôle du propriétaire ; rend son issue.
async fn ecrire(pool: &PgPool, ctx: &Contexte, sql: &str, id: &str) -> Result<u64, sqlx::Error> {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let r = sqlx::query(sql).bind(&ctx.compte_id).bind(id).execute(&mut *tx).await;
    match r {
        Ok(r) => {
            tx.commit().await.unwrap();
            Ok(r.rows_affected())
        }
        Err(e) => {
            tx.rollback().await.ok();
            Err(e)
        }
    }
}


/// Une facture émise du compte : son identifiant.
async fn facture_emise(pool: &PgPool, ctx: &Contexte, client: &str) -> String {
    let f = brouillon(pool, ctx, Some(client)).await;
    avertir(pool, ctx, &f).await;
    emettre(pool, ctx, &f, 1).await.unwrap();
    f
}


/// Montre l'avertissement de l'avoir `avoir` (6.10), comme l'écran avant de confirmer.
async fn avertir_avoir(pool: &PgPool, ctx: &Contexte, avoir: &str) {
    let (reglages, avertissements) = (DepotReglagesSqlx::new(pool.clone()), DepotAvertissementsSqlx::new(pool.clone()));
    PresenterAvertissement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), reglages: &reglages, avertissements: &avertissements }
        .executer(ctx, avoir, TypeDocument::Avoir)
        .await
        .unwrap();
}

/// Émet un avoir (avertissement montré d'abord) sous l'identifiant `avoir`.
async fn crediter(pool: &PgPool, ctx: &Contexte, f: &str, avoir: &str, credit: &Credit) -> Result<AvoirEmis, ErreurAvoir> {
    avertir_avoir(pool, ctx, avoir).await;
    let p = pool.clone();
    let (avoirs, avertissements, numerotations, logos) = (DepotAvoirsSqlx::new(p.clone()), DepotAvertissementsSqlx::new(p.clone()), DepotNumerotationSqlx::new(p.clone()), DepotLogosSqlx::new(p));
    let coeur = identite();
    EmettreAvoir { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), avoirs: &avoirs, avertissements: &avertissements, numerotations: &numerotations, logos: &logos, coeur: &coeur }
        .executer(ctx, f, avoir, credit)
        .await
}

fn lignes(quantite: &str) -> Credit {
    Credit::Lignes(SaisieAvoir { lignes: vec![(0, quantite.into())], motif: Some("Erreur de quantité".into()) })
}

async fn relue(pool: &PgPool, ctx: &Contexte, f: &str) -> Option<Box<FactureACorriger>> {
    LireAvoirs { avoirs: &DepotAvoirsSqlx::new(pool.clone()) }.executer(ctx, f).await.unwrap()
}

/// Le document cité par un document émis (`document_origine`).
async fn origine(pool: &PgPool, ctx: &Contexte, document: &str) -> Option<String> {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let o: Option<String> = sqlx::query_scalar("SELECT document_origine::text FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid")
        .bind(&ctx.compte_id)
        .bind(document)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    o
}


// --- Story 5.7 -----------------------------------------------------------------------------------

use adaptateurs::consultation::LiensDeConsultationSqlx;
use adaptateurs::lien::LiensDocumentSqlx;
use adaptateurs::rendu::{DocumentsARemettreSqlx, RenduTypst};
use application::consultation::{ConsulterDocumentParLien, ErreurFichierParLien, ErreurLienDeConsultation, ObtenirFichierParLien, ObtenirLienDeConsultation, RetirerLienDeConsultation};
use application::rendu::ObtenirFichierFacture;
use domaine::calendrier::plus_jours;
use domaine::consultation::{DocumentVise, IssueFichier, IssueTirage, LiensDeConsultation, FENETRE_FICHIERS_SECONDES, REFUS_LIEN_DEVIS, REFUS_LIEN_EN_ATTENTE, REFUS_LIEN_REFUSE};
use domaine::lien::{LiensDocument, UsageDuLien};

const T0: i64 = 1_800_000_000;

fn liens(pool: &PgPool) -> LiensDeConsultationSqlx {
    LiensDeConsultationSqlx::new(pool.clone())
}

fn dans_trente_jours() -> DateCalendaire {
    plus_jours(date(), 30).unwrap()
}

async fn obtenir(pool: &PgPool, ctx: &Contexte, f: &str, avoir: Option<&str>) -> Result<String, ErreurLienDeConsultation> {
    ObtenirLienDeConsultation { liens: &liens(pool), aujourd_hui: date(), jours: 30 }.executer(ctx, f, avoir, T0).await.map(|l| l.jeton)
}

/// Un compte de lignes d'une table du compte, dans la transaction du propriétaire.
async fn compter(pool: &PgPool, ctx: &Contexte, sql: &str) -> i64 {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let n: i64 = sqlx::query_scalar(sql).bind(&ctx.compte_id).fetch_one(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    n
}

const TRACES_LIEN: &str = "SELECT count(*) FROM trace_remise WHERE compte_id = $1::uuid AND voie = 'lien' AND destinataire = '' AND courriel_id IS NULL";
const LIENS: &str = "SELECT count(*) FROM lien_document WHERE compte_id = $1::uuid AND usage = 'consultation'";

/// Un document émis écrit directement, d'un type et d'un état donnés (aucun chemin du service n'émet
/// un document « en attente de certification » ou « refusé par le dispositif » : aucun profil livré
/// n'est raccordé), copié sur un document du compte.
async fn document_direct(pool: &PgPool, ctx: &Contexte, type_document: &str, etat: &str) -> String {
    let id = nouvel_id();
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    sqlx::query(
        "INSERT INTO document_emis (id, compte_id, type_document, etat, emis_le, fuseau, base_des_fuseaux, profil_code, profil_revision, profil_empreinte, coeur_version, coeur_empreinte, monnaie, instantane, empreinte_contenu) \
         SELECT $2::uuid, $1::uuid, $3, $4, emis_le, fuseau, base_des_fuseaux, profil_code, profil_revision, profil_empreinte, coeur_version, coeur_empreinte, monnaie, '{}', encode(sha256('{}'::bytea), 'hex') \
         FROM document_emis WHERE compte_id = $1::uuid LIMIT 1",
    )
    .bind(&ctx.compte_id)
    .bind(&id)
    .bind(type_document)
    .bind(etat)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    id
}

async fn fichier_par_lien(pool: &PgPool, jeton: &str, maintenant: i64) -> Result<Vec<u8>, ErreurFichierParLien> {
    ObtenirFichierParLien { liens: &liens(pool), rendu: &RenduTypst, aujourd_hui: date(), octets_max: 5 * 1024 * 1024, fichiers_max: 20 }.executer(jeton, maintenant).await.map(|f| f.octets)
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — le lien d'une facture : tiré, la trace écrite, ouvert (la facture, le nombre de ses avoirs),
// le fichier identique à la version à remettre ; même parcours pour un avoir ; puis retiré
async fn lien_d_une_facture_et_d_un_avoir() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let document = etat(&pool, &a, &f).await.2.unwrap();
    let avoir = nouvel_id();
    crediter(&pool, &a, &f, &avoir, &lignes("1")).await.unwrap();

    let jeton = obtenir(&pool, &a, &f, None).await.unwrap();
    assert_eq!(compter(&pool, &a, TRACES_LIEN).await, 1, "une trace de voie « lien » par lien créé");
    let lu = ConsulterDocumentParLien { liens: &liens(&pool), aujourd_hui: date() }.executer(&jeton).await.unwrap();
    assert_eq!((lu.document.id.as_str(), lu.document.type_document.as_str(), lu.avoirs), (document.as_str(), "facture", 1));
    assert_eq!(lu.valable_jusqu_au, dans_trente_jours());
    assert_eq!(lu.compte, a.compte_id);
    let par_lien = fichier_par_lien(&pool, &jeton, T0).await.unwrap();
    let a_remettre = ObtenirFichierFacture { documents: &DocumentsARemettreSqlx::new(pool.clone()), rendu: &RenduTypst, octets_max: 5 * 1024 * 1024 }.executer(&a, &f).await.unwrap();
    assert_eq!(sha(&par_lien), sha(&a_remettre.octets), "le fichier du lien est celui de la version à remettre, au bit près");

    let de_l_avoir = obtenir(&pool, &a, &f, Some(&avoir)).await.unwrap();
    let lu = ConsulterDocumentParLien { liens: &liens(&pool), aujourd_hui: date() }.executer(&de_l_avoir).await.unwrap();
    assert_eq!((lu.document.id.as_str(), lu.document.type_document.as_str(), lu.avoirs), (avoir.as_str(), "avoir", 0));
    assert!(fichier_par_lien(&pool, &de_l_avoir, T0).await.unwrap().starts_with(b"%PDF-"));
    assert_eq!(compter(&pool, &a, TRACES_LIEN).await, 2);
    let en_cours = liens(&pool).en_cours(&a.compte_id, &f).await.unwrap();
    assert_eq!(en_cours.len(), 2);
    assert!(en_cours.iter().any(|l| l.avoir.is_none()) && en_cours.iter().any(|l| l.avoir.as_deref() == Some(avoir.as_str())));

    assert_eq!(RetirerLienDeConsultation { liens: &liens(&pool) }.executer(&a, &f, None).await, Ok(true));
    assert!(liens(&pool).lire(&jeton).await.unwrap().is_none(), "retiré : il ne mène plus à rien");
    assert!(liens(&pool).lire(&de_l_avoir).await.unwrap().is_some(), "le lien de l'avoir reste");
    assert_eq!(compter(&pool, &a, TRACES_LIEN).await, 2, "la trace survit au retrait");
}

fn sha(o: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(o).iter().map(|b| format!("{b:02x}")).collect()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — lien inconnu, faux, retiré, remplacé, périmé (échéance antidatée) : rien ; lien demandé
// pour un brouillon, un devis, un document en attente de certification puis refusé par le dispositif :
// refusé et nommé, ni lien ni trace ; vingt et unième fichier dans la fenêtre : refusé
async fn refus_et_liens_qui_ne_valent_plus() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let document = etat(&pool, &a, &f).await.2.unwrap();
    let l = liens(&pool);
    for faux in ["", "pas-un-jeton", &"0".repeat(64), &"g".repeat(64)] {
        assert!(l.lire(faux).await.unwrap().is_none(), "{faux}");
        assert_eq!(l.compter_fichier(faux, T0, 20).await.unwrap(), IssueFichier::Absent);
    }
    let ancien = obtenir(&pool, &a, &f, None).await.unwrap();
    let nouveau = obtenir(&pool, &a, &f, None).await.unwrap();
    assert_ne!(ancien, nouveau);
    assert!(l.lire(&ancien).await.unwrap().is_none(), "remplacé : l'ancien cesse de valoir");
    assert_eq!(compter(&pool, &a, LIENS).await, 1, "un lien par document et par usage");
    assert_eq!(compter(&pool, &a, TRACES_LIEN).await, 2, "chaque lien créé a laissé sa trace");

    // Périmé : un lien dont l'échéance est passée (donnée antidatée) répond comme un inconnu.
    let IssueTirage::Tire(perime) = l.tirer(&a.compte_id, &document, DateCalendaire::analyser("2020-01-31").unwrap(), T0).await.unwrap() else { panic!("tiré") };
    assert!(l.lire(&perime).await.unwrap().is_some(), "la ligne existe");
    let ouvert = ConsulterDocumentParLien { liens: &l, aujourd_hui: date() }.executer(&perime).await;
    assert_eq!(ouvert.unwrap_err(), ErreurApplication::Introuvable);
    assert_eq!(fichier_par_lien(&pool, &perime, T0).await.unwrap_err(), ErreurFichierParLien::Application(ErreurApplication::Introuvable));

    let b = brouillon(&pool, &a, Some(&client)).await;
    assert!(matches!(obtenir(&pool, &a, &b, None).await, Err(ErreurLienDeConsultation::Refusee(_))), "brouillon : refusé");
    let (liens_avant, traces_avant) = (compter(&pool, &a, LIENS).await, compter(&pool, &a, TRACES_LIEN).await);
    for (type_document, etat, refus) in [("devis", "emis", REFUS_LIEN_DEVIS), ("facture", "en_attente_de_certification", REFUS_LIEN_EN_ATTENTE), ("avoir", "refuse_par_le_dispositif", REFUS_LIEN_REFUSE)] {
        let d = document_direct(&pool, &a, type_document, etat).await;
        assert_eq!(l.tirer(&a.compte_id, &d, dans_trente_jours(), T0).await.unwrap(), IssueTirage::Refuse(refus), "{type_document} {etat}");
    }
    assert_eq!((compter(&pool, &a, LIENS).await, compter(&pool, &a, TRACES_LIEN).await), (liens_avant, traces_avant), "refusé : rien d'écrit");
    assert_eq!(l.tirer(&a.compte_id, &nouvel_id(), dans_trente_jours(), T0).await.unwrap(), IssueTirage::Absent);

    let jeton = obtenir(&pool, &a, &f, None).await.unwrap();
    for n in 0..20 {
        assert_eq!(l.compter_fichier(&jeton, T0 + n, 20).await.unwrap(), IssueFichier::Permis, "fichier {n}");
    }
    assert_eq!(l.compter_fichier(&jeton, T0 + 100, 20).await.unwrap(), IssueFichier::Epuise, "vingt et unième : refusé");
    assert_eq!(fichier_par_lien(&pool, &jeton, T0 + 100).await.unwrap_err(), ErreurFichierParLien::TropDeFichiers);
    assert!(l.lire(&jeton).await.unwrap().is_some(), "la page reste lisible");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — lien ouvert plusieurs fois ; fenêtre écoulée : le compteur repart ; lien redemandé après
// vingt fichiers : compteur à zéro ; deux demandes au même instant sur le dernier fichier permis :
// une seule passe ; facture annulée par l'avoir du reste : montrée inchangée, ses avoirs comptés
async fn compteur_fenetre_et_facture_annulee() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let l = liens(&pool);
    let jeton = obtenir(&pool, &a, &f, None).await.unwrap();
    let premier = l.lire(&jeton).await.unwrap().unwrap();
    for _ in 0..3 {
        assert_eq!(l.lire(&jeton).await.unwrap().unwrap(), premier, "ouvert plusieurs fois : la même lecture");
    }
    for n in 0..20 {
        assert_eq!(l.compter_fichier(&jeton, T0 + n, 20).await.unwrap(), IssueFichier::Permis);
    }
    assert_eq!(l.compter_fichier(&jeton, T0 + FENETRE_FICHIERS_SECONDES - 1, 20).await.unwrap(), IssueFichier::Epuise);
    assert_eq!(l.compter_fichier(&jeton, T0 + FENETRE_FICHIERS_SECONDES, 20).await.unwrap(), IssueFichier::Permis, "fenêtre écoulée : une nouvelle s'ouvre");
    let etat_du_compteur: (i32,) = sqlx::query_as("SELECT fichiers_compte FROM lien_document WHERE compte_id = $1::uuid AND usage = 'consultation'").bind(&a.compte_id).fetch_one(&pool).await.unwrap();
    assert_eq!(etat_du_compteur.0, 1, "le compteur est reparti à un");
    for n in 1..20 {
        assert_eq!(l.compter_fichier(&jeton, T0 + FENETRE_FICHIERS_SECONDES + n, 20).await.unwrap(), IssueFichier::Permis);
    }
    assert_eq!(l.compter_fichier(&jeton, T0 + FENETRE_FICHIERS_SECONDES + 50, 20).await.unwrap(), IssueFichier::Epuise);
    let redemande = obtenir(&pool, &a, &f, None).await.unwrap();
    assert_eq!(l.compter_fichier(&redemande, T0 + FENETRE_FICHIERS_SECONDES + 60, 20).await.unwrap(), IssueFichier::Permis, "lien redemandé : compteur à zéro");

    // Deux demandes au même instant, une seule place : une seule passe.
    let seul = obtenir(&pool, &a, &f, None).await.unwrap();
    let (l1, l2) = (liens(&pool), liens(&pool));
    let (x, y) = tokio::join!(l1.compter_fichier(&seul, T0, 1), l2.compter_fichier(&seul, T0, 1));
    let issues = [x.unwrap(), y.unwrap()];
    assert_eq!(issues.iter().filter(|i| **i == IssueFichier::Permis).count(), 1, "{issues:?}");
    assert_eq!(issues.iter().filter(|i| **i == IssueFichier::Epuise).count(), 1, "{issues:?}");

    let avant = l.lire(&seul).await.unwrap().unwrap();
    crediter(&pool, &a, &f, &nouvel_id(), &Credit::Reste { motif: Some("Annulation".into()) }).await.unwrap();
    let apres = l.lire(&seul).await.unwrap().unwrap();
    assert_eq!((apres.document.clone(), apres.emis_le.clone()), (avant.document, avant.emis_le), "la facture annulée est montrée inchangée");
    assert_eq!(apres.avoirs, 1, "la page dit combien d'avoirs existent");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — seule l'empreinte du jeton est gardée ; un jeton de consultation n'ouvre rien par
// l'usage d'acceptation ; un autre compte ne tire, ne retire ni ne voit rien ; le lien ne mène qu'à
// son document ; la trace d'un lien ne se modifie ni ne se supprime
async fn empreinte_seule_et_cloisonnement() {
    let pool = pool().await;
    let (a, client_a) = compte(&pool).await;
    let (b, client_b) = compte(&pool).await;
    let fa = facture_emise(&pool, &a, &client_a).await;
    let fb = facture_emise(&pool, &b, &client_b).await;
    let doc_a = etat(&pool, &a, &fa).await.2.unwrap();
    let l = liens(&pool);
    let jeton = obtenir(&pool, &a, &fa, None).await.unwrap();
    assert_eq!(jeton.len(), 64, "32 octets tirés au hasard, en hexadécimal");
    let (gardee,): (String,) = sqlx::query_as("SELECT empreinte FROM lien_document WHERE compte_id = $1::uuid AND usage = 'consultation'").bind(&a.compte_id).fetch_one(&pool).await.unwrap();
    assert_ne!(gardee.trim(), jeton, "le jeton n'est pas en base");
    let (en_clair,): (i64,) = sqlx::query_as("SELECT count(*) FROM lien_document WHERE to_jsonb(lien_document)::text LIKE '%' || $1 || '%'").bind(&jeton).fetch_one(&pool).await.unwrap();
    assert_eq!(en_clair, 0, "aucune colonne ne porte le jeton");

    assert!(LiensDocumentSqlx::new(pool.clone()).lire(&jeton, UsageDuLien::Acceptation).await.unwrap().is_none(), "un jeton de consultation n'est pas un lien d'acceptation");

    // B ne vise, ne tire ni ne retire rien de A.
    assert_eq!(l.viser(&b.compte_id, &fa, None).await.unwrap(), DocumentVise::Absent);
    assert_eq!(l.tirer(&b.compte_id, &doc_a, dans_trente_jours(), T0).await.unwrap(), IssueTirage::Absent);
    assert!(!l.retirer(&b.compte_id, &doc_a).await.unwrap());
    assert!(l.en_cours(&b.compte_id, &fa).await.unwrap().is_empty());
    assert!(matches!(obtenir(&pool, &b, &fa, None).await, Err(ErreurLienDeConsultation::Application(ErreurApplication::Introuvable))));
    assert!(l.lire(&jeton).await.unwrap().is_some(), "le lien de A vaut toujours");
    assert_eq!(compter(&pool, &b, TRACES_LIEN).await, 0);

    // Le lien de A ne mène qu'au document de A ; celui de B, qu'au sien.
    let jeton_b = obtenir(&pool, &b, &fb, None).await.unwrap();
    let (lu_a, lu_b) = (l.lire(&jeton).await.unwrap().unwrap(), l.lire(&jeton_b).await.unwrap().unwrap());
    assert_eq!((lu_a.compte.as_str(), lu_a.document.id.as_str()), (a.compte_id.as_str(), doc_a.as_str()));
    assert_eq!(lu_b.compte, b.compte_id);
    assert_ne!(lu_a.document.id, lu_b.document.id);

    // La trace d'un lien est en ajout seul, comme celle d'un courriel.
    assert!(ecrire(&pool, &a, "UPDATE trace_remise SET destinataire = 'x' WHERE compte_id = $1::uuid AND document_id = $2::uuid", &doc_a).await.is_err());
    assert!(ecrire(&pool, &a, "DELETE FROM trace_remise WHERE compte_id = $1::uuid AND document_id = $2::uuid", &doc_a).await.is_err());
    // La base refuse une trace de voie « lien » qui porterait un destinataire, et un lien de consultation sans échéance.
    assert!(ecrire(&pool, &a, "INSERT INTO trace_remise (id, compte_id, document_id, voie, destinataire, courriel_id, remise_le) VALUES (gen_random_uuid(), $1::uuid, $2::uuid, 'lien', 'x@exemple.invalid', NULL, CURRENT_TIMESTAMP)", &doc_a).await.is_err());
    assert!(ecrire(&pool, &a, "INSERT INTO lien_document (id, compte_id, document_id, usage, empreinte, cree_le) VALUES (gen_random_uuid(), $1::uuid, $2::uuid, 'consultation', repeat('a', 64), CURRENT_TIMESTAMP) ON CONFLICT (compte_id, document_id, usage) DO UPDATE SET valable_jusqu_au = NULL", &doc_a).await.is_err());
}
