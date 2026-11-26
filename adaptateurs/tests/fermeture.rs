//! Story 1.6 — fermer son compte, sur PostgreSQL réel — `#[ignore]` : joué par le gate `integration`,
//! **dans les deux modes d'isolation**, login sans privilège. Un compte fourni par le chemin du service
//! entier (aides reprises de `consultation.rs`), puis sa fermeture : ce qui s'efface, ce qui se garde,
//! les échéances, et ce que la base refuse ensuite.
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

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — un compte fourni (entreprise, client, facture émise et payée, avoir, brouillon, liens,
// deux sessions) : fermé en une fois ; ce qui s'efface est effacé, les documents émis et leurs lignes
// rattachées sont inchangés, chacun a son échéance ; plus rien n'ouvre le compte ni ses liens
async fn fermeture_d_un_compte_fourni() {
    let pool = pool().await;
    let (ctx, client) = compte(&pool).await;
    let adresse = adresse_de(&pool, &ctx.compte_id).await;
    let f = facture_emise(&pool, &ctx, &client).await;
    let facture = etat(&pool, &ctx, &f).await.2.unwrap();
    let avoir = nouvel_id();
    crediter(&pool, &ctx, &f, &avoir, &lignes("1")).await.unwrap();
    brouillon(&pool, &ctx, Some(&client)).await;
    payer(&pool, &ctx, &facture, "2020-01-01").await;
    let jeton = obtenir(&pool, &ctx, &f, None).await.unwrap();
    // Un devis envoyé, son lien d'acceptation remis au client ; un message qui attend dans la file.
    let jeton_devis = devis_envoye_avec_lien(&pool, &ctx, &client).await;
    courriel_en_attente(&pool, &ctx, &adresse).await;
    // Un client archivé (3.7) et une prestation (4.13), écrits directement dans la transaction du propriétaire.
    let archive = nouvel_id();
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }
        .executer(&ctx, &archive, &SaisieClient { nom: "Client archivé".into(), type_client: Some(TypeDeClient::Entreprise), ..Default::default() })
        .await
        .unwrap();
    assert_eq!(ecrire(&pool, &ctx, "UPDATE client SET archive_le = CURRENT_TIMESTAMP WHERE compte_id = $1::uuid AND id = $2::uuid", &archive).await.unwrap(), 1);
    assert_eq!(
        ecrire(&pool, &ctx, "INSERT INTO prestation (id, compte_id, designation, designation_cle, version, cree_le, modifie_le) VALUES ($2::uuid, $1::uuid, 'Pose', 'pose', 1, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)", &nouvel_id()).await.unwrap(),
        1
    );
    assert_eq!(compter(&pool, &ctx, "SELECT count(*) FROM client WHERE compte_id = $1::uuid AND archive_le IS NOT NULL").await, 1);
    let liens_devis = LiensDocumentSqlx::new(pool.clone());
    assert!(liens_devis.lire(&jeton_devis, UsageDuLien::Acceptation).await.unwrap().is_some());
    let sessions = SessionsSqlx::new(pool.clone());
    let (s1, s2) = (sessions.ouvrir(&ctx.compte_id, T0, T0 + 86_400 * 30).await.unwrap(), sessions.ouvrir(&ctx.compte_id, T0, T0 + 86_400 * 30).await.unwrap());
    sqlx::query("INSERT INTO jeton_lien (id, empreinte, compte_id, usage, cree_le, expire_le) VALUES ($1::uuid, $2, $3::uuid, 'nouveau_mot_de_passe', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)")
        .bind(nouvel_id())
        .bind(adaptateurs::jetons::empreinte(&nouvel_id()))
        .bind(&ctx.compte_id)
        .execute(&pool)
        .await
        .unwrap();
    for t in ["entreprise", "client", "prestation", "devis", "ligne_devis", "brouillon_facture", "ligne_brouillon_facture", "courriel_sortant", "lien_document", "session", "jeton_lien", "compteur_numero"] {
        assert!(lignes_de(&pool, &ctx.compte_id, t).await > 0, "{t} : le compte d'essai devait en avoir");
    }
    assert!(liens(&pool).lire(&jeton).await.unwrap().is_some() && sessions.resoudre(&s1, T0 + 10).await.unwrap().is_some());
    let avant = images(&pool, &ctx.compte_id).await;
    assert_eq!(lignes_de(&pool, &ctx.compte_id, "document_emis").await, 3);
    assert_eq!(lignes_de(&pool, &ctx.compte_id, "lien_document").await, 2, "un lien de consultation, un lien d'acceptation");

    assert_eq!(fermer(&pool, &ctx).await.unwrap(), Some(Fermeture { documents_conserves: 3, echeances_ecrites: 3, compte_efface: false }));

    // La ligne du compte : gardée, fermée, sans rien qui permette de se connecter ; l'adresse a quitté la colonne unique.
    assert_eq!(fiche(&pool, &ctx.compte_id).await, Some(("ferme".into(), None, Some(adresse.clone()), false, true, 0)));
    let comptes = DepotComptesSqlx::new(pool.clone());
    assert!(comptes.par_adresse(&Adresse::new(&adresse).unwrap()).await.unwrap().is_none() && comptes.par_id(&ctx.compte_id).await.unwrap().is_none());
    // Les deux sessions sont tombées ; le lien de consultation répond comme un lien inconnu.
    assert!(sessions.resoudre(&s1, T + 1).await.unwrap().is_none() && sessions.resoudre(&s2, T + 1).await.unwrap().is_none());
    assert!(liens(&pool).lire(&jeton).await.unwrap().is_none());
    // Le lien d'acceptation du devis envoyé ne mène plus à rien ; le message en attente ne partira pas.
    assert!(liens_devis.lire(&jeton_devis, UsageDuLien::Acceptation).await.unwrap().is_none());
    assert_eq!(lignes_de(&pool, &ctx.compte_id, "courriel_sortant").await, 0);
    // Table par table : tout ce qui s'efface est vide, tout ce qui se garde est inchangé.
    for t in EFFACEES {
        assert_eq!(lignes_de(&pool, &ctx.compte_id, t).await, 0, "{t} devait être effacée");
    }
    assert_eq!(images(&pool, &ctx.compte_id).await, avant, "une table gardée a changé");
    // Une échéance par document : durée du profil, départ à l'émission (la facture est citée par son
    // avoir du même jour ; son paiement est antérieur), calculée au jour de la fermeture.
    let e = echeances(&pool, &ctx.compte_id).await;
    assert_eq!(e.len(), 3);
    let duree = duree_du_profil();
    for (document, (echeance, mois, depart, calculee_le)) in &e {
        let emis: NaiveDate = lire_table(&pool, &ctx.compte_id, &format!("SELECT emis_le::text FROM document_emis WHERE compte_id = $1::uuid AND id = '{document}'")).await.parse().unwrap();
        assert_eq!((*mois, *depart), (duree, emis), "{document}");
        let attendue = plus_mois(DateCalendaire::analyser(&emis.to_string()).unwrap(), duree as u32).unwrap();
        assert_eq!(echeance.to_string(), attendue.to_string());
        assert!((*calculee_le - jour("2027-01-16")).num_days().abs() <= 1, "calculée le {calculee_le}");
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — compte inconnu, identifiant illisible, compte déjà fermé : rien ; une panne au milieu
// (un document au fuseau illisible) : la transaction entière est défaite, rien n'a changé
async fn refus_et_tout_ou_rien() {
    let pool = pool().await;
    let fantome = Contexte { compte_id: nouvel_id(), session_id: nouvel_id() };
    assert_eq!(fermer(&pool, &fantome).await.unwrap(), None);
    assert_eq!(FermeturesSqlx::new(pool.clone()).fermer("pas-un-identifiant", T).await.unwrap(), None);

    let (ctx, client) = compte(&pool).await;
    let adresse = adresse_de(&pool, &ctx.compte_id).await;
    facture_emise(&pool, &ctx, &client).await;
    let casse = document_date(&pool, &ctx, "2020-01-01", Some(12), Some("Zone/Inconnue"), None).await;
    let (clients, avant) = (lignes_de(&pool, &ctx.compte_id, "client").await, images(&pool, &ctx.compte_id).await);
    assert!(fermer(&pool, &ctx).await.is_err(), "le fuseau illisible devait arrêter la fermeture");
    assert_eq!(fiche(&pool, &ctx.compte_id).await, Some(("actif".into(), Some(adresse.clone()), None, true, false, 0)));
    assert_eq!((lignes_de(&pool, &ctx.compte_id, "client").await, lignes_de(&pool, &ctx.compte_id, "entreprise").await), (clients, 1));
    assert_eq!(lignes_de(&pool, &ctx.compte_id, "echeance_conservation").await, 0);
    assert_eq!(images(&pool, &ctx.compte_id).await, avant);
    assert!(!casse.is_empty());

    // Un compte fermé ne se ferme pas deux fois ; aucune échéance ne s'ajoute.
    let (ctx, client) = compte(&pool).await;
    facture_emise(&pool, &ctx, &client).await;
    assert!(fermer(&pool, &ctx).await.unwrap().is_some());
    let n = lignes_de(&pool, &ctx.compte_id, "echeance_conservation").await;
    assert_eq!(fermer(&pool, &ctx).await.unwrap(), None);
    assert_eq!(lignes_de(&pool, &ctx.compte_id, "echeance_conservation").await, n);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — compte sans document émis (sa ligne s'efface) ; même adresse réinscrite (compte neuf, vide) ;
// point de départ le plus tardif (paiement, document qui cite) ; durée la plus longue (durée figée
// plus courte ou plus longue que celle du profil) ; durée « non renseignée » (aucune échéance)
async fn echeances_et_comptes_aux_limites() {
    let pool = pool().await;
    let (vide, _) = compte(&pool).await;
    assert_eq!(fermer(&pool, &vide).await.unwrap(), Some(Fermeture { documents_conserves: 0, echeances_ecrites: 0, compte_efface: true }));
    assert_eq!(fiche(&pool, &vide.compte_id).await, None, "sans document émis, la ligne du compte est effacée");
    for t in EFFACEES {
        assert_eq!(lignes_de(&pool, &vide.compte_id, t).await, 0, "{t}");
    }

    let (ctx, client) = compte(&pool).await;
    let adresse = adresse_de(&pool, &ctx.compte_id).await;
    facture_emise(&pool, &ctx, &client).await;
    let duree = duree_du_profil();
    let (courte, longue) = (12, duree + 24);
    let ancien = document_date(&pool, &ctx, "2015-01-31", Some(courte), None, None).await;
    let paye = document_date(&pool, &ctx, "2015-01-31", Some(courte), None, None).await;
    payer(&pool, &ctx, &paye, "2015-02-10").await;
    payer(&pool, &ctx, &paye, "2016-03-05").await;
    let cite = document_date(&pool, &ctx, "2015-01-31", Some(courte), None, None).await;
    let citant = document_date(&pool, &ctx, "2017-06-30", Some(courte), None, Some(&cite)).await;
    let fige_long = document_date(&pool, &ctx, "2015-01-31", Some(longue), None, None).await;
    let sans_duree = document_date(&pool, &ctx, "2015-01-31", None, None, None).await;
    assert_eq!(fermer(&pool, &ctx).await.unwrap(), Some(Fermeture { documents_conserves: 7, echeances_ecrites: 6, compte_efface: false }));
    let e = echeances(&pool, &ctx.compte_id).await;
    let plus = |d: &str, mois: i32| jour(&plus_mois(DateCalendaire::analyser(d).unwrap(), mois as u32).unwrap().to_string());
    let lu = |d: &String| e.get(d).map(|(echeance, mois, depart, _)| (*echeance, *mois, *depart));
    // Durée figée plus courte que celle du profil : celle du profil vaut ; départ à l'émission.
    assert_eq!(lu(&ancien), Some((plus("2015-01-31", duree), duree, jour("2015-01-31"))));
    // Payé après son émission : départ au dernier paiement.
    assert_eq!(lu(&paye), Some((plus("2016-03-05", duree), duree, jour("2016-03-05"))));
    // Cité par un document plus récent : départ à l'émission de celui-ci ; il ne s'effacera pas avant lui.
    assert_eq!(lu(&cite), Some((plus("2017-06-30", duree), duree, jour("2017-06-30"))));
    assert_eq!(lu(&citant), Some((plus("2017-06-30", duree), duree, jour("2017-06-30"))));
    // Durée figée plus longue que celle du profil d'aujourd'hui : la durée figée vaut.
    assert_eq!(lu(&fige_long), Some((plus("2015-01-31", longue), longue, jour("2015-01-31"))));
    // Durée « non renseignée » à l'émission : aucune échéance, le document ne s'effacera jamais.
    assert_eq!(lu(&sans_duree), None);

    // La même adresse se réinscrit : un compte neuf, vide ; les documents conservés ne lui sont pas rendus.
    let neuf = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&Adresse::new(&adresse).unwrap(), "$argon2id$essai", T + 10).await.unwrap();
    assert_ne!(neuf, ctx.compte_id);
    assert_eq!((lignes_de(&pool, &neuf, "document_emis").await, lignes_de(&pool, &ctx.compte_id, "document_emis").await), (0, 7));
    assert_eq!(fiche(&pool, &ctx.compte_id).await.map(|f| (f.0, f.1, f.2)), Some(("ferme".into(), None, Some(adresse.clone()))));
    assert_eq!(DepotComptesSqlx::new(pool.clone()).par_adresse(&Adresse::new(&adresse).unwrap()).await.unwrap().map(|(c, _)| c.id), Some(neuf));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — toute table qui porte un compte est classée (effacée ou gardée) ; aucune échéance pour
// un compte actif ; après la fermeture, un document conservé ne se modifie ni ne s'efface, son
// échéance ne recule pas ; un autre compte ne lit rien ; l'accès est énuméré, avec sa raison
async fn classement_des_tables_et_documents_conserves() {
    let pool = pool().await;
    // Le catalogue de la base fait foi : une table nouvelle qui porte `compte_id` doit être classée.
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT c.table_name::text FROM information_schema.columns c JOIN information_schema.tables t ON t.table_schema = c.table_schema AND t.table_name = c.table_name \
         WHERE c.table_schema = current_schema() AND c.column_name = 'compte_id' AND t.table_type = 'BASE TABLE' ORDER BY 1",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    for t in &tables {
        assert!(EFFACEES.contains(&t.as_str()) != GARDEES.contains(&t.as_str()), "{t} : ni effacée ni gardée à la fermeture (adaptateurs/src/fermeture.rs)");
    }
    for t in EFFACEES.iter().chain(GARDEES) {
        assert!(tables.iter().any(|x| x == t), "{t} : classée, mais absente de la base");
    }
    // Les clés étrangères de la base font foi pour l'ordre : entre deux tables effacées, celle qui
    // cite passe avant celle qu'elle cite ; aucune table gardée ne cite une table effacée (sinon
    // la fermeture d'un compte qui a de telles lignes échouerait, ou une ligne gardée resterait orpheline).
    let cles: Vec<(String, String)> = sqlx::query_as(
        "SELECT a.relname::text, b.relname::text FROM pg_constraint k JOIN pg_class a ON a.oid = k.conrelid JOIN pg_class b ON b.oid = k.confrelid \
         JOIN pg_namespace n ON n.oid = a.relnamespace WHERE k.contype = 'f' AND n.nspname = current_schema() AND a.oid <> b.oid",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(cles.len() > 10, "le catalogue des clés étrangères est illisible : le contrôle ne prouverait rien");
    let rang = |t: &str| EFFACEES.iter().position(|x| *x == t);
    for (citante, citee) in &cles {
        if let (Some(a), Some(b)) = (rang(citante), rang(citee)) {
            assert!(a < b, "{citante} cite {citee} : elle doit être effacée avant");
        }
        assert!(!(GARDEES.contains(&citante.as_str()) && rang(citee).is_some()), "{citante} (gardée) cite {citee} (effacée)");
    }
    assert!(!AccesPlateforme::FermetureCompte.raison().is_empty());

    let (ctx, client) = compte(&pool).await;
    let (autre, _) = compte(&pool).await;
    let f = facture_emise(&pool, &ctx, &client).await;
    let document = etat(&pool, &ctx, &f).await.2.unwrap();
    obtenir(&pool, &ctx, &f, None).await.unwrap(); // une trace de remise, rattachée au document
    let echeance_directe = "INSERT INTO echeance_conservation (id, compte_id, document_id, echeance, duree_mois, depart, profil_code, profil_revision, calculee_le) \
         SELECT gen_random_uuid(), $1::uuid, $2::uuid, DATE '2000-01-01', 1, DATE '2000-01-01', profil_code, profil_revision, CURRENT_DATE FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid";
    assert!(refusee(&pool, &ctx.compte_id, echeance_directe, &document).await, "une échéance pour un compte actif");
    assert!(fermer(&pool, &ctx).await.unwrap().is_some());
    // Fermé : ni modification, ni suppression avant l'échéance, ni échéance qui recule, ni échéance effacée.
    for (quoi, sql) in [
        ("modifier un document conservé", "UPDATE document_emis SET instantane = '{}' WHERE compte_id = $1::uuid AND id = $2::uuid"),
        ("effacer un document avant son échéance", "DELETE FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid"),
        ("effacer sa trace de remise", "DELETE FROM trace_remise WHERE compte_id = $1::uuid AND document_id = $2::uuid"),
        ("effacer son échéance", "DELETE FROM echeance_conservation WHERE compte_id = $1::uuid AND document_id = $2::uuid"),
        ("modifier son échéance", "UPDATE echeance_conservation SET echeance = DATE '2000-01-01' WHERE compte_id = $1::uuid AND document_id = $2::uuid"),
        ("faire reculer son échéance", echeance_directe),
    ] {
        assert!(refusee(&pool, &ctx.compte_id, sql, &document).await, "{quoi} : la base devait refuser");
    }
    assert_eq!((lignes_de(&pool, &ctx.compte_id, "document_emis").await, lignes_de(&pool, &ctx.compte_id, "echeance_conservation").await), (1, 1));
    // Un autre compte ne lit rien du compte fermé, et la fermeture ne lui a rien pris.
    let mut tx = transaction_proprietaire(&pool, &autre.compte_id).await.unwrap();
    let vus: i64 = sqlx::query_scalar("SELECT count(*) FROM document_emis WHERE id = $1::uuid").bind(&document).fetch_one(&mut *tx).await.unwrap();
    let echeances_vues: i64 = sqlx::query_scalar("SELECT count(*) FROM echeance_conservation").fetch_one(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!((vus, echeances_vues), (0, 0));
    assert_eq!(fiche(&pool, &autre.compte_id).await.map(|f| f.0), Some("actif".into()));
    assert_eq!((lignes_de(&pool, &autre.compte_id, "client").await, lignes_de(&pool, &autre.compte_id, "entreprise").await), (1, 1));
}

// ------------------------------------------------------- story 1.7 — effacer à l'échéance
// Échéances simulées par des DONNÉES ANTIDATÉES (dates d'émission et échéances dans le passé),
// jamais par une horloge injectée : la base compare à sa propre date du jour.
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

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — compte fermé, échéances passées (données antidatées), tâche allumée : devis, facture,
// avoir, paiements (contre-passation et droits sur l'encaissement compris) et lignes rattachées
// effacés dans l'ordre ; une ligne de journal par document ; la ligne du compte avec le dernier.
// Tâche éteinte, juste avant : rien ne bouge.
async fn effacement_dans_l_ordre_journal_et_compte() {
    let pool = pool().await;
    let (ctx, _) = compte(&pool).await;
    let c = ctx.compte_id.clone();
    let devis = document_ancien(&pool, &c, "devis", an(2000, 1, 10), Some(12), None).await;
    let facture = document_ancien(&pool, &c, "facture", an(2000, 2, 10), Some(12), Some(&devis)).await;
    let avoir = document_ancien(&pool, &c, "avoir", an(2000, 3, 10), Some(12), Some(&facture)).await;
    let seule = document_ancien(&pool, &c, "facture_acompte", an(2001, 5, 31), Some(12), None).await;
    let p1 = paiement_ancien(&pool, &c, &facture, "2000-02-15", None).await;
    let p2 = paiement_ancien(&pool, &c, &facture, "2000-02-20", Some(&p1)).await;
    let p3 = paiement_ancien(&pool, &c, &facture, "2000-04-01", None).await;
    paiement_ancien(&pool, &c, &seule, "2001-06-01", None).await;
    // Des droits sur l'encaissement écrits AVANT la fermeture, comme ceux de 6.13 : ils nomment
    // leur paiement, pas leur document.
    for (paiement, prelevement) in [(&p1, "essai_a"), (&p2, "essai_a"), (&p3, "essai_a"), (&p3, "essai_b")] {
        directe(&pool, &c, "", DROIT, &[&c, paiement, prelevement]).await.unwrap();
    }
    directe(&pool, &c, "", CERTIFICATION, &[&c, &facture]).await.unwrap();
    directe(&pool, &c, "", TRACE, &[&c, &facture]).await.unwrap();
    directe(&pool, &c, "", TRACE, &[&c, &avoir]).await.unwrap();
    directe(&pool, &c, "", REPONSE, &[&c, &devis]).await.unwrap();
    directe(&pool, &c, "", IMAGE, &[&c, "a"]).await.unwrap();
    directe(&pool, &c, "", IMAGE, &[&c, "b"]).await.unwrap();
    directe(&pool, &c, "", IMPRIME, &[&c, &devis, "a"]).await.unwrap();
    directe(&pool, &c, "", IMPRIME, &[&c, &facture, "a"]).await.unwrap();
    assert_eq!(fermer(&pool, &ctx).await.unwrap(), Some(Fermeture { documents_conserves: 4, echeances_ecrites: 4, compte_efface: false }));
    // Chaque table gardée porte vraiment des lignes de ce compte : l'effacement ne passe pas à vide.
    for t in GARDEES {
        assert!(lignes_de(&pool, &c, t).await > 0, "{t} : aucune ligne, l'essai ne prouverait rien");
    }
    let ecrites = echeances(&pool, &c).await;
    let aujourd_hui = jour_base(&pool, 0).await;
    assert!(ecrites.values().all(|e| e.0 < aujourd_hui), "les quatre documents antidatés devaient être échus");
    // Le devis a une échéance plus proche que la facture qui le cite (payée plus tard) : c'est la
    // règle « un document cité reste tant que son citant reste » qui les fait partir ensemble.
    assert!(ecrites[&devis].0 < ecrites[&facture].0);

    // Tâche ÉTEINTE (réglage absent) : une échéance passée, et rien n'est effacé.
    let avant = images(&pool, &c).await;
    let depot = effacements(&pool);
    for interrupteur in [Interrupteur::Eteinte, Interrupteur::lire(None).unwrap()] {
        let eteinte = EffacerAEcheance { effacements: &depot, interrupteur }.executer(adaptateurs::temps::maintenant()).await.unwrap();
        assert_eq!((eteinte.allumee, eteinte.comptes_fermes, eteinte.documents_effaces), (false, 0, 0));
    }
    assert_eq!(images(&pool, &c).await, avant, "éteinte : les documents existent, inchangés");
    assert!(journal(&pool, &c).await.is_empty());

    // Tâche ALLUMÉE.
    let bilan = EffacerAEcheance { effacements: &depot, interrupteur: Interrupteur::Allumee }.executer(adaptateurs::temps::maintenant()).await.unwrap();
    assert!(bilan.allumee && bilan.comptes_fermes >= 1 && bilan.documents_effaces >= 4 && bilan.comptes_effaces >= 1, "{bilan:?}");
    assert_eq!(bilan.comptes_en_echec, 0, "aucun compte fermé de la base ne doit échouer : {bilan:?}");
    for t in GARDEES {
        assert_eq!(lignes_de(&pool, &c, t).await, 0, "{t}");
    }
    assert_eq!(fiche(&pool, &c).await, None, "le dernier document parti, la ligne du compte et son adresse de contact aussi");
    let j = journal(&pool, &c).await;
    assert_eq!(j.len(), 4, "une ligne de journal par document");
    for (document, type_document) in [(&devis, "devis"), (&facture, "facture"), (&avoir, "avoir"), (&seule, "facture_acompte")] {
        assert_eq!(j[document], (type_document.to_string(), ecrites[document].0, aujourd_hui), "{type_document}");
        assert!(j[document].2 > j[document].1, "effacé le lendemain de l'échéance au plus tôt");
    }
    // Relancée : elle ne refait rien.
    assert_eq!(passer(&pool, &c).await, BilanCompte::default());
    assert_eq!(journal(&pool, &c).await.len(), 4);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — rien avant l'heure, rien par un autre chemin. Compte actif : refusé. Compte fermé :
// le jour même de l'échéance, refusé ; avant l'échéance, refusé ; document encore cité (par un
// avoir, par un paiement, par le droit de ce paiement) : refusé ; durée vide : aucune échéance,
// aucun effacement ; échéance qui recule ou qui précède la durée figée : refusée ; modification et
// vidage : refusés toujours, échéance passée ou non. Le droit sur l'encaissement suit son paiement :
// refusé pour un compte actif et avant terme, effaçable après, lignes déjà écrites comprises.
async fn rien_avant_l_echeance_ni_par_un_autre_chemin() {
    let pool = pool().await;
    let aujourd_hui = jour_base(&pool, 0).await;
    let duree = duree_du_profil();
    const EFFACER_DOCUMENT: &str = "DELETE FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid";
    const EFFACER_PAIEMENTS: &str = "DELETE FROM paiement WHERE compte_id = $1::uuid AND document_id = $2::uuid";
    const EFFACER_DROITS: &str = "DELETE FROM droit_encaissement WHERE compte_id = $1::uuid AND paiement_id = $2::uuid";

    // --- Compte ACTIF, documents antidatés, droit écrit : rien ne s'efface, par aucun chemin.
    let (actif, _) = compte(&pool).await;
    let a = actif.compte_id.clone();
    let vieux = document_ancien(&pool, &a, "facture", an(2000, 1, 31), Some(12), None).await;
    let paiement_actif = paiement_ancien(&pool, &a, &vieux, "2000-02-01", None).await;
    directe(&pool, &a, "", DROIT, &[&a, &paiement_actif, "essai"]).await.unwrap();
    assert!(echeance_directe(&pool, &a, &vieux, an(2001, 1, 31), 12, an(2000, 1, 31)).await.unwrap_err().contains("n'est pas fermé"));
    for (quoi, sql, id) in [("le droit", EFFACER_DROITS, &paiement_actif), ("le paiement", EFFACER_PAIEMENTS, &vieux), ("le document", EFFACER_DOCUMENT, &vieux)] {
        let refus = directe(&pool, &a, "effacement", sql, &[&a, id]).await.unwrap_err();
        assert!(refus.contains("n'est pas fermé"), "{quoi} d'un compte actif : {refus}");
    }
    assert_eq!(passer(&pool, &a).await, BilanCompte::default(), "la tâche ne fait rien d'un compte actif");
    let depot = effacements(&pool);
    EffacerAEcheance { effacements: &depot, interrupteur: Interrupteur::Allumee }.executer(adaptateurs::temps::maintenant()).await.unwrap();
    assert_eq!((documents_de(&pool, &a).await, lignes_de(&pool, &a, "droit_encaissement").await, lignes_de(&pool, &a, "paiement").await), (vec![vieux.clone()], 1, 1));
    assert!(!depot.comptes_fermes().await.unwrap().contains(&a));

    // --- Compte FERMÉ. Les cas sont posés après la fermeture, chacun avec l'échéance qu'il faut.
    let (c, du_jour) = compte_ferme(&pool).await;
    let depart = an(2000, 1, 31);
    // Le jour même de l'échéance ; la veille (échéance demain) ; une durée vide.
    let jour_meme = document_ancien(&pool, &c, "facture", depart, Some(12), None).await;
    echeance_directe(&pool, &c, &jour_meme, aujourd_hui, duree, depart).await.unwrap();
    let demain = document_ancien(&pool, &c, "facture", depart, Some(12), None).await;
    echeance_directe(&pool, &c, &demain, jour_base(&pool, 1).await, duree, depart).await.unwrap();
    let sans_duree = document_ancien(&pool, &c, "facture", depart, None, None).await;
    assert!(echeance_directe(&pool, &c, &sans_duree, an(2001, 1, 31), 12, depart).await.unwrap_err().contains("non renseignée"));
    // Un paiement et son droit sur le document du jour même : ils attendent avec lui.
    let paiement_jour_meme = paiement_ancien(&pool, &c, &jour_meme, "2000-02-01", None).await;
    directe(&pool, &c, "", DROIT, &[&c, &paiement_jour_meme, "essai"]).await.unwrap();
    // Échu depuis hier, mais encore cité par un avoir qui, lui, ne l'est pas.
    let cite = document_ancien(&pool, &c, "facture", depart, Some(12), None).await;
    echeance_directe(&pool, &c, &cite, jour_base(&pool, -1).await, duree, depart).await.unwrap();
    let citant = document_ancien(&pool, &c, "avoir", depart, Some(12), Some(&cite)).await;
    echeance_directe(&pool, &c, &citant, jour_base(&pool, 30).await, duree, depart).await.unwrap();
    // Échu depuis hier, payé, le paiement portant un droit : c'est lui qu'on effacera à la main, à l'endroit puis à l'envers.
    let echu = document_ancien(&pool, &c, "facture", depart, Some(12), None).await;
    echeance_directe(&pool, &c, &echu, jour_base(&pool, -1).await, duree, depart).await.unwrap();
    let paiement_echu = paiement_ancien(&pool, &c, &echu, "2000-02-01", None).await;
    directe(&pool, &c, "", DROIT, &[&c, &paiement_echu, "essai"]).await.unwrap();

    // Une échéance ne recule pas, et ne précède jamais l'émission augmentée de la durée figée.
    assert!(echeance_directe(&pool, &c, &demain, aujourd_hui, duree, depart).await.unwrap_err().contains("ne recule jamais"));
    assert!(echeance_directe(&pool, &c, &sans_duree, an(2000, 6, 30), 1, depart).await.is_err());
    let court = document_ancien(&pool, &c, "facture", depart, Some(12), None).await;
    assert!(echeance_directe(&pool, &c, &court, an(2001, 1, 30), 12, depart).await.unwrap_err().contains("durée figée"), "un jour avant l'émission augmentée de la durée figée");

    // Suppressions directes refusées, avec ou sans l'accès de plateforme de la tâche posé à la main.
    for plateforme in ["", "effacement"] {
        for (quoi, sql, id, motif) in [
            ("document, le jour même de l'échéance", EFFACER_DOCUMENT, &jour_meme, "avant le lendemain"),
            ("paiement, le jour même de l'échéance", EFFACER_PAIEMENTS, &jour_meme, "avant le lendemain"),
            ("droit, le jour même de l'échéance", EFFACER_DROITS, &paiement_jour_meme, "avant le lendemain"),
            ("document, la veille de l'échéance", EFFACER_DOCUMENT, &demain, "avant le lendemain"),
            ("document sans durée", EFFACER_DOCUMENT, &sans_duree, "avant le lendemain"),
            ("document sans échéance écrite", EFFACER_DOCUMENT, &court, "avant le lendemain"),
            ("document du jour", EFFACER_DOCUMENT, &du_jour, "avant le lendemain"),
            ("document échu encore cité par un avoir", EFFACER_DOCUMENT, &cite, "document_emis"),
            ("document échu encore cité par un paiement", EFFACER_DOCUMENT, &echu, "paiement"),
            ("paiement échu encore cité par son droit", EFFACER_PAIEMENTS, &echu, "droit_encaissement"),
        ] {
            let refus = directe(&pool, &c, plateforme, sql, &[&c, id]).await.unwrap_err();
            assert!(refus.contains(motif), "{quoi} (plateforme « {plateforme} ») : {refus}");
        }
    }
    // Modification et vidage : toujours refusés, même pour des lignes échues d'un compte fermé.
    for (quoi, sql, id) in [
        ("modifier un droit échu", "UPDATE droit_encaissement SET montant = 0 WHERE compte_id = $1::uuid AND paiement_id = $2::uuid", &paiement_echu),
        ("modifier un paiement échu", "UPDATE paiement SET montant = 0 WHERE compte_id = $1::uuid AND document_id = $2::uuid", &echu),
        ("modifier un document échu", "UPDATE document_emis SET instantane = '[]' WHERE compte_id = $1::uuid AND id = $2::uuid", &echu),
        ("rattacher un droit à un autre paiement", "UPDATE droit_encaissement SET paiement_id = paiement_id WHERE compte_id = $1::uuid AND paiement_id = $2::uuid", &paiement_echu),
    ] {
        let refus = directe(&pool, &c, "effacement", sql, &[&c, id]).await.unwrap_err();
        assert!(refus.contains("ne se modifie jamais"), "{quoi} : {refus}");
    }
    for table in ["droit_encaissement", "paiement", "document_emis"] {
        assert!(directe(&pool, &c, "effacement", &format!("TRUNCATE {table} CASCADE"), &[]).await.is_err(), "vider {table}");
    }

    // La tâche, elle : elle ne touche à aucun de ces documents sauf « échu », dont plus rien ne retient l'effacement.
    assert_eq!(passer(&pool, &c).await, BilanCompte { documents_effaces: 1, echeances_allongees: 0, compte_efface: false });
    let mut restent = vec![du_jour.clone(), jour_meme.clone(), demain.clone(), sans_duree.clone(), cite.clone(), citant.clone(), court.clone()];
    restent.sort();
    assert_eq!(documents_de(&pool, &c).await, restent, "le jour même, la veille, sans durée, sans échéance, cité : tous gardés");
    assert_eq!((lignes_de(&pool, &c, "droit_encaissement").await, lignes_de(&pool, &c, "paiement").await), (1, 1), "le droit et le paiement du document échu sont partis avec lui, les autres restent");
    assert_eq!(journal(&pool, &c).await.keys().cloned().collect::<Vec<_>>(), vec![echu.clone()]);
    assert_eq!(fiche(&pool, &c).await.map(|f| f.0), Some("ferme".into()), "il reste des documents : le compte reste");
    assert_eq!(passer(&pool, &c).await, BilanCompte::default(), "relancée : rien de plus");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — le droit sur l'encaissement après l'échéance (arbitrage S12V1-E20, modalité (a)) : des
// lignes écrites avant l'amendement de la règle s'effacent, à la main, dans l'ordre et pas dans un
// autre ; programme arrêté au milieu d'un compte (la transaction n'a rien fait ; à la reprise,
// l'effacement se fait une seule fois) ; durée du profil allongée puis raccourcie ; image figée
// citée par deux documents dont un seul est échu (elle reste) ; même adresse réinscrite (le compte
// neuf n'est pas touché) ; échéance le lendemain de la fermeture (rien ce jour-là)
async fn apres_l_echeance_ce_que_la_base_laisse_effacer() {
    let pool = pool().await;
    let duree = duree_du_profil();
    let depart = an(2000, 1, 31);
    let hier = jour_base(&pool, -1).await;

    // --- À la main, hors du service : le seul ordre que la base accepte.
    let (ctx, _) = compte(&pool).await;
    let c = ctx.compte_id.clone();
    let adresse = adresse_de(&pool, &c).await;
    let tenu = document_ancien(&pool, &c, "facture", depart, Some(12), None).await;
    let paiement = paiement_ancien(&pool, &c, &tenu, "2000-02-01", None).await;
    directe(&pool, &c, "", DROIT, &[&c, &paiement, "essai"]).await.unwrap();
    let recent = document_ancien(&pool, &c, "facture", jour_base(&pool, 0).await, Some(duree), None).await;
    assert_eq!(fermer(&pool, &ctx).await.unwrap().map(|f| (f.documents_conserves, f.echeances_ecrites)), Some((2, 2)));
    let e = echeances(&pool, &c).await;
    assert!(e[&tenu].0 < hier && e[&recent].0 > hier, "l'ancien est échu, celui du jour ne l'est pas");
    // À l'envers : le document d'abord, puis le paiement. Refusé par les clés.
    assert!(directe(&pool, &c, "", "DELETE FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid", &[&c, &tenu]).await.is_err());
    assert!(directe(&pool, &c, "", "DELETE FROM paiement WHERE compte_id = $1::uuid AND document_id = $2::uuid", &[&c, &tenu]).await.is_err());
    assert!(directe(&pool, &c, "", "DELETE FROM echeance_conservation WHERE compte_id = $1::uuid AND document_id = $2::uuid", &[&c, &tenu]).await.unwrap_err().contains("encore conservé"));
    // À l'endroit : le droit, son paiement, le document, son échéance.
    assert_eq!(directe(&pool, &c, "", "DELETE FROM droit_encaissement WHERE compte_id = $1::uuid AND paiement_id = $2::uuid", &[&c, &paiement]).await, Ok(1));
    assert_eq!(directe(&pool, &c, "", "DELETE FROM paiement WHERE compte_id = $1::uuid AND document_id = $2::uuid", &[&c, &tenu]).await, Ok(1));
    assert_eq!(directe(&pool, &c, "", "DELETE FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid", &[&c, &tenu]).await, Ok(1));
    assert_eq!(directe(&pool, &c, "", "DELETE FROM echeance_conservation WHERE compte_id = $1::uuid AND document_id = $2::uuid", &[&c, &tenu]).await, Ok(1));
    assert_eq!(documents_de(&pool, &c).await, vec![recent.clone()]);
    // Un droit dont le paiement n'est pas visible (aucun compte posé) : aucun document, donc refus.
    let p2 = paiement_ancien(&pool, &c, &recent, "2000-02-01", None).await;
    directe(&pool, &c, "", DROIT, &[&c, &p2, "essai"]).await.unwrap();
    assert!(directe(&pool, "", "", "DELETE FROM droit_encaissement WHERE paiement_id = $1::uuid", &[&p2]).await.map(|n| n == 0).unwrap_or(true), "sans compte posé, aucune ligne ne part");
    assert_eq!(lignes_de(&pool, &c, "droit_encaissement").await, 1);

    // --- Même adresse réinscrite : un compte neuf, que la tâche ne touche pas.
    let neuf = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&Adresse::new(&adresse).unwrap(), "$argon2id$essai", T + 10).await.unwrap();
    let du_neuf = document_ancien(&pool, &neuf, "facture", depart, Some(12), None).await;

    // --- Arrêt au milieu d'un compte, puis reprise.
    let (ctx2, _) = compte(&pool).await;
    let k = ctx2.compte_id.clone();
    let d1 = document_ancien(&pool, &k, "facture", depart, Some(12), None).await;
    let d2 = document_ancien(&pool, &k, "avoir", an(2000, 3, 31), Some(12), Some(&d1)).await;
    let pk = paiement_ancien(&pool, &k, &d1, "2000-02-01", None).await;
    directe(&pool, &k, "", DROIT, &[&k, &pk, "essai"]).await.unwrap();
    assert!(fermer(&pool, &ctx2).await.unwrap().is_some());
    let avant = images(&pool, &k).await;
    {
        let mut tx = ouvrir(&pool, &k).await.unwrap();
        let fait = effacer_dans(&mut tx, &k, adaptateurs::temps::maintenant()).await.unwrap();
        assert_eq!(fait, BilanCompte { documents_effaces: 2, echeances_allongees: 0, compte_efface: true }, "tout est fait dans la transaction…");
        // … et le programme s'arrête ici : la transaction est abandonnée, jamais validée.
        tx.rollback().await.unwrap();
    }
    assert_eq!(images(&pool, &k).await, avant, "la transaction abandonnée n'a rien fait");
    assert_eq!((lignes_de(&pool, &k, "echeance_conservation").await, journal(&pool, &k).await.len()), (2, 0));
    assert_eq!(fiche(&pool, &k).await.map(|f| f.0), Some("ferme".into()));
    // Reprise : rien n'était en mémoire, tout se relit en base ; l'effacement se fait une seule fois.
    assert_eq!(passer(&pool, &k).await, BilanCompte { documents_effaces: 2, echeances_allongees: 0, compte_efface: true });
    assert_eq!(passer(&pool, &k).await, BilanCompte::default());
    let j = journal(&pool, &k).await;
    assert_eq!((j.len(), j[&d1].0.as_str(), j[&d2].0.as_str()), (2, "facture", "avoir"));
    assert_eq!(fiche(&pool, &k).await, None);

    // --- Durée du profil allongée, puis raccourcie, depuis la fermeture ; images ; lendemain.
    let (m, du_jour) = compte_ferme(&pool).await;
    // Allongée : l'échéance écrite l'a été pour une durée plus courte que celle du profil du jour.
    let allonge = document_ancien(&pool, &m, "facture", depart, Some(12), None).await;
    echeance_directe(&pool, &m, &allonge, an(2001, 1, 31), 12, depart).await.unwrap();
    // Allongée, et la nouvelle échéance tombe dans l'avenir : un départ d'il y a treize mois.
    let treize_mois: NaiveDate = sqlx::query_scalar("SELECT ((CURRENT_TIMESTAMP AT TIME ZONE 'UTC')::date - make_interval(months => 13))::date").fetch_one(&pool).await.unwrap();
    let un_mois: NaiveDate = sqlx::query_scalar("SELECT ((CURRENT_TIMESTAMP AT TIME ZONE 'UTC')::date - make_interval(months => 1))::date").fetch_one(&pool).await.unwrap();
    let prolonge = document_ancien(&pool, &m, "facture", treize_mois, Some(12), None).await;
    echeance_directe(&pool, &m, &prolonge, un_mois, 12, treize_mois).await.unwrap();
    // Raccourcie : l'échéance écrite l'a été pour une durée plus longue que celle du profil du jour.
    // Passée : elle vaut, on efface. Pas encore passée : on garde, même si la durée du jour dirait « échu ».
    let longue = duree + 24;
    let raccourci_echu = document_ancien(&pool, &m, "facture", an(1990, 1, 31), Some(longue), None).await;
    echeance_directe(&pool, &m, &raccourci_echu, jour(&plus_mois(DateCalendaire::analyser("1990-01-31").unwrap(), longue as u32).unwrap().to_string()), longue, an(1990, 1, 31)).await.unwrap();
    let depart_garde: NaiveDate = sqlx::query_scalar("SELECT ((CURRENT_TIMESTAMP AT TIME ZONE 'UTC')::date - make_interval(months => $1 + 6))::date").bind(duree).fetch_one(&pool).await.unwrap();
    let raccourci_garde = document_ancien(&pool, &m, "facture", depart_garde, Some(longue), None).await;
    let echeance_garde = jour(&plus_mois(DateCalendaire::analyser(&depart_garde.to_string()).unwrap(), longue as u32).unwrap().to_string());
    echeance_directe(&pool, &m, &raccourci_garde, echeance_garde, longue, depart_garde).await.unwrap();
    // Échéance le lendemain (demain) : rien aujourd'hui.
    let lendemain = document_ancien(&pool, &m, "facture", depart, Some(12), None).await;
    echeance_directe(&pool, &m, &lendemain, jour_base(&pool, 1).await, duree, depart).await.unwrap();
    // Trois images figées : « c », imprimée par un document échu et par le document du jour (elle
    // reste) ; « d », par le seul document allongé (elle part avec lui, au second passage) ; « e »,
    // que plus rien n'imprime (elle part au premier effacement).
    for lettre in ["c", "d", "e"] {
        directe(&pool, &m, "", IMAGE, &[&m, lettre]).await.unwrap();
    }
    for (document, lettre) in [(&raccourci_echu, "c"), (&du_jour, "c"), (&allonge, "d")] {
        directe(&pool, &m, "", IMPRIME, &[&m, document, lettre]).await.unwrap();
    }
    assert_eq!((lignes_de(&pool, &m, "image_emise").await, lignes_de(&pool, &m, "image_document").await), (3, 3));

    let premier = passer(&pool, &m).await;
    assert_eq!(premier, BilanCompte { documents_effaces: 1, echeances_allongees: 2, compte_efface: false }, "deux échéances allongées, rien d'effacé pour elles ; le raccourci échu part");
    let apres = echeances(&pool, &m).await;
    assert_eq!(apres[&allonge].1, duree, "l'échéance allongée porte la durée du profil du jour");
    assert_eq!(apres[&prolonge].1, duree);
    assert!(!documents_de(&pool, &m).await.contains(&raccourci_echu));
    assert_eq!((lignes_de(&pool, &m, "image_emise").await, lignes_de(&pool, &m, "image_document").await), (2, 2), "« e » est partie ; « c », encore imprimée par le document du jour, reste");
    assert_eq!(lignes_de(&pool, &m, "echeance_conservation").await, 1 + 2 + 2 + 1 + 1, "du jour ; allongé (deux lignes) ; prolongé (deux lignes) ; raccourci gardé ; lendemain");
    // Second passage : l'allongé, dont la nouvelle échéance est passée elle aussi, part ; le prolongé reste.
    let second = passer(&pool, &m).await;
    assert_eq!(second, BilanCompte { documents_effaces: 1, echeances_allongees: 0, compte_efface: false });
    assert_eq!((lignes_de(&pool, &m, "image_emise").await, lignes_de(&pool, &m, "image_document").await), (1, 1), "« d » est partie avec son seul document ; « c » reste");
    assert_eq!(passer(&pool, &m).await, BilanCompte::default(), "troisième passage : plus rien, aucune échéance réécrite");
    let mut gardes = vec![du_jour.clone(), prolonge.clone(), raccourci_garde.clone(), lendemain.clone()];
    gardes.sort();
    assert_eq!(documents_de(&pool, &m).await, gardes);
    assert_eq!(journal(&pool, &m).await.len(), 2);

    // Le compte neuf de la même adresse, et le compte du début : intacts.
    assert_eq!((documents_de(&pool, &neuf).await, fiche(&pool, &neuf).await.map(|f| f.0)), (vec![du_neuf], Some("actif".into())));
    assert_eq!(documents_de(&pool, &c).await, vec![recent]);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — l'effacement est un accès hors propriétaire énuméré ; `journal_effacement` est une
// table globale déclarée (PRO1), sans contenu ni donnée personnelle, que seul cet accès écrit et lit,
// et qui ne se modifie ni ne s'efface jamais ; en mode par rôle, le rôle du propriétaire n'a le droit
// de supprimer sur aucune table gardée ni aucun droit sur le journal ; aucun réglage de session ne
// lève le refus ; un autre compte ne lit ni n'efface rien d'un compte fermé
async fn acces_enumere_journal_et_droits_de_suppression() {
    let pool = pool().await;
    assert!(AccesPlateforme::EffacementAEcheance.raison().contains("effacement"));
    let globales = adaptateurs::proprietaire::tables_globales();
    assert!(globales.iter().any(|(t, r)| *t == JAMAIS_EFFACEE && r.contains("aucun contenu")), "journal_effacement déclarée globale, avec sa raison");
    let mut connexion = pool.acquire().await.unwrap();
    assert_eq!(adaptateurs::proprietaire::pro1(&mut *connexion).await.unwrap(), Vec::<String>::new(), "PRO1");
    drop(connexion);
    // Le journal : cinq colonnes, des identifiants, un type et deux dates ; aucune clé étrangère.
    let colonnes: Vec<(String, String)> =
        sqlx::query_as("SELECT column_name::text, data_type::text FROM information_schema.columns WHERE table_schema = current_schema() AND table_name = 'journal_effacement' ORDER BY ordinal_position").fetch_all(&pool).await.unwrap();
    assert_eq!(
        colonnes.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect::<Vec<_>>(),
        vec![("compte", "uuid"), ("document", "uuid"), ("type_document", "character varying"), ("echeance", "date"), ("efface_le", "date")]
    );
    let cles: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_constraint k JOIN pg_class c ON c.oid = k.conrelid WHERE k.contype = 'f' AND c.relname = 'journal_effacement'").fetch_one(&pool).await.unwrap();
    assert_eq!(cles, 0, "le journal survit au compte : aucune clé étrangère");
    let (rls, forcee): (bool, bool) = sqlx::query_as("SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = 'journal_effacement'").fetch_one(&pool).await.unwrap();
    assert!(rls && forcee);

    // Un compte effacé par la tâche : son journal reste, et ne bouge plus.
    let (ctx, _) = compte(&pool).await;
    let (autre, _) = compte(&pool).await;
    let c = ctx.compte_id.clone();
    let d = document_ancien(&pool, &c, "facture", an(2000, 1, 31), Some(12), None).await;
    let garde = document_ancien(&pool, &c, "facture", jour_base(&pool, 0).await, Some(duree_du_profil()), None).await;
    assert!(fermer(&pool, &ctx).await.unwrap().is_some());
    // Un autre compte, dans sa transaction : il ne voit ni n'efface rien du compte fermé.
    let mut tx = transaction_proprietaire(&pool, &autre.compte_id).await.unwrap();
    let vus: i64 = sqlx::query_scalar("SELECT count(*) FROM document_emis WHERE id = $1::uuid").bind(&d).fetch_one(&mut *tx).await.unwrap();
    assert_eq!(vus, 0);
    let efface = sqlx::query("DELETE FROM document_emis WHERE id = $1::uuid").bind(&d).execute(&mut *tx).await;
    assert!(efface.map(|r| r.rows_affected() == 0).unwrap_or(true), "le document échu d'un autre compte ne s'efface pas depuis le sien");
    tx.rollback().await.ok();
    // Le rôle du propriétaire, en mode par rôle : aucun droit de supprimer sur les tables gardées
    // (le rôle de la tâche est le login, en accès de plateforme), aucun droit sur le journal.
    if isolation() == Isolation::Role {
        for t in GARDEES {
            let peut: bool = sqlx::query_scalar("SELECT has_table_privilege($1, $2, 'DELETE') OR has_table_privilege($1, $2, 'UPDATE') OR has_table_privilege($1, $2, 'TRUNCATE')").bind(ROLE_PROPRIETAIRE).bind(t).fetch_one(&pool).await.unwrap();
            assert!(!peut, "{t} : le rôle du propriétaire ne doit ni modifier, ni supprimer, ni vider");
        }
        let sur_le_journal: bool = sqlx::query_scalar("SELECT has_table_privilege($1, 'journal_effacement', 'SELECT') OR has_table_privilege($1, 'journal_effacement', 'INSERT') OR has_table_privilege($1, 'journal_effacement', 'DELETE')")
            .bind(ROLE_PROPRIETAIRE)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(!sur_le_journal, "le rôle du propriétaire n'a aucun droit sur le journal");
        // Dans la transaction du titulaire (rôle pris), un document échu de son propre compte fermé : refusé par les droits.
        let mut tx = transaction_proprietaire(&pool, &c).await.unwrap();
        let refus = sqlx::query("DELETE FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid").bind(&c).bind(&d).execute(&mut *tx).await.unwrap_err().to_string();
        assert!(refus.contains("permission denied") || refus.contains("droit refusé"), "{refus}");
        tx.rollback().await.ok();
    }
    assert_eq!(passer(&pool, &c).await, BilanCompte { documents_effaces: 1, echeances_allongees: 0, compte_efface: false });
    assert_eq!(journal(&pool, &c).await.len(), 1);
    // Sans l'accès de plateforme de la tâche : le journal ne se lit pas, et rien ne s'y écrit.
    let ligne = "INSERT INTO journal_effacement (compte, document, type_document, echeance, efface_le) VALUES ($1::uuid, gen_random_uuid(), 'facture', DATE '2000-01-01', DATE '2000-01-02')";
    for plateforme in ["", "fermeture", "envoi_courriels", "identite"] {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SELECT set_config('df.compte', $1, true), set_config('df.plateforme', $2, true)").bind(&c).bind(plateforme).execute(&mut *tx).await.unwrap();
        let vues: i64 = sqlx::query_scalar("SELECT count(*) FROM journal_effacement").fetch_one(&mut *tx).await.unwrap();
        tx.rollback().await.ok();
        assert_eq!(vues, 0, "accès « {plateforme} » : le journal ne se lit pas");
        assert!(directe(&pool, &c, plateforme, ligne, &[&c]).await.is_err(), "accès « {plateforme} » : rien ne s'écrit au journal");
    }
    // Avec lui : insertion seule. Ni modification, ni suppression, ni vidage ; ni le jour même.
    for (quoi, sql) in [
        ("modifier", "UPDATE journal_effacement SET efface_le = efface_le + 1 WHERE compte = $1::uuid"),
        ("effacer", "DELETE FROM journal_effacement WHERE compte = $1::uuid"),
        ("écrire un effacement daté du jour de l'échéance", "INSERT INTO journal_effacement (compte, document, type_document, echeance, efface_le) VALUES ($1::uuid, gen_random_uuid(), 'facture', DATE '2000-01-01', DATE '2000-01-01')"),
    ] {
        assert!(directe(&pool, &c, "effacement", sql, &[&c]).await.is_err(), "{quoi} le journal : la base devait refuser");
    }
    assert!(directe(&pool, &c, "effacement", "TRUNCATE journal_effacement", &[]).await.is_err());
    assert_eq!(journal(&pool, &c).await.len(), 1);

    // Aucun réglage de session ne lève le refus : ni un fuseau qui avance la date, ni l'accès de
    // plateforme posé à la main, ni le mode réplication (interdit au login).
    let jour_meme = document_ancien(&pool, &c, "facture", an(2000, 1, 31), Some(12), None).await;
    echeance_directe(&pool, &c, &jour_meme, jour_base(&pool, 0).await, duree_du_profil(), an(2000, 1, 31)).await.unwrap();
    for reglage in ["SET LOCAL TimeZone = 'Pacific/Kiritimati'", "SET LOCAL TimeZone = 'Etc/GMT+12'", "SET LOCAL TimeZone = 'Etc/GMT-14'", "SET LOCAL DateStyle = 'SQL, DMY'", "SET LOCAL session_replication_role = replica"] {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SELECT set_config('df.compte', $1, true), set_config('df.plateforme', 'effacement', true)").bind(&c).execute(&mut *tx).await.unwrap();
        let pose = sqlx::query(reglage).execute(&mut *tx).await;
        if pose.is_err() {
            assert!(reglage.contains("session_replication_role"), "{reglage} : seul le mode réplication est interdit au login");
            tx.rollback().await.ok();
            continue;
        }
        assert!(!reglage.contains("session_replication_role"), "le login ne doit pas pouvoir rendre les déclencheurs muets");
        let refus = sqlx::query("DELETE FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid").bind(&c).bind(&jour_meme).execute(&mut *tx).await.unwrap_err().to_string();
        tx.rollback().await.ok();
        assert!(refus.contains("avant le lendemain"), "{reglage} : {refus}");
    }
    let mut restent = vec![garde, jour_meme];
    restent.sort();
    assert_eq!(documents_de(&pool, &c).await, restent);
    assert_eq!(fiche(&pool, &autre.compte_id).await.map(|f| f.0), Some("actif".into()));
}

// ---------------------------------------------------------------------------------------------
// Story 8.1 — dire quels comptes une violation touche, et prévenir chacun. Ici (et non dans un
// fichier à part) parce que ses cas reposent sur les aides de la fermeture et de l'effacement :
// compte fermé prévenu à son adresse de contact, même adresse réinscrite, puis l'effacement à
// l'échéance d'un compte prévenu. Aucun courriel réel : la file, et un facteur d'essai.
// ---------------------------------------------------------------------------------------------
use adaptateurs::violation::ViolationsSqlx;
use domaine::violation::{table, Appartenance, Avertissement, Ecriture, Element, EtatAvertissement, EtatCompte, Perimetre, Portee, Releve, Violations, TABLES};

fn signalement() -> String {
    format!("V-{}", &uuid::Uuid::new_v4().simple().to_string()[..16])
}

fn perimetre(elements: Vec<(&str, Portee)>) -> Perimetre {
    Perimetre { signalement: signalement(), detecte_le: adaptateurs::temps::maintenant(), elements: elements.into_iter().map(|(t, portee)| Element { table: table(t).expect("table du registre"), portee }).collect() }
}

async fn relever(pool: &PgPool, p: &Perimetre) -> Releve {
    ViolationsSqlx::new(pool.clone()).relever(p).await.unwrap()
}

async fn prevenir(pool: &PgPool, compte: &str, signalement: &str) -> Option<Avertissement> {
    ViolationsSqlx::new(pool.clone()).prevenir(compte, signalement, adaptateurs::temps::maintenant()).await.unwrap()
}

/// Les avertissements d'un compte dans la file : (signalement, destinataire, état, corps présent).
async fn avertissements_de(pool: &PgPool, compte: &str) -> Vec<(String, String, String, bool)> {
    let mut tx = transaction_proprietaire(pool, compte).await.unwrap();
    let l = sqlx::query_as("SELECT signalement::text, destinataire::text, etat::text, corps IS NOT NULL FROM courriel_sortant WHERE compte_id = $1::uuid AND sorte = 'avertissement_violation' ORDER BY depose_le, id")
        .bind(compte)
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    l
}

/// Un facteur d'essai : il garde les destinataires qu'on lui confie, rien ne part.
#[derive(Clone, Default)]
struct FacteurDEssai(std::sync::Arc<std::sync::Mutex<Vec<(String, String)>>>);
impl adaptateurs::courriel::Facteur for FacteurDEssai {
    async fn envoyer(&self, c: &adaptateurs::courriel::CourrielSortant) -> Result<(), String> {
        self.0.lock().unwrap().push((c.destinataire.clone(), c.corps.clone()));
        Ok(())
    }
}

async fn clients_de(pool: &PgPool, compte: &str) -> Vec<String> {
    let mut tx = transaction_proprietaire(pool, compte).await.unwrap();
    let l = sqlx::query_scalar("SELECT id::text FROM client WHERE compte_id = $1::uuid ORDER BY 1").bind(compte).fetch_all(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    l
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — trois comptes du profil livré, désignés par les fiches client touchées : la liste est
// juste (ces trois-là, aucun autre), chacun avec son adresse et son profil ; trois avertissements
// déposés dans la file, que la tâche d'envoi confie au facteur d'essai (aucun courriel réel)
async fn violation_trois_comptes_listes_et_prevenus() {
    let pool = pool().await;
    let mut attendus = Vec::new();
    let mut fiches = Vec::new();
    for _ in 0..3 {
        let (ctx, client) = compte(&pool).await;
        attendus.push((ctx.compte_id.clone(), adresse_de(&pool, &ctx.compte_id).await));
        fiches.push(client);
    }
    let (temoin, _) = compte(&pool).await;
    attendus.sort();
    let p = perimetre(vec![("client", Portee::Lignes(fiches))]);
    let releve = relever(&pool, &p).await;
    assert_eq!(releve.comptes.iter().map(|c| (c.id.clone(), c.adresse.clone().unwrap())).collect::<Vec<_>>(), attendus);
    assert_eq!(releve.identifiants_introuvables, 0);
    for c in &releve.comptes {
        assert_eq!((c.etat, c.profils.clone()), (EtatCompte::Actif, vec![profil().0.code().to_string()]));
    }
    // Lister n'écrit rien.
    for (c, _) in &attendus {
        assert!(avertissements_de(&pool, c).await.is_empty());
    }
    for (c, adresse) in &attendus {
        let a = prevenir(&pool, c, &p.signalement).await.expect("compte prévenu");
        assert_eq!((a.compte.as_str(), a.nouveau, a.etat), (c.as_str(), true, EtatAvertissement::EnAttente));
        assert_eq!(avertissements_de(&pool, c).await, vec![(p.signalement.clone(), adresse.clone(), "en_attente".to_string(), true)]);
    }
    assert!(avertissements_de(&pool, &temoin.compte_id).await.is_empty(), "un compte hors du périmètre n'est pas prévenu");
    // La tâche d'envoi les prend comme tout message de la file ; le facteur d'essai les garde.
    let facteur = FacteurDEssai::default();
    for _ in 0..200 {
        let bilan = adaptateurs::courriel::vider_boite(&pool, &facteur, 50, None, adaptateurs::temps::maintenant(), true).await.unwrap();
        if bilan.envoyes == 0 && bilan.echecs == 0 {
            break;
        }
    }
    let recus = facteur.0.lock().unwrap().clone();
    for (c, adresse) in &attendus {
        assert_eq!(recus.iter().filter(|(d, corps)| d == adresse && corps.contains(&p.signalement)).count(), 1, "{adresse}");
        assert_eq!(avertissements_de(&pool, c).await, vec![(p.signalement.clone(), adresse.clone(), "envoye".to_string(), false)], "parti : corps effacé");
        let a = prevenir(&pool, c, &p.signalement).await.unwrap();
        assert_eq!((a.nouveau, a.etat), (false, EtatAvertissement::Envoye), "la relance dit où en est l'avertissement");
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — rien de touché : identifiants que personne n'a (comptés, jamais tus), période vide,
// table qui ne nomme aucun compte ; compte inconnu ou identifiant mal formé : personne à prévenir,
// rien de déposé
async fn violation_rien_de_touche_rien_de_depose() {
    let pool = pool().await;
    let (ctx, client) = compte(&pool).await;
    let r = relever(&pool, &perimetre(vec![("client", Portee::Lignes(vec![nouvel_id(), nouvel_id()]))])).await;
    assert_eq!((r.comptes.len(), r.identifiants_introuvables), (0, 2));
    // Un identifiant vrai et un faux : le compte est touché, le faux est compté.
    let r = relever(&pool, &perimetre(vec![("client", Portee::Lignes(vec![client.clone(), nouvel_id()]))])).await;
    assert_eq!((r.comptes.iter().map(|c| c.id.clone()).collect::<Vec<_>>(), r.identifiants_introuvables), (vec![ctx.compte_id.clone()], 1));
    // L'identifiant d'une fiche, cherché dans une autre table : personne.
    let r = relever(&pool, &perimetre(vec![("devis", Portee::Lignes(vec![client]))])).await;
    assert_eq!((r.comptes.len(), r.identifiants_introuvables), (0, 1));
    // Une période où rien n'a été écrit (l'an 2001).
    let r = relever(&pool, &perimetre(vec![("client", Portee::Periode { debut: 978_307_200, fin: 978_393_600 }), ("document_emis", Portee::Periode { debut: 978_307_200, fin: 978_393_600 })])).await;
    assert_eq!(r.comptes.len(), 0);
    // Le journal des effacements et le suivi des migrations ne nomment aucun compte.
    let r = relever(&pool, &perimetre(vec![("journal_effacement", Portee::Tout), ("_sqlx_migrations", Portee::Tout)])).await;
    assert_eq!((r.comptes.len(), r.identifiants_introuvables), (0, 0));
    assert_eq!(prevenir(&pool, &nouvel_id(), "V-inconnu").await, None);
    assert_eq!(prevenir(&pool, "pas-un-identifiant", "V-inconnu").await, None);
    assert!(avertissements_de(&pool, &ctx.compte_id).await.is_empty());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — commande relancée (aucun second avertissement) ; compte fermé (prévenu à son adresse de
// contact, profil lu sur ses documents) ; même adresse réinscrite (deux comptes, deux
// avertissements, jamais fusionnés) ; périmètre sur une table globale ; période d'écriture ; puis
// l'effacement à l'échéance d'un compte prévenu : sa ligne part quand même, sa file avec elle
async fn violation_compte_ferme_reinscrit_relance_et_effacement() {
    let pool = pool().await;
    // Un compte fermé qui ne garde qu'un document échu (données antidatées).
    let (ctx, _) = compte(&pool).await;
    let ferme = ctx.compte_id.clone();
    let adresse = adresse_de(&pool, &ferme).await;
    let echu = document_ancien(&pool, &ferme, "facture", an(2000, 1, 31), Some(12), None).await;
    assert!(fermer(&pool, &ctx).await.unwrap().is_some());
    assert_eq!(fiche(&pool, &ferme).await.map(|f| (f.0, f.1, f.2)), Some(("ferme".into(), None, Some(adresse.clone()))));
    // La même adresse, réinscrite : un compte neuf, qui n'a rien du premier.
    let reinscrit = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&Adresse::new(&adresse).unwrap(), "$argon2id$essai", T0).await.unwrap();
    let (autre, _) = compte(&pool).await;

    // Périmètre sur une table globale, par ses propres lignes : les deux comptes de la même adresse.
    let p = perimetre(vec![("compte", Portee::Lignes(vec![ferme.clone(), reinscrit.clone()]))]);
    let r = relever(&pool, &p).await;
    let mut attendus = vec![ferme.clone(), reinscrit.clone()];
    attendus.sort();
    assert_eq!(r.comptes.iter().map(|c| c.id.clone()).collect::<Vec<_>>(), attendus);
    let du_ferme = r.comptes.iter().find(|c| c.id == ferme).unwrap();
    assert_eq!((du_ferme.etat, du_ferme.adresse.as_deref(), du_ferme.profils.clone()), (EtatCompte::Ferme, Some(adresse.as_str()), vec![profil().0.code().to_string()]), "adresse de contact ; profil de ses documents");
    let du_neuf = r.comptes.iter().find(|c| c.id == reinscrit).unwrap();
    assert_eq!((du_neuf.etat, du_neuf.adresse.as_deref(), du_neuf.profils.len()), (EtatCompte::Actif, Some(adresse.as_str()), 0), "pays pas encore choisi : aucun profil, et c'est dit");
    for c in &attendus {
        assert!(prevenir(&pool, c, &p.signalement).await.unwrap().nouveau);
    }
    // Deux comptes, deux avertissements à la même adresse : un par compte, jamais fusionnés.
    for c in &attendus {
        assert_eq!(avertissements_de(&pool, c).await, vec![(p.signalement.clone(), adresse.clone(), "en_attente".to_string(), true)]);
    }
    // Relancée, et deux fois à la fois : aucun second avertissement.
    let v = ViolationsSqlx::new(pool.clone());
    let t = adaptateurs::temps::maintenant();
    let (a, b) = tokio::join!(v.prevenir(&ferme, &p.signalement, t + 5), v.prevenir(&ferme, &p.signalement, t + 5));
    let (a, b) = (a.unwrap().unwrap(), b.unwrap().unwrap());
    assert!(!a.nouveau && !b.nouveau);
    assert_eq!(a.depose_le, b.depose_le, "l'instant du premier dépôt, pas celui de la relance");
    assert_eq!(avertissements_de(&pool, &ferme).await.len(), 1);
    // Un autre signalement est une autre affaire.
    assert!(prevenir(&pool, &ferme, &signalement()).await.unwrap().nouveau);
    assert_eq!(avertissements_de(&pool, &ferme).await.len(), 2);

    // Toute une table globale : tous les comptes, les nôtres compris.
    let tous = relever(&pool, &perimetre(vec![("compte", Portee::Tout)])).await;
    for c in [&ferme, &reinscrit, &autre.compte_id] {
        assert!(tous.comptes.iter().any(|x| &x.id == c));
    }
    assert!(tous.comptes.windows(2).all(|w| w[0].id < w[1].id), "chacun une fois, dans l'ordre");
    // Période d'écriture : la fiche client de l'autre compte vient d'être créée ; le document du
    // compte fermé date de l'an 2000 (une date : bornes ramenées à leur jour).
    let maintenant = adaptateurs::temps::maintenant();
    let recents = relever(&pool, &perimetre(vec![("client", Portee::Periode { debut: maintenant - 3600, fin: maintenant + 60 })])).await;
    assert!(recents.comptes.iter().any(|c| c.id == autre.compte_id) && !recents.comptes.iter().any(|c| c.id == ferme), "les fiches du compte fermé sont effacées");
    let an_2000 = relever(&pool, &perimetre(vec![("document_emis", Portee::Periode { debut: 949_276_800, fin: 949_363_199 })])).await;
    assert!(an_2000.comptes.iter().any(|c| c.id == ferme) && !an_2000.comptes.iter().any(|c| c.id == autre.compte_id));
    assert!(!relever(&pool, &perimetre(vec![("document_emis", Portee::Periode { debut: 949_363_200, fin: 949_449_600 })])).await.comptes.iter().any(|c| c.id == ferme), "le lendemain : hors de la période");

    // Avec 1.7 : le compte prévenu s'efface à son échéance, sa ligne comprise ; sa file part avec elle.
    assert_eq!(passer(&pool, &ferme).await, BilanCompte { documents_effaces: 1, echeances_allongees: 0, compte_efface: true });
    assert_eq!(fiche(&pool, &ferme).await, None);
    assert!(journal(&pool, &ferme).await.contains_key(&echu));
    let restent: i64 = sqlx::query_scalar("SELECT count(*) FROM courriel_sortant WHERE compte_id = $1::uuid").bind(&ferme).fetch_one(&mut *directe_plateforme(&pool, "envoi_courriels").await).await.unwrap();
    assert_eq!(restent, 0);
    // Effacé : plus personne à prévenir, et le compte réinscrit n'a pas bougé.
    assert_eq!(prevenir(&pool, &ferme, &signalement()).await, None);
    assert!(!relever(&pool, &p).await.comptes.iter().any(|c| c.id == ferme));
    assert_eq!(avertissements_de(&pool, &reinscrit).await.len(), 1);
}

/// Une transaction du login du harnais avec un accès de plateforme posé à la main (lecture d'essai).
async fn directe_plateforme(pool: &PgPool, plateforme: &str) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('df.plateforme', $1, true)").bind(plateforme).execute(&mut *tx).await.unwrap();
    tx
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — l'accès est énuméré (S0.9) ; le registre des tables est celui du schéma réel (une
// table neuve oubliée est un rouge, une colonne fausse aussi) ; « une seule fois » est tenu par la
// base elle-même ; un compte ne voit pas l'avertissement d'un autre ; le relevé d'un périmètre ne
// nomme que les comptes touchés
async fn violation_acces_enumere_registre_et_cloisonnement() {
    let pool = pool().await;
    assert!(AccesPlateforme::Violation.raison().contains("violation") && AccesPlateforme::Violation.raison().contains("un à un"));
    // Le registre contre le schéma : toutes les tables, et seulement elles.
    let tables: Vec<String> = sqlx::query_scalar("SELECT c.relname::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE n.nspname = current_schema() AND c.relkind = 'r' ORDER BY 1").fetch_all(&pool).await.unwrap();
    for t in &tables {
        assert!(table(t).is_some(), "{t} : table absente du registre des violations (domaine/src/violation.rs)");
    }
    let colonnes: Vec<(String, String, String)> =
        sqlx::query_as("SELECT table_name::text, column_name::text, data_type::text FROM information_schema.columns WHERE table_schema = current_schema()").fetch_all(&pool).await.unwrap();
    let type_de = |t: &str, c: &str| colonnes.iter().find(|(a, b, _)| a == t && b == c).map(|(_, _, d)| d.clone());
    let globales = adaptateurs::proprietaire::tables_globales();
    for t in TABLES {
        assert!(tables.iter().any(|x| x == t.nom), "{} : au registre, absente du schéma", t.nom);
        match t.compte {
            Appartenance::Colonne(c) => assert_eq!(type_de(t.nom, c).as_deref(), Some("uuid"), "{}.{c}", t.nom),
            // Seule une table globale déclarée peut ne nommer aucun compte ; une table qui porte
            // compte_id ne peut pas être rangée là.
            Appartenance::Aucune => {
                assert!(globales.iter().any(|(g, _)| *g == t.nom), "{} : ne nomme aucun compte sans être globale", t.nom);
                assert_eq!(type_de(t.nom, "compte_id"), None, "{} porte compte_id", t.nom);
            }
        }
        if !globales.iter().any(|(g, _)| *g == t.nom) {
            assert_eq!(t.compte, Appartenance::Colonne("compte_id"), "{} : table du propriétaire", t.nom);
        }
        if let Some(l) = t.ligne {
            assert_eq!(type_de(t.nom, l).as_deref(), Some("uuid"), "{}.{l}", t.nom);
        }
        match t.ecriture {
            Ecriture::Instants(cs) => cs.iter().for_each(|c| assert_eq!(type_de(t.nom, c).as_deref(), Some("timestamp with time zone"), "{}.{c}", t.nom)),
            Ecriture::Jours(cs) => cs.iter().for_each(|c| assert_eq!(type_de(t.nom, c).as_deref(), Some("date"), "{}.{c}", t.nom)),
            // Une table dite « non datée » ne cache pas une colonne d'horodatage oubliée.
            Ecriture::NonDatee => assert!(!colonnes.iter().any(|(a, _, d)| a == t.nom && d == "timestamp with time zone") || t.compte == Appartenance::Aucune, "{} : horodatée, dite non datée", t.nom),
        }
    }

    let (ctx, client) = compte(&pool).await;
    let (autre, _) = compte(&pool).await;
    let c = ctx.compte_id.clone();
    let p = perimetre(vec![("client", Portee::Lignes(vec![client]))]);
    assert_eq!(relever(&pool, &p).await.comptes.iter().map(|x| x.id.clone()).collect::<Vec<_>>(), vec![c.clone()]);
    assert!(prevenir(&pool, &c, &p.signalement).await.unwrap().nouveau);
    // Un autre compte, dans sa transaction : il ne voit pas cet avertissement.
    let mut tx = transaction_proprietaire(&pool, &autre.compte_id).await.unwrap();
    let vus: i64 = sqlx::query_scalar("SELECT count(*) FROM courriel_sortant WHERE signalement = $1").bind(&p.signalement).fetch_one(&mut *tx).await.unwrap();
    tx.rollback().await.ok();
    assert_eq!(vus, 0);
    // L'accès « violation » seul, sans compte posé, ne montre aucune ligne d'une table du propriétaire.
    let mut tx = directe_plateforme(&pool, "violation").await;
    for t in ["client", "courriel_sortant", "document_emis", "entreprise"] {
        let vues: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {t}")).fetch_one(&mut *tx).await.unwrap();
        assert_eq!(vues, 0, "{t} : aucune politique transversale pour cet accès");
    }
    tx.rollback().await.ok();
    // « Une seule fois » : la base refuse un second avertissement du même signalement, même écrit à la main.
    let second = "INSERT INTO courriel_sortant (id, compte_id, sorte, destinataire, sujet, corps, etat, tentatives, depose_le, prochain_essai_le, signalement) \
                  VALUES (gen_random_uuid(), $1::uuid, 'avertissement_violation', 'x@exemple.invalid', 's', 'c', 'en_attente', 0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, $2)";
    let refus = directe(&pool, &c, "", second, &[&c, &p.signalement]).await.unwrap_err();
    assert!(refus.contains("courriel_sortant_un_avertissement"), "{refus}");
    // Un avertissement sans signalement, un signalement sur une autre sorte : refusés.
    let sans = "INSERT INTO courriel_sortant (id, compte_id, sorte, destinataire, sujet, corps, etat, tentatives, depose_le, prochain_essai_le) \
                VALUES (gen_random_uuid(), $1::uuid, 'avertissement_violation', 'x@exemple.invalid', 's', 'c', 'en_attente', 0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)";
    assert!(directe(&pool, &c, "", sans, &[&c]).await.unwrap_err().contains("courriel_sortant_signalement_si_violation"));
    let ailleurs = "INSERT INTO courriel_sortant (id, compte_id, sorte, destinataire, sujet, corps, etat, tentatives, depose_le, prochain_essai_le, signalement) \
                    VALUES (gen_random_uuid(), $1::uuid, 'compte_existant', 'x@exemple.invalid', 's', 'c', 'en_attente', 0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 'V-x')";
    assert!(directe(&pool, &c, "", ailleurs, &[&c]).await.unwrap_err().contains("courriel_sortant_signalement_si_violation"));
    // Le texte déposé : le gabarit, la référence, rien d'autre du compte.
    let corps: String = lire_table(&pool, &c, "SELECT corps FROM courriel_sortant WHERE compte_id = $1::uuid AND sorte = 'avertissement_violation'").await;
    assert!(corps.contains(&p.signalement) && !corps.contains(&c) && !corps.contains("Awa Essai") && !corps.contains("http"));
    assert_eq!(avertissements_de(&pool, &c).await.len(), 1);
}

// ---------------------------------------------------------------------------------------------
// Story 8.2 — extraire, avec trace, les documents conservés d'un compte fermé (ADR-017, point 7).
// Ici pour les mêmes raisons que 8.1 : ses cas reposent sur la fermeture (1.6) et sur l'effacement
// à l'échéance (1.7), données antidatées. L'archive elle-même (écrite, relue par le programme
// d'essai de 1.5) est jouée sur le binaire livré : http/tests/exploitation.rs.
// ---------------------------------------------------------------------------------------------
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

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — un compte fermé qui garde une facture émise : l'extraction lit ce document (contenu figé,
// vrai fichier PDF), son échéance écrite, la date de fermeture et l'adresse de contact ; les
// sections effacées à la fermeture sont vides à la source ; la trace garde le motif, la date de la
// demande et des empreintes
async fn extraction_compte_ferme_documents_echeances_et_trace() {
    let pool = pool().await;
    let (ctx, client) = compte(&pool).await;
    let c = ctx.compte_id.clone();
    let adresse = adresse_de(&pool, &c).await;
    facture_emise(&pool, &ctx, &client).await;
    let avant = empreintes_des_documents(&pool, &c).await;
    assert_eq!(avant.len(), 1);
    assert!(fermer(&pool, &ctx).await.unwrap().is_some());

    match ExtractionsSqlx::new(pool.clone()).compte(&c).await.unwrap() {
        CompteAExtraire::Ferme(f) => {
            assert_eq!((f.adresse_de_contact.as_deref(), f.documents_effaces), (Some(adresse.as_str()), 0));
            assert!(adaptateurs::temps::lire_instant(&f.ferme_le).is_some() && f.ferme_le.ends_with('Z'), "{}", f.ferme_le);
        }
        autre => panic!("{autre:?}"),
    }
    let p = extraire(&pool, &c, None).await.unwrap();
    assert_eq!(p.copie.donnees.documents_emis.iter().map(|d| (d.id.clone(), d.empreinte_contenu.clone())).collect::<Vec<_>>(), avant);
    let d = &p.copie.donnees;
    assert!(d.entreprise.is_none() && d.identifiants_legaux.is_empty() && d.clients.is_empty() && d.prestations.is_empty() && d.brouillons.is_empty(), "effacés à la fermeture");
    assert!(p.copie.fichiers[0].octets.as_ref().is_some_and(|o| o.starts_with(b"%PDF-")) && p.copie.fichiers[0].motif_absence.is_none());
    // L'échéance écrite à la fermeture, telle que la base la garde.
    let ecrite: NaiveDate = sqlx::query_scalar("SELECT max(echeance) FROM echeance_conservation WHERE compte_id = $1::uuid").bind(&c).fetch_one(&mut *directe_compte(&pool, &c).await).await.unwrap();
    assert_eq!(p.echeances.iter().map(|e| (e.document_id.clone(), e.echeance.clone())).collect::<Vec<_>>(), vec![(avant[0].0.clone(), Some(ecrite.to_string()))]);
    assert_eq!((p.adresse_de_contact.as_deref(), p.motif.as_str(), p.documents_effaces), (Some(adresse.as_str()), MOTIF_PAR_DEFAUT, 0));
    assert_eq!(p.demande_du, jour_base(&pool, 0).await.to_string());

    assert!(traces(&pool, &c).await.is_empty(), "lire n'écrit aucune trace");
    let id = tracer(&pool, &p, b"octets de l'archive").await;
    assert!(uuid::Uuid::parse_str(&id).is_ok());
    assert_eq!(traces(&pool, &c).await, vec![(MOTIF_PAR_DEFAUT.to_string(), jour_base(&pool, 0).await, Some(empreinte(adresse.as_bytes())), 1, empreinte(b"octets de l'archive"))]);
    assert_eq!(empreintes_des_documents(&pool, &c).await, avant, "aucun document modifié");
}

/// Une transaction du login du harnais, un compte posé (lecture d'essai d'une table du propriétaire).
async fn directe_compte(pool: &PgPool, compte: &str) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT set_config('df.compte', $1, true)").bind(compte).execute(&mut *tx).await.unwrap();
    tx
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — compte actif (il a sa copie), compte inconnu, identifiant mal formé, motif vide :
// refus nommés, aucune trace ; la base elle-même refuse une trace sans motif
async fn extraction_refus_compte_ouvert_inconnu_motif_vide() {
    let pool = pool().await;
    let (ouvert, _) = compte(&pool).await;
    let (ferme, _) = compte_ferme(&pool).await;
    let x = ExtractionsSqlx::new(pool.clone());
    assert_eq!(x.compte(&ouvert.compte_id).await.unwrap(), CompteAExtraire::Ouvert);
    assert_eq!(x.compte(&nouvel_id()).await.unwrap(), CompteAExtraire::Inconnu);
    assert_eq!(x.compte("pas-un-identifiant").await.unwrap(), CompteAExtraire::Inconnu);
    assert_eq!(code_du_refus(extraire(&pool, &ouvert.compte_id, None).await), CODE_COMPTE_OUVERT);
    assert_eq!(code_du_refus(extraire(&pool, &nouvel_id(), None).await), CODE_COMPTE_INCONNU);
    assert_eq!(code_du_refus(extraire(&pool, "pas-un-identifiant", None).await), CODE_COMPTE_INCONNU);
    assert_eq!(code_du_refus(extraire(&pool, &ferme, Some("  ")).await), CODE_MOTIF);
    assert!(traces(&pool, &ouvert.compte_id).await.is_empty() && traces(&pool, &ferme).await.is_empty());
    // Écrite à la main sous le bon accès, une trace sans motif est refusée par la base.
    let sans_motif = "INSERT INTO trace_extraction (id, compte, extrait_le, motif, demande_du, documents, empreinte_archive) VALUES (gen_random_uuid(), $1::uuid, CURRENT_TIMESTAMP, '  ', CURRENT_DATE, 0, $2)";
    assert!(directe(&pool, "", "extraction", sans_motif, &[&ferme, &"0".repeat(64)]).await.is_err());
    let empreinte_fausse = "INSERT INTO trace_extraction (id, compte, extrait_le, motif, demande_du, documents, empreinte_archive) VALUES (gen_random_uuid(), $1::uuid, CURRENT_TIMESTAMP, 'm', CURRENT_DATE, 0, $2)";
    assert!(directe(&pool, "", "extraction", empreinte_fausse, &[&ferme, "awa@exemple.invalid"]).await.is_err(), "une empreinte, jamais une adresse");
    assert!(traces(&pool, &ferme).await.is_empty());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — deux extractions, deux traces ; document conservé sans fichier présentable (motif) ;
// document arrivé à échéance et effacé par 1.7 : absent, et compté ; même adresse réinscrite :
// l'extraction ne lit que le compte fermé désigné ; puis, avec 1.7 : le compte s'efface entier à
// l'échéance, **la trace reste**, et une extraction demandée après est refusée sous un code à part
async fn extraction_deux_traces_document_echu_reinscrit_et_apres_effacement() {
    let pool = pool().await;
    // Un compte fermé qui garde un document échu (an 2000), un document du jour, et un document en
    // attente de certification, sans durée de conservation figée : pas de fichier présentable, et
    // aucune échéance écrite.
    let (ctx, _) = compte(&pool).await;
    let c = ctx.compte_id.clone();
    let adresse = adresse_de(&pool, &c).await;
    let echu = document_ancien(&pool, &c, "facture", an(2000, 1, 31), Some(12), None).await;
    let du_jour = document_ancien(&pool, &c, "facture", jour_base(&pool, 0).await, Some(duree_du_profil()), None).await;
    let attente = document_direct(&pool, &ctx, "facture", "en_attente_de_certification").await;
    assert!(fermer(&pool, &ctx).await.unwrap().is_some());
    // La même adresse, réinscrite : un compte neuf, avec ses propres données.
    let reinscrit = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&Adresse::new(&adresse).unwrap(), "$argon2id$essai", T0).await.unwrap();
    let ctx_neuf = Contexte { compte_id: reinscrit.clone(), session_id: nouvel_id() };
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }.executer(&ctx_neuf, None, &SaisieEntreprise { nom: "Atelier réinscrit".into(), ..Default::default() }).await.unwrap();

    let p1 = extraire(&pool, &c, None).await.unwrap();
    let mut attendus = vec![echu.clone(), du_jour.clone(), attente.clone()];
    attendus.sort();
    // L'ordre de l'archive est celui de la copie de 1.5 (par date d'émission) : on compare l'ensemble.
    let mut lus = p1.copie.donnees.documents_emis.iter().map(|d| d.id.clone()).collect::<Vec<_>>();
    lus.sort();
    assert_eq!(lus, attendus);
    assert_eq!(p1.echeances.iter().map(|e| e.document_id.clone()).collect::<Vec<_>>(), p1.copie.donnees.documents_emis.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), "une échéance par document, dans l'ordre des documents");
    let fichier = p1.copie.fichiers.iter().find(|f| f.document_id == attente).unwrap();
    assert_eq!((fichier.chemin.as_deref(), fichier.octets.is_some(), fichier.motif_absence.as_deref()), (None, false, Some(domaine::copie::MOTIF_NON_EMIS)), "sans fichier présentable : le motif le dit");
    for e in &p1.echeances {
        assert_eq!(e.echeance.is_some(), e.document_id != attente, "durée non renseignée : aucune échéance écrite, et aucune inventée");
    }
    assert_eq!(p1.echeances.len(), 3);
    assert!(p1.copie.donnees.entreprise.is_none(), "rien du compte réinscrit à la même adresse");
    assert_eq!(code_du_refus(extraire(&pool, &reinscrit, None).await), CODE_COMPTE_OUVERT);
    tracer(&pool, &p1, b"un").await;
    tracer(&pool, &extraire(&pool, &c, Some("décision écrite de l'éditeur, dossier 12")).await.unwrap(), b"deux").await;
    let t = traces(&pool, &c).await;
    // Deux traces écrites dans la même seconde n'ont pas d'ordre entre elles (l'instant est à la
    // seconde, puis l'identifiant, tiré au hasard) : on compare l'ensemble.
    let mut lues = t.iter().map(|x| (x.0.as_str(), x.3, x.4.clone())).collect::<Vec<_>>();
    lues.sort();
    let mut attendues = vec![(MOTIF_PAR_DEFAUT, 3, empreinte(b"un")), ("décision écrite de l'éditeur, dossier 12", 3, empreinte(b"deux"))];
    attendues.sort();
    assert_eq!(lues, attendues);

    // 1.7 passe : le document échu s'efface, l'autre reste. L'extraction le dit.
    assert_eq!(passer(&pool, &c).await, BilanCompte { documents_effaces: 1, echeances_allongees: 0, compte_efface: false });
    let p2 = extraire(&pool, &c, None).await.unwrap();
    let mut restent = p2.copie.donnees.documents_emis.iter().map(|d| d.id.clone()).collect::<Vec<_>>();
    restent.sort();
    let mut gardes = vec![du_jour.clone(), attente.clone()];
    gardes.sort();
    assert_eq!((restent, p2.documents_effaces), (gardes, 1), "le document échu est absent, et c'est compté");
    assert_eq!(p2.echeances.len(), 2);
    assert_eq!(traces(&pool, &c).await, t, "l'effacement d'un document ne touche à aucune trace");

    // Un compte fermé qui ne garde qu'un document échu : extrait et tracé, puis effacé entier.
    let (ctx, _) = compte(&pool).await;
    let parti = ctx.compte_id.clone();
    document_ancien(&pool, &parti, "facture", an(2000, 1, 31), Some(12), None).await;
    assert!(fermer(&pool, &ctx).await.unwrap().is_some());
    tracer(&pool, &extraire(&pool, &parti, None).await.unwrap(), b"avant l'effacement").await;
    let avant = traces(&pool, &parti).await;
    assert_eq!(avant.len(), 1);
    assert_eq!(passer(&pool, &parti).await, BilanCompte { documents_effaces: 1, echeances_allongees: 0, compte_efface: true });
    assert_eq!(fiche(&pool, &parti).await, None, "la ligne du compte est partie");
    assert_eq!(traces(&pool, &parti).await, avant, "la trace survit à l'effacement du compte");
    // Demandée après l'effacement : refus à part, ni « inconnu », ni archive vide ; aucune trace de plus.
    assert_eq!(ExtractionsSqlx::new(pool.clone()).compte(&parti).await.unwrap(), CompteAExtraire::Efface { documents: 1 });
    assert_eq!(code_du_refus(extraire(&pool, &parti, None).await), CODE_COMPTE_EFFACE);
    assert_eq!(traces(&pool, &parti).await, avant);
    // La trace d'un compte effacé ne se réécrit pas davantage qu'une autre.
    assert!(directe(&pool, "", "extraction", "DELETE FROM trace_extraction WHERE compte = $1::uuid", &[&parti]).await.is_err());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — accès énuméré (S0.9) ; `trace_extraction` est globale, en ajout seul, jamais effacée
// (ni modifiée, ni supprimée, ni vidée, même sous son propre accès) ; le propriétaire d'un compte
// n'y voit et n'y écrit rien, les autres accès de plateforme non plus ; elle ne porte aucune adresse
// en clair ; l'extraction ne dépose aucun courriel et ne modifie aucun document ; cet accès ne lit
// le journal des effacements qu'en lecture
async fn extraction_acces_enumere_trace_en_ajout_seul_et_cloisonnee() {
    let pool = pool().await;
    assert!(AccesPlateforme::Extraction.raison().contains("documents conservés") && AccesPlateforme::Extraction.raison().contains("ajout seul"));
    assert!(adaptateurs::proprietaire::tables_globales().iter().any(|(t, r)| *t == "trace_extraction" && r.len() > 40));
    assert!(!EFFACEES.contains(&"trace_extraction") && !GARDEES.contains(&"trace_extraction"), "elle n'appartient à aucun compte : ni effacée, ni gardée avec lui");
    let (c, _) = compte_ferme(&pool).await;
    let adresse = fiche(&pool, &c).await.unwrap().2.unwrap();
    let avant = empreintes_des_documents(&pool, &c).await;
    let courriels = "SELECT count(*) FROM courriel_sortant";
    let file_avant: i64 = sqlx::query_scalar(courriels).fetch_one(&mut *directe_plateforme(&pool, "envoi_courriels").await).await.unwrap();
    let p = extraire(&pool, &c, None).await.unwrap();
    tracer(&pool, &p, b"archive").await;
    let file_apres: i64 = sqlx::query_scalar(courriels).fetch_one(&mut *directe_plateforme(&pool, "envoi_courriels").await).await.unwrap();
    assert_eq!(file_apres, file_avant, "aucun courriel, rien dans la file");
    assert_eq!(empreintes_des_documents(&pool, &c).await, avant, "aucun document modifié");

    // La ligne entière, relue : aucune adresse en clair, l'empreinte seule.
    let ligne: String = sqlx::query_scalar("SELECT row_to_json(t)::text FROM trace_extraction t WHERE compte = $1::uuid").bind(&c).fetch_one(&mut *directe_plateforme(&pool, "extraction").await).await.unwrap();
    assert!(!ligne.contains('@') && !ligne.contains(&adresse) && ligne.contains(&empreinte(adresse.as_bytes())), "{ligne}");

    // En ajout seul, même sous l'accès qui l'écrit.
    for interdit in ["UPDATE trace_extraction SET motif = 'réécrit' WHERE compte = $1::uuid", "DELETE FROM trace_extraction WHERE compte = $1::uuid"] {
        let refus = directe(&pool, "", "extraction", interdit, &[&c]).await.unwrap_err();
        assert!(refus.contains("ajout seul"), "{refus}");
    }
    assert!(directe(&pool, "", "extraction", "TRUNCATE trace_extraction", &[]).await.is_err());
    assert_eq!(traces(&pool, &c).await.len(), 1);

    // Le propriétaire du compte, et un autre : rien à voir, rien à écrire.
    let (autre, _) = compte(&pool).await;
    let insertion = "INSERT INTO trace_extraction (id, compte, extrait_le, motif, demande_du, documents, empreinte_archive) VALUES (gen_random_uuid(), $1::uuid, CURRENT_TIMESTAMP, 'm', CURRENT_DATE, 0, $2)";
    let zeros = "0".repeat(64);
    for compte_pose in [c.as_str(), autre.compte_id.as_str()] {
        let mut tx = transaction_proprietaire(&pool, compte_pose).await.unwrap();
        let vues = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM trace_extraction").fetch_one(&mut *tx).await;
        tx.rollback().await.ok();
        assert!(matches!(vues, Ok(0) | Err(_)), "le propriétaire ne voit aucune trace : {vues:?}");
        let mut tx = transaction_proprietaire(&pool, compte_pose).await.unwrap();
        let ecrite = sqlx::query(insertion).bind(&c).bind(&zeros).execute(&mut *tx).await;
        tx.rollback().await.ok();
        assert!(ecrite.is_err(), "le propriétaire n'écrit aucune trace");
    }
    // Les autres accès de plateforme n'y écrivent pas ; sans accès : rien n'est visible.
    for acces in ["", "effacement", "violation", "fermeture", "envoi_courriels"] {
        assert!(directe(&pool, "", acces, insertion, &[&c, &zeros]).await.is_err(), "{acces:?}");
    }
    let sans_acces: i64 = sqlx::query_scalar("SELECT count(*) FROM trace_extraction").fetch_one(&mut *directe_plateforme(&pool, "").await).await.unwrap();
    assert_eq!(sans_acces, 0);
    // L'accès « extraction » lit le journal des effacements, il n'y écrit pas ; il ne voit aucune table du propriétaire.
    let au_journal = "INSERT INTO journal_effacement (compte, document, type_document, echeance, efface_le) VALUES ($1::uuid, gen_random_uuid(), 'facture', CURRENT_DATE - 2, CURRENT_DATE)";
    assert!(directe(&pool, "", "extraction", au_journal, &[&c]).await.is_err());
    let mut tx = directe_plateforme(&pool, "extraction").await;
    for t in ["document_emis", "echeance_conservation", "paiement", "courriel_sortant"] {
        let vues: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {t}")).fetch_one(&mut *tx).await.unwrap();
        assert_eq!(vues, 0, "{t}");
    }
    tx.rollback().await.ok();
    // 8.1 : la trace nomme un compte ; une violation qui la touche touche ce compte.
    let r = relever(&pool, &perimetre(vec![("trace_extraction", Portee::Tout)])).await;
    assert!(r.comptes.iter().any(|x| x.id == c) && !r.comptes.iter().any(|x| x.id == autre.compte_id));
    assert_eq!(traces(&pool, &c).await.len(), 1);
}
