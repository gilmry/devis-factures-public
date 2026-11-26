//! Route de l'accueil (story 7.1, FR-060) : `GET /api/v1/accueil`, lecture seule, portée « Compte » :
//! les plus récents de mes brouillons (client à jour, ou « à rattacher ») et de mes clients, et de
//! quoi guider un compte neuf. Rien d'un autre compte. Écrit à neuf.
//!
//! Story 7.2 (FR-061) : `GET /api/v1/documents`, mes documents émis avec leur état du jour, filtrés
//! par type et par état (paramètres de requête, inconnus refusés).
//!
//! Story 6.7 : l'état de paiement d'une facture (et son reste dû) au suivi et à l'accueil. Story 7.3
//! (FR-062) : `GET /api/v1/sommes-en-jeu`.

use actix_web::{web, HttpResponse};
use adaptateurs::suivi::AccueilSqlx;
use application::suivi::{FiltreSuivi, LireAccueil, LireSommesEnJeu, ListerDocuments};
use domaine::suivi::{Accueil, DocumentSuivi};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::auth::ContexteHttp;
use crate::devis::{montant_vue, ClientDuBrouillonVue, MontantVue};
use application::chiffrage::RegleDesLignes;
use crate::erreurs::{reponse, Erreur};
use crate::AppState;

/// Un brouillon récent.
#[derive(Serialize, ToSchema)]
pub struct BrouillonRecentVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ac")]
    id: String,
    /// Vrai quand aucun client n'est choisi (« à rattacher »).
    a_rattacher: bool,
    client: Option<ClientDuBrouillonVue>,
    #[schema(example = 2)]
    lignes: u32,
    #[schema(example = "2026-11-19T08:30:00Z")]
    cree_le: String,
}

/// Un client récent.
#[derive(Serialize, ToSchema)]
pub struct ClientRecentVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ab")]
    id: String,
    #[schema(example = "Awa Diallo")]
    nom: String,
}

/// L'accueil : le plus récent d'abord, cinq de chaque au plus ; `neuf` quand rien n'est enregistré.
#[derive(Serialize, ToSchema)]
pub struct AccueilVue {
    brouillons: Vec<BrouillonRecentVue>,
    clients: Vec<ClientRecentVue>,
    /// L'identité de l'entreprise est-elle enregistrée ?
    entreprise_decrite: bool,
    /// Le pays et le régime sont-ils choisis (story 2.2) ?
    pays_choisi: bool,
    /// Rien n'est encore enregistré : l'écran guide vers les premières actions.
    neuf: bool,
    /// Story 7.4 : les devis envoyés qui attendent la réponse du client (ni expirés, ni répondus,
    /// ni annulés), la validité la plus proche d'abord, cinq au plus.
    en_attente: Vec<DocumentSuiviVue>,
    /// Story 7.4 : combien attendent en tout.
    en_attente_total: u32,
    /// Story 7.4 : mes cinq documents émis les plus récents.
    documents_recents: Vec<DocumentSuiviVue>,
    /// Story 6.7 : les factures à encaisser (non payées ou payées en partie, avec leur reste dû), la
    /// plus ancienne d'abord, cinq au plus.
    a_encaisser: Vec<DocumentSuiviVue>,
    /// Story 6.7 : combien en tout.
    a_encaisser_total: u32,
}

fn vue(a: &Accueil, regle: Option<&RegleDesLignes>) -> AccueilVue {
    AccueilVue {
        brouillons: a
            .brouillons
            .iter()
            .map(|b| BrouillonRecentVue {
                id: b.id.clone(),
                a_rattacher: b.client.is_none(),
                client: b.client.as_ref().map(|c| ClientDuBrouillonVue::new(&c.id, &c.nom)),
                lignes: u32::try_from(b.lignes).unwrap_or(u32::MAX),
                cree_le: b.cree_le.clone(),
            })
            .collect(),
        clients: a.clients.iter().map(|c| ClientRecentVue { id: c.id.clone(), nom: c.nom.clone() }).collect(),
        entreprise_decrite: a.entreprise_decrite,
        pays_choisi: a.pays_choisi,
        neuf: a.est_neuf(),
        en_attente: a.en_attente.iter().map(|d| document_vue(d, regle)).collect(),
        en_attente_total: u32::try_from(a.en_attente_total).unwrap_or(u32::MAX),
        documents_recents: a.documents_recents.iter().map(|d| document_vue(d, regle)).collect(),
        a_encaisser: a.a_encaisser.iter().map(|d| document_vue(d, regle)).collect(),
        a_encaisser_total: u32::try_from(a.a_encaisser_total).unwrap_or(u32::MAX),
    }
}

#[utoipa::path(
    get, path = "/api/v1/accueil", operation_id = "accueil_lire", tag = "suivi",
    summary = "Lire l'accueil : reprendre là où j'en étais",
    description = "Lecture seule. Les cinq brouillons de devis les plus récents (client à jour, ou « à rattacher »), les cinq clients les plus récemment créés ou modifiés, si l'identité de l'entreprise est décrite et si le pays et le régime sont choisis (2.2) ; `neuf` quand rien n'est enregistré. Story 7.4 : ce qui attend une action, les devis envoyés sans réponse ni expirés (référence, client tel que l'instantané le porte, validité), la validité la plus proche d'abord, cinq au plus, et combien en tout ; mes cinq documents émis les plus récents. Story 6.7 : à part, les factures à encaisser (non payées ou payées en partie, avec leur reste dû), la plus ancienne d'abord, cinq au plus, et combien en tout. Un devis envoyé n'est plus un brouillon. Rien d'un autre compte.",
    security(("session" = [])),
    responses(
        (status = 200, description = "L'accueil du compte", body = AccueilVue,
            example = json!({"brouillons": [{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ac", "a_rattacher": false, "client": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "nom": "Awa Diallo"}, "lignes": 2, "cree_le": "2026-11-19T08:30:00Z"}], "clients": [{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "nom": "Awa Diallo"}], "entreprise_decrite": true, "pays_choisi": true, "neuf": false, "en_attente": [{"document_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ad", "type": "devis", "reference": "D-2026-0001", "client": "Awa Diallo", "emis_le": "2026-11-19", "etat": "envoye", "devis_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ae", "validite": "2026-12-31", "reste_du": null}], "en_attente_total": 1, "documents_recents": [{"document_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ad", "type": "devis", "reference": "D-2026-0001", "client": "Awa Diallo", "emis_le": "2026-11-19", "etat": "envoye", "devis_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ae", "validite": "2026-12-31", "reste_du": null}], "a_encaisser": [], "a_encaisser_total": 0})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let l = AccueilSqlx::new(etat.pool.clone());
    let r = match crate::devis::regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    match (LireAccueil { lectures: &l, aujourd_hui: adaptateurs::profils::date_du_jour() }).executer(&ctx.0).await {
        Ok(a) => HttpResponse::Ok().json(vue(&a, r.as_ref())),
        Err(e) => reponse(&e),
    }
}

/// Story 7.2 : un document émis, tel que le suivi le montre.
#[derive(Serialize, ToSchema)]
pub struct DocumentSuiviVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ad")]
    document_id: String,
    /// `devis`, `facture`, `facture_acompte` ou `avoir`.
    #[serde(rename = "type")]
    #[schema(example = "devis")]
    type_document: String,
    #[schema(example = "D-2026-0001")]
    reference: Option<String>,
    /// Le nom du client tel que l'instantané l'a figé à l'émission (jamais la fiche d'aujourd'hui).
    #[schema(example = "Awa Diallo")]
    client: Option<String>,
    #[schema(example = "2026-11-19")]
    emis_le: String,
    /// `emis`, `envoye`, `accepte`, `refuse`, `expire` (lu à la date du jour, jamais gardé), `annule`,
    /// `converti` ; une facture (6.7) : `non_payee`, `payee_en_partie`, `payee` (déduits des
    /// paiements, jamais gardés).
    #[schema(example = "envoye")]
    etat: String,
    /// Le devis du document, s'il en a un : sa fiche s'ouvre par cet identifiant.
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ac")]
    devis_id: Option<String>,
    /// La validité du devis, s'il en a une.
    #[schema(example = "2026-12-31")]
    validite: Option<String>,
    /// Story 6.7 : le reste dû d'une facture (net à payer attendu moins la somme reçue ; zéro une
    /// fois payée) ; absent pour un document qui ne s'encaisse pas, ou un attendu non calculé.
    reste_du: Option<MontantVue>,
    /// Story 6.7 : la facture de ce document, s'il en est l'émission : sa fiche s'ouvre par cet
    /// identifiant.
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789af")]
    facture_id: Option<String>,
}

pub(crate) fn document_vue(d: &DocumentSuivi, regle: Option<&RegleDesLignes>) -> DocumentSuiviVue {
    let devis = d.document.devis.as_ref();
    DocumentSuiviVue {
        document_id: d.document.id.clone(),
        type_document: d.document.type_document.clone(),
        reference: d.document.reference.clone(),
        client: d.document.client.clone(),
        emis_le: d.document.emis_le.clone(),
        etat: d.etat.cle().into(),
        devis_id: devis.map(|x| x.id.clone()),
        validite: devis.and_then(|x| x.validite).map(|v| v.to_string()),
        reste_du: d.document.encaissement.as_ref().and_then(|e| Some(montant_vue(e.reste()?, &e.monnaie, regle))),
        facture_id: d.document.facture_id.clone(),
    }
}

/// Story 7.2 : mes documents émis, le plus récent d'abord.
#[derive(Serialize, ToSchema)]
pub struct ListeDocumentsVue {
    documents: Vec<DocumentSuiviVue>,
}

/// Story 7.2 : le filtre du suivi. Sans paramètre : tout.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct FiltreEntree {
    /// `devis`, `facture`, `facture_acompte` ou `avoir`.
    #[serde(rename = "type")]
    #[param(rename = "type")]
    type_document: Option<String>,
    /// `emis`, `envoye`, `accepte`, `refuse`, `expire`, `annule`, `converti`, `non_payee`,
    /// `payee_en_partie` ou `payee`.
    etat: Option<String>,
}

#[utoipa::path(
    get, path = "/api/v1/documents", operation_id = "documents_lister", tag = "suivi",
    summary = "Suivre mes documents émis et leurs états",
    description = "Lecture seule. Story 7.2 : mes documents émis, le plus récent d'abord, chacun avec son type, sa référence, son client **tel que l'instantané le porte** et son état du jour. « Expiré » n'est pas gardé : un devis envoyé dont la validité est passée (le jour même, il ne l'est pas) ; un devis expiré n'est plus « envoyé ». Une facture porte son état de paiement (6.7) : non payée, payée en partie (avec le reste dû), payée, déduit des paiements notés, jamais gardé. Filtre par type, par état, ou les deux ; sans filtre, tout. Un type ou un état inconnu : 400. Aucun document : une liste vide. Rien d'un autre compte.",
    security(("session" = [])),
    params(FiltreEntree),
    responses(
        (status = 200, description = "Mes documents émis (éventuellement filtrés)", body = ListeDocumentsVue,
            example = json!({"documents": [{"document_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ad", "type": "devis", "reference": "D-2026-0001", "client": "Awa Diallo", "emis_le": "2026-11-19", "etat": "envoye", "devis_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ac", "validite": "2026-12-31"}]})),
        (status = 400, description = "Type ou état inconnu, ou paramètre inconnu : rien n'est lu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Cet état de document n'existe pas."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn documents(etat: web::Data<AppState>, ctx: ContexteHttp, filtre: web::Query<FiltreEntree>) -> HttpResponse {
    let f = filtre.into_inner();
    let filtre = FiltreSuivi { type_document: f.type_document, etat: f.etat };
    let lectures = AccueilSqlx::new(etat.pool.clone());
    let r = match crate::devis::regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    match (ListerDocuments { documents: &lectures, aujourd_hui: adaptateurs::profils::date_du_jour() }).executer(&ctx.0, &filtre).await {
        Ok(v) => HttpResponse::Ok().json(ListeDocumentsVue { documents: v.iter().map(|d| document_vue(d, r.as_ref())).collect() }),
        Err(e) => reponse(&e),
    }
}

/// Story 7.3 : les sommes en jeu, dans la monnaie du profil du compte ; `null` : aucun profil choisi
/// (rien n'est compté).
#[derive(Serialize, ToSchema)]
pub struct SommesEnJeuVue {
    /// Le reste à encaisser : net à payer attendu de chaque facture non payée ou payée en partie,
    /// moins ses paiements (un trop-perçu ne retranche rien).
    reste_a_encaisser: Option<MontantVue>,
    /// Combien de factures y sont comptées.
    #[schema(example = 2)]
    factures: u32,
    /// À part : le total dû des devis envoyés sans réponse (ni expirés).
    devis_sans_reponse: Option<MontantVue>,
    /// Combien de devis y sont comptés.
    #[schema(example = 1)]
    devis: u32,
    /// Combien de documents sont laissés de côté : une somme qui dépend d'une valeur « non
    /// renseignée » (G7), ou dans une autre monnaie que celle du profil.
    #[schema(example = 0)]
    laisses_de_cote: u32,
}

#[utoipa::path(
    get, path = "/api/v1/sommes-en-jeu", operation_id = "sommes_en_jeu_lire", tag = "suivi",
    summary = "Voir les sommes en jeu",
    description = "Lecture seule. Story 7.3 (FR-062) : calculées par le service seul, sur mes documents émis, dans la monnaie du profil de mon compte : le reste à encaisser (net à payer attendu de chaque facture non payée ou payée en partie, moins ses paiements), et à part le total dû des devis envoyés sans réponse (ni expirés). Un document dont la somme dépend d'une valeur « non renseignée », ou dans une autre monnaie, n'est pas compté : `laisses_de_cote` dit combien. Aucun document : des sommes nulles. Rien d'un autre compte, aucune somme reprise de l'écran.",
    security(("session" = [])),
    responses(
        (status = 200, description = "Les sommes en jeu", body = SommesEnJeuVue,
            example = json!({"reste_a_encaisser": {"unites_mineures": 1600, "monnaie": "ZZZ", "decimales": 0, "affiche": "1 600 Z", "saisie": "1600"}, "factures": 2, "devis_sans_reponse": {"unites_mineures": 700, "monnaie": "ZZZ", "decimales": 0, "affiche": "700 Z", "saisie": "700"}, "devis": 1, "laisses_de_cote": 0})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn sommes_en_jeu(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let r = match crate::devis::regle(&etat, &ctx.0).await {
        Ok(r) => r,
        Err(e) => return reponse(&e),
    };
    let monnaie = r.as_ref().map(|r| r.monnaie.code.clone());
    let lectures = AccueilSqlx::new(etat.pool.clone());
    let cas = LireSommesEnJeu { documents: &lectures, aujourd_hui: adaptateurs::profils::date_du_jour(), monnaie: monnaie.as_deref() };
    match cas.executer(&ctx.0).await {
        Ok(s) => {
            let m = |u: i64| monnaie.as_deref().map(|c| montant_vue(u, c, r.as_ref()));
            let n = |x: usize| u32::try_from(x).unwrap_or(u32::MAX);
            HttpResponse::Ok().json(SommesEnJeuVue {
                reste_a_encaisser: m(s.reste_a_encaisser),
                factures: n(s.factures),
                devis_sans_reponse: m(s.devis_sans_reponse),
                devis: n(s.devis),
                laisses_de_cote: n(s.laisses_de_cote),
            })
        }
        Err(e) => reponse(&e),
    }
}
