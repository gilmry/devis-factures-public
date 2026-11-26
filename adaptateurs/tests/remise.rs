//! Stories 5.1 et 5.4 sur PostgreSQL réel — `#[ignore]` : joué par le gate `integration`, **dans les
//! deux modes d'isolation**, login sans privilège. Comptes neufs à chaque test, devis envoyés par le
//! vrai cas d'usage et le profil livré (aucun littéral de pays). **Aucun vrai courriel** : la tâche
//! d'envoi confie ses messages à un transport de capture, en mémoire.
//!
//! 5.1 : le document à remettre d'un devis, lu dans la transaction du propriétaire avec l'image figée
//! qu'il cite, rendu en PDF. 5.4 : la remise par courriel, déposée avec l'identifiant du document ; la
//! tâche d'envoi fabrique le fichier, le joint, ne le garde pas, et écrit la trace (`trace_remise`, en
//! ajout seul).
use std::io::Cursor;
use std::sync::{Arc, Mutex};

use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::courriel::{vider_boite, CourrielSortant, Facteur};
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::identite_coeur::identite;
use adaptateurs::image::TraitementImageNatif;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::proprietaire::transaction_proprietaire;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use adaptateurs::remise::DepotRemisesSqlx;
use adaptateurs::rendu::{rendre_maintenant, DocumentsARemettreSqlx, RenduTypst};
use application::chiffrage::regle_pour;
use application::clients::CreerClient;
use application::entreprise::EnregistrerEntreprise;
use application::envoi::EnvoyerDevis;
use application::identite::Contexte;
use application::logo::{DeposerLogo, RetirerLogo};
use application::reglage::{profil_offert, ChoisirPaysEtRegime, SaisieReglage};
use application::remise::{ErreurRemise, ListerRemisesDevis, RemettreDevisParCourriel};
use application::rendu::{ErreurFichier, ObtenirFichierDevis};
use application::ErreurApplication;
use coeur::commun::{DateCalendaire, QuantiteExacte};
use coeur::profil::{CatalogueProfils, Profil};
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, LigneDevis, MontantDeLigne};
use domaine::ecriture::DepotVersionne;
use domaine::entreprise::SaisieEntreprise;
use domaine::identite::Adresse;
use domaine::logo::TypeImage;
use domaine::remise::EtatRemise;
use domaine::rendu::{DevisARemettre, DocumentsARemettre, FICHIER_OCTETS_MAX_DEFAUT};
use image::{DynamicImage, ImageBuffer, ImageFormat, Rgba};
use sha2::{Digest, Sha256};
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
    let p = cat.profil(cat.codes()[0]).unwrap();
    let regime = profil_offert(p, date())
        .regimes
        .into_iter()
        .map(|r| r.id)
        .find(|r| regle_pour(p, r, date()).is_some_and(|g| g.impose.is_some() || !g.traitements.is_empty()))
        .expect("un régime envoyable au profil livré");
    (p, regime)
}

/// Un compte neuf : entreprise nommée, pays et régime du profil livré, un client (avec ou sans
/// adresse électronique). Rend (contexte, client, adresse du compte).
async fn compte(pool: &PgPool, adresse_client: Option<&str>) -> (Contexte, String, String) {
    let adresse = format!("remise-{}@exemple.invalid", uuid::Uuid::new_v4());
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&Adresse::new(&adresse).unwrap(), "$argon2id$essai", 1_800_000_000).await.unwrap();
    let ctx = Contexte { compte_id: id, session_id: nouvel_id() };
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(&ctx, None, &SaisieEntreprise { nom: "Atelier de la remise".into(), ..Default::default() })
        .await
        .unwrap();
    let (p, regime) = profil();
    ChoisirPaysEtRegime { depot: &DepotReglagesSqlx::new(pool.clone()), catalogue: catalogue_livre(), date: date(), documents: &DepotDocumentsEmisSqlx::new(pool.clone()) }
        .executer(&ctx, Some(1), &SaisieReglage { pays: p.code().into(), regime, declarations: vec![] })
        .await
        .unwrap();
    let client = nouvel_id();
    let saisie = SaisieClient { nom: "Awa Essai".into(), type_client: Some(TypeDeClient::Entreprise), adresse_electronique: adresse_client.map(Into::into), ..Default::default() };
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }.executer(&ctx, &client, &saisie).await.unwrap();
    (ctx, client, adresse)
}

/// Un brouillon complet du compte (`n` lignes), posé par le dépôt ; rend son identifiant.
async fn brouillon(pool: &PgPool, ctx: &Contexte, client: &str, n: usize) -> String {
    let (p, regime) = profil();
    let regle = regle_pour(p, &regime, date()).unwrap();
    let traitement = if regle.impose.is_some() { None } else { regle.traitements.first().map(|t| t.id.clone()) };
    let ligne = |i: usize| {
        LigneDevis::relue(format!("Pose de carrelage, pièce {i}"), QuantiteExacte::analyser("2.5").unwrap(), Some("m²".into()))
            .avec_prix(Some(MontantDeLigne::relu(150_000, regle.monnaie.code.clone())), None)
            .avec_traitement(traitement.clone(), None)
    };
    let b = BrouillonDeDevis::relu(Some(client.into()), (1..=n).map(ligne).collect(), Some(DateCalendaire::analyser("2026-12-31").unwrap()), None, None);
    let id = nouvel_id();
    DepotDevisSqlx::new(pool.clone()).inserer_si_absente(&ctx.compte_id, &id, &b).await.unwrap();
    id
}

async fn envoyer(pool: &PgPool, ctx: &Contexte, id: &str) {
    let (devis, envoi, logos, reglages) = (DepotDevisSqlx::new(pool.clone()), DepotEnvoiSqlx::new(pool.clone()), DepotLogosSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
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
    .executer(ctx, id, Some(1), &nouvel_id())
    .await
    .unwrap();
}

fn png(couleur: u8) -> Vec<u8> {
    let img = DynamicImage::ImageRgba8(ImageBuffer::from_pixel(40, 20, Rgba([couleur, 10, 10, 255])));
    let mut p = Vec::new();
    img.write_to(&mut Cursor::new(&mut p), ImageFormat::Png).unwrap();
    p
}

fn obtenir<'a>(documents: &'a DocumentsARemettreSqlx, octets_max: usize) -> ObtenirFichierDevis<'a, DocumentsARemettreSqlx, RenduTypst> {
    ObtenirFichierDevis { documents, rendu: &RenduTypst, octets_max }
}

/// Transport de capture : garde ce qu'on lui confie (aucun envoi réel).
#[derive(Clone, Default)]
struct Capture {
    recus: Arc<Mutex<Vec<CourrielSortant>>>,
}
impl Facteur for Capture {
    async fn envoyer(&self, c: &CourrielSortant) -> Result<(), String> {
        self.recus.lock().unwrap().push(c.clone());
        Ok(())
    }
}

fn empreinte(o: &[u8]) -> String {
    format!("{:x}", Sha256::digest(o))
}

// --- Story 5.1 -------------------------------------------------------------------------------------

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — la version à remettre d'un devis envoyé : un vrai PDF, nommé `devis-<référence>.pdf`,
// identique au bit près d'une demande à l'autre ; @edge : remis sans logo (envoyé avant tout dépôt)
async fn r51_happy_fichier_du_devis_envoye() {
    let pool = pool().await;
    let (ctx, client, _) = compte(&pool, None).await;
    let id = brouillon(&pool, &ctx, &client, 1).await;
    envoyer(&pool, &ctx, &id).await;
    let documents = DocumentsARemettreSqlx::new(pool.clone());
    let DevisARemettre::Emis(d) = documents.du_devis(&ctx.compte_id, &id).await.unwrap() else { panic!("devis émis attendu") };
    assert!(d.logo.is_none(), "envoyé avant tout dépôt de logo : sans logo");
    let reference = d.reference.clone().expect("référence attribuée à l'envoi");
    let a = obtenir(&documents, FICHIER_OCTETS_MAX_DEFAUT).executer(&ctx, &id).await.unwrap();
    let b = obtenir(&documents, FICHIER_OCTETS_MAX_DEFAUT).executer(&ctx, &id).await.unwrap();
    assert_eq!(a.nom, format!("devis-{reference}.pdf"));
    assert!(a.octets.starts_with(b"%PDF-"));
    assert_eq!(a, b, "deux demandes, le même fichier au bit près");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — un brouillon n'a pas de version à remettre ; un devis absent : introuvable
async fn r51_negative_brouillon_et_absent() {
    let pool = pool().await;
    let (ctx, client, _) = compte(&pool, None).await;
    let id = brouillon(&pool, &ctx, &client, 1).await;
    let documents = DocumentsARemettreSqlx::new(pool.clone());
    assert_eq!(documents.du_devis(&ctx.compte_id, &id).await.unwrap(), DevisARemettre::Brouillon);
    assert!(matches!(obtenir(&documents, FICHIER_OCTETS_MAX_DEFAUT).executer(&ctx, &id).await, Err(ErreurFichier::Refusee(_))));
    assert_eq!(obtenir(&documents, FICHIER_OCTETS_MAX_DEFAUT).executer(&ctx, &nouvel_id()).await, Err(ErreurFichier::Application(ErreurApplication::Introuvable)));
    assert_eq!(obtenir(&documents, FICHIER_OCTETS_MAX_DEFAUT).executer(&ctx, "pas-un-uuid").await, Err(ErreurFichier::Application(ErreurApplication::Introuvable)));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — logo remplacé puis retiré après l'envoi : le document garde l'image figée à son émission ;
// plusieurs pages ; borne de taille dépassée : refusée, nommée
async fn r51_edge_logo_fige_pages_et_borne() {
    let pool = pool().await;
    let (ctx, client, _) = compte(&pool, None).await;
    let logos = DepotLogosSqlx::new(pool.clone());
    let l1 = DeposerLogo { logos: &logos, traitement: &TraitementImageNatif }.executer(&ctx, "image/png", &png(50)).await.unwrap();
    let id = brouillon(&pool, &ctx, &client, 60).await;
    envoyer(&pool, &ctx, &id).await;
    DeposerLogo { logos: &logos, traitement: &TraitementImageNatif }.executer(&ctx, "image/png", &png(200)).await.unwrap();
    RetirerLogo { logos: &logos }.executer(&ctx).await.unwrap();
    let documents = DocumentsARemettreSqlx::new(pool.clone());
    let DevisARemettre::Emis(d) = documents.du_devis(&ctx.compte_id, &id).await.unwrap() else { panic!("devis émis attendu") };
    let logo = d.logo.clone().expect("logo figé à l'émission");
    assert_eq!((logo.type_image, logo.octets), (TypeImage::Png, l1.octets));
    let f = obtenir(&documents, FICHIER_OCTETS_MAX_DEFAUT).executer(&ctx, &id).await.unwrap();
    assert_eq!(f.octets, rendre_maintenant(&d, catalogue_livre()).unwrap(), "le fichier est le rendu de l'instantané et de l'image figée");
    assert!(lopdf::Document::load_mem(&f.octets).unwrap().get_pages().len() >= 2, "60 lignes : plusieurs pages");
    assert!(matches!(obtenir(&documents, 1024).executer(&ctx, &id).await, Err(ErreurFichier::TropLourd(m)) if m.contains("taille permise")));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — le devis d'un autre compte : absent, à l'identique (ni son fichier, ni son document)
async fn r51_security_devis_d_un_autre() {
    let pool = pool().await;
    let (a, client, _) = compte(&pool, None).await;
    let (b, _, _) = compte(&pool, None).await;
    let id = brouillon(&pool, &a, &client, 1).await;
    envoyer(&pool, &a, &id).await;
    let documents = DocumentsARemettreSqlx::new(pool.clone());
    assert_eq!(documents.du_devis(&b.compte_id, &id).await.unwrap(), DevisARemettre::Absent);
    let DevisARemettre::Emis(d) = documents.du_devis(&a.compte_id, &id).await.unwrap() else { panic!() };
    assert_eq!(documents.document(&b.compte_id, &d.id).await.unwrap(), None);
    assert_eq!(obtenir(&documents, FICHIER_OCTETS_MAX_DEFAUT).executer(&b, &id).await, Err(ErreurFichier::Application(ErreurApplication::Introuvable)));
}

// --- Story 5.4 -------------------------------------------------------------------------------------

fn remettre<'a>(documents: &'a DocumentsARemettreSqlx, remises: &'a DepotRemisesSqlx) -> RemettreDevisParCourriel<'a, DocumentsARemettreSqlx, RenduTypst, DepotRemisesSqlx> {
    RemettreDevisParCourriel { documents, rendu: &RenduTypst, remises, octets_max: FICHIER_OCTETS_MAX_DEFAUT }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — la remise jouée par la tâche d'envoi avec un transport de capture : message à l'adresse de
// la fiche, le fichier joint sous son nom, son empreinte égale à celle du rendu de l'instantané,
// réponses à l'adresse du compte ; corps effacé de la file ; trace écrite (en ajout seul), lue
// par le professionnel : faite, et quand
async fn r54_happy_piece_jointe_et_trace() {
    let pool = pool().await;
    let (ctx, client, adresse_compte) = compte(&pool, Some("awa@client.invalid")).await;
    let id = brouillon(&pool, &ctx, &client, 1).await;
    envoyer(&pool, &ctx, &id).await;
    let (documents, remises) = (DocumentsARemettreSqlx::new(pool.clone()), DepotRemisesSqlx::new(pool.clone()));
    let courriel = remettre(&documents, &remises).executer(&ctx, &id).await.unwrap();
    let capture = Capture::default();
    let bilan = vider_boite(&pool, &capture, 10, Some(&courriel), adaptateurs::temps::maintenant(), true).await.unwrap();
    assert_eq!(bilan.envoyes, 1);
    let DevisARemettre::Emis(d) = documents.du_devis(&ctx.compte_id, &id).await.unwrap() else { panic!() };
    let recu = capture.recus.lock().unwrap()[0].clone();
    assert_eq!(recu.destinataire, "awa@client.invalid");
    assert_eq!(recu.repondre_a.as_deref(), Some(adresse_compte.as_str()));
    assert!(!recu.corps.contains("http"), "aucun lien");
    let pj = recu.piece_jointe.expect("fichier joint");
    assert_eq!(pj.nom, d.nom_du_fichier());
    assert_eq!(empreinte(&pj.octets), empreinte(&rendre_maintenant(&d, catalogue_livre()).unwrap()));
    let mut tx = transaction_proprietaire(&pool, &ctx.compte_id).await.unwrap();
    let (etat, corps, doc): (String, Option<String>, Option<String>) = sqlx::query_as("SELECT etat, corps, document_id::text FROM courriel_sortant WHERE id = $1::uuid").bind(&courriel).fetch_one(&mut *tx).await.unwrap();
    assert_eq!((etat.as_str(), corps, doc.as_deref()), ("envoye", None, Some(d.id.as_str())), "le corps est effacé ; restent le document, le destinataire, le moment, le résultat");
    let traces: i64 = sqlx::query_scalar("SELECT count(*) FROM trace_remise WHERE document_id = $1::uuid AND courriel_id = $2::uuid").bind(&d.id).bind(&courriel).fetch_one(&mut *tx).await.unwrap();
    assert_eq!(traces, 1);
    tx.commit().await.unwrap();
    let l = ListerRemisesDevis { documents: &documents, remises: &remises }.executer(&ctx, &id).await.unwrap();
    assert!(matches!(&l[..], [r] if r.destinataire == "awa@client.invalid" && matches!(r.etat, EtatRemise::Faite { .. })), "{l:?}");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — pas d'adresse, adresse non valable, brouillon : rien ne part, la raison est dite ; aucun
// message dans la file
async fn r54_negative_rien_ne_part() {
    let pool = pool().await;
    let (ctx, client, _) = compte(&pool, None).await;
    let id = brouillon(&pool, &ctx, &client, 1).await;
    let (documents, remises) = (DocumentsARemettreSqlx::new(pool.clone()), DepotRemisesSqlx::new(pool.clone()));
    assert!(matches!(remettre(&documents, &remises).executer(&ctx, &id).await, Err(ErreurRemise::Etat(_))), "brouillon");
    envoyer(&pool, &ctx, &id).await;
    assert!(matches!(remettre(&documents, &remises).executer(&ctx, &id).await, Err(ErreurRemise::Destinataire { code: "client_sans_adresse", .. })));
    let mut tx = transaction_proprietaire(&pool, &ctx.compte_id).await.unwrap();
    sqlx::query("UPDATE client SET adresse_electronique = 'pas une adresse' WHERE id = $1::uuid").bind(&client).execute(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    assert!(matches!(remettre(&documents, &remises).executer(&ctx, &id).await, Err(ErreurRemise::Destinataire { code: "adresse_invalide", .. })));
    let mut tx = transaction_proprietaire(&pool, &ctx.compte_id).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM courriel_sortant WHERE sorte = 'remise_document'").fetch_one(&mut *tx).await.unwrap();
    assert_eq!(n, 0, "rien n'est déposé");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — envoi répété : deux messages, deux traces, fichiers identiques au bit près ; adresse changée
// après l'émission : la nouvelle adresse de la fiche ; document de plusieurs pages
async fn r54_edge_envoi_repete_et_adresse_changee() {
    let pool = pool().await;
    let (ctx, client, _) = compte(&pool, Some("avant@client.invalid")).await;
    let id = brouillon(&pool, &ctx, &client, 60).await;
    envoyer(&pool, &ctx, &id).await;
    let mut tx = transaction_proprietaire(&pool, &ctx.compte_id).await.unwrap();
    sqlx::query("UPDATE client SET adresse_electronique = 'apres@client.invalid' WHERE id = $1::uuid").bind(&client).execute(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    let (documents, remises) = (DocumentsARemettreSqlx::new(pool.clone()), DepotRemisesSqlx::new(pool.clone()));
    let capture = Capture::default();
    for _ in 0..2 {
        let c = remettre(&documents, &remises).executer(&ctx, &id).await.unwrap();
        vider_boite(&pool, &capture, 10, Some(&c), adaptateurs::temps::maintenant(), true).await.unwrap();
    }
    let recus = capture.recus.lock().unwrap().clone();
    assert_eq!(recus.len(), 2);
    assert!(recus.iter().all(|r| r.destinataire == "apres@client.invalid"));
    assert_eq!(recus[0].piece_jointe, recus[1].piece_jointe, "fichiers identiques au bit près");
    let l = ListerRemisesDevis { documents: &documents, remises: &remises }.executer(&ctx, &id).await.unwrap();
    assert_eq!(l.iter().filter(|r| matches!(r.etat, EtatRemise::Faite { .. })).count(), 2, "deux traces");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — `trace_remise` ne se modifie ni ne se supprime (refus en base) ; le document d'un autre
// n'est pas envoyable ; le fichier n'est gardé ni dans la file (aucune colonne d'octets) ni ailleurs
async fn r54_security_trace_et_cloison() {
    let pool = pool().await;
    let (ctx, client, _) = compte(&pool, Some("awa@client.invalid")).await;
    let (autre, _, _) = compte(&pool, Some("b@client.invalid")).await;
    let id = brouillon(&pool, &ctx, &client, 1).await;
    envoyer(&pool, &ctx, &id).await;
    let (documents, remises) = (DocumentsARemettreSqlx::new(pool.clone()), DepotRemisesSqlx::new(pool.clone()));
    assert!(matches!(remettre(&documents, &remises).executer(&autre, &id).await, Err(ErreurRemise::Application(ErreurApplication::Introuvable))));
    let c = remettre(&documents, &remises).executer(&ctx, &id).await.unwrap();
    vider_boite(&pool, &Capture::default(), 10, Some(&c), adaptateurs::temps::maintenant(), true).await.unwrap();
    for sql in ["UPDATE trace_remise SET destinataire = 'x@y.invalid'", "DELETE FROM trace_remise"] {
        let mut tx = transaction_proprietaire(&pool, &ctx.compte_id).await.unwrap();
        assert!(sqlx::query(sql).execute(&mut *tx).await.is_err(), "{sql} : accepté");
    }
    let colonnes: Vec<String> = sqlx::query_scalar("SELECT column_name::text FROM information_schema.columns WHERE table_name = 'courriel_sortant' AND data_type = 'bytea'").fetch_all(&pool).await.unwrap();
    assert!(colonnes.is_empty(), "la file ne garde aucun fichier : {colonnes:?}");
    // Le propriétaire n'écrit pas de trace lui-même pour un autre compte (politique du propriétaire).
    let DevisARemettre::Emis(d) = documents.du_devis(&ctx.compte_id, &id).await.unwrap() else { panic!() };
    let mut tx = transaction_proprietaire(&pool, &autre.compte_id).await.unwrap();
    let r = sqlx::query("INSERT INTO trace_remise (id, compte_id, document_id, voie, destinataire, courriel_id, remise_le) VALUES ($1::uuid, $2::uuid, $3::uuid, 'courriel', 'x@y.invalid', $1::uuid, now())")
        .bind(nouvel_id())
        .bind(&ctx.compte_id)
        .bind(&d.id)
        .execute(&mut *tx)
        .await;
    assert!(r.is_err(), "trace écrite pour un autre compte");
}
