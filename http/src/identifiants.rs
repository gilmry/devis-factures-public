//! Routes des identifiants de l'entreprise et de ses références bancaires (story 2.4). Portée
//! « Compte ». Aucun nom d'identifiant d'un pays n'est écrit ici ni dans le contrat : les types, leur
//! caractère obligatoire, leur forme et la demande de références bancaires viennent du profil du
//! compte (catalogue livré). Écrit à neuf, dans un fichier à part (la voie 2 touche `entreprise.rs`).
//! Story 3.4 : les identifiants et les qualités d'une fiche client, sous-ressource de la fiche.

use actix_web::{web, HttpResponse};
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::reglage::{catalogue_livre as catalogue, DepotReglagesSqlx};
use application::ecriture::RefusEcriture;
use application::identifiants::{
    DeclarerIdentifiants, DeclarerIdentifiantsClient, Forme, LireIdentifiants, LireIdentifiantsClient, SaisieIdentifiants, SaisieIdentifiantsClient, TypeOffert, VueIdentifiants,
    VueIdentifiantsClient,
};
use domaine::identifiants::{IdentifiantsClient, IdentifiantsEmetteur};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, reponse_ecriture, Erreur, ErreurConflit};
use crate::AppState;

/// La forme d'un identifiant, quand le profil la donne ; un champ absent n'est pas contrôlé.
#[derive(Serialize, ToSchema)]
pub struct FormeVue {
    /// `chiffres` ou `lettres_et_chiffres`.
    #[schema(example = "chiffres")]
    caracteres: Option<String>,
    #[schema(example = 6)]
    longueur_min: Option<usize>,
    #[schema(example = 12)]
    longueur_max: Option<usize>,
}

/// Un type d'identifiant du profil.
#[derive(Serialize, ToSchema)]
pub struct TypeIdentifiantVue {
    #[schema(example = "type_a")]
    id: String,
    /// Nom tiré du profil.
    #[schema(example = "Identifiant A")]
    nom: String,
    /// Types de documents sur lesquels il est obligatoire (vide : facultatif).
    obligatoire_sur: Vec<String>,
    forme: Option<FormeVue>,
}

/// Un identifiant déclaré.
#[derive(Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct IdentifiantVue {
    #[serde(rename = "type")]
    #[schema(example = "type_a")]
    type_: String,
    #[schema(example = "123 456")]
    valeur: String,
}

/// Un identifiant obligatoire laissé vide : il manque pour émettre ce type de document.
#[derive(Serialize, ToSchema)]
pub struct ManquantVue {
    #[schema(example = "devis")]
    document: String,
    #[serde(rename = "type")]
    #[schema(example = "type_a")]
    type_: String,
    #[schema(example = "Identifiant A")]
    nom: String,
}

/// Les identifiants de l'entreprise, ses références bancaires, et ce que le profil en dit.
#[derive(Serialize, ToSchema)]
pub struct IdentifiantsVue {
    /// Version des identifiants (celle dont part une écriture).
    #[schema(example = 2)]
    version: u64,
    /// Le pays est-il choisi ? Sinon, aucun type n'est proposé.
    pays_choisi: bool,
    types: Vec<TypeIdentifiantVue>,
    identifiants: Vec<IdentifiantVue>,
    /// Le profil demande-t-il des références bancaires au régime du compte ?
    references_demandees: bool,
    #[schema(example = "")]
    references_bancaires: String,
    manquants: Vec<ManquantVue>,
}

fn forme(f: &Forme) -> FormeVue {
    FormeVue { caracteres: f.caracteres.clone(), longueur_min: f.longueur_min, longueur_max: f.longueur_max }
}

fn type_vue(t: &TypeOffert) -> TypeIdentifiantVue {
    TypeIdentifiantVue { id: t.id.clone(), nom: t.nom.clone(), obligatoire_sur: t.obligatoire_sur.clone(), forme: t.forme.as_ref().map(forme) }
}

fn identifiants(i: &IdentifiantsEmetteur) -> Vec<IdentifiantVue> {
    i.identifiants().iter().map(|x| IdentifiantVue { type_: x.type_().into(), valeur: x.valeur().into() }).collect()
}

fn vue(v: &VueIdentifiants) -> IdentifiantsVue {
    IdentifiantsVue {
        version: v.en_ligne.version.valeur(),
        pays_choisi: v.pays_choisi,
        types: v.types.iter().map(type_vue).collect(),
        identifiants: identifiants(&v.en_ligne.donnee),
        references_demandees: v.references_demandees,
        references_bancaires: v.en_ligne.donnee.references_bancaires().into(),
        manquants: v.manquants.iter().map(|m| ManquantVue { document: m.document.clone(), type_: m.type_.clone(), nom: m.nom.clone() }).collect(),
    }
}

/// La version en ligne rendue avec un conflit : les identifiants et les références, sans ce que le
/// profil en dit (l'écran les a déjà).
#[derive(Serialize, ToSchema)]
pub struct IdentifiantsEnLigneVue {
    version: u64,
    identifiants: Vec<IdentifiantVue>,
    references_bancaires: String,
}

/// Déclarer ses identifiants (types du profil) et ses références bancaires.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct IdentifiantsEntree {
    /// Version des identifiants dont part l'écriture (celle de la dernière lecture).
    #[schema(example = 1)]
    version: Option<u64>,
    #[serde(default)]
    identifiants: Vec<IdentifiantVue>,
    #[serde(default)]
    references_bancaires: String,
}

#[utoipa::path(
    get, path = "/api/v1/entreprise/identifiants", operation_id = "identifiants_lire", tag = "entreprise",
    summary = "Lire ses identifiants et ses références bancaires",
    description = "Les identifiants déclarés, les types que le profil du compte propose (nom, documents sur lesquels ils sont obligatoires, forme quand le profil la donne), si le profil demande des références bancaires au régime, et ce qui manque pour émettre chaque type de document. Pays non choisi : aucun type proposé. Aucune entreprise décrite : 404.",
    security(("session" = [])),
    responses(
        (status = 200, description = "Les identifiants", body = IdentifiantsVue,
            example = json!({"version": 2, "pays_choisi": true, "types": [{"id": "type_a", "nom": "Identifiant A", "obligatoire_sur": ["devis"], "forme": null}], "identifiants": [], "references_demandees": false, "references_bancaires": "", "manquants": [{"document": "devis", "type": "type_a", "nom": "Identifiant A"}]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "L'entreprise n'est pas encore décrite", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let (d, r) = (DepotIdentifiantsSqlx::new(etat.pool.clone()), DepotReglagesSqlx::new(etat.pool.clone()));
    match (LireIdentifiants { depot: &d, reglages: &r, catalogue: catalogue(), date: adaptateurs::profils::date_du_jour() }).executer(&ctx.0).await {
        Ok(v) => HttpResponse::Ok().json(vue(&v)),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    put, path = "/api/v1/entreprise/identifiants", operation_id = "identifiants_declarer", tag = "entreprise",
    summary = "Déclarer ses identifiants et ses références bancaires",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Depuis la version des identifiants : chaque type est un type du profil du compte, déclaré une fois, sa valeur respecte la forme que le profil donne (aucun contrôle sinon) ; un identifiant obligatoire peut rester vide (il est compté parmi ce qui manque). Des références bancaires que le profil ne demande pas au régime sont refusées. Sinon 400, rien n'est écrit. Version périmée : 409, avec la version en ligne. Aucune entreprise décrite : 404.",
    security(("session" = [])),
    request_body(content = IdentifiantsEntree, example = json!({"version": 1, "identifiants": [{"type": "type_a", "valeur": "123 456"}], "references_bancaires": ""})),
    responses(
        (status = 200, description = "Identifiants enregistrés, version suivante", body = IdentifiantsVue,
            example = json!({"version": 2, "pays_choisi": true, "types": [{"id": "type_a", "nom": "Identifiant A", "obligatoire_sur": ["devis"], "forme": null}], "identifiants": [{"type": "type_a", "valeur": "123 456"}], "references_demandees": false, "references_bancaires": "", "manquants": []})),
        (status = 400, description = "Type hors du profil, forme fausse, références non demandées, version absente, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Ce type d'identifiant n'est pas prévu par la règle de votre pays."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "L'entreprise n'est pas encore décrite", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Les identifiants ont changé entre-temps : voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 2, "donnee": {"version": 2, "identifiants": [], "references_bancaires": ""}}})),
    )
)]
pub async fn declarer(etat: web::Data<AppState>, ctx: ContexteHttp, corps: web::Json<IdentifiantsEntree>) -> HttpResponse {
    let c = corps.into_inner();
    let (d, r) = (DepotIdentifiantsSqlx::new(etat.pool.clone()), DepotReglagesSqlx::new(etat.pool.clone()));
    let s = SaisieIdentifiants { identifiants: c.identifiants.into_iter().map(|i| (i.type_, i.valeur)).collect(), references_bancaires: c.references_bancaires };
    let cas = DeclarerIdentifiants { depot: &d, reglages: &r, catalogue: catalogue(), date: adaptateurs::profils::date_du_jour() };
    match cas.executer(&ctx.0, c.version, &s).await {
        Ok(v) => HttpResponse::Ok().json(vue(&v)),
        Err(refus) => {
            let version = match &refus {
                RefusEcriture::Conflit(v) => v.version.valeur(),
                RefusEcriture::Autre(_) => 0,
            };
            reponse_ecriture(&refus, |x| IdentifiantsEnLigneVue { version, identifiants: identifiants(x), references_bancaires: x.references_bancaires().into() })
        }
    }
}

// --- Story 3.4 : identifiants et qualités d'une fiche client ----------------------------------------

/// Une qualité qu'un client peut avoir, selon le profil.
#[derive(Serialize, ToSchema)]
pub struct QualiteVue {
    #[schema(example = "qualite_a")]
    id: String,
    #[schema(example = "Qualité A")]
    libelle: String,
}

/// Les identifiants et qualités d'une fiche, et ce que le profil du compte en dit pour ce client.
#[derive(Serialize, ToSchema)]
pub struct IdentifiantsClientVue {
    /// Version des identifiants et qualités de la fiche (celle dont part une écriture).
    #[schema(example = 2)]
    version: u64,
    /// `particulier` ou `entreprise` : les types proposés en dépendent quand le profil le dit.
    #[schema(example = "entreprise")]
    type_client: String,
    pays_choisi: bool,
    types: Vec<TypeIdentifiantVue>,
    qualites_offertes: Vec<QualiteVue>,
    identifiants: Vec<IdentifiantVue>,
    qualites: Vec<String>,
}

fn identifiants_client(i: &IdentifiantsClient) -> Vec<IdentifiantVue> {
    i.identifiants().iter().map(|x| IdentifiantVue { type_: x.type_().into(), valeur: x.valeur().into() }).collect()
}

fn vue_client(v: &VueIdentifiantsClient) -> IdentifiantsClientVue {
    IdentifiantsClientVue {
        version: v.en_ligne.version.valeur(),
        type_client: v.type_client.as_str().into(),
        pays_choisi: v.pays_choisi,
        types: v.types.iter().map(type_vue).collect(),
        qualites_offertes: v.qualites.iter().map(|q| QualiteVue { id: q.id.clone(), libelle: q.libelle.clone() }).collect(),
        identifiants: identifiants_client(&v.en_ligne.donnee),
        qualites: v.en_ligne.donnee.qualites().to_vec(),
    }
}

/// La version en ligne rendue avec un conflit.
#[derive(Serialize, ToSchema)]
pub struct IdentifiantsClientEnLigneVue {
    version: u64,
    identifiants: Vec<IdentifiantVue>,
    qualites: Vec<String>,
}

/// Renseigner les identifiants (types du profil) et les qualités (clés du profil) d'une fiche.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct IdentifiantsClientEntree {
    #[schema(example = 1)]
    version: Option<u64>,
    #[serde(default)]
    identifiants: Vec<IdentifiantVue>,
    #[serde(default)]
    qualites: Vec<String>,
}

#[utoipa::path(
    get, path = "/api/v1/clients/{id}/identifiants", operation_id = "client_identifiants_lire", tag = "clients",
    summary = "Lire les identifiants et les qualités d'une fiche client",
    description = "Les identifiants et qualités déclarés, les types d'identifiants que le profil du compte propose pour ce type de client (nom, documents sur lesquels ils sont obligatoires, forme quand le profil la donne) et les qualités qu'il prévoit. Pays non choisi : aucun type ni aucune qualité proposés. Fiche absente ou d'un autre compte : 404, la même réponse.",
    params(("id" = String, Path, description = "Identifiant de la fiche")),
    security(("session" = [])),
    responses(
        (status = 200, description = "Les identifiants et qualités", body = IdentifiantsClientVue,
            example = json!({"version": 1, "type_client": "entreprise", "pays_choisi": true, "types": [{"id": "type_a", "nom": "Identifiant A", "obligatoire_sur": [], "forme": null}], "qualites_offertes": [{"id": "qualite_a", "libelle": "Qualité A"}], "identifiants": [], "qualites": []})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "Aucune fiche de ce compte sous cet identifiant", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn client_lire(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>) -> HttpResponse {
    let (d, r) = (DepotIdentifiantsSqlx::new(etat.pool.clone()), DepotReglagesSqlx::new(etat.pool.clone()));
    match (LireIdentifiantsClient { depot: &d, reglages: &r, catalogue: catalogue(), date: adaptateurs::profils::date_du_jour() }).executer(&ctx.0, &id).await {
        Ok(v) => HttpResponse::Ok().json(vue_client(&v)),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    put, path = "/api/v1/clients/{id}/identifiants", operation_id = "client_identifiants_declarer", tag = "clients",
    summary = "Renseigner les identifiants et les qualités d'une fiche client",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. La fiche est cherchée d'abord : absente ou d'un autre compte, 404. Depuis la version des identifiants de la fiche : chaque type est un type du profil pour ce client, déclaré une fois, de la forme que le profil donne ; chaque qualité est une qualité du profil (le service ne la déduit jamais). Sinon 400, rien n'est écrit. Version périmée : 409, avec la version en ligne.",
    params(("id" = String, Path, description = "Identifiant de la fiche")),
    security(("session" = [])),
    request_body(content = IdentifiantsClientEntree, example = json!({"version": 1, "identifiants": [{"type": "type_a", "valeur": "123 456"}], "qualites": []})),
    responses(
        (status = 200, description = "Enregistrés, version suivante", body = IdentifiantsClientVue,
            example = json!({"version": 2, "type_client": "entreprise", "pays_choisi": true, "types": [{"id": "type_a", "nom": "Identifiant A", "obligatoire_sur": [], "forme": null}], "qualites_offertes": [], "identifiants": [{"type": "type_a", "valeur": "123 456"}], "qualites": []})),
        (status = 400, description = "Type ou qualité hors du profil, forme fausse, version absente, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Cette qualité n'est pas prévue par la règle de votre pays."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Aucune fiche de ce compte sous cet identifiant", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 422, description = "Story 3.7 : la fiche est archivée, en lecture seule ; rétablissez-la d'abord", body = Erreur,
            example = json!({"code": "client_archive", "message": domaine::clients::MESSAGE_MODIFIER_ARCHIVE})),
        (status = 409, description = "Ils ont changé entre-temps : voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 2, "donnee": {"version": 2, "identifiants": [], "qualites": []}}})),
    )
)]
pub async fn client_declarer(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<IdentifiantsClientEntree>) -> HttpResponse {
    let c = corps.into_inner();
    let (d, r) = (DepotIdentifiantsSqlx::new(etat.pool.clone()), DepotReglagesSqlx::new(etat.pool.clone()));
    let s = SaisieIdentifiantsClient { identifiants: c.identifiants.into_iter().map(|i| (i.type_, i.valeur)).collect(), qualites: c.qualites };
    // Story 3.7 : une fiche archivée est en lecture seule, identifiants et qualités compris.
    if let Err(e) = application::clients::exiger_client_courant(&adaptateurs::clients::DepotClientsSqlx::new(etat.pool.clone()), &ctx.0, &id).await {
        return crate::erreurs::reponse(&e);
    }
    let cas = DeclarerIdentifiantsClient { depot: &d, reglages: &r, catalogue: catalogue(), date: adaptateurs::profils::date_du_jour() };
    match cas.executer(&ctx.0, &id, c.version, &s).await {
        Ok(v) => HttpResponse::Ok().json(vue_client(&v)),
        Err(refus) => {
            let version = match &refus {
                RefusEcriture::Conflit(v) => v.version.valeur(),
                RefusEcriture::Autre(_) => 0,
            };
            reponse_ecriture(&refus, |x| IdentifiantsClientEnLigneVue { version, identifiants: identifiants_client(x), qualites: x.qualites().to_vec() })
        }
    }
}
