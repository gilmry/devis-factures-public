//! Story 5.7 — le lien de consultation d'une facture émise ou de l'un de ses avoirs (ADR-019).
//!
//! Portée « Compte » (une facture d'un autre compte répond comme une absente, 404) :
//! - `POST /api/v1/factures/{id}/lien` : obtenir le lien de la facture, ou de l'un de ses avoirs
//!   (`avoir` dans le corps) ; un nouveau lien à chaque demande, l'ancien cesse de valoir ; chaque
//!   lien créé laisse une trace de remise de voie « lien » ;
//! - `DELETE /api/v1/factures/{id}/lien` (`?avoir=` pour un avoir) : retirer le lien (rejouable) ;
//! - `GET /api/v1/factures/{id}/liens` : les liens en cours de la facture et de ses avoirs (jamais
//!   le jeton : le service n'en garde pas de quoi le retrouver).
//!
//! Portée « Public », sans compte, le jeton lu après le `#` par la page et envoyé **dans le corps**
//! (jamais dans un chemin, une requête ou un journal) :
//! - `POST /api/v1/public/document/consulter` : le document tel que son contenu figé le porte, sans
//!   aucun identifiant ; rien ne s'écrit ;
//! - `POST /api/v1/public/document/fichier` : son fichier PDF, celui de la version à remettre ;
//!   chaque fichier fabriqué est compté (au plus 20 par lien et par fenêtre de 24 heures), puis 429.
//!
//! Un jeton inconnu, faux, retiré, remplacé ou périmé : la même réponse 404, freinée. Aucune réponse
//! ne se garde en cache (`Cache-Control: no-store`) ni ne s'indexe (`X-Robots-Tag: noindex`).
use actix_web::http::header::{HeaderName, HeaderValue};
use actix_web::{web, HttpResponse};
use adaptateurs::consultation::{fichiers_par_fenetre, validite_jours, LiensDeConsultationSqlx};
use adaptateurs::reglage::catalogue_livre;
use adaptateurs::rendu::RenduTypst;
use adaptateurs::temps::maintenant;
use application::consultation::{ConsulterDocumentParLien, ErreurFichierParLien, ErreurLienDeConsultation, LireLiensDeConsultation, ObtenirFichierParLien, ObtenirLienDeConsultation, RetirerLienDeConsultation};
use application::ErreurApplication;
use domaine::consultation::{DocumentParLien, REFUS_TROP_DE_FICHIERS};
use domaine::rendu::FICHIER_OCTETS_MAX_DEFAUT;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, Erreur, ErreurConflit};
use crate::fichier::{octets_max, reponse_fichier, BorneFichier, OctetsPdf};
use crate::lien::{ConsultationEntree, FREIN_MS, PAGE_DU_LIEN};
use crate::AppState;

/// Ce qui précède le jeton, après le `#` de l'adresse : la page du lien y reconnaît un lien de
/// consultation (le lien d'acceptation d'un devis, 5.5, porte le jeton seul).
pub const MARQUE_CONSULTATION: &str = "document-";

/// Le document dont on veut le lien : la facture (sans `avoir`), ou l'un de ses avoirs.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct LienConsultationEntree {
    /// Identifiant de l'avoir (UUID) ; absent ou `null` : la facture elle-même.
    #[serde(default)]
    avoir: Option<String>,
}

/// Le lien de consultation d'un document, remis au professionnel une seule fois.
#[derive(Serialize, ToSchema)]
pub struct LienConsultationVue {
    /// Le chemin de l'adresse à transmettre au client, sur l'origine du service : propre à ce
    /// document, le jeton après le `#`.
    #[schema(example = "/app/lien/#document-0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0")]
    lien: String,
    /// Dernier jour où le lien vaut (date calendaire, fuseau du pays de l'entreprise).
    #[schema(example = "2026-12-23")]
    valable_jusqu_au: String,
}

/// L'avoir visé, quand ce n'est pas la facture.
#[derive(Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct AvoirFacultatif {
    /// Identifiant de l'avoir (UUID) ; absent : la facture elle-même.
    avoir: Option<String>,
}

/// Un lien de consultation en cours.
#[derive(Serialize, ToSchema)]
pub struct LienEnCoursVue {
    /// L'avoir que le lien montre (UUID) ; `null` : la facture elle-même.
    #[schema(required = true)]
    avoir: Option<String>,
    #[schema(example = "2026-11-23T09:00:00Z")]
    cree_le: String,
    #[schema(example = "2026-12-23")]
    valable_jusqu_au: String,
    /// Le dernier jour est passé : le lien ne mène plus à rien, il reste à retirer ou à redemander.
    #[schema(example = false)]
    perime: bool,
}

/// Les liens de consultation en cours d'une facture et de ses avoirs.
#[derive(Serialize, ToSchema)]
pub struct LiensEnCoursVue {
    liens: Vec<LienEnCoursVue>,
}

fn sans_cache(mut r: HttpResponse) -> HttpResponse {
    let h = r.headers_mut();
    h.insert(actix_web::http::header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(HeaderName::from_static("x-robots-tag"), HeaderValue::from_static("noindex"));
    r
}

#[utoipa::path(
    post, path = "/api/v1/factures/{id}/lien", operation_id = "factures_obtenir_lien", tag = "factures",
    summary = "Obtenir le lien de consultation d'une facture émise ou de l'un de ses avoirs",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Pour une facture émise, ou l'un de ses avoirs (`avoir`) : un nouveau lien est tiré, propre à ce document ; le précédent cesse de valoir (le service ne garde du jeton qu'une forme qui ne permet pas de le retrouver : il n'est remis qu'ici, une fois). Le lien vaut jusqu'au jour dit (30 jours par défaut) ; le client y voit le document et en obtient le fichier, sans compte. Chaque lien créé est noté parmi les remises du document (voie « lien »). Un brouillon, ou un document en attente de la réponse du dispositif du pays, ou que ce dispositif a refusé : aucun lien (409, avec la facture en ligne).",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    request_body(content = LienConsultationEntree, example = json!({"avoir": null})),
    responses(
        (status = 200, description = "Lien tiré : l'adresse à transmettre au client, remise une seule fois", body = LienConsultationVue,
            example = json!({"lien": "/app/lien/#document-0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0", "valable_jusqu_au": "2026-12-23"})),
        (status = 400, description = "Champ inconnu", body = Erreur,
            example = json!({"code": "validation_champ_inconnu", "message": "Le corps de la requête porte un champ inconnu."})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Facture ou avoir introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "La facture est un brouillon, ou le document n'est pas « émis » : aucun lien ; voici la facture en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": domaine::consultation::REFUS_LIEN_BROUILLON, "en_ligne": {"version": 1, "donnee": {}}})),
    )
)]
pub async fn obtenir(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<LienConsultationEntree>) -> HttpResponse {
    let liens = LiensDeConsultationSqlx::new(etat.pool.clone());
    let cas = ObtenirLienDeConsultation { liens: &liens, aujourd_hui: adaptateurs::profils::date_du_jour(), jours: validite_jours() };
    match cas.executer(&ctx.0, &id, corps.avoir.as_deref(), maintenant()).await {
        Ok(l) => sans_cache(HttpResponse::Ok().json(LienConsultationVue { lien: format!("{PAGE_DU_LIEN}#{MARQUE_CONSULTATION}{}", l.jeton), valable_jusqu_au: l.valable_jusqu_au.to_string() })),
        Err(ErreurLienDeConsultation::Refusee(message)) => super::emission::conflit_facture(&etat, &ctx.0, &id, message).await,
        Err(ErreurLienDeConsultation::Application(e)) => reponse(&e),
    }
}

#[utoipa::path(
    delete, path = "/api/v1/factures/{id}/lien", operation_id = "factures_retirer_lien", tag = "factures",
    summary = "Retirer le lien de consultation d'une facture ou de l'un de ses avoirs",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Le lien du document cesse de valoir à l'instant : qui l'ouvre ne voit plus rien. Sans lien en cours, rien ne change (le retrait se rejoue). Les remises déjà notées restent.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)"), AvoirFacultatif),
    responses(
        (status = 204, description = "Le document n'a plus de lien de consultation"),
        (status = 400, description = "Paramètre inconnu", body = Erreur,
            example = json!({"code": "validation_champ_inconnu", "message": "La requête porte un paramètre inconnu."})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Facture ou avoir introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn retirer(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, q: web::Query<AvoirFacultatif>) -> HttpResponse {
    let liens = LiensDeConsultationSqlx::new(etat.pool.clone());
    match (RetirerLienDeConsultation { liens: &liens }).executer(&ctx.0, &id, q.avoir.as_deref()).await {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    get, path = "/api/v1/factures/{id}/liens", operation_id = "factures_liens_lister", tag = "factures",
    summary = "Voir les liens de consultation en cours d'une facture et de ses avoirs",
    description = "Pour la facture et chacun de ses avoirs : le lien en cours s'il y en a un, quand il a été créé, jusqu'à quel jour il vaut, s'il est périmé. L'adresse du lien n'est jamais redonnée : le service ne garde pas de quoi la retrouver ; pour la retransmettre, on en demande un nouveau. Un brouillon n'en a aucun.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la facture (UUID)")),
    responses(
        (status = 200, description = "Les liens en cours", body = LiensEnCoursVue,
            example = json!({"liens": [{"avoir": null, "cree_le": "2026-11-23T09:00:00Z", "valable_jusqu_au": "2026-12-23", "perime": false}]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Facture introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn lister(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>) -> HttpResponse {
    let liens = LiensDeConsultationSqlx::new(etat.pool.clone());
    let aujourd_hui = adaptateurs::profils::date_du_jour();
    match (LireLiensDeConsultation { liens: &liens }).executer(&ctx.0, &id).await {
        Ok(l) => sans_cache(HttpResponse::Ok().json(LiensEnCoursVue {
            liens: l
                .into_iter()
                .map(|l| LienEnCoursVue { avoir: l.avoir, cree_le: l.cree_le, perime: !domaine::consultation::lien_vaut(l.valable_jusqu_au, aujourd_hui), valable_jusqu_au: l.valable_jusqu_au.to_string() })
                .collect(),
        })),
        Err(e) => reponse(&e),
    }
}

// --- Routes ouvertes au client, sans compte -------------------------------------------------------

/// Une ligne d'identité (de l'entreprise ou du client), telle que le document l'imprime.
#[derive(Serialize, ToSchema)]
pub struct LigneIdentiteVue {
    #[schema(example = "Adresse")]
    libelle: String,
    #[schema(example = "12 rue du Marché")]
    valeur: String,
}

/// Une ligne du document, telle que le fichier l'imprime (textes déjà mis en forme).
#[derive(Serialize, ToSchema)]
pub struct LigneDocumentVue {
    #[schema(example = "Pose de carrelage")]
    designation: String,
    #[schema(example = "12,5 m²")]
    quantite: String,
    #[schema(example = "1 500 Z")]
    prix_unitaire: String,
    #[schema(required = true)]
    remise: Option<String>,
    #[schema(example = "18 750 Z")]
    net: String,
}

/// Un total du document, dans l'ordre où le fichier les imprime.
#[derive(Serialize, ToSchema)]
pub struct TotalVue {
    #[schema(example = "Total dû")]
    libelle: String,
    #[schema(example = "18 750 Z")]
    montant: String,
    /// Le total à mettre en avant.
    fort: bool,
}

/// La facture qu'un avoir corrige.
#[derive(Serialize, ToSchema)]
pub struct OrigineVue {
    #[schema(required = true, example = "F-1")]
    reference: Option<String>,
    #[schema(required = true, example = "19/11/2026")]
    emise_le: Option<String>,
    #[schema(required = true)]
    motif: Option<String>,
}

/// Un document émis vu par son lien de consultation, sans compte : ce que son fichier imprime, et
/// aucun identifiant.
#[derive(Serialize, ToSchema)]
pub struct DocumentParLienVue {
    /// Clé générique du type : `facture` ou `avoir`.
    #[schema(example = "facture")]
    type_document: String,
    /// L'intitulé que le fichier porte.
    #[schema(example = "Facture")]
    titre: String,
    /// La mention de non-certification, quand le pays exige un dispositif auquel le service n'est
    /// pas raccordé ; jamais rien qui imite un élément de certification.
    #[schema(required = true)]
    mention_non_certification: Option<String>,
    #[schema(required = true, example = "F-1")]
    reference: Option<String>,
    #[schema(required = true, example = "19/11/2026")]
    emis_le: Option<String>,
    #[schema(required = true, example = "Atelier Awa")]
    entreprise: Option<String>,
    emetteur: Vec<LigneIdentiteVue>,
    #[schema(required = true, example = "Awa Diallo")]
    client: Option<String>,
    client_identite: Vec<LigneIdentiteVue>,
    lignes: Vec<LigneDocumentVue>,
    totaux: Vec<TotalVue>,
    mentions: Vec<String>,
    #[schema(required = true)]
    notes: Option<String>,
    #[schema(required = true)]
    conditions: Option<String>,
    /// Pour un avoir : la facture qu'il corrige.
    #[schema(required = true)]
    origine: Option<OrigineVue>,
    /// Nombre d'avoirs émis sur ce document (une facture corrigée ou annulée depuis) : dit, jamais montré.
    #[schema(example = 0)]
    avoirs: u32,
    /// Dernier jour où le lien vaut.
    #[schema(example = "2026-12-23")]
    valable_jusqu_au: String,
}

fn texte(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

fn identite(v: &Value) -> Vec<LigneIdentiteVue> {
    v.as_array().into_iter().flatten().filter_map(|l| Some(LigneIdentiteVue { libelle: texte(&l["libelle"])?, valeur: texte(&l["valeur"])? })).collect()
}

/// La vue ouverte au client : les données mêmes du gabarit du fichier (une seule source de rendu,
/// ADR-012), dans une liste fermée de champs — jamais l'instantané tel quel (il porte des identifiants).
fn vue(lu: &DocumentParLien) -> Result<DocumentParLienVue, ErreurApplication> {
    let d = adaptateurs::rendu::donnees(&lu.document, catalogue_livre()).map_err(|e| ErreurApplication::Depot(format!("rendu : {}", e.0)))?;
    let liste = |v: &Value| v.as_array().cloned().unwrap_or_default();
    Ok(DocumentParLienVue {
        type_document: lu.document.type_document.clone(),
        titre: texte(&d["titre"]).unwrap_or_default(),
        mention_non_certification: texte(&d["non_raccorde"]),
        reference: lu.document.reference.clone(),
        emis_le: texte(&d["emis_le"]),
        entreprise: texte(&d["emetteur_nom"]),
        emetteur: identite(&d["emetteur"]),
        client: texte(&d["client_nom"]),
        client_identite: identite(&d["client"]),
        lignes: liste(&d["lignes"])
            .iter()
            .map(|l| LigneDocumentVue {
                designation: texte(&l["designation"]).unwrap_or_default(),
                quantite: texte(&l["quantite"]).unwrap_or_default(),
                prix_unitaire: texte(&l["prix_unitaire"]).unwrap_or_default(),
                remise: texte(&l["remise"]),
                net: texte(&l["net"]).unwrap_or_default(),
            })
            .collect(),
        totaux: liste(&d["totaux"]).iter().map(|t| TotalVue { libelle: texte(&t["libelle"]).unwrap_or_default(), montant: texte(&t["montant"]).unwrap_or_default(), fort: t["fort"] == true }).collect(),
        mentions: liste(&d["mentions"]).iter().filter_map(texte).collect(),
        notes: texte(&d["notes"]),
        conditions: texte(&d["conditions"]),
        origine: d["origine"].is_object().then(|| OrigineVue { reference: texte(&d["origine"]["reference"]), emise_le: texte(&d["origine"]["emise_le"]), motif: texte(&d["origine"]["motif"]) }),
        avoirs: lu.avoirs,
        valable_jusqu_au: lu.valable_jusqu_au.to_string(),
    })
}

/// Une réponse publique refusée : freinée, jamais gardée en cache.
async fn freinee(r: HttpResponse) -> HttpResponse {
    tokio::time::sleep(std::time::Duration::from_millis(FREIN_MS)).await;
    sans_cache(r)
}

#[utoipa::path(
    post, path = "/api/v1/public/document/consulter", operation_id = "lien_document_consulter", tag = "lien",
    summary = "Ouvrir une facture ou un avoir par son lien de consultation, sans compte",
    description = "Route ouverte sans compte. Le jeton est celui de l'adresse du lien, lu après le `#` par la page. Tant que le lien vaut (ni retiré, ni remplacé, son dernier jour non passé) : le document tel que son contenu figé à l'émission le porte — ce que son fichier imprime, la mention de non-certification comprise quand le pays l'exige —, et le nombre d'avoirs émis depuis sur lui, sans leur contenu. Rien d'autre : aucun identifiant, aucun autre document, aucune fiche. Rien ne s'écrit. Un jeton inconnu, faux, retiré, remplacé ou périmé répond la même chose (404), après un temps d'attente. La réponse ne se garde dans aucun cache.",
    request_body(content = ConsultationEntree, example = json!({"jeton": "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0"})),
    responses(
        (status = 200, description = "Le document", body = DocumentParLienVue,
            example = json!({"type_document": "facture", "titre": "Facture", "mention_non_certification": null, "reference": "F-1", "emis_le": "19/11/2026", "entreprise": "Atelier Awa", "emetteur": [],
                "client": "Awa Diallo", "client_identite": [], "lignes": [{"designation": "Pose de carrelage", "quantite": "12,5 m²", "prix_unitaire": "1 500 Z", "remise": null, "net": "18 750 Z"}],
                "totaux": [{"libelle": "Total dû", "montant": "18 750 Z", "fort": true}], "mentions": [], "notes": null, "conditions": null, "origine": null, "avoirs": 0, "valable_jusqu_au": "2026-12-23"})),
        (status = 400, description = "Champ inconnu", body = Erreur,
            example = json!({"code": "validation_champ_inconnu", "message": "Le corps de la requête porte un champ inconnu."})),
        (status = 404, description = "Lien inconnu, faux, retiré, remplacé ou périmé", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 503, description = "Service momentanément indisponible", body = Erreur,
            example = json!({"code": "indisponible", "message": "Le service est momentanément indisponible."})),
    )
)]
pub async fn consulter(etat: web::Data<AppState>, corps: web::Json<ConsultationEntree>) -> HttpResponse {
    let liens = LiensDeConsultationSqlx::new(etat.pool.clone());
    let lu = ConsulterDocumentParLien { liens: &liens, aujourd_hui: adaptateurs::profils::date_du_jour() }.executer(corps.jeton()).await;
    match lu.and_then(|lu| vue(&lu)) {
        Ok(v) => sans_cache(HttpResponse::Ok().json(v)),
        Err(ErreurApplication::Introuvable) => freinee(reponse(&ErreurApplication::Introuvable)).await,
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    post, path = "/api/v1/public/document/fichier", operation_id = "lien_document_fichier", tag = "lien",
    summary = "Obtenir le fichier d'une facture ou d'un avoir par son lien de consultation, sans compte",
    description = "Route ouverte sans compte. Le fichier PDF du document, le même que sa version à remettre (fabriqué depuis son contenu figé à l'émission, au bit près), en pièce à enregistrer. Chaque fichier fabriqué est compté : au plus 20 par lien et par fenêtre de 24 heures, ouverte au premier fichier ; au-delà, 429 — la page, elle, reste lisible. Un lien redemandé repart de zéro. Un jeton inconnu, faux, retiré, remplacé ou périmé répond la même chose (404), après un temps d'attente. Un fichier qui dépasserait la taille permise n'est pas remis (422).",
    request_body(content = ConsultationEntree, example = json!({"jeton": "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0"})),
    responses(
        (status = 200, description = "Le fichier PDF du document, en pièce à enregistrer (`Content-Disposition: attachment`)", content((OctetsPdf = "application/pdf"))),
        (status = 400, description = "Champ inconnu", body = Erreur,
            example = json!({"code": "validation_champ_inconnu", "message": "Le corps de la requête porte un champ inconnu."})),
        (status = 404, description = "Lien inconnu, faux, retiré, remplacé ou périmé", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Le fichier dépasserait la taille permise : il n'est pas remis", body = Erreur,
            example = json!({"code": "fichier_trop_lourd", "message": domaine::rendu::refus_trop_lourd(FICHIER_OCTETS_MAX_DEFAUT)})),
        (status = 429, description = "Trop de fichiers demandés par ce lien dans la fenêtre de 24 heures", body = Erreur,
            example = json!({"code": "trop_de_requetes", "message": REFUS_TROP_DE_FICHIERS})),
        (status = 503, description = "Service momentanément indisponible", body = Erreur,
            example = json!({"code": "indisponible", "message": "Le service est momentanément indisponible."})),
    )
)]
pub async fn fichier(etat: web::Data<AppState>, corps: web::Json<ConsultationEntree>, borne: Option<web::Data<BorneFichier>>) -> HttpResponse {
    let liens = LiensDeConsultationSqlx::new(etat.pool.clone());
    let cas = ObtenirFichierParLien { liens: &liens, rendu: &RenduTypst, aujourd_hui: adaptateurs::profils::date_du_jour(), octets_max: borne.map_or_else(octets_max, |b| b.0), fichiers_max: fichiers_par_fenetre() };
    match cas.executer(corps.jeton(), maintenant()).await {
        Ok(f) => sans_cache(reponse_fichier(&f.nom, f.octets)),
        Err(ErreurFichierParLien::TropDeFichiers) => freinee(HttpResponse::TooManyRequests().json(Erreur::new("trop_de_requetes", REFUS_TROP_DE_FICHIERS))).await,
        Err(ErreurFichierParLien::TropLourd(message)) => sans_cache(HttpResponse::UnprocessableEntity().json(Erreur::new("fichier_trop_lourd", &message))),
        Err(ErreurFichierParLien::Application(ErreurApplication::Introuvable)) => freinee(reponse(&ErreurApplication::Introuvable)).await,
        Err(ErreurFichierParLien::Application(e)) => reponse(&e),
    }
}
