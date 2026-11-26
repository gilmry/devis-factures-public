//! Le rendu des documents émis (story 5.1 ; ADR-012, décision T13 du 2026-11-20).
//!
//! **Générateur** : typst embarqué, repris de Carnet (`adaptateurs/src/pdf.rs`, commit `0599224c`,
//! licence MIT, AVIS-TIERS.md ; ADR-018 de Carnet), **réduit** à ce que la décision T13 permet :
//! polices embarquées (aucune police du système), **aucun résolveur de fichiers** (le moteur ne
//! connaît que les sources des gabarits, compilées dans le programme : un gabarit qui voudrait lire
//! un fichier échoue), aucune horloge (aucune date du jour : deux rendus du même instantané sont
//! identiques au bit près). Les données entrent par `sys.inputs` : le texte des données en JSON, et
//! les octets de l'image figée. Non repris : les gabarits de Carnet (ceux d'ici sont écrits à neuf,
//! contre le profil), le thème de couleur, la fusion de PDF (ADR-012).
//!
//! **Données du gabarit** : tirées de l'**instantané seul** (ADR-012). Ce que l'instantané ne porte pas
//! — la forme d'affichage des montants (P1), le libellé d'un traitement (P4), le nom d'un identifiant
//! (P5, P6), l'impression du net à payer (P7) — se lit dans le profil **que l'instantané nomme**,
//! résolu **à sa date d'émission**, jamais dans le réglage du compte au jour du rendu.
//!
//! Aucun texte propre à un pays ici ni dans les gabarits (FIS1, qui lit aussi les `.typ`).
use std::sync::OnceLock;

use application::chiffrage::{regle_pour, RegleDesLignes};
use application::identifiants::types_offerts;
use coeur::commun::DateCalendaire;
use coeur::profil::{CatalogueProfils, Profil, Resolution};
use domaine::logo::{ImageFigee, TypeImage};
use domaine::rendu::{DevisARemettre, DocumentARemettre, DocumentsARemettre, ErreurRendu, RenduDocument};
use domaine::RepoError;
use serde_json::{json, Value};
use sqlx::PgPool;
use typst::foundations::{Bytes, Dict, IntoValue};
use typst_as_lib::typst_kit_options::TypstKitFontOptions;
use typst_as_lib::TypstEngine;

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;

// --- Lecture des documents à remettre ----------------------------------------------------------

pub struct DocumentsARemettreSqlx {
    pool: PgPool,
}

impl DocumentsARemettreSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

type LigneDocument = (String, String, String, Option<String>, Option<i64>, String, Option<String>);

/// Le document lu, avec l'image figée qu'il cite (dans la même transaction du propriétaire).
async fn complet(tx: &mut sqlx::PgConnection, compte: &str, l: LigneDocument) -> Result<DocumentARemettre, RepoError> {
    let (id, type_document, etat, serie, rang, instantane, logo) = l;
    let reference = match (serie, rang.and_then(|r| u64::try_from(r).ok())) {
        (Some(s), Some(r)) => Some(crate::envoi::reference(&s, r)),
        _ => None,
    };
    let logo = match logo.map(|l| l.trim().to_string()) {
        None => None,
        Some(e) => Some(crate::logo::image_figee_dans(tx, compte, &e).await?.ok_or_else(|| RepoError("le document cite une image qui n'est pas figée".into()))?),
    };
    Ok(DocumentARemettre { id, type_document, etat, reference, instantane, logo })
}

const COLONNES: &str = "e.id::text, e.type_document, e.etat, e.serie, e.rang, e.instantane, e.logo";

impl DocumentsARemettre for DocumentsARemettreSqlx {
    async fn du_devis(&self, compte: &str, devis: &str) -> Result<DevisARemettre, RepoError> {
        let Ok(devis) = uuid::Uuid::parse_str(devis) else { return Ok(DevisARemettre::Absent) };
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let etat: Option<String> = sqlx::query_scalar("SELECT etat FROM devis WHERE compte_id = $1::uuid AND id = $2::uuid")
            .bind(crate::compte::uuid(compte)?)
            .bind(devis.to_string())
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let issue = match etat.as_deref() {
            None => DevisARemettre::Absent,
            Some("brouillon") => DevisARemettre::Brouillon,
            Some(_) => {
                let l: Option<LigneDocument> = sqlx::query_as(&format!(
                    "SELECT {COLONNES} FROM devis d JOIN document_emis e ON e.compte_id = d.compte_id AND e.id = d.document_id \
                     WHERE d.compte_id = $1::uuid AND d.id = $2::uuid"
                ))
                .bind(crate::compte::uuid(compte)?)
                .bind(devis.to_string())
                .fetch_optional(&mut *tx)
                .await
                .map_err(erreur_depot)?;
                let l = l.ok_or_else(|| RepoError("devis émis sans document".into()))?;
                DevisARemettre::Emis(complet(&mut tx, compte, l).await?)
            }
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }

    async fn de_la_facture(&self, compte: &str, facture: &str) -> Result<DevisARemettre, RepoError> {
        let Ok(facture) = uuid::Uuid::parse_str(facture) else { return Ok(DevisARemettre::Absent) };
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lu: Option<(String, Option<String>)> = sqlx::query_as("SELECT etat, document_id::text FROM brouillon_facture WHERE compte_id = $1::uuid AND id = $2::uuid")
            .bind(crate::compte::uuid(compte)?)
            .bind(facture.to_string())
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let issue = match lu {
            None => DevisARemettre::Absent,
            Some((etat, _)) if etat == "brouillon" => DevisARemettre::Brouillon,
            Some((_, document)) => {
                let document = document.ok_or_else(|| RepoError("facture émise sans document".into()))?;
                let l: LigneDocument = sqlx::query_as(&format!("SELECT {COLONNES} FROM document_emis e WHERE e.compte_id = $1::uuid AND e.id = $2::uuid"))
                    .bind(crate::compte::uuid(compte)?)
                    .bind(&document)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(erreur_depot)?
                    .ok_or_else(|| RepoError("facture émise sans document".into()))?;
                DevisARemettre::Emis(complet(&mut tx, compte, l).await?)
            }
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(issue)
    }

    async fn document(&self, compte: &str, document: &str) -> Result<Option<DocumentARemettre>, RepoError> {
        let Ok(document) = uuid::Uuid::parse_str(document) else { return Ok(None) };
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let l: Option<LigneDocument> = sqlx::query_as(&format!("SELECT {COLONNES} FROM document_emis e WHERE e.compte_id = $1::uuid AND e.id = $2::uuid"))
            .bind(crate::compte::uuid(compte)?)
            .bind(document.to_string())
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        let d = match l {
            None => None,
            Some(l) => Some(complet(&mut tx, compte, l).await?),
        };
        tx.commit().await.map_err(erreur_depot)?;
        Ok(d)
    }
}

// --- Données du gabarit, depuis l'instantané --------------------------------------------------

fn texte(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string).filter(|s| !s.trim().is_empty())
}

/// Une date `AAAA-MM-JJ` écrite `JJ/MM/AAAA` (langue du produit) ; illisible : telle quelle.
fn date_fr(iso: &str) -> String {
    match DateCalendaire::analyser(iso) {
        Ok(d) => format!("{:02}/{:02}/{}", d.jour(), d.mois(), d.annee()),
        Err(_) => iso.to_string(),
    }
}

/// Une quantité de l'instantané (`12.5`), écrite avec la virgule décimale.
fn quantite_fr(q: &str) -> String {
    q.replace('.', ",")
}

/// Un taux du profil (`19`, `2.5`), écrit en pourcentage.
fn taux_fr(t: &str) -> String {
    format!("{}\u{a0}%", t.replace('.', ","))
}

/// Le libellé d'un champ de l'identité figée (émetteur ou client) : les clés du service, ou le nom
/// que le profil donne à un identifiant (P5, P6) ; `None` : le champ ne s'imprime pas sous un libellé
/// (le nom, le type du client).
fn libelle_du_champ(cle: &str, noms_ids: &[(String, String)]) -> Option<String> {
    let fixe = match cle {
        "nom" | "type" => return None,
        "forme" => "Forme juridique",
        "activite" => "Activité",
        "adresse" => "Adresse",
        "ville" => "Ville",
        "telephone" => "Téléphone",
        "courriel" | "adresse_electronique" => "Courriel",
        "references_bancaires" => "Références bancaires",
        _ => return Some(noms_ids.iter().find(|(id, _)| id == cle).map_or_else(|| cle.to_string(), |(_, n)| n.clone())),
    };
    Some(fixe.to_string())
}

/// `[[clé, valeur], …]` de l'instantané → le nom, et les lignes `{libelle, valeur}` à imprimer.
fn identite(paires: &Value, noms_ids: &[(String, String)]) -> (Option<String>, Vec<Value>) {
    let mut nom = None;
    let mut lignes = Vec::new();
    for p in paires.as_array().into_iter().flatten() {
        let (Some(cle), Some(valeur)) = (p[0].as_str(), texte(&p[1])) else { continue };
        if cle == "nom" {
            nom = Some(valeur);
        } else if let Some(libelle) = libelle_du_champ(cle, noms_ids) {
            lignes.push(json!({ "libelle": libelle, "valeur": valeur }));
        }
    }
    (nom, lignes)
}

/// Le profil nommé par l'instantané, s'il est au catalogue, et la date d'émission.
fn profil_et_date<'c, C: CatalogueProfils>(i: &Value, catalogue: &'c C) -> (Option<&'c Profil>, Option<DateCalendaire>) {
    let profil = i["profil"]["code"].as_str().and_then(|c| catalogue.profil(c));
    let date = i["emission"]["date"].as_str().and_then(|d| DateCalendaire::analyser(d).ok());
    (profil, date)
}

/// Le net à payer s'imprime-t-il ? Seulement si le profil le dit (P7 `net_a_payer_imprime`,
/// renseigné à la date d'émission) ; « non renseigné » : calculé et gardé, non imprimé.
fn net_imprime(profil: Option<&Profil>, date: Option<DateCalendaire>) -> bool {
    match (profil, date) {
        (Some(p), Some(d)) => matches!(p.resoudre("P7", "net_a_payer_imprime", None, d), Resolution::Renseignee(_)),
        _ => false,
    }
}

/// Story 6.11 : l'intitulé et la mention de non-certification (P12 `mention_non_certification`,
/// résolue à la date d'émission dans le profil que l'instantané nomme), **seulement** si l'instantané
/// garde l'avertissement vu (`avertissement_vu` : la facture a été émise « requis, non raccordé »).
/// Profil ou valeur absents : la seule mention générique du produit, jamais rien qui imite une
/// certification.
fn non_certification(i: &Value, profil: Option<&Profil>, date: Option<DateCalendaire>) -> Option<(Option<String>, String)> {
    if i.get("avertissement_vu").is_none_or(Value::is_null) {
        return None;
    }
    let v = match (profil, date) {
        (Some(p), Some(d)) => match p.resoudre("P12", "mention_non_certification", None, d) {
            Resolution::Renseignee(v) => Some(v),
            _ => None,
        },
        _ => None,
    };
    let lire = |cle: &str| v.as_ref().and_then(|v| v.contenu().champ(cle).and_then(coeur::profil::Brut::texte)).map(str::to_string).filter(|t| !t.trim().is_empty());
    Some((lire("intitule"), lire("mention").unwrap_or_else(|| MENTION_NON_RACCORDE.to_string())))
}

/// Le texte du produit quand le profil ne nomme pas la mention : il dit seulement que le service
/// n'est raccordé à aucun dispositif du pays (aucun terme de pays, S10V1-E30).
const MENTION_NON_RACCORDE: &str = "Service non raccordé au dispositif du pays";

/// Les données du gabarit d'un document, tirées de son instantané (et du profil qu'il nomme, à sa
/// date d'émission, pour ce que l'instantané ne porte pas).
pub fn donnees<C: CatalogueProfils>(document: &DocumentARemettre, catalogue: &C) -> Result<Value, ErreurRendu> {
    let i: Value = serde_json::from_str(&document.instantane).map_err(|_| ErreurRendu("instantané illisible".into()))?;
    let (profil, date) = profil_et_date(&i, catalogue);
    let regime = i["parties"]["regime"].as_str().unwrap_or_default();
    let regle: Option<RegleDesLignes> = profil.zip(date).and_then(|(p, d)| regle_pour(p, regime, d));
    let monnaie = i["montants"]["monnaie"].as_str().unwrap_or_default().to_string();
    let decimales = i["montants"]["decimales"].as_u64().and_then(|d| u8::try_from(d).ok()).unwrap_or(0);
    let affichage = regle.as_ref().filter(|r| r.monnaie.code == monnaie).map(|r| r.affichage.clone());
    let affichage = affichage.unwrap_or(application::chiffrage::Affichage { sigle: monnaie.clone(), avant: false, grouper: true });
    let m = |v: &Value| v.as_i64().map(|u| application::chiffrage::ecrire(u, decimales, &affichage));
    let noms_ids: Vec<(String, String)> = match (profil, date) {
        (Some(p), Some(d)) => types_offerts(p, "P5", d).into_iter().chain(types_offerts(p, "P6", d)).map(|t| (t.id, t.nom)).collect(),
        _ => Vec::new(),
    };
    let libelle_traitement = |t: &str| regle.as_ref().and_then(|r| r.libelle(t)).unwrap_or(t).to_string();

    let (emetteur_nom, emetteur) = identite(&i["parties"]["emetteur"], &noms_ids);
    let (client_nom, client) = identite(&i["parties"]["client"]["champs"], &noms_ids);

    let lignes: Vec<Value> = i["lignes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|l| {
            let q = texte(&l["quantite"]).map(|q| quantite_fr(&q)).unwrap_or_default();
            json!({
                "designation": texte(&l["designation"]).unwrap_or_default(),
                "quantite": match texte(&l["unite"]) { Some(u) => format!("{q}\u{a0}{u}"), None => q },
                "prix_unitaire": m(&l["prix_unitaire"]).unwrap_or_default(),
                "remise": m(&l["remise"]),
                "net": m(&l["net"]).unwrap_or_default(),
            })
        })
        .collect();
    let avec_remise = lignes.iter().any(|l| !l["remise"].is_null());

    // Les totaux, dans l'ordre de la chaîne de calcul. G8 : sans taxe dans l'instantané (régime qui
    // ne facture pas la taxe), aucun bloc de taxe — ni total hors taxe, ni taxe, ni total toutes taxes.
    let mo = &i["montants"];
    let taxes = mo["taxes"].as_array().cloned().unwrap_or_default();
    let avec_taxe = taxes.iter().any(|t| !t["taxe"].is_null());
    let mut totaux = Vec::new();
    let mut total = |libelle: String, montant: Option<String>, fort: bool| {
        if let Some(montant) = montant {
            totaux.push(json!({ "libelle": libelle, "montant": montant, "fort": fort }));
        }
    };
    if avec_taxe {
        total("Total hors taxe".into(), m(&mo["total_hors_taxe"]), false);
        for t in &taxes {
            let traitement = t["traitement"].as_str().unwrap_or_default();
            let libelle = match texte(&t["taux"]) {
                Some(x) => format!("{} ({})", libelle_traitement(traitement), taux_fr(&x)),
                None => libelle_traitement(traitement),
            };
            total(libelle, m(&t["taxe"]), false);
        }
        total("Total toutes taxes comprises".into(), m(&mo["total_toutes_taxes"]), false);
    }
    for p in mo["ajoutes_au_du"].as_array().into_iter().flatten() {
        total(texte(&p["libelle"]).unwrap_or_default(), m(&p["montant"]), false);
    }
    total("Total dû".into(), m(&mo["total_du"]), true);
    if net_imprime(profil, date) {
        for p in mo["retenues"].as_array().into_iter().flatten() {
            total(texte(&p["libelle"]).unwrap_or_default(), m(&p["montant"]).map(|x| format!("-\u{a0}{x}")), false);
        }
        total("Net à payer".into(), m(&mo["net_a_payer"]), true);
    }

    // Les mentions du profil, telles que l'instantané les a écrites (P7, filtrées par régime au
    // scellement, S3V2-E19) : une mention qui nomme un identifiant imprimé dans l'identité de
    // l'émetteur est satisfaite par lui et ne se répète pas.
    let imprimes: Vec<&str> = emetteur.iter().filter_map(|l| l["libelle"].as_str()).collect();
    let mentions: Vec<String> = i["textes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| texte(&t["texte"]))
        .filter(|t| !imprimes.contains(&t.as_str()))
        .collect();

    let titre = match document.type_document.as_str() {
        "devis" => "Devis",
        "facture" => "Facture",
        "facture_acompte" => "Facture d'acompte",
        "avoir" => "Avoir",
        _ => "Document",
    };
    // 6.11 : une facture émise « requis, non raccordé » porte l'intitulé du profil et la mention.
    let non_raccorde = non_certification(&i, profil, date);
    // 6.5 : un avoir garde son titre — l'intitulé du profil nomme la facture (S11V1, écart R1) ; la
    // mention de non-certification, elle, s'imprime comme sur la facture.
    let est_avoir = document.type_document == "avoir";
    // 6.9 : la facture d'acompte garde son titre elle aussi — l'intitulé du profil nomme la facture,
    // et rien d'autre sur le document ne dirait qu'il s'agit d'un acompte (écart S14V1).
    let garde_son_titre = est_avoir || document.type_document == "facture_acompte";
    let titre = non_raccorde.as_ref().and_then(|(intitule, _)| intitule.clone()).filter(|_| !garde_son_titre).unwrap_or_else(|| titre.to_string());
    let avoir = &i["avoir"];
    let origine = (est_avoir && avoir.is_object()).then(|| {
        json!({
            "reference": texte(&avoir["origine"]["reference"]),
            "emise_le": avoir["origine"]["emise_le"].as_str().map(date_fr),
            "motif": texte(&avoir["motif"]),
        })
    });
    Ok(json!({
        "titre": titre,
        "non_raccorde": non_raccorde.map(|(_, mention)| mention),
        "reference": document.reference,
        "emis_le": i["emission"]["date"].as_str().map(date_fr),
        "validite": i["validite"].as_str().map(date_fr),
        "emetteur_nom": emetteur_nom,
        "emetteur": emetteur,
        "client_nom": client_nom,
        "client": client,
        "lignes": lignes,
        "avec_remise": avec_remise,
        "totaux": totaux,
        "mentions": mentions,
        "notes": texte(&i["notes"]),
        "conditions": texte(&i["conditions"]),
        "logo": document.logo.as_ref().map(|l| format_typst(l.type_image)),
        "origine": origine,
    }))
}

/// Le format d'image que le gabarit passe à typst, tiré du type de l'image figée (jamais deviné).
fn format_typst(t: TypeImage) -> &'static str {
    match t {
        TypeImage::Png => "png",
        TypeImage::Jpeg => "jpg",
        TypeImage::Webp => "webp",
    }
}

// --- Le moteur ------------------------------------------------------------------------------

const COMMUN: &str = include_str!("../gabarits/commun.typ");

/// Les gabarits connus, par type de document (clé générique).
pub(crate) const GABARITS: &[(&str, &str)] = &[
    ("devis", include_str!("../gabarits/devis.typ")),
    ("facture", include_str!("../gabarits/facture.typ")),
    // 6.9 : la facture d'acompte se rend comme une facture ; seul son titre la distingue.
    ("facture_acompte", include_str!("../gabarits/facture.typ")),
    // 6.5 : l'avoir rattaché à sa facture.
    ("avoir", include_str!("../gabarits/avoir.typ")),
];

fn gabarit(type_document: &str) -> Option<&'static str> {
    GABARITS.iter().find(|(n, _)| *n == type_document).map(|(_, s)| *s)
}

/// Les polices embarquées, chargées une fois (les relire à chaque rendu coûte plus que le rendu).
fn options_polices() -> TypstKitFontOptions {
    TypstKitFontOptions::default().include_system_fonts(false).include_embedded_fonts(true)
}

/// Compile `source` (un gabarit) avec les données et l'image, et rend le PDF. Aucun résolveur de
/// fichiers : seules les sources des gabarits sont connues du moteur ; aucune horloge.
pub(crate) fn compiler(source: &'static str, donnees: &str, logo: Option<&ImageFigee>) -> Result<Vec<u8>, ErreurRendu> {
    static VERROU: OnceLock<std::sync::Mutex<()>> = OnceLock::new();
    let _garde = VERROU.get_or_init(Default::default).lock().map_err(|_| ErreurRendu("moteur de rendu indisponible".into()))?;
    let moteur = TypstEngine::builder().main_file(source).with_static_source_file_resolver([("commun.typ", COMMUN)]).search_fonts_with(options_polices()).build();
    let mut entrees = Dict::new();
    entrees.insert("donnees".into(), donnees.into_value());
    if let Some(l) = logo {
        entrees.insert("logo".into(), Bytes::new(l.octets.clone()).into_value());
    }
    let doc = moteur.compile_with_input(entrees).output.map_err(|e| ErreurRendu(format!("gabarit : {e:?}")))?;
    let pdf = typst_pdf::pdf(&doc, &typst_pdf::PdfOptions::default()).map_err(|e| ErreurRendu(format!("PDF : {e:?}")))?;
    domaine::pdf::verifier_pdf(&pdf, "Le document rendu").map_err(ErreurRendu)?;
    Ok(pdf)
}

/// Le rendu d'un document, synchrone (le moteur calcule) : données, gabarit du type, PDF vérifié.
pub fn rendre_maintenant<C: CatalogueProfils>(document: &DocumentARemettre, catalogue: &C) -> Result<Vec<u8>, ErreurRendu> {
    let source = gabarit(&document.type_document).ok_or_else(|| ErreurRendu(format!("aucun gabarit pour le type « {} »", document.type_document)))?;
    let d = donnees(document, catalogue)?;
    compiler(source, &d.to_string(), document.logo.as_ref())
}

/// Le port `RenduDocument` : le rendu sur le catalogue livré, hors des tâches d'écoute (le moteur
/// calcule : il tourne sur un fil de travail bloquant).
#[derive(Clone, Copy, Default)]
pub struct RenduTypst;

impl RenduDocument for RenduTypst {
    async fn rendre(&self, document: &DocumentARemettre) -> Result<Vec<u8>, ErreurRendu> {
        let d = document.clone();
        tokio::task::spawn_blocking(move || rendre_maintenant(&d, crate::reglage::catalogue_livre()))
            .await
            .map_err(|_| ErreurRendu("rendu interrompu".into()))?
    }
}

/// La borne de taille d'un fichier : `DF_FICHIER_OCTETS_MAX` (octets), 5 Mo par défaut
/// (ADR-012) ; une valeur illisible ou nulle garde le défaut.
pub fn octets_max() -> usize {
    static MAX: OnceLock<usize> = OnceLock::new();
    *MAX.get_or_init(|| std::env::var("DF_FICHIER_OCTETS_MAX").ok().and_then(|v| v.trim().parse().ok()).filter(|n| *n > 0).unwrap_or(domaine::rendu::FICHIER_OCTETS_MAX_DEFAUT))
}

/// Story 5.4 — le fichier d'un document à joindre, fabriqué par la tâche d'envoi au moment d'envoyer
/// (rendu de 5.1, mêmes contrôles : « émis », vrai PDF, borne de taille), jamais gardé. Erreur : une
/// catégorie (`document-absent`, `document-non-emis`, `fichier-trop-lourd`, `rendu-echoue` :
/// définitives ; `rendu-indisponible` : la base, à retenter).
pub async fn piece_jointe(pool: &PgPool, compte: &str, document: &str) -> Result<crate::courriel::PieceJointe, &'static str> {
    use application::rendu::{fabriquer, ErreurFichier};
    use application::ErreurApplication;
    let d = DocumentsARemettreSqlx::new(pool.clone()).document(compte, document).await.map_err(|_| "rendu-indisponible")?.ok_or("document-absent")?;
    match fabriquer(&RenduTypst, &d, octets_max()).await {
        Ok(f) => Ok(crate::courriel::PieceJointe { nom: f.nom, octets: f.octets }),
        Err(ErreurFichier::Refusee(_)) => Err("document-non-emis"),
        Err(ErreurFichier::TropLourd(_)) => Err("fichier-trop-lourd"),
        Err(ErreurFichier::Application(ErreurApplication::Depot(m))) if m.starts_with("rendu") => Err("rendu-echoue"),
        Err(ErreurFichier::Application(_)) => Err("rendu-indisponible"),
    }
}

#[cfg(test)]
mod tests;
