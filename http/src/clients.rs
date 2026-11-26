//! Routes des clients (stories 3.1 à 3.3) : créer (identifiant tiré par l'écran, rejouable),
//! lister, lire, modifier (depuis une version). Toutes de portée « Compte » : le compte est celui de
//! la session, jamais celui d'une requête ; le propriétaire ne figure dans aucune entrée. Une fiche
//! d'un autre compte répond exactement comme une fiche absente (404, même corps). Écrit à neuf.
//!
//! Story 3.7 : retirer (`POST …/{id}/retrait`, après confirmation : le service choisit, archivé ou
//! supprimé) et rétablir (`POST …/{id}/retablissement`) ; la liste des archivés (`?archives=true`) ;
//! une fiche archivée en lecture seule (422 `client_archive`).

use actix_web::{web, HttpResponse};
use adaptateurs::clients::DepotClientsSqlx;
use application::clients::{ChercherClients, CreerClient, IssueRetrait, LireClient, ModifierClient, RefusRetrait, RetablirClient, RetirerClient};
use application::ecriture::RefusEcriture;
use domaine::clients::{ClientEnLigne, FicheClient, SaisieClient, TypeDeClient, MESSAGE_MODIFIER_ARCHIVE};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, reponse_ecriture, EnLigne, Erreur, ErreurConflit};
use crate::AppState;

/// Particulier ou entreprise.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TypeClient {
    Particulier,
    Entreprise,
}

impl From<TypeClient> for TypeDeClient {
    fn from(t: TypeClient) -> Self {
        match t {
            TypeClient::Particulier => TypeDeClient::Particulier,
            TypeClient::Entreprise => TypeDeClient::Entreprise,
        }
    }
}

impl From<TypeDeClient> for TypeClient {
    fn from(t: TypeDeClient) -> Self {
        match t {
            TypeDeClient::Particulier => TypeClient::Particulier,
            TypeDeClient::Entreprise => TypeClient::Entreprise,
        }
    }
}

/// Créer une fiche : son identifiant est tiré par l'écran (UUID), une fois par formulaire ; la même
/// création rejouée ne crée rien de plus.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ClientCreer {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ab")]
    id: String,
    #[schema(example = "Awa Diallo", max_length = 100)]
    nom: String,
    #[serde(rename = "type")]
    type_client: TypeClient,
    #[serde(default)]
    #[schema(max_length = 200)]
    adresse: Option<String>,
    #[serde(default)]
    #[schema(max_length = 100)]
    ville: Option<String>,
    #[serde(default)]
    #[schema(max_length = 30)]
    telephone: Option<String>,
    #[serde(default)]
    #[schema(max_length = 254)]
    adresse_electronique: Option<String>,
    #[serde(default)]
    #[schema(max_length = 2000)]
    notes: Option<String>,
}

/// Modifier une fiche : la version dont on part, et la fiche entière.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ClientModifier {
    /// Version de la fiche dont part la modification (celle de la dernière lecture).
    #[schema(example = 1)]
    version: Option<u64>,
    #[schema(example = "Awa Diallo", max_length = 100)]
    nom: String,
    #[serde(rename = "type")]
    type_client: TypeClient,
    #[serde(default)]
    #[schema(max_length = 200)]
    adresse: Option<String>,
    #[serde(default)]
    #[schema(max_length = 100)]
    ville: Option<String>,
    #[serde(default)]
    #[schema(max_length = 30)]
    telephone: Option<String>,
    #[serde(default)]
    #[schema(max_length = 254)]
    adresse_electronique: Option<String>,
    #[serde(default)]
    #[schema(max_length = 2000)]
    notes: Option<String>,
}

/// Une fiche client, telle qu'elle est en ligne.
#[derive(Serialize, ToSchema)]
pub struct ClientVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ab")]
    id: String,
    /// Version en ligne : celle dont part une modification.
    #[schema(example = 1)]
    version: u64,
    #[schema(example = "Awa Diallo")]
    nom: String,
    #[serde(rename = "type")]
    type_client: TypeClient,
    adresse: Option<String>,
    ville: Option<String>,
    telephone: Option<String>,
    adresse_electronique: Option<String>,
    notes: Option<String>,
    /// Story 3.7 : date de son archivage ; vide pour un client courant. Archivée, la fiche est en
    /// lecture seule (on la rétablit pour la modifier).
    #[schema(example = json!(null))]
    archive_le: Option<String>,
}

/// Une ligne de la liste : nom, type, téléphone (story 3.7 : et date d'archivage, dans la liste des
/// archivés).
#[derive(Serialize, ToSchema)]
pub struct ClientResume {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ab")]
    id: String,
    #[schema(example = "Awa Diallo")]
    nom: String,
    #[serde(rename = "type")]
    type_client: TypeClient,
    telephone: Option<String>,
    archive_le: Option<String>,
}

/// Les clients du compte : tous, dans un ordre stable (par nom) ; ou, avec un texte cherché (3.5),
/// ceux dont le nom le contient (accents, casse et espaces sans effet), au plus 50, rangés par nom.
#[derive(Serialize, ToSchema)]
pub struct ListeClients {
    clients: Vec<ClientResume>,
    /// Story 3.5 : d'autres fiches correspondent au texte cherché, au-delà des 50 montrées.
    affinez: bool,
}

/// Story 3.5 : le texte cherché, facultatif ; vide ou absent, ce n'est pas une recherche (la liste
/// entière). Au plus 100 caractères, comptés tels que saisis.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct RechercheEntree {
    /// Une partie du nom du client.
    #[param(max_length = 100)]
    texte: Option<String>,
    /// Story 3.7 : `true` pour la liste des clients archivés (et y chercher) ; absent : les courants.
    archives: Option<bool>,
}

/// Story 3.7 — retirer un client : la version lue, et la confirmation donnée à l'écran.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RetraitEntree {
    /// Version de la fiche dont part le retrait (celle de la dernière lecture).
    #[schema(example = 1)]
    version: Option<u64>,
    /// Le retrait a été confirmé à l'écran ; sans elle, rien ne change.
    #[serde(default)]
    #[schema(example = true)]
    confirmation: bool,
}

/// Story 3.7 — rétablir un client archivé, depuis la version lue.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RetablissementEntree {
    #[schema(example = 2)]
    version: Option<u64>,
}

/// L'issue d'un retrait, choisie par le service.
#[derive(Serialize, ToSchema, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum IssueRetraitVue {
    /// Aucun document ne le citait : la fiche et ses identifiants sont effacés.
    Supprime,
    /// Cité par un document : archivé, ses documents inchangés.
    Archive,
}

/// Ce que dit le service après un retrait : l'issue, et la fiche archivée (absente si supprimée).
#[derive(Serialize, ToSchema)]
pub struct RetraitVue {
    issue: IssueRetraitVue,
    client: Option<ClientVue>,
}

fn vue_de(id: &str, version: u64, f: &FicheClient) -> ClientVue {
    ClientVue {
        id: id.to_string(),
        version,
        nom: f.nom().into(),
        type_client: f.type_client().into(),
        adresse: f.adresse().map(Into::into),
        ville: f.ville().map(Into::into),
        telephone: f.telephone().map(Into::into),
        adresse_electronique: f.adresse_electronique().map(Into::into),
        notes: f.notes().map(Into::into),
        archive_le: None,
    }
}

fn vue(c: &ClientEnLigne) -> ClientVue {
    ClientVue { archive_le: c.archive_le.clone(), ..vue_de(&c.id, c.fiche.version.valeur(), &c.fiche.donnee) }
}

/// Un refus de retrait ou de rétablissement : le conflit porte la fiche en ligne, sous sa vue.
fn refus_retrait(r: &RefusRetrait) -> HttpResponse {
    match r {
        RefusRetrait::Conflit { message, en_ligne } => match serde_json::to_value(vue(en_ligne)) {
            Ok(donnee) => HttpResponse::Conflict().json(ErreurConflit { code: "conflit".into(), message: message.clone(), en_ligne: EnLigne { version: en_ligne.fiche.version.valeur(), donnee } }),
            Err(_) => reponse(&application::ErreurApplication::Depot("vue du conflit".into())),
        },
        RefusRetrait::Autre(e) => reponse(e),
    }
}

/// Un refus d'écriture : un conflit porte la fiche en ligne, sous la forme de sa vue (S0.12).
fn refus(r: &RefusEcriture<FicheClient>, id: &str) -> HttpResponse {
    let version = match r {
        RefusEcriture::Conflit(v) => v.version.valeur(),
        RefusEcriture::Autre(_) => 0,
    };
    reponse_ecriture(r, |f| vue_de(id, version, f))
}

#[utoipa::path(
    get, path = "/api/v1/clients", operation_id = "clients_lister", tag = "clients",
    summary = "Lister ses clients, ou les chercher par une partie de leur nom",
    description = "Sans texte : tous les clients courants du compte, rangés par nom (ordre stable), avec leur nom, leur type et leur téléphone. Avec un texte (story 3.5) : ceux dont le nom le contient, accents, casse et espaces autour sans effet, `%`, `_` et `\\` cherchés comme des caractères, rangés par nom, au plus 50 (`affinez` dit qu'il y en a d'autres). Story 3.7 : avec `archives=true`, la liste des clients archivés (et la recherche parmi eux) ; un client archivé n'est jamais dans la liste courante. Rien d'un autre compte.",
    security(("session" = [])),
    params(RechercheEntree),
    responses(
        (status = 200, description = "Les clients du compte, ou ceux que le texte trouve (liste vide s'il n'y en a aucun)", body = ListeClients,
            example = json!({"clients": [{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "nom": "Awa Diallo", "type": "particulier", "telephone": null, "archive_le": null}], "affinez": false})),
        (status = 400, description = "Texte cherché plus long que le nom d'un client, ou paramètre inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Le texte cherché ne peut dépasser 100 caractères."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn lister(etat: web::Data<AppState>, ctx: ContexteHttp, recherche: web::Query<RechercheEntree>) -> HttpResponse {
    let d = DepotClientsSqlx::new(etat.pool.clone());
    let r = recherche.into_inner();
    let texte = r.texte.unwrap_or_default();
    match (ChercherClients { clients: &d }).executer(&ctx.0, &texte, r.archives.unwrap_or(false)).await {
        Ok(r) => HttpResponse::Ok().json(ListeClients {
            affinez: r.affinez,
            clients: r
                .clients
                .iter()
                .map(|c| ClientResume {
                    id: c.id.clone(),
                    nom: c.fiche.donnee.nom().into(),
                    type_client: c.fiche.donnee.type_client().into(),
                    telephone: c.fiche.donnee.telephone().map(Into::into),
                    archive_le: c.archive_le.clone(),
                })
                .collect(),
        }),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    post, path = "/api/v1/clients", operation_id = "client_creer", tag = "clients",
    summary = "Ajouter un client",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. L'identifiant est tiré par l'écran ; la même création rejouée (réponse perdue, double appui) ne crée rien de plus et rend la même fiche. Le même identifiant avec un autre contenu : conflit, avec la fiche en ligne.",
    security(("session" = [])),
    request_body(content = ClientCreer, example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "nom": "Awa Diallo", "type": "particulier", "telephone": "00 11 22 33"})),
    responses(
        (status = 201, description = "Fiche créée (ou création rejouée)", body = ClientVue,
            example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "version": 1, "nom": "Awa Diallo", "type": "particulier", "adresse": null, "ville": null, "telephone": "00 11 22 33", "adresse_electronique": null, "notes": null, "archive_le": null})),
        (status = 400, description = "Nom vide, texte trop long, adresse électronique mal formée, type hors liste, identifiant mal formé, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Le nom est obligatoire."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 409, description = "Le même identifiant porte déjà une autre fiche : voici la fiche en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 1, "donnee": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "version": 1, "nom": "Awa Diallo", "type": "particulier", "adresse": null, "ville": null, "telephone": null, "adresse_electronique": null, "notes": null, "archive_le": null}}})),
    )
)]
pub async fn creer(etat: web::Data<AppState>, ctx: ContexteHttp, corps: web::Json<ClientCreer>) -> HttpResponse {
    let c = corps.into_inner();
    let saisie = SaisieClient {
        nom: c.nom,
        type_client: Some(c.type_client.into()),
        adresse: c.adresse,
        ville: c.ville,
        telephone: c.telephone,
        adresse_electronique: c.adresse_electronique,
        notes: c.notes,
    };
    let d = DepotClientsSqlx::new(etat.pool.clone());
    let id = c.id.to_ascii_lowercase();
    match (CreerClient { clients: &d }).executer(&ctx.0, &c.id, &saisie).await {
        Ok(cree) => HttpResponse::Created().json(vue(&cree)),
        Err(r) => refus(&r, &id),
    }
}

#[utoipa::path(
    get, path = "/api/v1/clients/{id}", operation_id = "client_lire", tag = "clients",
    summary = "Consulter une fiche client",
    description = "Toute la fiche, et sa version. Une fiche qui n'existe pas, et celle d'un autre compte, répondent exactement de la même façon (404).",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la fiche (UUID)")),
    responses(
        (status = 200, description = "La fiche", body = ClientVue,
            example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "version": 2, "nom": "Awa Diallo", "type": "particulier", "adresse": null, "ville": null, "telephone": "00 11 22 33", "adresse_electronique": null, "notes": null, "archive_le": null})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Fiche introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>) -> HttpResponse {
    let d = DepotClientsSqlx::new(etat.pool.clone());
    match (LireClient { clients: &d }).executer(&ctx.0, &id).await {
        Ok(c) => HttpResponse::Ok().json(vue(&c)),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    put, path = "/api/v1/clients/{id}", operation_id = "client_modifier", tag = "clients",
    summary = "Modifier une fiche client",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. La fiche entière, et la version dont part la modification : appliquée seulement si c'est la version en ligne ; sinon conflit (409), avec la fiche en ligne, et rien n'est écrasé. Une fiche absente, ou d'un autre compte : 404.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la fiche (UUID)")),
    request_body(content = ClientModifier, example = json!({"version": 1, "nom": "Awa Diallo", "type": "particulier", "telephone": "44 55 66 77"})),
    responses(
        (status = 200, description = "Fiche modifiée, version suivante", body = ClientVue,
            example = json!({"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "version": 2, "nom": "Awa Diallo", "type": "particulier", "adresse": null, "ville": null, "telephone": "44 55 66 77", "adresse_electronique": null, "notes": null, "archive_le": null})),
        (status = 400, description = "Nom effacé, texte trop long, adresse électronique mal formée, type hors liste, version absente, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Le nom est obligatoire."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Fiche introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Story 3.7 : la fiche est archivée, en lecture seule ; rétablissez-la d'abord", body = Erreur,
            example = json!({"code": "client_archive", "message": MESSAGE_MODIFIER_ARCHIVE})),
        (status = 409, description = "La fiche a changé entre-temps : voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 2, "donnee": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "version": 2, "nom": "Awa Diallo", "type": "particulier", "adresse": null, "ville": null, "telephone": "00 11 22 33", "adresse_electronique": null, "notes": null, "archive_le": null}}})),
    )
)]
pub async fn modifier(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<ClientModifier>) -> HttpResponse {
    let c = corps.into_inner();
    let saisie = SaisieClient {
        nom: c.nom,
        type_client: Some(c.type_client.into()),
        adresse: c.adresse,
        ville: c.ville,
        telephone: c.telephone,
        adresse_electronique: c.adresse_electronique,
        notes: c.notes,
    };
    let d = DepotClientsSqlx::new(etat.pool.clone());
    let identifiant = id.to_ascii_lowercase();
    match (ModifierClient { clients: &d }).executer(&ctx.0, &id, c.version, &saisie).await {
        Ok(m) => HttpResponse::Ok().json(vue(&m)),
        Err(r) => refus(&r, &identifiant),
    }
}

const EXEMPLE_ARCHIVE: &str = r#"{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "version": 3, "nom": "Awa Diallo", "type": "particulier", "adresse": null, "ville": null, "telephone": null, "adresse_electronique": null, "notes": null, "archive_le": "2026-11-19T08:30:00Z"}"#;
const EXEMPLE_COURANT: &str = r#"{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "version": 4, "nom": "Awa Diallo", "type": "particulier", "adresse": null, "ville": null, "telephone": null, "adresse_electronique": null, "notes": null, "archive_le": null}"#;

fn exemple(texte: &str) -> serde_json::Value {
    serde_json::from_str(texte).expect("exemple JSON")
}

#[utoipa::path(
    post, path = "/api/v1/clients/{id}/retrait", operation_id = "client_retirer", tag = "clients",
    summary = "Retirer un client : le service l'archive ou le supprime",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Story 3.7 : après confirmation, depuis la version lue. **Le service choisit** : un client cité par un document (brouillon compris, ou document émis) est archivé — il sort de la liste courante, n'est plus proposé pour un nouveau document, reste lisible dans la liste des archivés, ses documents ne changent pas ; un client que rien ne cite est supprimé avec ses identifiants et ses qualités. Aucun appel ne supprime un client cité. Non confirmé : rien ne change (400). Une fiche absente, ou d'un autre compte : 404.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la fiche (UUID)")),
    request_body(content = RetraitEntree, example = json!({"version": 1, "confirmation": true})),
    responses(
        (status = 200, description = "Retiré : supprimé, ou archivé (la fiche archivée)", body = RetraitVue,
            example = json!({"issue": "archive", "client": exemple(EXEMPLE_ARCHIVE)})),
        (status = 400, description = "Retrait non confirmé, version absente ou nulle, identifiant mal formé, ou champ inconnu : rien ne change", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Le retrait d'un client doit être confirmé."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Fiche introuvable (absente, déjà supprimée, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "La fiche a changé entre-temps : rien n'est fait ; voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 2, "donnee": exemple(EXEMPLE_COURANT)}})),
    )
)]
pub async fn retirer(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<RetraitEntree>) -> HttpResponse {
    let d = DepotClientsSqlx::new(etat.pool.clone());
    match (RetirerClient { clients: &d }).executer(&ctx.0, &id, corps.version, corps.confirmation).await {
        Ok(IssueRetrait::Supprime) => HttpResponse::Ok().json(RetraitVue { issue: IssueRetraitVue::Supprime, client: None }),
        Ok(IssueRetrait::Archive(c)) => HttpResponse::Ok().json(RetraitVue { issue: IssueRetraitVue::Archive, client: Some(vue(&c)) }),
        Err(r) => refus_retrait(&r),
    }
}

#[utoipa::path(
    post, path = "/api/v1/clients/{id}/retablissement", operation_id = "client_retablir", tag = "clients",
    summary = "Rétablir un client archivé",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Story 3.7 : depuis la version lue, le client archivé redevient un client courant (proposition du PM) : il revient dans la liste, se modifie et se rattache de nouveau. Un client courant : conflit (409), rien n'est fait. Une fiche absente, ou d'un autre compte : 404.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant de la fiche (UUID)")),
    request_body(content = RetablissementEntree, example = json!({"version": 3})),
    responses(
        (status = 200, description = "Rétabli, version suivante", body = ClientVue, example = json!(exemple(EXEMPLE_COURANT))),
        (status = 400, description = "Version absente ou nulle, identifiant mal formé, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Une modification doit dire de quelle version elle part."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Fiche introuvable (absente, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "La fiche a changé entre-temps, ou elle n'est pas archivée : rien n'est fait ; voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "Ce client n'est pas archivé : il n'y a rien à rétablir.", "en_ligne": {"version": 4, "donnee": exemple(EXEMPLE_COURANT)}})),
    )
)]
pub async fn retablir(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<RetablissementEntree>) -> HttpResponse {
    let d = DepotClientsSqlx::new(etat.pool.clone());
    match (RetablirClient { clients: &d }).executer(&ctx.0, &id, corps.version).await {
        Ok(c) => HttpResponse::Ok().json(vue(&c)),
        Err(r) => refus_retrait(&r),
    }
}
