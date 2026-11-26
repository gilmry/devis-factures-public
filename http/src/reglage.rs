//! Routes du pays, du régime et des déclarations (story 2.2) : les profils offerts au choix, le
//! réglage de l'entreprise, le choisir depuis la version du réglage. Portée « Compte ». Aucune
//! liste de pays n'est écrite ici ni dans le contrat : tout vient du catalogue des profils **livrés**,
//! embarqué et validé au démarrage (une fixture n'y est jamais). Aucun taux, aucune monnaie, aucune
//! mention n'est accepté de l'écran (champ inconnu refusé). Écrit à neuf.

use actix_web::{web, HttpResponse};
use adaptateurs::reglage::{catalogue_livre as catalogue, DepotReglagesSqlx};
use application::ecriture::RefusEcriture;
use application::reglage::{profils_offerts, ChoisirPaysEtRegime, LireReglage, ProfilOffert, SaisieReglage};
use domaine::reglage::{ReglageEnLigne, ReglageFiscal};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::erreurs::{reponse, reponse_ecriture, Erreur, ErreurConflit};
use crate::AppState;

#[derive(Serialize, ToSchema)]
pub struct RegimeVue {
    #[schema(example = "regime_a")]
    id: String,
    /// Nom d'affichage, tiré du profil.
    #[schema(example = "Régime A")]
    nom: String,
    /// Autres noms sous lesquels le régime est connu (profil).
    synonymes: Vec<String>,
}

#[derive(Serialize, ToSchema)]
pub struct DeclarationVue {
    #[schema(example = "declaration_a")]
    id: String,
    #[schema(example = "Déclaration A")]
    libelle: String,
}

/// Un profil offert au choix : son code, son nom, ses régimes et ses déclarations renseignés.
#[derive(Serialize, ToSchema)]
pub struct ProfilVue {
    #[schema(example = "ZZ")]
    code: String,
    #[schema(example = "Pays d'essai")]
    nom: String,
    regimes: Vec<RegimeVue>,
    declarations: Vec<DeclarationVue>,
}

/// Les profils livrés, dans l'ordre du catalogue.
#[derive(Serialize, ToSchema)]
pub struct ListeProfils {
    profils: Vec<ProfilVue>,
}

fn profil_vue(p: ProfilOffert) -> ProfilVue {
    ProfilVue {
        code: p.code,
        nom: p.nom,
        regimes: p.regimes.into_iter().map(|r| RegimeVue { id: r.id, nom: r.nom, synonymes: r.synonymes }).collect(),
        declarations: p.declarations.into_iter().map(|d| DeclarationVue { id: d.id, libelle: d.libelle }).collect(),
    }
}

/// Le pays, le régime et les déclarations de l'entreprise, sous la version du réglage ; aucun
/// tant que le pays n'est pas choisi.
#[derive(Serialize, ToSchema)]
pub struct ReglageVue {
    #[schema(example = 2)]
    version: u64,
    #[schema(example = "ZZ")]
    pays: Option<String>,
    #[schema(example = "regime_a")]
    regime: Option<String>,
    declarations: Vec<String>,
}

fn vue_de(version: u64, r: &Option<ReglageFiscal>) -> ReglageVue {
    ReglageVue {
        version,
        pays: r.as_ref().map(|r| r.pays().to_string()),
        regime: r.as_ref().map(|r| r.regime().to_string()),
        declarations: r.as_ref().map(|r| r.declarations().to_vec()).unwrap_or_default(),
    }
}

fn vue(v: &ReglageEnLigne) -> ReglageVue {
    vue_de(v.version.valeur(), &v.donnee)
}

/// Choisir son pays et son régime, faire ses déclarations : des clés du profil, rien d'autre.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReglageEntree {
    /// Version de l'entreprise dont part l'écriture (celle de la dernière lecture).
    #[schema(example = 1)]
    version: Option<u64>,
    #[schema(example = "ZZ")]
    pays: String,
    #[schema(example = "regime_a")]
    regime: String,
    #[serde(default)]
    declarations: Vec<String>,
}

#[utoipa::path(
    get, path = "/api/v1/profils", operation_id = "profils_lister", tag = "entreprise",
    summary = "Les pays proposés, leurs régimes et leurs déclarations",
    description = "Les profils livrés (jamais une fixture), dans l'ordre du catalogue : pour chacun, son code et son nom, ses régimes sous leurs noms d'affichage et ses déclarations, renseignés à la date du jour. Aucune valeur non renseignée.",
    security(("session" = [])),
    responses(
        (status = 200, description = "Les profils offerts au choix", body = ListeProfils,
            example = json!({"profils": [{"code": "ZZ", "nom": "Pays d'essai", "regimes": [{"id": "regime_a", "nom": "Régime A", "synonymes": []}], "declarations": [{"id": "declaration_a", "libelle": "Déclaration A"}]}]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
    )
)]
pub async fn profils(_ctx: ContexteHttp) -> HttpResponse {
    let offerts = profils_offerts(catalogue(), adaptateurs::profils::date_du_jour());
    HttpResponse::Ok().json(ListeProfils { profils: offerts.into_iter().map(profil_vue).collect() })
}

#[utoipa::path(
    get, path = "/api/v1/entreprise/pays-et-regime", operation_id = "reglage_lire", tag = "entreprise",
    summary = "Lire son pays, son régime et ses déclarations",
    description = "Sous la version du réglage (celle dont part une écriture) ; pays et régime absents tant qu'ils ne sont pas choisis. Aucune entreprise décrite : 404.",
    security(("session" = [])),
    responses(
        (status = 200, description = "Le réglage", body = ReglageVue,
            example = json!({"version": 2, "pays": "ZZ", "regime": "regime_a", "declarations": []})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "L'entreprise n'est pas encore décrite", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn lire(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let d = DepotReglagesSqlx::new(etat.pool.clone());
    match (LireReglage { depot: &d }).executer(&ctx.0).await {
        Ok(v) => HttpResponse::Ok().json(vue(&v)),
        Err(e) => reponse(&e),
    }
}

#[utoipa::path(
    put, path = "/api/v1/entreprise/pays-et-regime", operation_id = "reglage_choisir", tag = "entreprise",
    summary = "Choisir son pays et son régime, faire ses déclarations",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Depuis la version du réglage : le pays est un profil livré, le régime un régime de ce profil, chaque déclaration une déclaration de ce profil ; sinon 400, rien n'est écrit. Aucun taux, aucune monnaie, aucune mention ne se saisit (champ inconnu : 400). Version périmée : 409, avec la version en ligne. Aucune entreprise décrite : 404.",
    security(("session" = [])),
    request_body(content = ReglageEntree, example = json!({"version": 1, "pays": "ZZ", "regime": "regime_a", "declarations": []})),
    responses(
        (status = 200, description = "Réglage enregistré, version suivante de l'entreprise", body = ReglageVue,
            example = json!({"version": 2, "pays": "ZZ", "regime": "regime_a", "declarations": []})),
        (status = 400, description = "Pays non proposé, régime ou déclaration hors du profil, version absente, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Ce régime n'est pas un régime du pays choisi."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "L'entreprise n'est pas encore décrite", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Le réglage a changé entre-temps : voici la version en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": "La donnée a changé entre-temps : voici la version en ligne.", "en_ligne": {"version": 2, "donnee": {"version": 2, "pays": "ZZ", "regime": "regime_a", "declarations": []}}})),
    )
)]
pub async fn choisir(etat: web::Data<AppState>, ctx: ContexteHttp, corps: web::Json<ReglageEntree>) -> HttpResponse {
    let c = corps.into_inner();
    let d = DepotReglagesSqlx::new(etat.pool.clone());
    let s = SaisieReglage { pays: c.pays, regime: c.regime, declarations: c.declarations };
    let documents = adaptateurs::emission::DepotDocumentsEmisSqlx::new(etat.pool.clone());
    let choisir = ChoisirPaysEtRegime { depot: &d, catalogue: catalogue(), date: adaptateurs::profils::date_du_jour(), documents: &documents };
    match choisir.executer(&ctx.0, c.version, &s).await {
        Ok(v) => HttpResponse::Ok().json(vue(&v)),
        Err(r) => {
            let version = match &r {
                RefusEcriture::Conflit(v) => v.version.valeur(),
                RefusEcriture::Autre(_) => 0,
            };
            reponse_ecriture(&r, |x| vue_de(version, x))
        }
    }
}

/// Story 6.10 — l'état du dispositif d'émission que le pays de l'entreprise exige (raccordé ou non),
/// et l'avertissement qu'il impose avant une facture, une facture d'acompte ou un avoir (texte du profil, P12, R1).
/// Rien n'est gardé : la trace « montré » ne s'écrit qu'avant une émission.
#[derive(Serialize, ToSchema)]
pub struct DispositifVue {
    /// `sans_objet`, `requis_non_raccorde` ou `raccorde` ; absent tant que le pays n'est pas choisi.
    #[schema(example = "requis_non_raccorde")]
    etat: Option<String>,
    /// Le texte du profil, à montrer tel quel ; absent quand rien n'est à montrer.
    #[schema(example = "Texte d'avertissement du profil.")]
    avertissement: Option<String>,
}

#[utoipa::path(
    get, path = "/api/v1/entreprise/dispositif", operation_id = "dispositif_lire", tag = "entreprise",
    summary = "Lire l'état du dispositif d'émission de son pays, et l'avertissement qu'il impose",
    description = "Lu du profil du pays de l'entreprise, à la date du jour (date d'obligation comprise). L'état dit si le dispositif est sans objet, requis et non raccordé, ou raccordé ; l'avertissement est le texte du profil que le service montre avant chaque facture, facture d'acompte ou avoir. Pays non choisi : ni état ni avertissement. Lecture seule : rien n'est gardé. Aucune entreprise décrite : 404.",
    security(("session" = [])),
    responses(
        (status = 200, description = "L'état du dispositif et l'avertissement", body = DispositifVue,
            example = json!({"etat": "requis_non_raccorde", "avertissement": "Texte d'avertissement du profil."})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 404, description = "L'entreprise n'est pas encore décrite", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
    )
)]
pub async fn dispositif(etat: web::Data<AppState>, ctx: ContexteHttp) -> HttpResponse {
    let d = DepotReglagesSqlx::new(etat.pool.clone());
    // Une entreprise non décrite : 404, comme la lecture du réglage.
    if let Err(e) = (LireReglage { depot: &d }).executer(&ctx.0).await {
        return reponse(&e);
    }
    let horloge = adaptateurs::horloge::HorlogeDuFuseau::systeme();
    match (application::avertissement::LireDispositif { catalogue: catalogue(), horloge: &horloge, reglages: &d }).executer(&ctx.0).await {
        Ok(v) => HttpResponse::Ok().json(DispositifVue { etat: v.etat.map(|e| e.cle().to_string()), avertissement: v.avertissement }),
        Err(e) => reponse(&e),
    }
}
