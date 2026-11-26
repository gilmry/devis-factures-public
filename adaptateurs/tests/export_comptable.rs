//! Story 7.5 — exporter les factures d'une période pour son comptable, sur PostgreSQL réel —
//! `#[ignore]` : joué par le gate `integration`, dans les deux modes d'isolation. Des factures et des
//! avoirs émis par le chemin du service entier (aides reprises de `avoirs.rs`), puis l'export de leur
//! période : une ligne par document, les montants de l'instantané au chiffre près, l'état de paiement
//! déduit des paiements et des avoirs, le fichier présentable de chacun, l'archive relue complète ;
//! jamais rien d'un autre compte, d'un autre type de document, ni d'un jour hors de la période.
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

use adaptateurs::archive;
use adaptateurs::export_comptable::{archive_de, montants_figes, DocumentsDeLaPeriodeSqlx};
use adaptateurs::paiements::DepotPaiementsSqlx;
use adaptateurs::rendu::RenduTypst;
use adaptateurs::RealClock;
use application::export_comptable::{ExportProduit, ExporterPeriode};
use application::paiements::NoterPaiement;
use coeur::paiement::moyens_de_paiement;
use domaine::calendrier::plus_jours;
use domaine::copie::{nom_sur, MOTIF_NON_EMIS};
use domaine::export_comptable::{colonnes, DocumentsDeLaPeriode, Periode, MESSAGE_TROP_LONGUE};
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
async fn payer(pool: &PgPool, ctx: &Contexte, f: &str, somme: &str) {
    let (p, _) = profil();
    let moyen = moyens_de_paiement(p, date()).remove(0).cle;
    let depot = DepotPaiementsSqlx::new(pool.clone());
    NoterPaiement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot }
        .executer(ctx, f, &SaisiePaiement { date: date().to_string(), somme: somme.into(), moyen, note: None }, &nouvel_id())
        .await
        .unwrap();
}

/// Un document écrit directement à partir d'un document du compte (aucun chemin du service ne le fait
/// ici) : de type et d'état donnés, émis `decalage` jours après lui.
async fn document_direct(pool: &PgPool, ctx: &Contexte, type_document: &str, etat: &str, decalage: i32) -> String {
    let id = nouvel_id();
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    sqlx::query(
        "INSERT INTO document_emis (id, compte_id, type_document, etat, emis_le, fuseau, base_des_fuseaux, profil_code, profil_revision, profil_empreinte, coeur_version, coeur_empreinte, monnaie, instantane, empreinte_contenu) \
         SELECT $2::uuid, $1::uuid, $3, $4, emis_le + $5::int, fuseau, base_des_fuseaux, profil_code, profil_revision, profil_empreinte, coeur_version, coeur_empreinte, monnaie, '{}', encode(sha256('{}'::bytea), 'hex') \
         FROM document_emis WHERE compte_id = $1::uuid ORDER BY emis_le LIMIT 1",
    )
    .bind(&ctx.compte_id)
    .bind(&id)
    .bind(type_document)
    .bind(etat)
    .bind(decalage)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    id
}

/// La ligne d'un type et d'une référence : sans préfixe réglé, une facture et un avoir portent le
/// même rang, donc la même référence ; c'est le type qui les distingue (comme dans le nom du fichier).
fn valeur<'a>(e: &'a ExportProduit, type_document: &str, reference: Option<&str>) -> &'a domaine::export_comptable::LigneExport {
    e.lignes.iter().find(|l| l.type_document == type_document && l.reference.as_deref() == reference).unwrap_or_else(|| panic!("ligne {type_document} {reference:?} absente"))
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — un jour avec deux factures et un avoir : une ligne par document, le plus ancien d'abord ; les
// montants sont ceux de l'instantané, au chiffre près ; l'avoir nomme la facture qu'il corrige ; l'état
// de paiement se déduit des paiements et des avoirs ; chaque document a son fichier PDF ; l'archive
// écrite se relit complète, avec son tableau et la liste des colonnes
async fn un_jour_factures_et_avoir() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f1 = facture_emise(&pool, &a, &client).await;
    let f2 = facture_emise(&pool, &a, &client).await;
    let (d1, d2) = (etat(&pool, &a, &f1).await.2.unwrap(), etat(&pool, &a, &f2).await.2.unwrap());
    payer(&pool, &a, &f1, "100").await;
    let AvoirEmis::Emis(av) = crediter(&pool, &a, &f2, &nouvel_id(), &lignes("1")).await.unwrap() else { panic!("émis") };
    let (jour, ref1, i1) = garde(&pool, &a, &d1).await;
    let (_, ref2, i2) = garde(&pool, &a, &d2).await;
    let (_, ref_avoir, i_avoir) = garde(&pool, &a, av.id().as_str()).await;
    let e = exporter(&pool, &a, &jour, &jour).await.unwrap();
    assert_eq!(e.nom, format!("export-comptable-{jour}-{jour}.zip"));
    assert_eq!(e.lignes.len(), 3, "deux factures et un avoir");
    assert_eq!(e.lignes.iter().map(|l| l.type_document.as_str()).filter(|t| *t == "avoir").count(), 1);
    for (type_document, reference, instantane) in [("facture", &ref1, &i1), ("facture", &ref2, &i2), ("avoir", &ref_avoir, &i_avoir)] {
        let l = valeur(&e, type_document, reference.as_deref());
        let m = montants_figes(instantane).expect("montants de l'instantané");
        let brut: serde_json::Value = serde_json::from_str(instantane).unwrap();
        assert_eq!((l.total_hors_taxe, l.total_du), (brut["montants"]["total_hors_taxe"].as_i64(), brut["montants"]["total_du"].as_i64()), "au chiffre près");
        assert_eq!((l.monnaie.as_deref(), l.decimales, l.total_taxe, l.net_a_payer_attendu), (Some(m.monnaie.as_str()), Some(m.decimales), m.total_taxe, m.net_a_payer));
        assert_eq!(l.date_emission, jour);
        assert_eq!(l.client.as_deref(), Some("Awa Essai"));
        assert!(l.fichier.as_deref().is_some_and(|c| c.starts_with("documents/") && nom_sur(c)), "{:?} {:?}", l.fichier, l.motif_absence_fichier);
    }
    let avoir = valeur(&e, "avoir", ref_avoir.as_deref());
    assert_eq!((avoir.document_origine.as_deref(), avoir.etat_paiement.as_deref()), (ref2.as_deref(), None), "l'avoir nomme sa facture, et ne s'encaisse pas");
    assert!(avoir.total_du.is_some_and(|t| t > 0), "les montants d'un avoir sont écrits tels qu'il les porte");
    assert_eq!(valeur(&e, "facture", ref1.as_deref()).etat_paiement.as_deref(), Some("payee_en_partie"));
    assert_eq!(valeur(&e, "facture", ref2.as_deref()).etat_paiement.as_deref(), Some("non_payee"));
    assert_eq!(valeur(&e, "facture", ref1.as_deref()).document_origine, None, "une facture sans devis n'a pas d'origine");
    assert_eq!(e.fichiers.len(), 3);
    assert!(e.fichiers.iter().all(|f| f.octets.starts_with(b"%PDF-")));
    let relue = archive::relire(&archive_de(&e).unwrap()).unwrap();
    assert_eq!(relue.entrees.len(), 5, "texte, tableau et trois fichiers");
    assert_eq!(relue.manifeste["colonnes"], serde_json::json!(colonnes()));
    let tableau = String::from_utf8(relue.entree("documents.csv").unwrap().octets.clone()).unwrap();
    assert_eq!(tableau.matches("\r\n").count(), 4, "la ligne des colonnes et trois documents");
    assert!(tableau.contains(ref1.as_deref().unwrap()) && tableau.contains(";payee_en_partie;"));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — période mal formée, à l'envers ou de plus de 366 jours : refusée, nommée ; un devis émis
// n'est pas exporté ; un identifiant de compte illisible ne lit rien
async fn periode_refusee_et_devis_exclus() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let d = etat(&pool, &a, &f).await.2.unwrap();
    let (jour, reference, _) = garde(&pool, &a, &d).await;
    for (du, au) in [("hier", jour.as_str()), (jour.as_str(), "2000-01-01"), ("2026-01-01", "2027-01-02")] {
        assert!(matches!(exporter(&pool, &a, du, au).await, Err(ErreurApplication::Validation(_))), "{du} {au}");
    }
    assert_eq!(exporter(&pool, &a, "2026-01-01", "2027-01-02").await.unwrap_err(), ErreurApplication::Validation(vec![MESSAGE_TROP_LONGUE.into()]));
    document_direct(&pool, &a, "devis", "emis", 0).await;
    let e = exporter(&pool, &a, &jour, &jour).await.unwrap();
    assert_eq!(e.lignes.iter().map(|l| (l.type_document.as_str(), l.reference.clone())).collect::<Vec<_>>(), [("facture", reference)], "le devis n'est pas exporté");
    let p = Periode::lire(&jour, &jour).unwrap();
    assert!(DocumentsDeLaPeriodeSqlx { pool: pool.clone() }.lire("pas-un-uuid", &p).await.is_err());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — facture annulée par l'avoir de tout son reste (« annule », quel que soit son paiement) ;
// document en attente de certification (ligne sans fichier, motif) ; bornes de la période comprises :
// un document du lendemain n'entre que si la fin l'atteint ; période sans document : export valide et vide
async fn annulee_en_attente_et_bornes() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let d = etat(&pool, &a, &f).await.2.unwrap();
    payer(&pool, &a, &f, "1").await;
    crediter(&pool, &a, &f, &nouvel_id(), &Credit::Reste { motif: Some("Annulation".into()) }).await.unwrap();
    let (jour, reference, _) = garde(&pool, &a, &d).await;
    let lendemain = plus_jours(DateCalendaire::analyser(&jour).unwrap(), 1).unwrap().to_string();
    let veille = { let mut tx = transaction_proprietaire(&pool, &a.compte_id).await.unwrap(); let v: String = sqlx::query_scalar("SELECT ($1::date - 1)::text").bind(&jour).fetch_one(&mut *tx).await.unwrap(); tx.commit().await.unwrap(); v };
    document_direct(&pool, &a, "facture", "en_attente_de_certification", 1).await;
    let e = exporter(&pool, &a, &jour, &jour).await.unwrap();
    assert_eq!(e.lignes.len(), 2, "la facture et son avoir ; pas le document du lendemain");
    assert_eq!(valeur(&e, "facture", reference.as_deref()).etat_paiement.as_deref(), Some("annule"));
    let e = exporter(&pool, &a, &veille, &lendemain).await.unwrap();
    assert_eq!(e.lignes.len(), 3, "bornes comprises");
    let attente = e.lignes.last().unwrap();
    assert_eq!((attente.date_emission.as_str(), attente.fichier.as_deref(), attente.motif_absence_fichier.as_deref()), (lendemain.as_str(), None, Some(MOTIF_NON_EMIS)));
    assert_eq!((attente.monnaie.as_deref(), attente.total_du, attente.etat_paiement.as_deref()), (None, None, None), "rien d'inventé pour un instantané sans montants");
    assert_eq!(exporter(&pool, &a, &lendemain, &lendemain).await.unwrap().lignes.len(), 1);
    let vide = exporter(&pool, &a, &veille, &veille).await.unwrap();
    assert!(vide.lignes.is_empty() && vide.fichiers.is_empty());
    let relue = archive::relire(&archive_de(&vide).unwrap()).unwrap();
    assert_eq!((relue.entrees.len(), relue.manifeste["documents"].as_u64()), (2, Some(0)), "un export valide et vide");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — l'export de B ne porte rien de A, celui de A rien de B (références, clients, fichiers) ;
// la lecture est une transaction en lecture seule ; un nom de client qui commence par un signe de
// formule sort neutralisé dans le tableau ; aucun secret du compte dans l'archive
async fn cloisonnement_lecture_seule_et_formule() {
    let pool = pool().await;
    let (a, client_a) = compte(&pool).await;
    let (b, _) = compte(&pool).await;
    let hostile = nouvel_id();
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }
        .executer(&b, &hostile, &SaisieClient { nom: "=SOMME(1;2)".into(), type_client: Some(TypeDeClient::Entreprise), ..Default::default() })
        .await
        .unwrap();
    let fa = facture_emise(&pool, &a, &client_a).await;
    let fb = facture_emise(&pool, &b, &hostile).await;
    let (da, db) = (etat(&pool, &a, &fa).await.2.unwrap(), etat(&pool, &b, &fb).await.2.unwrap());
    let (jour, _, _) = garde(&pool, &a, &da).await;
    let (jour_b, _, _) = garde(&pool, &b, &db).await;
    let (ea, eb) = (exporter(&pool, &a, &jour, &jour).await.unwrap(), exporter(&pool, &b, &jour_b, &jour_b).await.unwrap());
    assert_eq!((ea.lignes.len(), eb.lignes.len()), (1, 1));
    assert_eq!((ea.lignes[0].client.as_deref(), eb.lignes[0].client.as_deref()), (Some("Awa Essai"), Some("=SOMME(1;2)")));
    let lus_a = DocumentsDeLaPeriodeSqlx { pool: pool.clone() }.lire(&a.compte_id, &Periode::lire(&jour, &jour).unwrap()).await.unwrap();
    assert_eq!(lus_a.documents.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), [da.as_str()], "A ne lit que son document");
    assert_eq!(lus_a.pays.as_deref(), Some(profil().0.code()));
    let (ta, tb) = (archive_de(&ea).unwrap(), archive_de(&eb).unwrap());
    let csv = |o: &[u8]| String::from_utf8(archive::relire(o).unwrap().entree("documents.csv").unwrap().octets.clone()).unwrap();
    assert!(csv(&tb).contains(";\"'=SOMME(1;2)\";"), "formule neutralisée : {}", csv(&tb));
    assert!(!csv(&ta).contains("SOMME") && !csv(&tb).contains("Awa Essai"));
    assert!(!csv(&ta).contains("argon2") && !format!("{:?}", ea.lignes).contains("argon2"));
    // La transaction de la lecture refuse toute écriture (la même que celle de la copie, 1.5).
    let mut tx = adaptateurs::proprietaire::transaction_proprietaire_lecture(&pool, &a.compte_id).await.unwrap();
    let err = sqlx::query("UPDATE client SET notes = 'x' WHERE compte_id = $1::uuid").bind(&a.compte_id).execute(&mut *tx).await.unwrap_err();
    assert!(err.to_string().contains("read-only"), "{err}");
    tx.rollback().await.ok();
}
