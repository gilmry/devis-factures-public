//! Story 6.9 — la facture d'acompte, sur PostgreSQL réel — `#[ignore]` : joué par le gate `integration`,
//! **dans les deux modes d'isolation**. Le devis passe par le vrai chemin (envoi, réponse « accepté »),
//! l'acompte par le service entier (création, écriture, avertissement, émission), puis ce qui le lit :
//! paiement, export comptable, avoir, lien de consultation, fermeture, extraction, effacement.
//! Comptes neufs à chaque test. Aides reprises de `fermeture.rs` et de `export_comptable.rs`.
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

// ------------------------------------------------------------------ story 1.6 — fermer son compte
use adaptateurs::compte::SessionsSqlx;
use adaptateurs::fermeture::{FermeturesSqlx, EFFACEES, GARDEES};
use adaptateurs::proprietaire::AccesPlateforme;
use chrono::NaiveDate;
use domaine::calendrier::plus_mois;
use domaine::fermeture::{Fermeture, FermeturesDeCompte};
use domaine::identite::{DepotComptes, Sessions};
use domaine::RepoError;

/// L'instant des fermetures d'essai (le lendemain de la création des comptes).
const T: i64 = T0 + 86_400;

async fn fermer(pool: &PgPool, ctx: &Contexte) -> Result<Option<Fermeture>, RepoError> {
    FermeturesSqlx::new(pool.clone()).fermer(&ctx.compte_id, T).await
}

/// Une lecture d'une table pour un compte, **hors du service** : le login du harnais, le compte posé
/// (les politiques forcées ne montrent que ses lignes, dans les deux modes).
async fn lire_table(pool: &PgPool, compte: &str, sql: &str) -> String {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('df.compte', $1, true)").bind(compte).execute(&mut *tx).await.unwrap();
    let v: String = sqlx::query_scalar(sql).bind(compte).fetch_one(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    v
}

async fn lignes_de(pool: &PgPool, compte: &str, table: &str) -> i64 {
    lire_table(pool, compte, &format!("SELECT count(*)::text FROM {table} WHERE compte_id = $1::uuid")).await.parse().unwrap()
}

/// L'image d'une table gardée pour un compte : toutes ses lignes, en une empreinte.
async fn image(pool: &PgPool, compte: &str, table: &str) -> String {
    lire_table(pool, compte, &format!("SELECT coalesce(md5(string_agg(t::text, '|' ORDER BY t::text)), 'vide') FROM {table} t WHERE compte_id = $1::uuid")).await
}

async fn images(pool: &PgPool, compte: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for t in GARDEES.iter().filter(|t| **t != "echeance_conservation") {
        v.push((t.to_string(), image(pool, compte, t).await));
    }
    v
}

/// Un document émis **antidaté**, écrit directement (copie d'un document du compte) : sa date
/// d'émission, sa durée figée (rien : « non renseignée »), son fuseau, le document qu'il cite.
async fn document_date(pool: &PgPool, ctx: &Contexte, emis_le: &str, mois: Option<i32>, fuseau: Option<&str>, origine: Option<&str>) -> String {
    let id = nouvel_id();
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    sqlx::query(
        "INSERT INTO document_emis (id, compte_id, type_document, etat, emis_le, conservation_mois, fuseau, document_origine, base_des_fuseaux, profil_code, profil_revision, profil_empreinte, coeur_version, coeur_empreinte, monnaie, instantane, empreinte_contenu) \
         SELECT $2::uuid, $1::uuid, 'facture', 'emis', $3::date, $4, coalesce($5, fuseau), $6::uuid, base_des_fuseaux, profil_code, profil_revision, profil_empreinte, coeur_version, coeur_empreinte, monnaie, '{}', encode(sha256('{}'::bytea), 'hex') \
         FROM document_emis WHERE compte_id = $1::uuid ORDER BY id LIMIT 1",
    )
    .bind(&ctx.compte_id)
    .bind(&id)
    .bind(emis_le)
    .bind(mois)
    .bind(fuseau)
    .bind(origine)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    id
}

/// Un paiement écrit directement sur un document, à la date dite.
async fn payer(pool: &PgPool, ctx: &Contexte, document: &str, le: &str) {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    sqlx::query(
        "INSERT INTO paiement (id, compte_id, document_id, date_paiement, montant, monnaie, moyen, enregistre_le) \
         SELECT $3::uuid, $1::uuid, $2::uuid, $4::date, 1000, monnaie, 'especes', CURRENT_TIMESTAMP FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid",
    )
    .bind(&ctx.compte_id)
    .bind(document)
    .bind(nouvel_id())
    .bind(le)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
}

/// La ligne `compte` : état, adresse, adresse de contact, empreinte présente, date de fermeture posée.
async fn fiche(pool: &PgPool, compte: &str) -> Option<(String, Option<String>, Option<String>, bool, bool, i32)> {
    sqlx::query_as("SELECT etat, adresse, adresse_de_contact, empreinte_mot_de_passe IS NOT NULL, ferme_le IS NOT NULL, echecs FROM compte WHERE id = $1::uuid")
        .bind(compte)
        .fetch_optional(pool)
        .await
        .unwrap()
}

async fn adresse_de(pool: &PgPool, compte: &str) -> String {
    fiche(pool, compte).await.unwrap().1.unwrap()
}

/// Les échéances écrites pour un compte : document → (échéance, durée, départ, calculée le).
async fn echeances(pool: &PgPool, compte: &str) -> std::collections::HashMap<String, (NaiveDate, i32, NaiveDate, NaiveDate)> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('df.compte', $1, true)").bind(compte).execute(&mut *tx).await.unwrap();
    let l: Vec<(String, NaiveDate, i32, NaiveDate, NaiveDate)> =
        sqlx::query_as("SELECT document_id::text, echeance, duree_mois, depart, calculee_le FROM echeance_conservation WHERE compte_id = $1::uuid").bind(compte).fetch_all(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    l.into_iter().map(|(d, e, m, p, c)| (d, (e, m, p, c))).collect()
}

fn jour(t: &str) -> NaiveDate {
    NaiveDate::parse_from_str(t, "%Y-%m-%d").unwrap()
}

/// La durée de conservation du profil livré, aujourd'hui, en mois (lue du profil, jamais écrite ici).
fn duree_du_profil() -> i32 {
    i32::try_from(coeur::emission::conservation_mois(profil().0, date()).unwrap().expect("P11 renseignée au profil livré")).unwrap()
}

/// Une écriture directe refusée par la base ? (login du harnais, compte posé.)
async fn refusee(pool: &PgPool, compte: &str, sql: &str, id: &str) -> bool {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('df.compte', $1, true)").bind(compte).execute(&mut *tx).await.unwrap();
    let r = sqlx::query(sql).bind(compte).bind(id).execute(&mut *tx).await;
    tx.rollback().await.ok();
    r.is_err()
}

/// Un devis envoyé du compte, par le chemin du service (aides de `lien.rs`), et son lien d'acceptation.
async fn devis_envoye_avec_lien(pool: &PgPool, ctx: &Contexte, client: &str) -> String {
    let (p, regime) = profil();
    let regle = regle_pour(p, &regime, date()).unwrap();
    let traitement = if regle.impose.is_some() { None } else { regle.traitements.first().map(|t| t.id.clone()) };
    let ligne = LigneDevis::relue("Pose de carrelage".into(), QuantiteExacte::analyser("2.5").unwrap(), Some("m²".into()))
        .avec_prix(Some(MontantDeLigne::relu(150_000, regle.monnaie.code.clone())), None)
        .avec_traitement(traitement, None);
    let b = BrouillonDeDevis::relu(Some(client.into()), vec![ligne], Some(DateCalendaire::analyser("2099-12-31").unwrap()), None, None);
    let id = nouvel_id();
    let devis = DepotDevisSqlx::new(pool.clone());
    devis.inserer_si_absente(&ctx.compte_id, &id, &b).await.unwrap();
    let (envoi, logos, reglages) = (DepotEnvoiSqlx::new(pool.clone()), DepotLogosSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let (numerotations, entreprises, identifiants, clients) =
        (DepotNumerotationSqlx::new(pool.clone()), DepotEntreprisesSqlx::new(pool.clone()), DepotIdentifiantsSqlx::new(pool.clone()), DepotClientsSqlx::new(pool.clone()));
    EnvoyerDevis {
        devis: &devis,
        envoi: &envoi,
        horloge: &HorlogeDuFuseau::systeme(),
        catalogue: catalogue_livre(),
        coeur: &identite(),
        logos: &logos,
        reglages: &reglages,
        numerotations: &numerotations,
        entreprises: &entreprises,
        identifiants: &identifiants,
        clients: &clients,
    }
    .executer(ctx, &id, Some(1), &nouvel_id())
    .await
    .unwrap();
    match LiensDocumentSqlx::new(pool.clone()).tirer(&ctx.compte_id, &id, UsageDuLien::Acceptation, T0).await.unwrap() {
        domaine::lien::IssueLien::Tire(jeton) => jeton,
        domaine::lien::IssueLien::Absent => panic!("aucun lien d'acceptation tiré"),
    }
}

/// Un courriel du compte, en attente dans la file.
async fn courriel_en_attente(pool: &PgPool, ctx: &Contexte, adresse: &str) {
    use domaine::courriel::{message, BoiteEnvoi, SorteCourriel};
    let m = message(SorteCourriel::NouveauMotDePasse, Adresse::new(adresse).unwrap(), "https://service.invalid", &"a".repeat(64)).unwrap();
    adaptateurs::courriel::BoiteEnvoiSqlx::new(pool.clone()).deposer(&ctx.compte_id, &m).await.unwrap();
}

use adaptateurs::effacement::{effacer_dans, ouvrir, EffacementsSqlx, JAMAIS_EFFACEE};
use adaptateurs::proprietaire::{isolation, Isolation, ROLE_PROPRIETAIRE};
use application::effacement::EffacerAEcheance;
use domaine::effacement::{BilanCompte, EffacementsAEcheance, Interrupteur};
/// La date du jour **de la base**, en temps universel (celle que les déclencheurs comparent),
/// décalée d'un nombre de jours.
async fn jour_base(pool: &PgPool, jours: i32) -> NaiveDate {
    sqlx::query_scalar("SELECT (CURRENT_TIMESTAMP AT TIME ZONE 'UTC')::date + $1::int").bind(jours).fetch_one(pool).await.unwrap()
}

fn an(annee: i32, mois: u32, jour: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(annee, mois, jour).unwrap()
}

/// Une requête directe, **hors du service** : le login du harnais, le compte posé, et l'accès de
/// plateforme dit (rien : aucun). Validée si elle passe ; rend le nombre de lignes, ou le refus.
async fn directe(pool: &PgPool, compte: &str, plateforme: &str, sql: &str, valeurs: &[&str]) -> Result<u64, String> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('df.compte', $1, true), set_config('df.plateforme', $2, true)").bind(compte).bind(plateforme).execute(&mut *tx).await.unwrap();
    let mut q = sqlx::query(sql);
    for v in valeurs {
        q = q.bind(*v);
    }
    match q.execute(&mut *tx).await {
        Ok(r) => {
            tx.commit().await.unwrap();
            Ok(r.rows_affected())
        }
        Err(e) => {
            tx.rollback().await.ok();
            Err(e.to_string())
        }
    }
}

/// Un document émis **antidaté**, écrit directement, sans modèle : type, date d'émission, durée
/// figée (rien : « non renseignée »), document cité. Profil : le premier livré.
async fn document_ancien(pool: &PgPool, compte: &str, type_document: &str, emis_le: NaiveDate, mois: Option<i32>, cite: Option<&str>) -> String {
    let id = nouvel_id();
    let p = profil().0;
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('df.compte', $1, true)").bind(compte).execute(&mut *tx).await.unwrap();
    sqlx::query(
        "INSERT INTO document_emis (id, compte_id, type_document, etat, document_origine, emis_le, conservation_mois, fuseau, base_des_fuseaux, profil_code, profil_revision, profil_empreinte, coeur_version, coeur_empreinte, monnaie, instantane, empreinte_contenu) \
         VALUES ($1::uuid, $2::uuid, $3, 'emis', $4::uuid, $5, $6, 'UTC', 'essai', $7, $8, repeat('0', 64), 'essai', repeat('0', 64), 'XXX', '{}', encode(sha256('{}'::bytea), 'hex'))",
    )
    .bind(&id)
    .bind(compte)
    .bind(type_document)
    .bind(cite)
    .bind(emis_le)
    .bind(mois)
    .bind(p.code())
    .bind(i32::try_from(p.revision()).unwrap())
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    id
}

/// Un paiement écrit directement (au besoin, la contre-passation d'un autre) ; rend son identifiant.
async fn paiement_ancien(pool: &PgPool, compte: &str, document: &str, le: &str, contre_passe: Option<&str>) -> String {
    let id = nouvel_id();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('df.compte', $1, true)").bind(compte).execute(&mut *tx).await.unwrap();
    sqlx::query(
        "INSERT INTO paiement (id, compte_id, document_id, date_paiement, montant, monnaie, moyen, contre_passe, enregistre_le) \
         VALUES ($1::uuid, $2::uuid, $3::uuid, $4::date, 1000, 'XXX', 'especes', $5::uuid, CURRENT_TIMESTAMP)",
    )
    .bind(&id)
    .bind(compte)
    .bind(document)
    .bind(le)
    .bind(contre_passe)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    id
}

const DROIT: &str = "INSERT INTO droit_encaissement (compte_id, paiement_id, prelevement, libelle, montant, valeurs) VALUES ($1::uuid, $2::uuid, $3, 'Droit d''essai', 10, '{}')";
const CERTIFICATION: &str = "INSERT INTO certification (id, compte_id, document_id, demande, moment) VALUES (gen_random_uuid(), $1::uuid, $2::uuid, '{}', CURRENT_TIMESTAMP)";
const TRACE: &str = "INSERT INTO trace_remise (id, compte_id, document_id, voie, destinataire, remise_le) VALUES (gen_random_uuid(), $1::uuid, $2::uuid, 'lien', '', CURRENT_TIMESTAMP)";
const REPONSE: &str = "INSERT INTO reponse_devis (compte_id, document_id, reponse, notee_le, notee_par) VALUES ($1::uuid, $2::uuid, 'accepte', CURRENT_TIMESTAMP, 'professionnel')";
const IMAGE: &str = "INSERT INTO image_emise (compte_id, empreinte, type_image, octets) VALUES ($1::uuid, repeat($2, 64), 'png', '\\x00'::bytea)";
const IMPRIME: &str = "INSERT INTO image_document (compte_id, document_id, empreinte) VALUES ($1::uuid, $2::uuid, repeat($3, 64))";
/// Une échéance écrite directement (la base la vérifie comme celles de la fermeture).
const ECHEANCE: &str = "INSERT INTO echeance_conservation (id, compte_id, document_id, echeance, duree_mois, depart, profil_code, profil_revision, calculee_le) \
     SELECT gen_random_uuid(), $1::uuid, $2::uuid, $3::date, $4::int, $5::date, profil_code, profil_revision, CURRENT_DATE FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid";

async fn echeance_directe(pool: &PgPool, compte: &str, document: &str, echeance: NaiveDate, duree: i32, depart: NaiveDate) -> Result<u64, String> {
    directe(pool, compte, "", ECHEANCE, &[compte, document, &echeance.to_string(), &duree.to_string(), &depart.to_string()]).await
}

/// Le journal des effacements d'un compte, lu par l'accès de plateforme de la tâche (lui seul le
/// lit) : document → (type, échéance, effacé le).
async fn journal(pool: &PgPool, compte: &str) -> std::collections::HashMap<String, (String, NaiveDate, NaiveDate)> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('df.plateforme', 'effacement', true)").execute(&mut *tx).await.unwrap();
    let l: Vec<(String, String, NaiveDate, NaiveDate)> =
        sqlx::query_as("SELECT document::text, type_document::text, echeance, efface_le FROM journal_effacement WHERE compte = $1::uuid").bind(compte).fetch_all(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    l.into_iter().map(|(d, t, e, f)| (d, (t, e, f))).collect()
}

fn effacements(pool: &PgPool) -> EffacementsSqlx {
    EffacementsSqlx::new(pool.clone())
}

/// Un passage de la tâche sur un seul compte, par le port (une transaction).
async fn passer(pool: &PgPool, compte: &str) -> BilanCompte {
    effacements(pool).effacer_echus(compte, adaptateurs::temps::maintenant()).await.unwrap()
}

async fn documents_de(pool: &PgPool, compte: &str) -> Vec<String> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('df.compte', $1, true)").bind(compte).execute(&mut *tx).await.unwrap();
    let l: Vec<String> = sqlx::query_scalar("SELECT id::text FROM document_emis WHERE compte_id = $1::uuid ORDER BY 1").bind(compte).fetch_all(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    l
}

/// Un compte fermé qui garde un document du jour (non échu) : on y pose ensuite les cas d'essai.
async fn compte_ferme(pool: &PgPool) -> (String, String) {
    let (ctx, _) = compte(pool).await;
    let du_jour = document_ancien(pool, &ctx.compte_id, "facture", jour_base(pool, 0).await, Some(duree_du_profil()), None).await;
    assert!(fermer(pool, &ctx).await.unwrap().is_some());
    (ctx.compte_id, du_jour)
}

// @happy — compte fermé, échéances passées (données antidatées), tâche allumée : devis, facture,
// avoir, paiements (contre-passation et droits sur l'encaissement compris) et lignes rattachées
// effacés dans l'ordre ; une ligne de journal par document ; la ligne du compte avec le dernier.
/// Une transaction du login du harnais avec un accès de plateforme posé à la main (lecture d'essai).
async fn directe_plateforme(pool: &PgPool, plateforme: &str) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('df.plateforme', $1, true)").bind(plateforme).execute(&mut *tx).await.unwrap();
    tx
}
use adaptateurs::copie::DonneesCopieSqlx;
use adaptateurs::extraction::{empreinte, ExtractionsSqlx};
use application::copie::CopierDonnees;
use application::extraction::{ExtraireDocumentsConserves, ExtractionProduite, CODE_COMPTE_EFFACE, CODE_COMPTE_INCONNU, CODE_COMPTE_OUVERT, CODE_MOTIF};
use domaine::extraction::{CompteAExtraire, Extraction, Extractions, MOTIF_PAR_DEFAUT};

/// Le cas d'usage entier, sur la base : le programme de la copie de 1.5 et le vrai rendu.
async fn extraire(pool: &PgPool, compte: &str, motif: Option<&str>) -> Result<ExtractionProduite, ErreurApplication> {
    let (extractions, donnees, horloge) = (ExtractionsSqlx::new(pool.clone()), DonneesCopieSqlx { pool: pool.clone() }, HorlogeDuFuseau::systeme());
    ExtraireDocumentsConserves { extractions: &extractions, copie: CopierDonnees { donnees: &donnees, rendu: &RenduTypst, catalogue: catalogue_livre(), horloge: &horloge, clock: &adaptateurs::RealClock, octets_max: 5 * 1024 * 1024 } }
        .executer(compte, motif, None)
        .await
}

async fn tracer(pool: &PgPool, p: &ExtractionProduite, archive: &[u8]) -> String {
    let (extractions, donnees, horloge) = (ExtractionsSqlx::new(pool.clone()), DonneesCopieSqlx { pool: pool.clone() }, HorlogeDuFuseau::systeme());
    ExtraireDocumentsConserves { extractions: &extractions, copie: CopierDonnees { donnees: &donnees, rendu: &RenduTypst, catalogue: catalogue_livre(), horloge: &horloge, clock: &adaptateurs::RealClock, octets_max: 5 * 1024 * 1024 } }
        .tracer(p, archive, adaptateurs::temps::maintenant())
        .await
        .unwrap()
}

/// Les traces d'un compte, lues sous l'accès de la commande : (motif, date de la demande, empreinte
/// de l'adresse, documents, empreinte de l'archive), dans l'ordre d'écriture.
async fn traces(pool: &PgPool, compte: &str) -> Vec<(String, NaiveDate, Option<String>, i32, String)> {
    let mut tx = directe_plateforme(pool, "extraction").await;
    let l = sqlx::query_as("SELECT motif::text, demande_du, empreinte_adresse::text, documents, empreinte_archive::text FROM trace_extraction WHERE compte = $1::uuid ORDER BY extrait_le, id")
        .bind(compte)
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    l
}

fn code_du_refus(r: Result<ExtractionProduite, ErreurApplication>) -> &'static str {
    match r {
        Err(ErreurApplication::Refusee { code, .. }) => code,
        autre => panic!("refus attendu, reçu {:?}", autre.map(|p| p.compte)),
    }
}

/// Ce que la base garde des documents d'un compte : (identifiant, empreinte de contenu), triés.
async fn empreintes_des_documents(pool: &PgPool, compte: &str) -> Vec<(String, String)> {
    let mut tx = transaction_proprietaire(pool, compte).await.unwrap();
    let l = sqlx::query_as("SELECT id::text, empreinte_contenu::text FROM document_emis WHERE compte_id = $1::uuid ORDER BY 1").bind(compte).fetch_all(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    l
}

// @happy — un compte fermé qui garde une facture émise : l'extraction lit ce document (contenu figé,
// vrai fichier PDF), son échéance écrite, la date de fermeture et l'adresse de contact ; les
// sections effacées à la fermeture sont vides à la source ; la trace garde le motif, la date de la
use adaptateurs::archive;
use adaptateurs::export_comptable::{archive_de, montants_figes, DocumentsDeLaPeriodeSqlx};
use adaptateurs::paiements::DepotPaiementsSqlx;
use adaptateurs::RealClock;
use application::export_comptable::{ExportProduit, ExporterPeriode};
use application::paiements::NoterPaiement;
use coeur::paiement::moyens_de_paiement;
use domaine::copie::nom_sur;
use domaine::paiements::SaisiePaiement;

async fn exporter(pool: &PgPool, ctx: &Contexte, du: &str, au: &str) -> Result<ExportProduit, ErreurApplication> {
    let documents = DocumentsDeLaPeriodeSqlx { pool: pool.clone() };
    ExporterPeriode { documents: &documents, rendu: &RenduTypst, catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), clock: &RealClock, octets_max: 5 * 1024 * 1024 }.executer(ctx, du, au).await
}

/// Ce que la base garde d'un document émis : (date d'émission, référence, instantané).
async fn garde(pool: &PgPool, ctx: &Contexte, document: &str) -> (String, Option<String>, String) {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let (emis_le, serie, rang, instantane): (String, Option<String>, Option<i64>, String) =
        sqlx::query_as("SELECT emis_le::text, serie, rang, instantane FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid").bind(&ctx.compte_id).bind(document).fetch_one(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    let reference = match (serie, rang) {
        (Some(s), Some(r)) => Some(adaptateurs::envoi::reference(&s, u64::try_from(r).unwrap())),
        _ => None,
    };
    (emis_le, reference, instantane)
}

/// Note un paiement de `somme` (en unités de la monnaie) sur la facture, par le premier moyen du profil.
async fn payer_somme(pool: &PgPool, ctx: &Contexte, f: &str, somme: &str) {
    let (p, _) = profil();
    let moyen = moyens_de_paiement(p, date()).remove(0).cle;
    let depot = DepotPaiementsSqlx::new(pool.clone());
    NoterPaiement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot }
        .executer(ctx, f, &SaisiePaiement { date: date().to_string(), somme: somme.into(), moyen, note: None }, &nouvel_id())
        .await
        .unwrap();
}

/// La ligne d'un type et d'une référence : sans préfixe réglé, une facture et un avoir portent le
/// même rang, donc la même référence ; c'est le type qui les distingue (comme dans le nom du fichier).
fn valeur<'a>(e: &'a ExportProduit, type_document: &str, reference: Option<&str>) -> &'a domaine::export_comptable::LigneExport {
    e.lignes.iter().find(|l| l.type_document == type_document && l.reference.as_deref() == reference).unwrap_or_else(|| panic!("ligne {type_document} {reference:?} absente"))
}



// ------------------------------------------------------------------ story 6.9 — la facture d'acompte
use adaptateurs::factures::acompte::DepotAcomptesSqlx;
use adaptateurs::factures::DepotConversionsSqlx;
use application::acompte::{acompte_offert, reprise_dite, DemanderAcompte, LireLiens, ReglesDuProfil, CODE_ACOMPTE_NON_OFFERT};
use domaine::acompte::{DemandeAcompte, FacturesAcompte, TYPE_ACOMPTE, TYPE_FACTURE};
use domaine::devis::LecturesDevis;
use domaine::envoi::EtatDuDevis;
use domaine::factures::{Conversion, ConversionsDevis};

fn acomptes(pool: &PgPool) -> DepotAcomptesSqlx {
    DepotAcomptesSqlx::new(pool.clone())
}

/// Une ligne chiffrée du profil livré (le prix, en unités mineures).
fn ligne_de(prix: i64) -> LigneDevis {
    let (p, regime) = profil();
    let regle = regle_pour(p, &regime, date()).unwrap();
    let traitement = if regle.impose.is_some() { None } else { regle.traitements.first().map(|t| t.id.clone()) };
    LigneDevis::relue("Pose de carrelage".into(), QuantiteExacte::analyser("1").unwrap(), Some("forfait".into())).avec_prix(Some(MontantDeLigne::relu(prix, regle.monnaie.code.clone())), None).avec_traitement(traitement, None)
}

/// Un devis du compte en brouillon (une ligne à 150 000, des notes) ; rend son identifiant.
async fn devis_brouillon(pool: &PgPool, ctx: &Contexte, client: &str) -> String {
    let b = BrouillonDeDevis::relu(Some(client.into()), vec![ligne_de(150_000)], Some(DateCalendaire::analyser("2099-12-31").unwrap()), Some("Accès par la cour".into()), Some("Solde à la livraison".into()));
    let id = nouvel_id();
    DepotDevisSqlx::new(pool.clone()).inserer_si_absente(&ctx.compte_id, &id, &b).await.unwrap();
    id
}

async fn envoyer_devis(pool: &PgPool, ctx: &Contexte, id: &str) {
    let devis = DepotDevisSqlx::new(pool.clone());
    let (envoi, logos, reglages) = (DepotEnvoiSqlx::new(pool.clone()), DepotLogosSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let (numerotations, entreprises, identifiants, clients) =
        (DepotNumerotationSqlx::new(pool.clone()), DepotEntreprisesSqlx::new(pool.clone()), DepotIdentifiantsSqlx::new(pool.clone()), DepotClientsSqlx::new(pool.clone()));
    EnvoyerDevis { devis: &devis, envoi: &envoi, horloge: &HorlogeDuFuseau::systeme(), catalogue: catalogue_livre(), coeur: &identite(), logos: &logos, reglages: &reglages, numerotations: &numerotations, entreprises: &entreprises, identifiants: &identifiants, clients: &clients }
        .executer(ctx, id, Some(1), &nouvel_id())
        .await
        .unwrap();
}

/// Un devis du compte, accepté par le vrai chemin (envoi puis réponse) ; version 3.
async fn devis_accepte(pool: &PgPool, ctx: &Contexte, client: &str) -> String {
    let id = devis_brouillon(pool, ctx, client).await;
    envoyer_devis(pool, ctx, &id).await;
    let (devis, etats, suivi) = (DepotDevisSqlx::new(pool.clone()), DepotEnvoiSqlx::new(pool.clone()), adaptateurs::reponse::DepotSuiviSqlx::new(pool.clone()));
    application::reponse::NoterReponse { devis: &devis, etats: &etats, suivi: &suivi, aujourd_hui: date() }.executer(ctx, &id, Some(2), "accepte").await.unwrap();
    id
}

async fn etat_du_devis(pool: &PgPool, ctx: &Contexte, id: &str) -> (EtatDuDevis, u64) {
    use domaine::envoi::EnvoiDevis;
    let e = DepotEnvoiSqlx::new(pool.clone()).etat(&ctx.compte_id, id).await.unwrap().unwrap();
    (e.etat, e.version.valeur())
}

/// Le type que la base garde pour une facture.
async fn type_de(pool: &PgPool, ctx: &Contexte, f: &str) -> TypeDocument {
    DepotFacturesSqlx::new(pool.clone()).etat(&ctx.compte_id, f).await.unwrap().unwrap().type_document
}

/// Écrit une ligne à `prix` dans le brouillon de facture `f` (version 1 attendue), comme l'écran.
async fn chiffrer(pool: &PgPool, ctx: &Contexte, f: &str, client: &str, prix: i64) {
    let b = BrouillonDeDevis::relu(Some(client.into()), vec![ligne_de(prix)], Some(DateCalendaire::analyser("2099-12-31").unwrap()), None, None);
    let r = DepotDevisSqlx::factures(pool.clone()).remplacer_si_version(&ctx.compte_id, f, domaine::version::Version::depuis(1).unwrap(), &b).await.unwrap();
    assert!(matches!(r, domaine::ecriture::Remplacement::Remplacee(_)), "le brouillon d'acompte s'écrit comme une facture");
}

/// Montre l'avertissement du type que la base garde (comme la route), puis émet la facture `f`.
async fn emettre_selon_son_type(pool: &PgPool, ctx: &Contexte, f: &str, depuis: u64) -> Result<DocumentEmis, ErreurEnvoi> {
    let t = type_de(pool, ctx, f).await;
    let (reglages, avertissements) = (DepotReglagesSqlx::new(pool.clone()), DepotAvertissementsSqlx::new(pool.clone()));
    PresenterAvertissement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), reglages: &reglages, avertissements: &avertissements }.executer(ctx, f, t).await.unwrap();
    emettre(pool, ctx, f, depuis).await
}

/// Une facture d'acompte émise (du devis `devis`, ou sans devis) : son identifiant.
async fn acompte_emis(pool: &PgPool, ctx: &Contexte, client: &str, devis: Option<&str>, prix: i64) -> String {
    let f = nouvel_id();
    assert_eq!(acomptes(pool).creer(&ctx.compte_id, &f, devis).await.unwrap(), DemandeAcompte::Creee);
    chiffrer(pool, ctx, &f, client, prix).await;
    emettre_selon_son_type(pool, ctx, &f, 2).await.unwrap();
    f
}

async fn liens_lus(pool: &PgPool, ctx: &Contexte, f: &str) -> application::acompte::LiensLus {
    let (a, reglages, horloge) = (acomptes(pool), DepotReglagesSqlx::new(pool.clone()), HorlogeDuFuseau::systeme());
    LireLiens { acomptes: &a, regles: &ReglesDuProfil { catalogue: catalogue_livre(), horloge: &horloge, reglages: &reglages } }.executer(ctx, f).await.unwrap()
}

async fn demander(pool: &PgPool, ctx: &Contexte, f: &str, devis: Option<&str>) -> Result<String, ErreurApplication> {
    let (a, reglages, horloge) = (acomptes(pool), DepotReglagesSqlx::new(pool.clone()), HorlogeDuFuseau::systeme());
    DemanderAcompte { acomptes: &a, regles: &ReglesDuProfil { catalogue: catalogue_livre(), horloge: &horloge, reglages: &reglages } }.executer(ctx, f, devis).await
}

const FACTURES_DU_COMPTE: &str = "SELECT count(*) FROM brouillon_facture WHERE compte_id = $1::uuid";

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — depuis un devis accepté : le brouillon d'acompte naît avec le client, les notes et les
// conditions du devis, sans ligne, sa trace gardée, le devis inchangé ; chiffré puis émis, c'est un
// document « facture_acompte » avec sa référence, sans rien de la mention non renseignée du profil ;
// il se paie, s'exporte sous son type, et la facture finale du même devis, née entière (rien n'est
// déduit), est prévenue et le cite
async fn acompte_depuis_un_devis_emis_et_finale_prevenue() {
    let pool = pool().await;
    let (p, _) = profil();
    assert!(acompte_offert(p, date()), "le profil livré doit offrir la facture d'acompte, sinon cet essai ne prouve rien");
    let (ctx, client) = compte(&pool).await;
    let devis = devis_accepte(&pool, &ctx, &client).await;
    let a1 = nouvel_id();
    assert_eq!(demander(&pool, &ctx, &a1, Some(&devis)).await.unwrap(), a1);
    assert_eq!(demander(&pool, &ctx, &a1, Some(&devis)).await.unwrap(), a1, "rejouée : rien de plus");
    assert_eq!(compter(&pool, &ctx, FACTURES_DU_COMPTE).await, 1);
    let b = DepotDevisSqlx::factures(pool.clone()).lire(&ctx.compte_id, &a1).await.unwrap().unwrap();
    let donnee = &b.brouillon.donnee;
    assert_eq!((donnee.client(), donnee.lignes().len(), donnee.notes(), donnee.conditions()), (Some(client.as_str()), 0, Some("Accès par la cour"), Some("Solde à la livraison")), "aucune ligne : aucun montant calculé");
    assert_eq!(etat_du_devis(&pool, &ctx, &devis).await, (EtatDuDevis::Accepte, 3), "le devis ne change pas");
    assert_eq!(type_de(&pool, &ctx, &a1).await, TypeDocument::FactureAcompte);
    let l = liens_lus(&pool, &ctx, &a1).await;
    assert_eq!((l.liens.type_document.as_str(), l.liens.devis.as_deref(), l.liens.acomptes.len(), l.liens.finale.is_none(), l.avertissement.is_none()), (TYPE_ACOMPTE, Some(devis.as_str()), 0, true, true));

    // Chiffré par le professionnel (60 000 sur 150 000), puis émis : le type est celui de la base.
    chiffrer(&pool, &ctx, &a1, &client, 60_000).await;
    assert_eq!(type_de(&pool, &ctx, &a1).await, TypeDocument::FactureAcompte, "l'écriture du brouillon ne touche pas au type");
    let emis = emettre_selon_son_type(&pool, &ctx, &a1, 2).await.unwrap();
    assert_eq!(emis.type_document(), TypeDocument::FactureAcompte);
    let document = etat(&pool, &ctx, &a1).await.2.unwrap();
    let (jour, reference, instantane) = garde(&pool, &ctx, &document).await;
    assert!(reference.is_some(), "une référence dans la suite de son type");
    let garde_type: String = lire_table(&pool, &ctx.compte_id, &format!("SELECT type_document::text FROM document_emis WHERE compte_id = $1::uuid AND id = '{document}'::uuid")).await;
    assert_eq!(garde_type, TYPE_ACOMPTE);
    // La mention propre à l'acompte n'est pas renseignée au profil : rien d'elle n'est figé ni imprimé.
    assert!(!reprise_dite(p, date()), "si le profil renseigne un jour cette mention, relire cet essai et la story");
    assert!(!instantane.contains("mentions facture_acompte") && !instantane.contains("mentions propres") && !instantane.contains("déduction des acomptes"), "une valeur non renseignée n'atteint pas le document");

    // Il s'encaisse et s'exporte sous son type, avec son fichier.
    payer_somme(&pool, &ctx, &a1, "100").await;
    let e = exporter(&pool, &ctx, &jour, &jour).await.unwrap();
    let ligne = valeur(&e, TYPE_ACOMPTE, reference.as_deref());
    assert_eq!(ligne.etat_paiement.as_deref(), Some("payee_en_partie"));
    assert!(ligne.fichier.as_deref().is_some_and(|c| c.contains("facture-acompte") && nom_sur(c)), "{:?} {:?}", ligne.fichier, ligne.motif_absence_fichier);
    assert!(e.fichiers.iter().all(|f| f.octets.starts_with(b"%PDF-")));
    let tableau = String::from_utf8(archive::relire(&archive_de(&e).unwrap()).unwrap().entree("documents.csv").unwrap().octets.clone()).unwrap();
    assert!(tableau.contains("facture-acompte") || tableau.contains(TYPE_ACOMPTE), "{tableau}");

    // La facture finale : la transformation du devis reste possible, entière ; elle est prévenue.
    let finale = nouvel_id();
    assert_eq!(DepotConversionsSqlx::new(pool.clone()).convertir(&ctx.compte_id, &devis, &finale).await.unwrap(), Conversion::Convertie);
    assert_eq!(type_de(&pool, &ctx, &finale).await, TypeDocument::Facture);
    let bf = DepotDevisSqlx::factures(pool.clone()).lire(&ctx.compte_id, &finale).await.unwrap().unwrap();
    assert_eq!(bf.brouillon.donnee.lignes().len(), 1);
    assert_eq!(bf.brouillon.donnee.lignes()[0].prix().map(|m| m.unites()), Some(150_000), "le prix du devis, entier : rien n'est déduit");
    let l = liens_lus(&pool, &ctx, &finale).await;
    assert_eq!((l.liens.type_document.as_str(), l.liens.devis.as_deref()), (TYPE_FACTURE, Some(devis.as_str())));
    assert_eq!(l.liens.acomptes.iter().map(|a| (a.facture_id.as_str(), a.etat, a.reference.clone())).collect::<Vec<_>>(), vec![(a1.as_str(), EtatDeLaFacture::Emise, reference.clone())]);
    let t = l.avertissement.expect("une facture finale après un acompte émis est prévenue");
    assert!(t.contains(reference.as_deref().unwrap()) && t.contains("Rien n'est déduit par calcul") && t.contains("n'est pas renseignée"), "{t}");
    let l = liens_lus(&pool, &ctx, &a1).await;
    assert_eq!((l.liens.finale.map(|f| f.facture_id), l.avertissement), (Some(finale.clone()), None), "l'acompte cite la facture finale de son devis");
    // Rejouée, la transformation rend la facture finale, jamais l'acompte.
    assert_eq!(DepotConversionsSqlx::new(pool.clone()).convertir(&ctx.compte_id, &devis, &nouvel_id()).await.unwrap(), Conversion::DejaConvertie(finale));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — devis en brouillon, envoyé, déjà transformé : refusés, nommés ; devis absent :
// absent ; pays non choisi (le type n'est offert par aucun profil) : refus nommé dès la création ;
// rien n'est écrit dans aucun cas ; un brouillon d'acompte sans ligne ne s'émet pas
async fn devis_non_accepte_absent_et_type_non_offert() {
    let pool = pool().await;
    let (ctx, client) = compte(&pool).await;
    let brouillon_de_devis = devis_brouillon(&pool, &ctx, &client).await;
    assert_eq!(acomptes(&pool).creer(&ctx.compte_id, &nouvel_id(), Some(&brouillon_de_devis)).await.unwrap(), DemandeAcompte::Refusee(EtatDuDevis::Brouillon));
    let envoye = devis_brouillon(&pool, &ctx, &client).await;
    envoyer_devis(&pool, &ctx, &envoye).await;
    assert_eq!(acomptes(&pool).creer(&ctx.compte_id, &nouvel_id(), Some(&envoye)).await.unwrap(), DemandeAcompte::Refusee(EtatDuDevis::Envoye));
    assert_eq!(acomptes(&pool).creer(&ctx.compte_id, &nouvel_id(), Some(&nouvel_id())).await.unwrap(), DemandeAcompte::Absent);
    assert_eq!(acomptes(&pool).creer(&ctx.compte_id, &nouvel_id(), Some("pas-un-uuid")).await.unwrap(), DemandeAcompte::Absent);
    match demander(&pool, &ctx, &nouvel_id(), Some(&envoye)).await {
        Err(ErreurApplication::Refusee { code, message }) => assert_eq!((code, message.as_str()), (application::acompte::CODE_ACOMPTE_REFUSE, domaine::acompte::MESSAGE_ACOMPTE_NON_ACCEPTE)),
        autre => panic!("{autre:?}"),
    }
    assert_eq!(compter(&pool, &ctx, FACTURES_DU_COMPTE).await, 0, "aucun refus n'écrit");
    // Déjà transformé.
    let converti = devis_accepte(&pool, &ctx, &client).await;
    assert_eq!(DepotConversionsSqlx::new(pool.clone()).convertir(&ctx.compte_id, &converti, &nouvel_id()).await.unwrap(), Conversion::Convertie);
    assert_eq!(acomptes(&pool).creer(&ctx.compte_id, &nouvel_id(), Some(&converti)).await.unwrap(), DemandeAcompte::Refusee(EtatDuDevis::Converti));
    assert_eq!(compter(&pool, &ctx, FACTURES_DU_COMPTE).await, 1, "la seule facture finale");

    // Un compte qui n'a pas choisi son pays : aucun profil n'offre le type, rien n'est écrit.
    let adresse = Adresse::new(&format!("acompte-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&adresse, "$argon2id$essai", 1_800_000_000).await.unwrap();
    let sans_pays = Contexte { compte_id: id, session_id: nouvel_id() };
    match demander(&pool, &sans_pays, &nouvel_id(), None).await {
        Err(ErreurApplication::Refusee { code, .. }) => assert_eq!(code, CODE_ACOMPTE_NON_OFFERT),
        autre => panic!("{autre:?}"),
    }
    assert_eq!(compter(&pool, &sans_pays, FACTURES_DU_COMPTE).await, 0);

    // Un brouillon d'acompte sans ligne ne s'émet pas : incomplet, comme une facture.
    let vide = nouvel_id();
    assert_eq!(demander(&pool, &ctx, &vide, None).await.unwrap(), vide);
    assert!(matches!(emettre_selon_son_type(&pool, &ctx, &vide, 1).await, Err(ErreurEnvoi::Incomplet(_))));
    assert_eq!(etat(&pool, &ctx, &vide).await.0, EtatDeLaFacture::Brouillon);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — sans devis ; identifiant déjà pris (par une facture, par un acompte d'un autre devis) ;
// plusieurs acomptes sur le même devis, dans l'ordre ; un acompte en brouillon ne déclenche pas
// l'avertissement de la facture finale ; acompte et transformation du même devis au même instant :
// jamais d'erreur, une seule facture finale ; l'acompte émis se corrige par un avoir et se consulte
// par lien comme une facture
async fn sans_devis_identifiants_plusieurs_acomptes_concurrence_et_avoir() {
    let pool = pool().await;
    let (ctx, client) = compte(&pool).await;
    let seul = nouvel_id();
    assert_eq!(acomptes(&pool).creer(&ctx.compte_id, &seul, None).await.unwrap(), DemandeAcompte::Creee);
    assert_eq!(acomptes(&pool).creer(&ctx.compte_id, &seul, None).await.unwrap(), DemandeAcompte::DejaCreee);
    let l = liens_lus(&pool, &ctx, &seul).await;
    assert_eq!((l.liens.type_document.as_str(), l.liens.devis, l.liens.acomptes.len(), l.avertissement), (TYPE_ACOMPTE, None, 0, None));
    let devis = devis_accepte(&pool, &ctx, &client).await;
    assert_eq!(acomptes(&pool).creer(&ctx.compte_id, &seul, Some(&devis)).await.unwrap(), DemandeAcompte::IdentifiantPris, "même identifiant, autre devis");
    let facture = brouillon(&pool, &ctx, Some(&client)).await;
    assert_eq!(acomptes(&pool).creer(&ctx.compte_id, &facture, None).await.unwrap(), DemandeAcompte::IdentifiantPris, "une facture n'est pas un acompte rejoué");
    assert_eq!(type_de(&pool, &ctx, &facture).await, TypeDocument::Facture);

    // Deux acomptes sur le même devis : le premier émis, le second en brouillon.
    let a1 = acompte_emis(&pool, &ctx, &client, Some(&devis), 30_000).await;
    let a2 = nouvel_id();
    assert_eq!(acomptes(&pool).creer(&ctx.compte_id, &a2, Some(&devis)).await.unwrap(), DemandeAcompte::Creee);
    let l = liens_lus(&pool, &ctx, &a2).await;
    assert_eq!(l.liens.acomptes.iter().map(|a| (a.facture_id.as_str(), a.etat)).collect::<Vec<_>>(), vec![(a1.as_str(), EtatDeLaFacture::Emise)]);
    let types = acomptes(&pool).types(&ctx.compte_id).await.unwrap();
    assert_eq!(types.iter().filter(|(_, t)| t == TYPE_ACOMPTE).count(), 3);
    assert!(types.contains(&(facture.clone(), TYPE_FACTURE.to_string())));
    // La copie de ses données (1.5) dit le vrai type de chaque brouillon, sa trace du devis, et
    // porte l'acompte émis sous son type.
    {
        use domaine::copie::DonneesCopie;
        let copie = DonneesCopieSqlx { pool: pool.clone() }.lire(&ctx.compte_id).await.unwrap();
        let de = |id: &str| copie.brouillons.iter().find(|b| b.id == id).map(|b| (b.type_document.clone(), b.devis_origine.clone()));
        assert_eq!(de(&a2), Some((TYPE_ACOMPTE.to_string(), Some(devis.clone()))));
        assert_eq!(de(&seul), Some((TYPE_ACOMPTE.to_string(), None)));
        assert_eq!(de(&facture), Some((TYPE_FACTURE.to_string(), None)));
        let document_a1 = etat(&pool, &ctx, &a1).await.2.unwrap();
        assert_eq!(copie.documents_emis.iter().find(|d| d.id == document_a1).map(|d| d.type_document.as_str()), Some(TYPE_ACOMPTE));
    }

    // Un devis dont le seul acompte est en brouillon : la facture finale n'est pas prévenue.
    let d2 = devis_accepte(&pool, &ctx, &client).await;
    let b2 = nouvel_id();
    assert_eq!(acomptes(&pool).creer(&ctx.compte_id, &b2, Some(&d2)).await.unwrap(), DemandeAcompte::Creee);
    let f2 = nouvel_id();
    assert_eq!(DepotConversionsSqlx::new(pool.clone()).convertir(&ctx.compte_id, &d2, &f2).await.unwrap(), Conversion::Convertie);
    let l = liens_lus(&pool, &ctx, &f2).await;
    assert_eq!((l.liens.acomptes.len(), l.avertissement), (1, None), "un brouillon d'acompte ne demande encore rien");

    // Au même instant : un acompte et deux transformations du même devis.
    let d3 = devis_accepte(&pool, &ctx, &client).await;
    let (ia, i1, i2) = (nouvel_id(), nouvel_id(), nouvel_id());
    let (da, dc) = (acomptes(&pool), DepotConversionsSqlx::new(pool.clone()));
    let (ra, r1, r2) = tokio::join!(da.creer(&ctx.compte_id, &ia, Some(&d3)), dc.convertir(&ctx.compte_id, &d3, &i1), dc.convertir(&ctx.compte_id, &d3, &i2));
    let (ra, r1, r2) = (ra.unwrap(), r1.unwrap(), r2.unwrap());
    assert!(matches!(ra, DemandeAcompte::Creee | DemandeAcompte::Refusee(EtatDuDevis::Converti)), "{ra:?}");
    assert_eq!([&r1, &r2].iter().filter(|r| ***r == Conversion::Convertie).count(), 1, "{r1:?} {r2:?}");
    let finales: i64 = lire_table(&pool, &ctx.compte_id, &format!("SELECT count(*)::text FROM brouillon_facture WHERE compte_id = $1::uuid AND devis_origine = '{d3}'::uuid AND type_document = 'facture'")).await.parse().unwrap();
    assert_eq!(finales, 1, "une seule facture finale par devis");

    // L'acompte émis se corrige par un avoir qui le cite, et se consulte par lien, comme une facture.
    let document = etat(&pool, &ctx, &a1).await.2.unwrap();
    let AvoirEmis::Emis(avoir) = crediter(&pool, &ctx, &a1, &nouvel_id(), &lignes("1")).await.unwrap() else { panic!("avoir émis") };
    assert_eq!(origine(&pool, &ctx, avoir.id().as_str()).await.as_deref(), Some(document.as_str()));
    let jeton = obtenir(&pool, &ctx, &a1, None).await.unwrap();
    assert!(fichier_par_lien(&pool, &jeton, T0 + 1).await.unwrap().starts_with(b"%PDF-"));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — un autre compte ne voit ni le devis, ni l'acompte, ni son type ; la base refuse de
// changer le type ou la trace du devis d'une facture (brouillon comme émise), un type inconnu, et
// une seconde facture finale pour un devis ; fermeture : les brouillons d'acompte s'effacent avec les
// factures, l'acompte émis et l'avoir qui le cite sont conservés, extraits, puis effaçables à
// l'échéance dans l'ordre (le citant avant le cité)
async fn cloisonnement_type_fige_fermeture_extraction_et_effacement() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let (b, _) = compte(&pool).await;
    let devis = devis_accepte(&pool, &a, &client).await;
    let emis = acompte_emis(&pool, &a, &client, Some(&devis), 30_000).await;
    let en_brouillon = nouvel_id();
    assert_eq!(acomptes(&pool).creer(&a.compte_id, &en_brouillon, Some(&devis)).await.unwrap(), DemandeAcompte::Creee);
    // L'autre compte.
    assert_eq!(acomptes(&pool).creer(&b.compte_id, &nouvel_id(), Some(&devis)).await.unwrap(), DemandeAcompte::Absent, "le devis d'un autre compte est un devis absent");
    assert_eq!(acomptes(&pool).liens(&b.compte_id, &emis).await.unwrap(), None);
    assert!(acomptes(&pool).types(&b.compte_id).await.unwrap().is_empty());
    assert_eq!(compter(&pool, &b, FACTURES_DU_COMPTE).await, 0);
    assert!(matches!(demander(&pool, &b, &nouvel_id(), Some(&devis)).await, Err(ErreurApplication::Introuvable)));
    // Le même identifiant de facture, pris par l'autre compte : sa propre facture, sans effet sur la première.
    assert_eq!(acomptes(&pool).creer(&b.compte_id, &en_brouillon, None).await.unwrap(), DemandeAcompte::Creee);
    assert_eq!(acomptes(&pool).liens(&a.compte_id, &en_brouillon).await.unwrap().unwrap().devis.as_deref(), Some(devis.as_str()));

    // Ce que la base refuse, hors du service.
    for (f, quoi) in [(&en_brouillon, "brouillon"), (&emis, "émise")] {
        let e = ecrire(&pool, &a, "UPDATE brouillon_facture SET type_document = 'facture' WHERE compte_id = $1::uuid AND id = $2::uuid", f).await.unwrap_err().to_string();
        assert!(e.contains("figé"), "{quoi} : {e}");
        let e = ecrire(&pool, &a, "UPDATE brouillon_facture SET devis_origine = NULL WHERE compte_id = $1::uuid AND id = $2::uuid", f).await.unwrap_err().to_string();
        assert!(e.contains("figé"), "{quoi} : {e}");
    }
    let e = ecrire(&pool, &a, "INSERT INTO brouillon_facture (id, compte_id, etat, type_document, version, cree_le, modifie_le) VALUES ($2::uuid, $1::uuid, 'brouillon', 'avoir', 1, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)", &nouvel_id()).await.unwrap_err().to_string();
    assert!(e.contains("brouillon_facture_type_check"), "{e}");
    let finale = nouvel_id();
    assert_eq!(DepotConversionsSqlx::new(pool.clone()).convertir(&a.compte_id, &devis, &finale).await.unwrap(), Conversion::Convertie);
    let e = ecrire(&pool, &a, &format!("INSERT INTO brouillon_facture (id, compte_id, etat, devis_origine, version, cree_le, modifie_le) VALUES ($2::uuid, $1::uuid, 'brouillon', '{devis}'::uuid, 1, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"), &nouvel_id())
        .await
        .unwrap_err()
        .to_string();
    assert!(e.contains("brouillon_facture_devis_unique"), "{e}");

    // Fermeture : tout brouillon_facture s'efface (acomptes compris), les documents émis restent.
    let document = etat(&pool, &a, &emis).await.2.unwrap();
    let AvoirEmis::Emis(avoir) = crediter(&pool, &a, &emis, &nouvel_id(), &lignes("1")).await.unwrap() else { panic!("avoir émis") };
    let avoir = avoir.id().as_str().to_string();
    let c = a.compte_id.clone();
    assert!(fermer(&pool, &a).await.unwrap().is_some());
    assert_eq!(lignes_de(&pool, &c, "brouillon_facture").await, 0);
    assert_eq!(lignes_de(&pool, &c, "ligne_brouillon_facture").await, 0);
    let gardes = documents_de(&pool, &c).await;
    assert!(gardes.contains(&document) && gardes.contains(&avoir), "l'acompte émis et son avoir sont conservés");
    // Extraction (8.2) : l'acompte et l'avoir y sont, sous leur type, avec leur fichier.
    let p = extraire(&pool, &c, None).await.unwrap();
    let extraits: Vec<(&str, &str)> = p.copie.donnees.documents_emis.iter().map(|d| (d.id.as_str(), d.type_document.as_str())).collect();
    assert!(extraits.contains(&(document.as_str(), TYPE_ACOMPTE)) && extraits.contains(&(avoir.as_str(), "avoir")), "{extraits:?}");
    assert!(p.copie.fichiers.iter().all(|f| f.octets.as_ref().is_some_and(|o| o.starts_with(b"%PDF-"))), "chaque document conservé a son fichier");
    // Effacement (1.7) avant l'échéance : rien ne part, et l'acompte cité par son avoir ne se
    // supprime pas avant lui (l'ordre « citants avant cités » est tenu par la base).
    assert_eq!(passer(&pool, &c).await, BilanCompte::default(), "rien n'est échu");
    assert_eq!(documents_de(&pool, &c).await, gardes);
}
