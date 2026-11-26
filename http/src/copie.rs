//! Story 1.5 — récupérer une copie structurée de ses données : `GET /api/v1/compte/copie` (FR-005 ;
//! ADR-018). Une archive ZIP, produite à la demande, rendue d'un bloc : `LISEZMOI.txt`,
//! `donnees.json` (toutes les données du compte, un seul fichier), `schema/donnees.schema.json`
//! (son schéma JSON 2020-12, **généré depuis les types d'ici**, jamais écrit à la main), le fichier
//! PDF de chaque document émis (`documents/`), et `manifeste.json` en dernier.
//!
//! Les types `Copie…` décrivent `donnees.json`. Ils ne sont **pas** dans `openapi/api.json` (ils
//! portent les empreintes figées des documents, que le contrat de l'API ne décrit jamais :
//! `CHAMPS_INTERDITS` du gate `contrat`) : leur document est [`CopieDoc`], d'où
//! [`schema_copie`] tire `openapi/copie.schema.json`, comparé par le gate `contrat` comme `api.json`.
//!
//! Règles de forme (ADR-018, point 3) : un montant est un entier d'unités mineures, avec sa monnaie
//! et son nombre de décimales ; dates et instants en ISO 8601 ; identifiants en UUID ; une valeur
//! « non renseignée » au profil est **absente**, jamais zéro ; une valeur facultative de la saisie
//! (une adresse vide…) est `null`. Aucun libellé de pays : des clés du profil.
use actix_web::http::header::{self, HeaderValue};
use actix_web::{web, HttpResponse};
use adaptateurs::archive::{self, Entree};
use adaptateurs::copie::DonneesCopieSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::reglage::catalogue_livre;
use adaptateurs::rendu::RenduTypst;
use adaptateurs::RealClock;
use application::copie::{CopieProduite, CopierDonnees, FichierDocument};
use application::ErreurApplication;
use domaine::copie::{self as c, FICHIER_DONNEES, FICHIER_LISEZMOI, FICHIER_SCHEMA, FORMAT, PERIMETRE_COMPTE, VERSION_FORMAT};
use serde::Serialize;
use serde_json::{json, Map, Value};
use utoipa::{OpenApi, ToSchema};

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, Erreur};
use crate::fichier::{octets_max, BorneFichier};
use crate::AppState;

/// L'archive ZIP, en octets (le contrat la décrit comme binaire).
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
pub struct OctetsArchive(#[allow(dead_code)] Vec<u8>);

/// Un montant : un entier d'unités mineures, le code de sa monnaie, et son nombre de décimales tel
/// que le profil le dit (absent : aucun profil du catalogue ne connaît cette monnaie).
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieMontant {
    pub unites_mineures: i64,
    pub monnaie: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(required = false, nullable = false)]
    pub decimales: Option<u8>,
}

impl From<c::MontantCopie> for CopieMontant {
    fn from(m: c::MontantCopie) -> Self {
        Self { unites_mineures: m.unites_mineures, monnaie: m.monnaie, decimales: m.decimales }
    }
}

/// Le profil du compte (pays choisi) : ses clés éclairent celles de la copie.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieProfil {
    /// Code du profil (clé).
    pub code: String,
    pub revision: u32,
}

/// L'identité de l'entreprise, son pays, son régime et ses déclarations (clés du profil), ses
/// références bancaires.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieEntreprise {
    pub nom: String,
    pub forme: String,
    pub activite: String,
    pub adresse: String,
    pub ville: String,
    pub telephone: String,
    pub courriel: String,
    pub references_bancaires: String,
    /// Code du profil du pays choisi (clé) ; `null` : pas encore choisi.
    #[schema(required = true)]
    pub pays: Option<String>,
    /// Clé du régime au profil ; `null` : pas encore choisi.
    #[schema(required = true)]
    pub regime: Option<String>,
    /// Clés des déclarations au profil.
    pub declarations: Vec<String>,
    /// Instant de création (ISO 8601, UTC).
    pub cree_le: String,
    pub modifie_le: String,
}

/// Un identifiant légal : son type (clé du profil) et sa valeur, dans l'ordre saisi.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieIdentifiant {
    pub type_identifiant: String,
    pub valeur: String,
}

/// Une fiche client, courante ou archivée.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieClient {
    /// Identifiant (UUID).
    pub id: String,
    pub nom: String,
    /// `particulier` ou `entreprise`.
    pub type_client: String,
    #[schema(required = true)]
    pub adresse: Option<String>,
    #[schema(required = true)]
    pub ville: Option<String>,
    #[schema(required = true)]
    pub telephone: Option<String>,
    #[schema(required = true)]
    pub adresse_electronique: Option<String>,
    #[schema(required = true)]
    pub notes: Option<String>,
    /// Clés des qualités au profil.
    pub qualites: Vec<String>,
    pub identifiants: Vec<CopieIdentifiant>,
    /// Instant d'archivage (ISO 8601, UTC) ; `null` : fiche courante.
    #[schema(required = true)]
    pub archive_le: Option<String>,
    pub cree_le: String,
    pub modifie_le: String,
}

/// Une prestation habituelle.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopiePrestation {
    pub id: String,
    pub designation: String,
    #[schema(required = true)]
    pub unite: Option<String>,
    #[schema(required = true)]
    pub prix_unitaire: Option<CopieMontant>,
    /// Clé du traitement au profil.
    #[schema(required = true)]
    pub traitement: Option<String>,
    /// Clé de l'opération au profil.
    #[schema(required = true)]
    pub operation: Option<String>,
    pub cree_le: String,
    pub modifie_le: String,
}

/// Une ligne d'un brouillon. La quantité est un nombre décimal exact, écrit en texte (`2.5`).
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieLigne {
    pub rang: u32,
    pub designation: String,
    pub quantite: String,
    #[schema(required = true)]
    pub unite: Option<String>,
    #[schema(required = true)]
    pub prix_unitaire: Option<CopieMontant>,
    #[schema(required = true)]
    pub remise: Option<CopieMontant>,
    #[schema(required = true)]
    pub traitement: Option<String>,
    #[schema(required = true)]
    pub operation: Option<String>,
}

/// Une exclusion ou dispense déclarée sur un brouillon : prélèvement, sorte et motif (clés du profil).
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieExclusion {
    pub prelevement: String,
    pub sorte: String,
    pub motif: String,
}

/// Un brouillon de devis ou de facture : rien n'en est émis.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieBrouillon {
    pub id: String,
    /// `devis`, `facture` ou `facture_acompte`.
    pub type_document: String,
    /// Le client (UUID) ; `null` : à rattacher.
    #[schema(required = true)]
    pub client_id: Option<String>,
    /// La validité d'un devis (date).
    #[schema(required = true)]
    pub validite: Option<String>,
    /// L'échéance d'une facture (date).
    #[schema(required = true)]
    pub echeance: Option<String>,
    #[schema(required = true)]
    pub notes: Option<String>,
    #[schema(required = true)]
    pub conditions: Option<String>,
    pub exclusions: Vec<CopieExclusion>,
    /// Le devis d'où la facture vient (UUID).
    #[schema(required = true)]
    pub devis_origine: Option<String>,
    pub lignes: Vec<CopieLigne>,
    pub version: u64,
    pub cree_le: String,
    pub modifie_le: String,
}

/// Un droit né d'un paiement, avec les valeurs du profil qui ont servi (texte canonique).
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieDroit {
    pub prelevement: String,
    pub libelle: String,
    pub montant: CopieMontant,
    #[schema(required = true)]
    pub regle_attente: Option<String>,
    pub valeurs: String,
}

/// Un paiement reçu d'une facture émise ; une contre-passation cite le paiement qu'elle annule.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopiePaiement {
    pub id: String,
    /// Date du paiement.
    pub date: String,
    pub montant: CopieMontant,
    /// Clé du moyen au profil.
    pub moyen: String,
    #[schema(required = true)]
    pub note: Option<String>,
    /// Le paiement contre-passé (UUID).
    #[schema(required = true)]
    pub contre_passe: Option<String>,
    pub enregistre_le: String,
    pub droits: Vec<CopieDroit>,
}

/// Une remise d'un document émis : par courriel (voie `courriel`, à `destinataire`), ou par un lien
/// de consultation créé pour lui (voie `lien`, `destinataire` vide : story 5.7).
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieRemise {
    pub id: String,
    pub voie: String,
    pub destinataire: String,
    pub remise_le: String,
}

/// La réponse notée d'un devis émis.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieReponse {
    /// `accepte` ou `refuse`.
    pub reponse: String,
    pub notee_le: String,
    pub notee_par: String,
    /// L'adresse à laquelle le client a reçu son code, s'il a répondu par le lien.
    #[schema(required = true)]
    pub adresse_code: Option<String>,
    #[schema(required = true)]
    pub version_devis: Option<u64>,
}

/// Un document émis : ses données figées à l'émission, son **instantané recopié tel qu'il est
/// gardé** (texte canonique ; `empreinte_contenu` est le SHA-256 de ce texte, et se recalcule), ses
/// paiements et ses remises ; son fichier PDF dans l'archive, ou son absence et son motif.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieDocument {
    pub id: String,
    /// `devis`, `facture`, `facture_acompte` ou `avoir`.
    pub type_document: String,
    /// `emis`, `en_attente_de_certification` ou `refuse_par_le_dispositif`.
    pub etat_emission: String,
    /// État de suivi du devis ou de la facture d'où il vient (`envoye`, `accepte`, `emise`…).
    #[schema(required = true)]
    pub etat_suivi: Option<String>,
    /// Le devis ou le brouillon de facture d'où il vient (UUID).
    #[schema(required = true)]
    pub origine_id: Option<String>,
    /// La référence visible (préfixe et rang).
    #[schema(required = true)]
    pub reference: Option<String>,
    /// Date d'émission, au fuseau du profil.
    pub emis_le: String,
    #[schema(required = true)]
    pub document_origine: Option<String>,
    /// Le client (UUID).
    #[schema(required = true)]
    pub client: Option<String>,
    pub fuseau: String,
    pub base_des_fuseaux: String,
    pub profil_code: String,
    pub profil_revision: u32,
    pub profil_empreinte: String,
    pub coeur_version: String,
    pub coeur_empreinte: String,
    /// Durée de conservation figée à l'émission, en mois ; absente : non renseignée au profil.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(required = false, nullable = false)]
    pub conservation_mois: Option<u32>,
    pub instantane: String,
    pub empreinte_contenu: String,
    pub paiements: Vec<CopiePaiement>,
    pub remises: Vec<CopieRemise>,
    #[schema(required = true)]
    pub reponse: Option<CopieReponse>,
    /// Chemin du fichier PDF dans l'archive ; `null` : pas de fichier (voir `motif_absence`).
    #[schema(required = true)]
    pub fichier: Option<String>,
    /// Pourquoi le fichier manque : `document_non_emis`, `fichier_trop_lourd`, `rendu_en_echec`.
    #[schema(required = true)]
    pub motif_absence: Option<String>,
}

/// `donnees.json` : l'en-tête du format, puis toutes les données du compte.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CopieDonnees {
    /// `devis-factures.copie`.
    pub format: String,
    /// Version du format (entier) : un ajout facultatif la garde, un retrait l'incrémente.
    pub version_format: u32,
    /// Instant de production (ISO 8601, UTC).
    pub produite_le: String,
    /// `compte` : toutes les données du compte.
    pub perimetre: String,
    /// Le profil du compte ; `null` : pays pas encore choisi.
    #[schema(required = true)]
    pub profil: Option<CopieProfil>,
    #[schema(required = true)]
    pub entreprise: Option<CopieEntreprise>,
    /// Les identifiants légaux de l'entreprise.
    pub identifiants_legaux: Vec<CopieIdentifiant>,
    pub clients: Vec<CopieClient>,
    pub prestations: Vec<CopiePrestation>,
    pub brouillons: Vec<CopieBrouillon>,
    pub documents_emis: Vec<CopieDocument>,
}

/// Le document qui porte les schémas de la copie (hors de `api.json`).
#[derive(OpenApi)]
#[openapi(components(schemas(
    CopieDonnees,
    CopieProfil,
    CopieEntreprise,
    CopieIdentifiant,
    CopieClient,
    CopiePrestation,
    CopieBrouillon,
    CopieLigne,
    CopieExclusion,
    CopieDocument,
    CopiePaiement,
    CopieDroit,
    CopieRemise,
    CopieReponse,
    CopieMontant
)))]
pub struct CopieDoc;

pub(crate) fn rebaser(v: &mut Value) {
    match v {
        Value::Object(m) => {
            if let Some(Value::String(r)) = m.get_mut("$ref") {
                *r = r.replace("#/components/schemas/", "#/$defs/");
            }
            m.values_mut().for_each(rebaser);
        }
        Value::Array(a) => a.iter_mut().for_each(rebaser),
        _ => {}
    }
}

/// Le schéma JSON (2020-12) de `donnees.json`, tiré des types : `openapi/copie.schema.json` et
/// `schema/donnees.schema.json` de chaque archive. Indenté, clés dans l'ordre du document.
pub fn schema_copie() -> String {
    let doc = serde_json::to_value(CopieDoc::openapi()).expect("document de la copie");
    let mut defs = doc["components"]["schemas"].clone();
    rebaser(&mut defs);
    let schema = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": format!("{FORMAT}/v{VERSION_FORMAT}/donnees.schema.json"),
        "title": format!("{FICHIER_DONNEES} — copie structurée des données d'un compte, format « {FORMAT} », version {VERSION_FORMAT}"),
        "$ref": "#/$defs/CopieDonnees",
        "$defs": defs,
    });
    serde_json::to_string_pretty(&schema).expect("schéma de la copie")
}

fn vers<A, B: From<A>>(v: Vec<A>) -> Vec<B> {
    v.into_iter().map(B::from).collect()
}

impl From<c::IdentifiantCopie> for CopieIdentifiant {
    fn from(i: c::IdentifiantCopie) -> Self {
        Self { type_identifiant: i.type_identifiant, valeur: i.valeur }
    }
}

impl From<c::LigneCopiee> for CopieLigne {
    fn from(l: c::LigneCopiee) -> Self {
        Self {
            rang: l.rang,
            designation: l.designation,
            quantite: l.quantite,
            unite: l.unite,
            prix_unitaire: l.prix_unitaire.map(Into::into),
            remise: l.remise.map(Into::into),
            traitement: l.traitement,
            operation: l.operation,
        }
    }
}

impl From<c::PaiementCopie> for CopiePaiement {
    fn from(p: c::PaiementCopie) -> Self {
        Self {
            id: p.id,
            date: p.date,
            montant: p.montant.into(),
            moyen: p.moyen,
            note: p.note,
            contre_passe: p.contre_passe,
            enregistre_le: p.enregistre_le,
            droits: p.droits.into_iter().map(|d| CopieDroit { prelevement: d.prelevement, libelle: d.libelle, montant: d.montant.into(), regle_attente: d.regle_attente, valeurs: d.valeurs }).collect(),
        }
    }
}

pub(crate) fn document(d: c::DocumentCopie, f: Option<&FichierDocument>) -> CopieDocument {
    CopieDocument {
        id: d.id,
        type_document: d.type_document,
        etat_emission: d.etat_emission,
        etat_suivi: d.etat_suivi,
        origine_id: d.origine_id,
        reference: d.reference,
        emis_le: d.emis_le,
        document_origine: d.document_origine,
        client: d.client,
        fuseau: d.fuseau,
        base_des_fuseaux: d.base_des_fuseaux,
        profil_code: d.profil_code,
        profil_revision: d.profil_revision,
        profil_empreinte: d.profil_empreinte,
        coeur_version: d.coeur_version,
        coeur_empreinte: d.coeur_empreinte,
        conservation_mois: d.conservation_mois,
        instantane: d.instantane,
        empreinte_contenu: d.empreinte_contenu,
        paiements: vers(d.paiements),
        remises: d.remises.into_iter().map(|r| CopieRemise { id: r.id, voie: r.voie, destinataire: r.destinataire, remise_le: r.remise_le }).collect(),
        reponse: d.reponse.map(|r| CopieReponse { reponse: r.reponse, notee_le: r.notee_le, notee_par: r.notee_par, adresse_code: r.adresse_code, version_devis: r.version_devis }),
        fichier: f.and_then(|f| f.chemin.clone()),
        motif_absence: f.and_then(|f| f.motif_absence.clone()),
    }
}

/// `donnees.json` d'une copie produite.
pub fn donnees(copie: &CopieProduite) -> CopieDonnees {
    let d = copie.donnees.clone();
    CopieDonnees {
        format: FORMAT.into(),
        version_format: VERSION_FORMAT,
        produite_le: copie.produite_le.clone(),
        perimetre: PERIMETRE_COMPTE.into(),
        profil: copie.profil.as_ref().map(|p| CopieProfil { code: p.code.clone(), revision: p.revision }),
        entreprise: d.entreprise.map(|e| CopieEntreprise {
            nom: e.nom,
            forme: e.forme,
            activite: e.activite,
            adresse: e.adresse,
            ville: e.ville,
            telephone: e.telephone,
            courriel: e.courriel,
            references_bancaires: e.references_bancaires,
            pays: e.pays,
            regime: e.regime,
            declarations: e.declarations,
            cree_le: e.cree_le,
            modifie_le: e.modifie_le,
        }),
        identifiants_legaux: vers(d.identifiants_legaux),
        clients: d
            .clients
            .into_iter()
            .map(|x| CopieClient {
                id: x.id,
                nom: x.nom,
                type_client: x.type_client,
                adresse: x.adresse,
                ville: x.ville,
                telephone: x.telephone,
                adresse_electronique: x.adresse_electronique,
                notes: x.notes,
                qualites: x.qualites,
                identifiants: vers(x.identifiants),
                archive_le: x.archive_le,
                cree_le: x.cree_le,
                modifie_le: x.modifie_le,
            })
            .collect(),
        prestations: d
            .prestations
            .into_iter()
            .map(|p| CopiePrestation {
                id: p.id,
                designation: p.designation,
                unite: p.unite,
                prix_unitaire: p.prix_unitaire.map(Into::into),
                traitement: p.traitement,
                operation: p.operation,
                cree_le: p.cree_le,
                modifie_le: p.modifie_le,
            })
            .collect(),
        brouillons: d
            .brouillons
            .into_iter()
            .map(|b| CopieBrouillon {
                id: b.id,
                type_document: b.type_document,
                client_id: b.client_id,
                validite: b.validite,
                echeance: b.echeance,
                notes: b.notes,
                conditions: b.conditions,
                exclusions: b.exclusions.into_iter().map(|x| CopieExclusion { prelevement: x.prelevement, sorte: x.sorte, motif: x.motif }).collect(),
                devis_origine: b.devis_origine,
                lignes: vers(b.lignes),
                version: b.version,
                cree_le: b.cree_le,
                modifie_le: b.modifie_le,
            })
            .collect(),
        documents_emis: d.documents_emis.into_iter().map(|x| {
            let f = copie.fichiers.iter().find(|f| f.document_id == x.id);
            document(x, f)
        }).collect(),
    }
}

/// L'en-tête du manifeste : celui de `donnees.json`, sans les données.
fn entete(copie: &CopieProduite) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("format".into(), json!(FORMAT));
    m.insert("version_format".into(), json!(VERSION_FORMAT));
    m.insert("produite_le".into(), json!(copie.produite_le));
    m.insert("perimetre".into(), json!(PERIMETRE_COMPTE));
    m
}

/// L'archive d'une copie produite : texte d'accompagnement, données, schéma, fichiers PDF, puis le
/// manifeste.
pub fn archive_de(copie: &CopieProduite) -> Result<Vec<u8>, String> {
    let json = serde_json::to_vec_pretty(&donnees(copie)).map_err(|e| format!("copie : {e}"))?;
    let mut entrees = vec![
        Entree::new(FICHIER_LISEZMOI, c::lisezmoi(&copie.produite_le)),
        Entree::new(FICHIER_DONNEES, json),
        Entree::new(FICHIER_SCHEMA, format!("{}\n", schema_copie())),
    ];
    for f in &copie.fichiers {
        if let (Some(chemin), Some(octets)) = (&f.chemin, &f.octets) {
            entrees.push(Entree::new(chemin.clone(), octets.clone()));
        }
    }
    archive::ecrire(&entrees, &entete(copie))
}

#[utoipa::path(
    get, path = "/api/v1/compte/copie", operation_id = "compte_copie_obtenir", tag = "identite",
    summary = "Récupérer une copie structurée de ses données",
    description = "Une archive ZIP de toutes les données du compte connecté, produite à la demande et rendue d'un bloc (`copie-donnees-AAAA-MM-JJ.zip`) : `LISEZMOI.txt` ; `donnees.json` (l'entreprise et ses identifiants, les clients, archivés compris, les prestations, les brouillons, chaque document émis avec son contenu figé tel qu'il est gardé, ses paiements et ses remises) ; `schema/donnees.schema.json` (son schéma JSON 2020-12) ; le fichier PDF de chaque document émis (`documents/`) ; et `manifeste.json`, écrit en dernier, qui liste chaque fichier avec sa taille et son condensé SHA-256 : une archive sans lui est incomplète. Toutes les données sont lues d'une seule lecture : rien de ce qui s'écrit pendant la copie n'y entre à moitié. Rien d'un autre compte ; aucune donnée d'accès (mot de passe, session, lien).",
    security(("session" = [])),
    responses(
        (status = 200, description = "L'archive ZIP, en pièce à enregistrer (`Content-Disposition: attachment`)", content((OctetsArchive = "application/zip"))),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn obtenir(etat: web::Data<AppState>, ctx: ContexteHttp, borne: Option<web::Data<BorneFichier>>) -> HttpResponse {
    let donnees = DonneesCopieSqlx { pool: etat.pool.clone() };
    let horloge = HorlogeDuFuseau::systeme();
    let cas = CopierDonnees { donnees: &donnees, rendu: &RenduTypst, catalogue: catalogue_livre(), horloge: &horloge, clock: &RealClock, octets_max: borne.map_or_else(octets_max, |b| b.0) };
    let copie = match cas.executer(&ctx.0).await {
        Ok(c) => c,
        Err(e) => return reponse(&e),
    };
    match archive_de(&copie) {
        Ok(octets) => {
            // Le nom ne porte que des chiffres, des lettres ASCII et des tirets (domaine::copie).
            let disposition = HeaderValue::from_str(&format!("attachment; filename=\"{}\"", copie.nom)).unwrap_or(HeaderValue::from_static("attachment"));
            HttpResponse::Ok()
                .insert_header((header::CONTENT_TYPE, HeaderValue::from_static("application/zip")))
                .insert_header((header::CONTENT_DISPOSITION, disposition))
                .insert_header((header::CACHE_CONTROL, HeaderValue::from_static("no-store")))
                .body(octets)
        }
        Err(e) => reponse(&ErreurApplication::Depot(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy — le schéma est un JSON Schema 2020-12 autonome : chaque référence pointe dans ses `$defs`
    fn schema_autonome() {
        let s: Value = serde_json::from_str(&schema_copie()).unwrap();
        assert_eq!(s["$schema"], "https://json-schema.org/draft/2020-12/schema");
        let texte = schema_copie();
        assert!(!texte.contains("#/components/"));
        for nom in ["CopieDonnees", "CopieDocument", "CopieMontant"] {
            assert!(s["$defs"][nom].is_object(), "{nom}");
        }
    }

    #[test] // @security — les schémas de la copie restent hors du contrat de l'API (empreintes figées)
    fn hors_du_contrat_de_l_api() {
        assert!(!crate::openapi::document().contains("CopieDocument"));
        assert!(schema_copie().contains("empreinte_contenu"));
    }
}
