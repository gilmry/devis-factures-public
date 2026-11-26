//! Tests de contrat (S0.6) — **pilotés par le document OpenAPI généré** et par le catalogue.
//!
//! Repris de Carnet (fin de `http-a/tests/contrat.rs`, commit `0599224c`, licence MIT,
//! AVIS-TIERS.md : les tests sur le document, sans les scénarios métier de Carnet) ; réduits à la
//! portée de ce dépôt (pas de jeton de service, pas d'établissement).
//!
//! Partie statique (sans base, gate `unit`) : chaque opération a un `operationId` ; chaque réponse
//! JSON et chaque corps de requête JSON déclarent un **exemple** conforme à son schéma ; aucun
//! schéma n'expose un champ secret ; **chaque code de réponse déclaré a un scénario** (écrit, ou
//! généré : 400 champ inconnu) ; aucun scénario ne vise un code non déclaré ; pour chaque corps
//! JSON, un champ inconnu (et un champ « propriétaire ») vaut 400 `validation_champ_inconnu`.
//! Partie vivante (`#[ignore]`, base réelle, jouée par le gate `contrat`) : chaque scénario est
//! joué ; le statut obtenu est celui déclaré et le corps est conforme au schéma.
use actix_web::test as at;
use actix_web::{web, App};
use df_http::{configure, socle, AppState};
use serde_json::{json, Value};

/// Aucun schéma ne nomme une empreinte, un secret de session ou le propriétaire. (`mot_de_passe`
/// est une entrée, jamais une sortie : contrôlé à part.)
const CHAMPS_INTERDITS: &[&str] = &["empreinte", "secret", "jeton_lien", "compte_id", "adresse_de_contact"];

fn document() -> Value {
    serde_json::from_str(&df_http::openapi::document()).expect("document OpenAPI")
}

/// (operation_id, méthode, chemin, opération) pour chaque opération du document.
fn operations(doc: &Value) -> Vec<(String, String, String, Value)> {
    let mut v = Vec::new();
    for (chemin, item) in doc["paths"].as_object().unwrap() {
        for (methode, op) in item.as_object().unwrap() {
            if ["get", "post", "put", "patch", "delete"].contains(&methode.as_str()) {
                let id = op["operationId"].as_str().unwrap_or("").to_string();
                v.push((id, methode.clone(), chemin.clone(), op.clone()));
            }
        }
    }
    v
}

/// Valide `instance` contre `schema` en résolvant les `$ref` locales (`#/components/schemas/…`).
fn valider(doc: &Value, schema: &Value, instance: &Value) -> Result<(), String> {
    let racine = json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "components": doc["components"],
        "allOf": [schema]
    });
    let validateur = jsonschema::validator_for(&racine).map_err(|e| e.to_string())?;
    let erreurs: Vec<String> = validateur.iter_errors(instance).map(|e| e.to_string()).collect();
    if erreurs.is_empty() { Ok(()) } else { Err(erreurs.join(" ; ")) }
}

fn contenu_json(reponse: &Value) -> Option<&Value> {
    reponse.get("content").and_then(|c| c.get("application/json"))
}

fn schema_reponse<'a>(doc: &'a Value, operation_id: &str, statut: u16) -> Option<&'a Value> {
    for (chemin, item) in doc["paths"].as_object().unwrap() {
        for (methode, op) in item.as_object().unwrap() {
            if op["operationId"] == operation_id {
                return doc["paths"][chemin][methode]["responses"][statut.to_string()]["content"]["application/json"]
                    .get("schema");
            }
        }
    }
    None
}

// --- Scénarios : une opération, un code attendu, l'application qui le produit, la requête. -------

#[derive(Clone, Copy, PartialEq)]
enum AppKind {
    /// Base réelle (gate `contrat`, partie vivante).
    Normale,
    /// Base arrêtée : rien n'écoute (503).
    Degradee,
    /// Story 5.1 : base réelle, borne de taille des fichiers très basse (le refus 422).
    Bornee,
}

/// Données posées avant les scénarios (par l'API elle-même).
struct Jeu {
    /// Compte d'essai actif (S0.8) : son adresse, le secret de sa session ouverte, un lien de
    /// nouveau mot de passe non consommé.
    adresse: String,
    session: String,
    lien: String,
    /// Lien de confirmation d'une inscription demandée par l'API (story 1.1), lu dans la file.
    confirmation: String,
    /// Story 1.3 : sessions de comptes à part (celle du jeu est fermée par deux scénarios) : un
    /// compte qui change son mot de passe, un compte verrouillé, un compte pour les corps des routes
    /// de compte (champ inconnu, joué sur la base réelle).
    session_mdp: String,
    /// Story 1.6 : la session d'un compte à part, fermé par le scénario 204 de `compte_fermer`.
    session_fermeture: String,
    session_verrou: String,
    /// Le compte de `session_verrou` : verrouillé juste avant les scénarios (le verrou dure une
    /// minute ; posé à la préparation, il expirait pendant les cas croisés de l'arbre fusionné).
    verrou: String,
    session_corps: String,
    /// Stories 3.1 à 3.3 : le compte des clients (sa session, une fiche posée par l'API) et un autre
    /// compte, pour les accès croisés (une fiche d'un autre répond comme une fiche absente).
    session_clients: String,
    session_autre: String,
    client: String,
    /// Story 4.1 : un brouillon posé par l'API sur le compte des clients (rattaché à sa fiche).
    devis: String,
    /// Story 4.2 : un brouillon posé pour être supprimé (le scénario 204 consomme le sien).
    devis_a_supprimer: String,
    /// Story 2.2 : un compte dont l'entreprise est décrite (version 1), pour choisir pays et régime.
    session_reglage: String,
    /// Story S4 : le compte du logo (sa session ouverte par l'API).
    session_logo: String,
    /// Story 4.7 : le compte de l'envoi (entreprise, pays et régime, un client) ; un brouillon complet
    /// à envoyer, un devis déjà envoyé par le jeu, un brouillon incomplet (sans ligne).
    session_envoi: String,
    devis_a_envoyer: String,
    devis_envoye: String,
    devis_incomplet: String,
    /// Story 3.7 : le compte du retrait ; un client cité par un brouillon (il s'archive), un client
    /// que rien ne cite (il se supprime), un brouillon « à rattacher ».
    session_retrait: String,
    client_cite: String,
    client_libre: String,
    devis_sans_client: String,
    /// Story 5.5 : le client de l'envoi ; un devis envoyé dont le lien est tiré par l'API, et le
    /// jeton de ce lien (lu après le `#`).
    client_envoi: String,
    devis_lien: String,
    lien_client: String,
    /// Story 5.6 : le compte de l'envoi (pour lire les codes dans la file) ; un client avec une
    /// adresse électronique ; des liens de devis envoyés, chacun pour un sort : répondre (son code
    /// demandé et lu par le jeu), demander un code, demandes épuisées, essais épuisés.
    compte_envoi: String,
    client_adresse: String,
    jeton_reponse: String,
    code_reponse: String,
    jeton_code: String,
    jeton_demandes: String,
    jeton_essais: String,
    /// Story 5.4 : deux devis envoyés au client qui a une adresse : l'un à remettre par courriel,
    /// l'autre dont les envois de l'heure sont épuisés par le jeu.
    devis_remise: String,
    devis_remise_freine: String,
    /// Story 6.11 : deux factures émises au client qui a une adresse ; la seconde a épuisé ses envois.
    facture_remise: String,
    facture_remise_freine: String,
    /// Story 5.7 : le jeton du lien de consultation de la première (tiré par l'API), et celui de la
    /// seconde, dont le jeu a épuisé les fichiers de la fenêtre (compteur posé en base).
    jeton_document: String,
    jeton_document_epuise: String,
}

/// Story 2.2 : un réglage valide, **lu du catalogue livré** (aucun code de pays ni aucune clé n'est
/// écrit ici : FIS1), depuis la version donnée.
fn reglage_valide(version: u64) -> Value {
    let p = application::reglage::profils_offerts(adaptateurs::reglage::catalogue_livre(), adaptateurs::profils::date_du_jour()).remove(0);
    json!({"version": version, "pays": p.code, "regime": p.regimes[0].id, "declarations": []})
}

/// Story S4 : une image PNG d'un pixel, valide, pour le dépôt du logo.
const PNG_UN_PIXEL: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
    0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x64, 0x60,
    0xf8, 0x5f, 0x0f, 0x00, 0x02, 0x87, 0x01, 0x80, 0xeb, 0x47, 0xba, 0x92, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60,
    0x82,
];

fn deposer_logo(j: &Jeu, ecriture: bool, type_image: &str, corps: Vec<u8>) -> at::TestRequest {
    porte(&j.session_logo, at::TestRequest::put().uri("/api/v1/entreprise/logo"), ecriture).insert_header(("content-type", type_image.to_string())).set_payload(corps)
}

/// Story 2.4 : un identifiant valide du profil livré choisi par `reglage_valide` (type lu du
/// catalogue : FIS1), avec la valeur donnée.
fn identifiant_valide(valeur: &str) -> Value {
    let code = application::reglage::profils_offerts(adaptateurs::reglage::catalogue_livre(), adaptateurs::profils::date_du_jour()).remove(0).code;
    let t = application::identifiants::types_du_profil(adaptateurs::reglage::catalogue_livre(), &code, "P5", adaptateurs::profils::date_du_jour()).remove(0);
    json!({"type": t.id, "valeur": valeur})
}

/// Stories 4.4 à 4.11 : un brouillon complet sur le profil choisi par `reglage_valide` (prix, traitement,
/// nature et exclusion lus du catalogue : FIS1), pour que la réponse porte des montants.
fn devis_chiffre() -> Value {
    let date = adaptateurs::profils::date_du_jour();
    let p = application::reglage::profils_offerts(adaptateurs::reglage::catalogue_livre(), date).remove(0);
    let r = application::chiffrage::regle_du_profil(adaptateurs::reglage::catalogue_livre(), &p.code, &p.regimes[0].id, date).expect("règle");
    let traitement = if r.impose.is_some() { None } else { r.traitements.first().map(|t| t.id.clone()) };
    let exclusions: Vec<Value> = r.exclusions.first().map(|e| json!({"prelevement": e.prelevement, "sorte": e.sorte, "motif": "Motif d'essai"})).into_iter().collect();
    json!({"id": uuid::Uuid::new_v4().to_string(), "lignes": [{"designation": "Ligne chiffrée", "quantite": "2", "prix_unitaire": {"montant": "1500", "monnaie": r.monnaie.code}, "traitement": traitement, "operation": r.natures.first()}], "exclusions": exclusions})
}

/// Story 4.7 : le premier profil livré, à un régime sous lequel une ligne porte un traitement (offert
/// ou imposé) — lu du catalogue (FIS1).
fn regime_envoyable() -> (String, String) {
    let date = adaptateurs::profils::date_du_jour();
    let p = application::reglage::profils_offerts(adaptateurs::reglage::catalogue_livre(), date).remove(0);
    let r = p
        .regimes
        .iter()
        .find(|r| application::chiffrage::regle_du_profil(adaptateurs::reglage::catalogue_livre(), &p.code, &r.id, date).is_some_and(|g| g.impose.is_some() || !g.traitements.is_empty()))
        .expect("un régime envoyable au profil livré");
    (p.code.clone(), r.id.clone())
}

fn reglage_envoyable(version: u64) -> Value {
    let (pays, regime) = regime_envoyable();
    json!({"version": version, "pays": pays, "regime": regime, "declarations": []})
}

/// Story 4.7 : un brouillon complet (client, une ligne au prix et au traitement de la règle).
fn devis_envoyable(id: &str, client: &str) -> Value {
    let (pays, regime) = regime_envoyable();
    let r = application::chiffrage::regle_du_profil(adaptateurs::reglage::catalogue_livre(), &pays, &regime, adaptateurs::profils::date_du_jour()).expect("règle");
    let traitement = if r.impose.is_some() { None } else { r.traitements.first().map(|t| t.id.clone()) };
    json!({"id": id, "client_id": client, "validite": "2099-12-31", "lignes": [{"designation": "Pose", "quantite": "2", "unite": "m²", "prix_unitaire": {"montant": "1500", "monnaie": r.monnaie.code}, "traitement": traitement}]})
}

const MDP: &str = "un mot de passe assez long";
/// Jeton anti-falsification d'essai : la double soumission ne compare que cookie et en-tête.
const CSRF: &str = "jeton-anti-falsification-d-essai";

/// Requête portée par la session du jeu (cookie de session, et pour une écriture la double soumission).
fn avec_session(j: &Jeu, r: at::TestRequest, ecriture: bool) -> at::TestRequest {
    porte(&j.session, r, ecriture)
}

/// Requête portée par une session donnée (story 1.3 et suivantes : comptes à part du jeu).
fn porte(session: &str, r: at::TestRequest, ecriture: bool) -> at::TestRequest {
    let r = r.cookie(actix_web::cookie::Cookie::new("df_session", session.to_string()));
    if ecriture { r.cookie(actix_web::cookie::Cookie::new("df_csrf", CSRF)).insert_header(("X-DF-CSRF", CSRF)) } else { r }
}

type Requete = fn(&Jeu) -> at::TestRequest;

struct Scenario {
    operation_id: &'static str,
    statut: u16,
    app: AppKind,
    requete: Requete,
}

const INCONNU: &str = "00000000-0000-4000-8000-000000000000";

const SCENARIOS: &[Scenario] = &[
    Scenario { operation_id: "sante_obtenir", statut: 200, app: AppKind::Normale, requete: |_| at::TestRequest::get().uri("/api/v1/sante") },
    Scenario { operation_id: "sante_obtenir", statut: 503, app: AppKind::Degradee, requete: |_| at::TestRequest::get().uri("/api/v1/sante") },
    Scenario { operation_id: "session_ouvrir", statut: 200, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/session").set_json(json!({"adresse": j.adresse, "mot_de_passe": MDP})) },
    Scenario { operation_id: "session_ouvrir", statut: 401, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/session").set_json(json!({"adresse": j.adresse, "mot_de_passe": "mauvais mot de passe"})) },
    Scenario { operation_id: "session_lire", statut: 200, app: AppKind::Normale, requete: |j| avec_session(j, at::TestRequest::get().uri("/api/v1/session"), false) },
    // 2.1 — identité de l'entreprise, jouée dans cet ordre sur le compte du jeu (neuf : aucune encore),
    // avant que sa session ne soit fermée.
    Scenario { operation_id: "entreprise_lire", statut: 404, app: AppKind::Normale, requete: |j| avec_session(j, at::TestRequest::get().uri("/api/v1/entreprise"), false) },
    Scenario { operation_id: "entreprise_enregistrer", statut: 400, app: AppKind::Normale, requete: |j| avec_session(j, at::TestRequest::put().uri("/api/v1/entreprise").set_json(json!({"nom": "   "})), true) },
    Scenario { operation_id: "entreprise_enregistrer", statut: 404, app: AppKind::Normale, requete: |j| avec_session(j, at::TestRequest::put().uri("/api/v1/entreprise").set_json(json!({"version": 1, "nom": "Atelier"})), true) },
    Scenario { operation_id: "entreprise_enregistrer", statut: 403, app: AppKind::Normale, requete: |j| avec_session(j, at::TestRequest::put().uri("/api/v1/entreprise").set_json(json!({"nom": "Atelier"})), false) },
    Scenario { operation_id: "entreprise_enregistrer", statut: 200, app: AppKind::Normale, requete: |j| avec_session(j, at::TestRequest::put().uri("/api/v1/entreprise").set_json(json!({"nom": "Atelier", "ville": "Ville d'essai"})), true) },
    Scenario { operation_id: "entreprise_lire", statut: 200, app: AppKind::Normale, requete: |j| avec_session(j, at::TestRequest::get().uri("/api/v1/entreprise"), false) },
    Scenario { operation_id: "entreprise_enregistrer", statut: 409, app: AppKind::Normale, requete: |j| avec_session(j, at::TestRequest::put().uri("/api/v1/entreprise").set_json(json!({"nom": "Une autre première saisie"})), true) },
    Scenario { operation_id: "session_fermer", statut: 403, app: AppKind::Normale, requete: |j| avec_session(j, at::TestRequest::delete().uri("/api/v1/session"), false) },
    Scenario { operation_id: "session_fermer", statut: 204, app: AppKind::Normale, requete: |j| avec_session(j, at::TestRequest::delete().uri("/api/v1/session"), true) },
    Scenario { operation_id: "mot_de_passe_choisir", statut: 400, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/mot-de-passe").set_json(json!({"jeton": INCONNU, "mot_de_passe": "court"})) },
    Scenario { operation_id: "mot_de_passe_choisir", statut: 404, app: AppKind::Normale, requete: |_| at::TestRequest::post().uri("/api/v1/mot-de-passe").set_json(json!({"jeton": "0".repeat(64), "mot_de_passe": MDP})) },
    Scenario { operation_id: "mot_de_passe_choisir", statut: 204, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/mot-de-passe").set_json(json!({"jeton": j.lien, "mot_de_passe": MDP})) },
    Scenario { operation_id: "inscription_demander", statut: 202, app: AppKind::Normale, requete: |_| at::TestRequest::post().uri("/api/v1/inscription").set_json(json!({"adresse": format!("contrat-{}@exemple.invalid", uuid::Uuid::new_v4())})) },
    Scenario { operation_id: "inscription_demander", statut: 400, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/inscription").set_json(json!({"adresse": "pas une adresse"})) },
    Scenario { operation_id: "inscription_demander", statut: 503, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/inscription").set_json(json!({"adresse": "awa@exemple.invalid"})) },
    Scenario { operation_id: "inscription_confirmer", statut: 400, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/inscription/confirmer").set_json(json!({"jeton": "0".repeat(64), "mot_de_passe": "court"})) },
    Scenario { operation_id: "inscription_confirmer", statut: 404, app: AppKind::Normale, requete: |_| at::TestRequest::post().uri("/api/v1/inscription/confirmer").set_json(json!({"jeton": "0".repeat(64), "mot_de_passe": MDP})) },
    Scenario { operation_id: "inscription_confirmer", statut: 200, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/inscription/confirmer").set_json(json!({"jeton": j.confirmation, "mot_de_passe": MDP})) },
    // 1.3 — mot de passe oublié (réponse unique) ; changer le sien (comptes à part du jeu).
    Scenario { operation_id: "mot_de_passe_oublie", statut: 202, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/mot-de-passe/oublie").set_json(json!({"adresse": j.adresse})) },
    Scenario { operation_id: "mot_de_passe_oublie", statut: 400, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/mot-de-passe/oublie").set_json(json!({"adresse": "pas une adresse"})) },
    Scenario { operation_id: "mot_de_passe_oublie", statut: 503, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/mot-de-passe/oublie").set_json(json!({"adresse": "awa@exemple.invalid"})) },
    Scenario { operation_id: "mot_de_passe_changer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_mdp, at::TestRequest::put().uri("/api/v1/compte/mot-de-passe"), false).set_json(json!({"actuel": MDP, "nouveau": "un nouveau mot de passe"})) },
    Scenario { operation_id: "mot_de_passe_changer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_mdp, at::TestRequest::put().uri("/api/v1/compte/mot-de-passe"), true).set_json(json!({"actuel": "pas le bon mot de passe", "nouveau": "un nouveau mot de passe"})) },
    Scenario { operation_id: "mot_de_passe_changer", statut: 204, app: AppKind::Normale, requete: |j| porte(&j.session_mdp, at::TestRequest::put().uri("/api/v1/compte/mot-de-passe"), true).set_json(json!({"actuel": MDP, "nouveau": "un nouveau mot de passe"})) },
    Scenario { operation_id: "mot_de_passe_changer", statut: 429, app: AppKind::Normale, requete: |j| porte(&j.session_verrou, at::TestRequest::put().uri("/api/v1/compte/mot-de-passe"), true).set_json(json!({"actuel": MDP, "nouveau": "un nouveau mot de passe"})) },
    // Story 1.6 : un compte à part, que le dernier scénario ferme (aucun compte du jeu ne l'est).
    Scenario { operation_id: "compte_fermeture_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_fermeture, at::TestRequest::get().uri("/api/v1/compte/fermeture"), false) },
    Scenario { operation_id: "compte_fermer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_fermeture, at::TestRequest::post().uri("/api/v1/compte/fermeture"), false).set_json(json!({"mot_de_passe": MDP})) },
    Scenario { operation_id: "compte_fermer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_fermeture, at::TestRequest::post().uri("/api/v1/compte/fermeture"), true).set_json(json!({"mot_de_passe": "pas le bon mot de passe"})) },
    Scenario { operation_id: "compte_fermer", statut: 429, app: AppKind::Normale, requete: |j| porte(&j.session_verrou, at::TestRequest::post().uri("/api/v1/compte/fermeture"), true).set_json(json!({"mot_de_passe": MDP})) },
    Scenario { operation_id: "compte_fermer", statut: 204, app: AppKind::Normale, requete: |j| porte(&j.session_fermeture, at::TestRequest::post().uri("/api/v1/compte/fermeture"), true).set_json(json!({"mot_de_passe": MDP})) },
    // 3.1 à 3.3 — clients (compte à part du jeu ; accès croisés par un autre compte : 404 identique).
    Scenario { operation_id: "clients_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri("/api/v1/clients"), false) },
    // 3.5 — chercher par une partie du nom ; texte au-delà de la borne du nom : 400.
    Scenario { operation_id: "clients_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri("/api/v1/clients?texte=client%20DU%20jeu"), false) },
    Scenario { operation_id: "clients_lister", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri(&format!("/api/v1/clients?texte={}", "a".repeat(101))), false) },
    Scenario { operation_id: "client_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/clients"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "nom": "Awa Diallo", "type": "particulier"})) },
    Scenario { operation_id: "client_creer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/clients"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "nom": "   ", "type": "particulier"})) },
    Scenario { operation_id: "client_creer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/clients"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "nom": "Awa", "type": "association"})) },
    Scenario { operation_id: "client_creer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/clients"), false).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "nom": "Awa", "type": "particulier"})) },
    Scenario { operation_id: "client_creer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/clients"), true).set_json(json!({"id": j.client, "nom": "Un autre contenu", "type": "entreprise"})) },
    Scenario { operation_id: "client_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri(&format!("/api/v1/clients/{}", j.client)), false) },
    Scenario { operation_id: "client_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri(&format!("/api/v1/clients/{INCONNU}")), false) },
    Scenario { operation_id: "client_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/clients/{}", j.client)), false) },
    Scenario { operation_id: "client_modifier", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/clients/{}", j.client)), false).set_json(json!({"version": 1, "nom": "Awa", "type": "particulier"})) },
    Scenario { operation_id: "client_modifier", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::put().uri(&format!("/api/v1/clients/{}", j.client)), true).set_json(json!({"version": 1, "nom": "pris", "type": "particulier"})) },
    Scenario { operation_id: "client_modifier", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/clients/{INCONNU}")), true).set_json(json!({"version": 1, "nom": "Awa", "type": "particulier"})) },
    Scenario { operation_id: "client_modifier", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/clients/{}", j.client)), true).set_json(json!({"version": 1, "nom": "", "type": "particulier"})) },
    Scenario { operation_id: "client_modifier", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/clients/{}", j.client)), true).set_json(json!({"version": 1, "nom": "Awa Diallo", "type": "particulier", "telephone": "44 55 66 77"})) },
    // S4 — le logo : absent, refus (anti-falsification, type, fichier, poids), dépôt, relecture, celui d'un autre, retrait.
    Scenario { operation_id: "logo_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_logo, at::TestRequest::get().uri("/api/v1/entreprise/logo"), false) },
    Scenario { operation_id: "logo_deposer", statut: 403, app: AppKind::Normale, requete: |j| deposer_logo(j, false, "image/png", PNG_UN_PIXEL.to_vec()) },
    Scenario { operation_id: "logo_deposer", statut: 415, app: AppKind::Normale, requete: |j| deposer_logo(j, true, "image/svg+xml", b"<svg onload=\"alert(1)\"/>".to_vec()) },
    Scenario { operation_id: "logo_deposer", statut: 400, app: AppKind::Normale, requete: |j| deposer_logo(j, true, "image/png", b"ceci n'est pas une image".to_vec()) },
    Scenario { operation_id: "logo_deposer", statut: 413, app: AppKind::Normale, requete: |j| deposer_logo(j, true, "image/png", [PNG_UN_PIXEL, &vec![0u8; domaine::logo::LOGO_OCTETS_MAX][..]].concat()) },
    Scenario { operation_id: "logo_deposer", statut: 200, app: AppKind::Normale, requete: |j| deposer_logo(j, true, "image/png", PNG_UN_PIXEL.to_vec()) },
    Scenario { operation_id: "logo_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_logo, at::TestRequest::get().uri("/api/v1/entreprise/logo"), false) },
    Scenario { operation_id: "logo_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri("/api/v1/entreprise/logo"), false) },
    Scenario { operation_id: "logo_retirer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::delete().uri("/api/v1/entreprise/logo"), true) },
    Scenario { operation_id: "logo_retirer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_logo, at::TestRequest::delete().uri("/api/v1/entreprise/logo"), false) },
    Scenario { operation_id: "logo_retirer", statut: 204, app: AppKind::Normale, requete: |j| porte(&j.session_logo, at::TestRequest::delete().uri("/api/v1/entreprise/logo"), true) },
    Scenario { operation_id: "logo_retirer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_logo, at::TestRequest::delete().uri("/api/v1/entreprise/logo"), true) },
    Scenario { operation_id: "client_modifier", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/clients/{}", j.client)), true).set_json(json!({"version": 1, "nom": "Awa Diallo", "type": "particulier", "telephone": "00 00"})) },
    // 4.1 — brouillons de devis (compte des clients ; un autre compte : 404 identique).
    Scenario { operation_id: "devis_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/devis"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "client_id": j.client, "lignes": [{"designation": "Pose", "quantite": "2,5"}, {"designation": "Fourniture", "quantite": "1", "unite": "lot"}]})) },
    Scenario { operation_id: "devis_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/devis"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string()})) },
    Scenario { operation_id: "devis_creer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/devis"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "lignes": [{"designation": "Pose", "quantite": "0"}]})) },
    Scenario { operation_id: "devis_creer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/devis"), false).set_json(json!({"id": uuid::Uuid::new_v4().to_string()})) },
    Scenario { operation_id: "devis_creer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/devis"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "client_id": INCONNU})) },
    Scenario { operation_id: "devis_creer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri("/api/v1/devis"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "client_id": j.client})) },
    Scenario { operation_id: "devis_creer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/devis"), true).set_json(json!({"id": j.devis, "lignes": [{"designation": "Un autre contenu", "quantite": "1"}]})) },
    Scenario { operation_id: "devis_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri(&format!("/api/v1/devis/{}", j.devis)), false) },
    Scenario { operation_id: "devis_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri(&format!("/api/v1/devis/{INCONNU}")), false) },
    Scenario { operation_id: "devis_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/devis/{}", j.devis)), false) },
    // 2.2 — pays, régime et déclarations (compte à part, entreprise décrite ; un autre compte sans
    // entreprise : 404).
    Scenario { operation_id: "profils_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::get().uri("/api/v1/profils"), false) },
    Scenario { operation_id: "reglage_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri("/api/v1/entreprise/pays-et-regime"), false) },
    Scenario { operation_id: "reglage_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::get().uri("/api/v1/entreprise/pays-et-regime"), false) },
    Scenario { operation_id: "reglage_choisir", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/pays-et-regime"), false).set_json(reglage_valide(1)) },
    Scenario { operation_id: "reglage_choisir", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/pays-et-regime"), true).set_json(json!({"version": 1, "pays": "ZZ", "regime": "regime_a"})) },
    Scenario { operation_id: "reglage_choisir", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::put().uri("/api/v1/entreprise/pays-et-regime"), true).set_json(reglage_valide(1)) },
    Scenario { operation_id: "reglage_choisir", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/pays-et-regime"), true).set_json(reglage_valide(1)) },
    Scenario { operation_id: "reglage_choisir", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/pays-et-regime"), true).set_json(reglage_valide(1)) },
    // 2.4 — identifiants de l'entreprise (compte du réglage, pays choisi ci-dessus ; un autre compte
    // sans entreprise : 404).
    Scenario { operation_id: "identifiants_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri("/api/v1/entreprise/identifiants"), false) },
    Scenario { operation_id: "identifiants_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::get().uri("/api/v1/entreprise/identifiants"), false) },
    Scenario { operation_id: "identifiants_declarer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/identifiants"), false).set_json(json!({"version": 1, "identifiants": [identifiant_valide("123")]})) },
    Scenario { operation_id: "identifiants_declarer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/identifiants"), true).set_json(json!({"version": 1, "identifiants": [{"type": "type_inconnu_du_profil", "valeur": "1"}]})) },
    Scenario { operation_id: "identifiants_declarer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::put().uri("/api/v1/entreprise/identifiants"), true).set_json(json!({"version": 1, "identifiants": []})) },
    Scenario { operation_id: "identifiants_declarer", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/identifiants"), true).set_json(json!({"version": 1, "identifiants": [identifiant_valide("123")]})) },
    Scenario { operation_id: "identifiants_declarer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/identifiants"), true).set_json(json!({"version": 1, "identifiants": []})) },
    // 3.4 — identifiants et qualités d'une fiche (compte des clients, pays non choisi : rien n'est
    // proposé, une liste vide s'enregistre ; un autre compte : 404 identique).
    Scenario { operation_id: "client_identifiants_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri(&format!("/api/v1/clients/{}/identifiants", j.client)), false) },
    Scenario { operation_id: "client_identifiants_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/clients/{}/identifiants", j.client)), false) },
    Scenario { operation_id: "client_identifiants_declarer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/clients/{}/identifiants", j.client)), false).set_json(json!({"version": 1})) },
    Scenario { operation_id: "client_identifiants_declarer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/clients/{}/identifiants", j.client)), true).set_json(json!({"version": 1, "qualites": ["Pas une clé"]})) },
    Scenario { operation_id: "client_identifiants_declarer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::put().uri(&format!("/api/v1/clients/{}/identifiants", j.client)), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "client_identifiants_declarer", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/clients/{}/identifiants", j.client)), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "client_identifiants_declarer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/clients/{}/identifiants", j.client)), true).set_json(json!({"version": 1})) },
    // 4.4 à 4.11 — un brouillon chiffré (compte du réglage, pays choisi) : la réponse porte ses montants.
    Scenario { operation_id: "devis_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::post().uri("/api/v1/devis"), true).set_json(devis_chiffre()) },
    // 4.4 — la règle des lignes : pays choisi (compte du réglage), ou non (compte des clients).
    Scenario { operation_id: "regle_lignes_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::get().uri("/api/v1/entreprise/regle-des-lignes"), false) },
    Scenario { operation_id: "regle_lignes_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri("/api/v1/entreprise/regle-des-lignes"), false) },
    // 2.3 — numérotation : le compte du réglage a choisi son pays juste au-dessus ; un autre compte,
    // sans entreprise, lit « pays non choisi » et ne règle rien (404). Un préfixe en minuscules est
    // refusé quel que soit le profil livré (400) ; aucun numéro ne se saisit (champ inconnu : 400).
    Scenario { operation_id: "numerotation_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri("/api/v1/entreprise/numerotation"), false) },
    Scenario { operation_id: "numerotation_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::get().uri("/api/v1/entreprise/numerotation"), false) },
    Scenario { operation_id: "numerotation_regler", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/numerotation"), false).set_json(json!({"version": 1, "prefixes": []})) },
    Scenario { operation_id: "numerotation_regler", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/numerotation"), true).set_json(json!({"version": 1, "prefixes": [{"type": "devis", "prefixe": "dev"}]})) },
    Scenario { operation_id: "numerotation_regler", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/numerotation"), true).set_json(json!({"version": 1, "prefixes": [], "rang": 1})) },
    Scenario { operation_id: "numerotation_regler", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::put().uri("/api/v1/entreprise/numerotation"), true).set_json(json!({"version": 1, "prefixes": []})) },
    Scenario { operation_id: "numerotation_regler", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/numerotation"), true).set_json(json!({"version": 1, "prefixes": []})) },
    Scenario { operation_id: "numerotation_regler", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::put().uri("/api/v1/entreprise/numerotation"), true).set_json(json!({"version": 1, "prefixes": []})) },
    // 7.1 — l'accueil (lecture seule).
    Scenario { operation_id: "accueil_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri("/api/v1/accueil"), false) },
    // 4.2 — lister, modifier (dont rattacher), supprimer depuis une version.
    Scenario { operation_id: "devis_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri("/api/v1/devis"), false) },
    Scenario { operation_id: "devis_modifier", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/devis/{}", j.devis)), false).set_json(json!({"version": 1})) },
    Scenario { operation_id: "devis_modifier", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/devis/{}", j.devis)), true).set_json(json!({"version": 1, "lignes": [{"designation": "", "quantite": "1"}]})) },
    Scenario { operation_id: "devis_modifier", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/devis/{INCONNU}")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "devis_modifier", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::put().uri(&format!("/api/v1/devis/{}", j.devis)), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "devis_modifier", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/devis/{}", j.devis)), true).set_json(json!({"version": 1, "client_id": INCONNU})) },
    Scenario { operation_id: "devis_modifier", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/devis/{}", j.devis)), true).set_json(json!({"version": 1, "client_id": j.client, "lignes": [{"designation": "Ligne déplacée", "quantite": "2"}, {"designation": "Ligne du jeu", "quantite": "1"}]})) },
    Scenario { operation_id: "devis_modifier", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/devis/{}", j.devis)), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "devis_supprimer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/devis/{}", j.devis_a_supprimer)), false).set_json(json!({"version": 1})) },
    Scenario { operation_id: "devis_supprimer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/devis/{}", j.devis_a_supprimer)), true).set_json(json!({})) },
    Scenario { operation_id: "devis_supprimer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/devis/{}", j.devis)), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "devis_supprimer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::delete().uri(&format!("/api/v1/devis/{}", j.devis_a_supprimer)), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "devis_supprimer", statut: 204, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/devis/{}", j.devis_a_supprimer)), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "devis_supprimer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/devis/{}", j.devis_a_supprimer)), true).set_json(json!({"version": 1})) },
    // 4.7 — envoyer un devis (compte de l'envoi, en fin de liste : ses données ne servent qu'ici).
    Scenario { operation_id: "devis_envoyer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/envoi", j.devis_a_envoyer)), false).set_json(json!({"version": 1})) },
    Scenario { operation_id: "devis_envoyer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/envoi", j.devis_a_envoyer)), true).set_json(json!({})) },
    Scenario { operation_id: "devis_envoyer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{INCONNU}/envoi")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "devis_envoyer", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/envoi", j.devis_incomplet)), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "devis_envoyer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/envoi", j.devis_a_envoyer)), true).set_json(json!({"version": 2})) },
    Scenario { operation_id: "devis_envoyer", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/envoi", j.devis_a_envoyer)), true).set_json(json!({"version": 1})) },
    // Le double appui : déjà envoyé, rien de plus n'est émis ; voici le devis en ligne.
    Scenario { operation_id: "devis_envoyer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/envoi", j.devis_a_envoyer)), true).set_json(json!({"version": 1})) },
    // Un devis envoyé se lit (état, référence, montants scellés) ; il ne se modifie ni ne se supprime.
    Scenario { operation_id: "devis_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/devis/{}", j.devis_envoye)), false) },
    Scenario { operation_id: "devis_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/devis"), false) },
    Scenario { operation_id: "devis_modifier", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::put().uri(&format!("/api/v1/devis/{}", j.devis_envoye)), true).set_json(json!({"version": 2})) },
    Scenario { operation_id: "devis_supprimer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::delete().uri(&format!("/api/v1/devis/{}", j.devis_envoye)), true).set_json(json!({"version": 2})) },
    // Un devis **envoyé** d'un autre compte répond comme un absent, pour chaque route.
    Scenario { operation_id: "devis_envoyer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/envoi", j.devis_envoye)), true).set_json(json!({"version": 2})) },
    Scenario { operation_id: "devis_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/devis/{}", j.devis_envoye)), false) },
    Scenario { operation_id: "devis_modifier", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::put().uri(&format!("/api/v1/devis/{}", j.devis_envoye)), true).set_json(json!({"version": 2})) },
    Scenario { operation_id: "devis_supprimer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::delete().uri(&format!("/api/v1/devis/{}", j.devis_envoye)), true).set_json(json!({"version": 2})) },
    // 4.8 — noter la réponse : le devis envoyé par le scénario 200 de l'envoi (version 2).
    Scenario { operation_id: "devis_noter_reponse", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/reponse", j.devis_a_envoyer)), false).set_json(json!({"version": 2, "sens": "accepte"})) },
    Scenario { operation_id: "devis_noter_reponse", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/reponse", j.devis_a_envoyer)), true).set_json(json!({"sens": "accepte"})) },
    Scenario { operation_id: "devis_noter_reponse", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/reponse", j.devis_a_envoyer)), true).set_json(json!({"version": 2, "sens": "annule"})) },
    Scenario { operation_id: "devis_noter_reponse", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{INCONNU}/reponse")), true).set_json(json!({"version": 2, "sens": "accepte"})) },
    Scenario { operation_id: "devis_noter_reponse", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/reponse", j.devis_a_envoyer)), true).set_json(json!({"version": 2, "sens": "accepte"})) },
    // Un brouillon n'a pas de réponse ; une version périmée ne note rien : 409, le devis en ligne.
    Scenario { operation_id: "devis_noter_reponse", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/reponse", j.devis_incomplet)), true).set_json(json!({"version": 1, "sens": "accepte"})) },
    Scenario { operation_id: "devis_noter_reponse", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/reponse", j.devis_a_envoyer)), true).set_json(json!({"version": 1, "sens": "accepte"})) },
    Scenario { operation_id: "devis_noter_reponse", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/reponse", j.devis_a_envoyer)), true).set_json(json!({"version": 2, "sens": "accepte"})) },
    // La réponse ne change plus.
    Scenario { operation_id: "devis_noter_reponse", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/reponse", j.devis_a_envoyer)), true).set_json(json!({"version": 3, "sens": "refuse"})) },
    // 4.9 — annuler le devis envoyé à la préparation (version 2) ; confirmation exigée.
    Scenario { operation_id: "devis_annuler", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/annulation", j.devis_envoye)), false).set_json(json!({"version": 2, "confirmation": true})) },
    Scenario { operation_id: "devis_annuler", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/annulation", j.devis_envoye)), true).set_json(json!({"version": 2})) },
    Scenario { operation_id: "devis_annuler", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{INCONNU}/annulation")), true).set_json(json!({"version": 2, "confirmation": true})) },
    Scenario { operation_id: "devis_annuler", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/annulation", j.devis_envoye)), true).set_json(json!({"version": 2, "confirmation": true})) },
    // Un brouillon ne s'annule pas (il se supprime) ; un devis accepté non plus.
    Scenario { operation_id: "devis_annuler", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/annulation", j.devis_incomplet)), true).set_json(json!({"version": 1, "confirmation": true})) },
    Scenario { operation_id: "devis_annuler", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/annulation", j.devis_a_envoyer)), true).set_json(json!({"version": 3, "confirmation": true})) },
    Scenario { operation_id: "devis_annuler", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/annulation", j.devis_envoye)), true).set_json(json!({"version": 2, "confirmation": true})) },
    // Annulé : toujours lisible, sa référence gardée.
    Scenario { operation_id: "devis_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/devis/{}", j.devis_envoye)), false) },
    // 4.13 — prestations habituelles, sur le compte des clients (pays non choisi : sans prix). Les
    // identifiants sont fixes, le compte étant neuf à chaque jeu ; l'ordre des scénarios compte.
    Scenario { operation_id: "prestation_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/prestations"), true).set_json(json!({"id": PRESTATION, "designation": "Pose de carrelage", "unite": "m²"})) },
    Scenario { operation_id: "prestation_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/prestations"), true).set_json(json!({"id": PRESTATION_A_SUPPRIMER, "designation": "Plinthes"})) },
    Scenario { operation_id: "prestation_creer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/prestations"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "designation": "   "})) },
    Scenario { operation_id: "prestation_creer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/prestations"), false).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "designation": "Pose"})) },
    Scenario { operation_id: "prestation_creer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/prestations"), true).set_json(json!({"id": PRESTATION, "designation": "Un autre contenu"})) },
    Scenario { operation_id: "prestations_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri("/api/v1/prestations"), false) },
    Scenario { operation_id: "prestations_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri("/api/v1/prestations?texte=CARRELAGE"), false) },
    Scenario { operation_id: "prestations_lister", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri(&format!("/api/v1/prestations?texte={}", "a".repeat(301))), false) },
    Scenario { operation_id: "prestation_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri(&format!("/api/v1/prestations/{PRESTATION}")), false) },
    Scenario { operation_id: "prestation_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri(&format!("/api/v1/prestations/{INCONNU}")), false) },
    Scenario { operation_id: "devis_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/devis"), true).set_json(json!({"id": DEVIS_PRESTATION})) },
    Scenario { operation_id: "devis_ajouter_prestation", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri(&format!("/api/v1/devis/{DEVIS_PRESTATION}/prestations")), false).set_json(json!({"version": 1, "prestation_id": PRESTATION, "quantite": "2"})) },
    Scenario { operation_id: "devis_ajouter_prestation", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri(&format!("/api/v1/devis/{DEVIS_PRESTATION}/prestations")), true).set_json(json!({"version": 1, "prestation_id": PRESTATION, "quantite": "0"})) },
    Scenario { operation_id: "devis_ajouter_prestation", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri(&format!("/api/v1/devis/{DEVIS_PRESTATION}/prestations")), true).set_json(json!({"version": 1, "prestation_id": INCONNU, "quantite": "2"})) },
    Scenario { operation_id: "devis_ajouter_prestation", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/devis/{DEVIS_PRESTATION}/prestations")), true).set_json(json!({"version": 1, "prestation_id": PRESTATION, "quantite": "2"})) },
    Scenario { operation_id: "devis_ajouter_prestation", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri(&format!("/api/v1/devis/{DEVIS_PRESTATION}/prestations")), true).set_json(json!({"version": 1, "prestation_id": PRESTATION, "quantite": "2"})) },
    Scenario { operation_id: "devis_ajouter_prestation", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri(&format!("/api/v1/devis/{DEVIS_PRESTATION}/prestations")), true).set_json(json!({"version": 1, "prestation_id": PRESTATION, "quantite": "2"})) },
    Scenario { operation_id: "prestation_modifier", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/prestations/{PRESTATION}")), false).set_json(json!({"version": 1, "designation": "Pose"})) },
    Scenario { operation_id: "prestation_modifier", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/prestations/{PRESTATION}")), true).set_json(json!({"version": 1, "designation": ""})) },
    Scenario { operation_id: "prestation_modifier", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/prestations/{INCONNU}")), true).set_json(json!({"version": 1, "designation": "Pose"})) },
    Scenario { operation_id: "prestation_modifier", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/prestations/{PRESTATION}")), true).set_json(json!({"version": 1, "designation": "Pose de carrelage mural", "unite": "m²"})) },
    Scenario { operation_id: "prestation_modifier", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/prestations/{PRESTATION}")), true).set_json(json!({"version": 1, "designation": "Pose"})) },
    Scenario { operation_id: "prestation_supprimer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/prestations/{PRESTATION_A_SUPPRIMER}")), false).set_json(json!({"version": 1})) },
    Scenario { operation_id: "prestation_supprimer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/prestations/{PRESTATION_A_SUPPRIMER}")), true).set_json(json!({})) },
    Scenario { operation_id: "prestation_supprimer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/prestations/{PRESTATION}")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "prestation_supprimer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/prestations/{INCONNU}")), true).set_json(json!({"version": 1})) },
    // Fusion S6 (A et B) : un devis émis (ici annulé, version 3) ne reçoit aucune prestation, même
    // depuis sa version en ligne : 409, le devis en ligne, comme sa modification (4.7).
    Scenario { operation_id: "devis_ajouter_prestation", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/prestations", j.devis_envoye)), true).set_json(json!({"version": 3, "prestation_id": PRESTATION, "quantite": "1"})) },
    Scenario { operation_id: "prestation_supprimer", statut: 204, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/prestations/{PRESTATION_A_SUPPRIMER}")), true).set_json(json!({"version": 1})) },
    // 3.7 — retirer : refus d'abord (rien ne change), puis le client cité s'archive, le libre se supprime.
    Scenario { operation_id: "client_retirer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri(&format!("/api/v1/clients/{}/retrait", j.client_cite)), false).set_json(json!({"version": 1, "confirmation": true})) },
    Scenario { operation_id: "client_retirer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri(&format!("/api/v1/clients/{}/retrait", j.client_cite)), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "client_retirer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri(&format!("/api/v1/clients/{INCONNU}/retrait")), true).set_json(json!({"version": 1, "confirmation": true})) },
    Scenario { operation_id: "client_retirer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/clients/{}/retrait", j.client_cite)), true).set_json(json!({"version": 1, "confirmation": true})) },
    Scenario { operation_id: "client_retirer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri(&format!("/api/v1/clients/{}/retrait", j.client_cite)), true).set_json(json!({"version": 7, "confirmation": true})) },
    Scenario { operation_id: "client_retirer", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri(&format!("/api/v1/clients/{}/retrait", j.client_cite)), true).set_json(json!({"version": 1, "confirmation": true})) },
    Scenario { operation_id: "client_retirer", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri(&format!("/api/v1/clients/{}/retrait", j.client_libre)), true).set_json(json!({"version": 1, "confirmation": true})) },
    Scenario { operation_id: "client_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::get().uri(&format!("/api/v1/clients/{}", j.client_libre)), false) },
    // Archivé (version 2) : lisible, dans la liste des archivés, en lecture seule, jamais rattaché à un nouveau brouillon.
    Scenario { operation_id: "client_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::get().uri(&format!("/api/v1/clients/{}", j.client_cite)), false) },
    Scenario { operation_id: "clients_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::get().uri("/api/v1/clients?archives=true"), false) },
    Scenario { operation_id: "client_modifier", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::put().uri(&format!("/api/v1/clients/{}", j.client_cite)), true).set_json(json!({"version": 2, "nom": "Client cité", "type": "entreprise"})) },
    Scenario { operation_id: "client_identifiants_declarer", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::put().uri(&format!("/api/v1/clients/{}/identifiants", j.client_cite)), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "devis_creer", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri("/api/v1/devis"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "client_id": j.client_cite})) },
    Scenario { operation_id: "devis_modifier", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::put().uri(&format!("/api/v1/devis/{}", j.devis_sans_client)), true).set_json(json!({"version": 1, "client_id": j.client_cite})) },
    // 6.2 — un client archivé ne se rattache à aucun brouillon de facture.
    Scenario { operation_id: "factures_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri("/api/v1/factures"), true).set_json(json!({"id": FACTURE_RETRAIT})) },
    Scenario { operation_id: "factures_creer", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri("/api/v1/factures"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "client_id": j.client_cite})) },
    Scenario { operation_id: "factures_modifier", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::put().uri(&format!("/api/v1/factures/{FACTURE_RETRAIT}")), true).set_json(json!({"version": 1, "client_id": j.client_cite})) },
    // Rétablir : refus d'abord, puis le client redevient courant ; un courant ne se rétablit pas.
    Scenario { operation_id: "client_retablir", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri(&format!("/api/v1/clients/{}/retablissement", j.client_cite)), false).set_json(json!({"version": 2})) },
    Scenario { operation_id: "client_retablir", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri(&format!("/api/v1/clients/{}/retablissement", j.client_cite)), true).set_json(json!({})) },
    Scenario { operation_id: "client_retablir", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri(&format!("/api/v1/clients/{INCONNU}/retablissement")), true).set_json(json!({"version": 2})) },
    Scenario { operation_id: "client_retablir", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri(&format!("/api/v1/clients/{}/retablissement", j.client_cite)), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "client_retablir", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri(&format!("/api/v1/clients/{}/retablissement", j.client_cite)), true).set_json(json!({"version": 2})) },
    Scenario { operation_id: "client_retablir", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_retrait, at::TestRequest::post().uri(&format!("/api/v1/clients/{}/retablissement", j.client_cite)), true).set_json(json!({"version": 3})) },
    // 7.2 — le suivi des documents émis du compte de l'envoi (filtré), un filtre inconnu.
    Scenario { operation_id: "documents_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/documents?type=devis&etat=accepte"), false) },
    Scenario { operation_id: "documents_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/documents"), false) },
    Scenario { operation_id: "documents_lister", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/documents?etat=perdu"), false) },
    // 7.3 — les sommes en jeu d'un compte qui a émis.
    Scenario { operation_id: "sommes_en_jeu_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/sommes-en-jeu"), false) },
    // Story 5.5 — le lien d'un devis : le client l'ouvre sans compte ; un jeton inconnu répond 404 ;
    // puis le professionnel en tire un nouveau (l'ancien, celui du jeu, ne s'ouvre plus : 404).
    Scenario { operation_id: "lien_consulter", statut: 200, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/devis/consulter").set_json(json!({"jeton": j.lien_client})) },
    Scenario { operation_id: "lien_consulter", statut: 404, app: AppKind::Normale, requete: |_| at::TestRequest::post().uri("/api/v1/public/devis/consulter").set_json(json!({"jeton": "0".repeat(64)})) },
    Scenario { operation_id: "lien_consulter", statut: 404, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/public/devis/consulter").set_json(json!({"jeton": "pas-un-jeton"})) },
    Scenario { operation_id: "lien_consulter", statut: 503, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/public/devis/consulter").set_json(json!({"jeton": "0".repeat(64)})) },
    Scenario { operation_id: "devis_obtenir_lien", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/lien", j.devis_lien)), false) },
    Scenario { operation_id: "devis_obtenir_lien", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{INCONNU}/lien")), true) },
    Scenario { operation_id: "devis_obtenir_lien", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/lien", j.devis_lien)), true) },
    Scenario { operation_id: "devis_obtenir_lien", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/lien", j.devis_incomplet)), true) },
    Scenario { operation_id: "devis_obtenir_lien", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/lien", j.devis_lien)), true) },
    Scenario { operation_id: "lien_consulter", statut: 404, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/devis/consulter").set_json(json!({"jeton": j.lien_client})) },
    // Story 5.6 : demander un code, répondre avec ; une seule réponse compte.
    Scenario { operation_id: "lien_demander_code", statut: 202, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/devis/code").set_json(json!({"jeton": j.jeton_code})) },
    Scenario { operation_id: "lien_demander_code", statut: 404, app: AppKind::Normale, requete: |_| at::TestRequest::post().uri("/api/v1/public/devis/code").set_json(json!({"jeton": "0".repeat(64)})) },
    Scenario { operation_id: "lien_demander_code", statut: 429, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/devis/code").set_json(json!({"jeton": j.jeton_demandes})) },
    Scenario { operation_id: "lien_demander_code", statut: 503, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/public/devis/code").set_json(json!({"jeton": "0".repeat(64)})) },
    Scenario { operation_id: "lien_repondre", statut: 400, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/devis/reponse").set_json(json!({"jeton": j.jeton_reponse, "code": j.code_reponse, "reponse": "peut-etre"})) },
    Scenario { operation_id: "lien_repondre", statut: 404, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/devis/reponse").set_json(json!({"jeton": "0".repeat(64), "code": j.code_reponse, "reponse": "accepte"})) },
    Scenario { operation_id: "lien_repondre", statut: 422, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/devis/reponse").set_json(json!({"jeton": j.jeton_reponse, "code": "12", "reponse": "accepte"})) },
    Scenario { operation_id: "lien_repondre", statut: 429, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/devis/reponse").set_json(json!({"jeton": j.jeton_essais, "code": "000000", "reponse": "accepte"})) },
    Scenario { operation_id: "lien_repondre", statut: 503, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/public/devis/reponse").set_json(json!({"jeton": "0".repeat(64), "code": "000000", "reponse": "accepte"})) },
    Scenario { operation_id: "lien_repondre", statut: 200, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/devis/reponse").set_json(json!({"jeton": j.jeton_reponse, "code": j.code_reponse, "reponse": "accepte"})) },
    Scenario { operation_id: "lien_repondre", statut: 409, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/devis/reponse").set_json(json!({"jeton": j.jeton_reponse, "code": j.code_reponse, "reponse": "refuse"})) },
    Scenario { operation_id: "lien_demander_code", statut: 409, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/devis/code").set_json(json!({"jeton": j.jeton_reponse})) },
    // Story 4.12 — refaire un devis (ici le devis envoyé puis annulé du jeu : tout état est permis) ;
    // rejoué : le même brouillon ; l'identifiant d'un autre brouillon : 409 ; un autre compte : 404.
    Scenario { operation_id: "devis_refaire", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/refaire", j.devis_envoye)), false).set_json(json!({"id": REFAIT})) },
    Scenario { operation_id: "devis_refaire", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/refaire", j.devis_envoye)), true).set_json(json!({"id": "pas-un-uuid"})) },
    Scenario { operation_id: "devis_refaire", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/refaire", j.devis_envoye)), true).set_json(json!({"id": j.devis_envoye})) },
    Scenario { operation_id: "devis_refaire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/refaire", j.devis_envoye)), true).set_json(json!({"id": REFAIT})) },
    Scenario { operation_id: "devis_refaire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{INCONNU}/refaire")), true).set_json(json!({"id": REFAIT})) },
    Scenario { operation_id: "devis_refaire", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/refaire", j.devis_envoye)), true).set_json(json!({"id": REFAIT})) },
    Scenario { operation_id: "devis_refaire", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/refaire", j.devis_envoye)), true).set_json(json!({"id": REFAIT})) },
    Scenario { operation_id: "devis_refaire", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/refaire", j.devis_envoye)), true).set_json(json!({"id": j.devis_incomplet})) },
    // Story 5.1 — la version à remettre d'un devis : le fichier du devis envoyé (puis annulé : son
    // contenu figé demeure) ; un brouillon n'en a pas (409, devis en ligne) ; absent ou d'un autre
    // compte : 404 ; au-delà de la borne de taille : 422, rien n'est fabriqué.
    Scenario { operation_id: "devis_fichier_obtenir", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/devis/{}/fichier", j.devis_envoye)), false) },
    Scenario { operation_id: "devis_fichier_obtenir", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/devis/{}/fichier", j.devis_incomplet)), false) },
    Scenario { operation_id: "devis_fichier_obtenir", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/devis/{INCONNU}/fichier")), false) },
    Scenario { operation_id: "devis_fichier_obtenir", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/devis/{}/fichier", j.devis_envoye)), false) },
    Scenario { operation_id: "devis_fichier_obtenir", statut: 422, app: AppKind::Bornee, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/devis/{}/fichier", j.devis_envoye)), false) },
    // Story 5.4 — envoyer un devis par courriel, le fichier joint : déposé (202) ; sans jeton
    // anti-falsification (403) ; brouillon (409) ; client sans adresse (422) ; envois de l'heure épuisés
    // (429) ; absent ou d'un autre compte (404). Les envois se lisent ensuite.
    Scenario { operation_id: "devis_remettre", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/remise", j.devis_remise)), false) },
    Scenario { operation_id: "devis_remettre", statut: 202, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/remise", j.devis_remise)), true) },
    Scenario { operation_id: "devis_remettre", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/remise", j.devis_incomplet)), true) },
    Scenario { operation_id: "devis_remettre", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/remise", j.devis_envoye)), true) },
    Scenario { operation_id: "devis_remettre", statut: 429, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/remise", j.devis_remise_freine)), true) },
    Scenario { operation_id: "devis_remettre", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{INCONNU}/remise")), true) },
    Scenario { operation_id: "devis_remettre", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/remise", j.devis_remise)), true) },
    Scenario { operation_id: "devis_remises_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/devis/{}/remises", j.devis_remise)), false) },
    Scenario { operation_id: "devis_remises_lister", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/devis/{}/remises", j.devis_remise)), false) },
    // 6.10 — l'état du dispositif et l'avertissement, lus du profil du pays de l'entreprise.
    Scenario { operation_id: "dispositif_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_reglage, at::TestRequest::get().uri("/api/v1/entreprise/dispositif"), false) },
    Scenario { operation_id: "dispositif_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri("/api/v1/entreprise/dispositif"), false) },
    // 6.2 — brouillons de facture : mêmes règles que le brouillon de devis, l'échéance au lieu de la validité.
    Scenario { operation_id: "factures_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/factures"), true).set_json(json!({"id": FACTURE, "client_id": j.client, "lignes": [{"designation": "Pose", "quantite": "2"}], "echeance": "2026-12-31"})) },
    Scenario { operation_id: "factures_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/factures"), true).set_json(json!({"id": FACTURE_A_SUPPRIMER})) },
    Scenario { operation_id: "factures_creer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/factures"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "echeance": "2026-02-30"})) },
    Scenario { operation_id: "factures_creer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/factures"), false).set_json(json!({"id": uuid::Uuid::new_v4().to_string()})) },
    Scenario { operation_id: "factures_creer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/factures"), true).set_json(json!({"id": uuid::Uuid::new_v4().to_string(), "client_id": INCONNU})) },
    Scenario { operation_id: "factures_creer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri("/api/v1/factures"), true).set_json(json!({"id": FACTURE, "lignes": [{"designation": "Un autre contenu", "quantite": "1"}]})) },
    Scenario { operation_id: "factures_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE}")), false) },
    Scenario { operation_id: "factures_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri(&format!("/api/v1/factures/{INCONNU}")), false) },
    Scenario { operation_id: "factures_lire", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE}")), false) },
    Scenario { operation_id: "factures_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::get().uri("/api/v1/factures"), false) },
    Scenario { operation_id: "factures_modifier", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/factures/{FACTURE}")), false).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_modifier", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/factures/{FACTURE}")), true).set_json(json!({"version": 1, "lignes": [{"designation": "", "quantite": "1"}]})) },
    Scenario { operation_id: "factures_modifier", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/factures/{INCONNU}")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_modifier", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::put().uri(&format!("/api/v1/factures/{FACTURE}")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_modifier", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/factures/{FACTURE}")), true).set_json(json!({"version": 1, "client_id": j.client, "lignes": [{"designation": "Pose", "quantite": "2"}], "echeance": "2020-01-31"})) },
    Scenario { operation_id: "factures_modifier", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::put().uri(&format!("/api/v1/factures/{FACTURE}")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_ajouter_prestation", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE}/prestations")), false).set_json(json!({"version": 2, "prestation_id": PRESTATION, "quantite": "2"})) },
    Scenario { operation_id: "factures_ajouter_prestation", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE}/prestations")), true).set_json(json!({"version": 2, "prestation_id": PRESTATION, "quantite": "0"})) },
    Scenario { operation_id: "factures_ajouter_prestation", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE}/prestations")), true).set_json(json!({"version": 2, "prestation_id": INCONNU, "quantite": "2"})) },
    Scenario { operation_id: "factures_ajouter_prestation", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE}/prestations")), true).set_json(json!({"version": 2, "prestation_id": PRESTATION, "quantite": "2"})) },
    Scenario { operation_id: "factures_ajouter_prestation", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE}/prestations")), true).set_json(json!({"version": 2, "prestation_id": PRESTATION, "quantite": "2"})) },
    Scenario { operation_id: "factures_ajouter_prestation", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE}/prestations")), true).set_json(json!({"version": 2, "prestation_id": PRESTATION, "quantite": "2"})) },
    Scenario { operation_id: "factures_supprimer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_A_SUPPRIMER}")), false).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_supprimer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_A_SUPPRIMER}")), true).set_json(json!({})) },
    Scenario { operation_id: "factures_supprimer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE}")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_supprimer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_A_SUPPRIMER}")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_supprimer", statut: 204, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_A_SUPPRIMER}")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_supprimer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_clients, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_A_SUPPRIMER}")), true).set_json(json!({"version": 1})) },
    // 6.1 — transformer un devis accepté (devis_a_envoyer, accepté en version 3 par 4.8 ci-dessus).
    // L'identifiant d'un brouillon de facture déjà né du compte : 409, rien n'est écrit, le devis reste accepté.
    Scenario { operation_id: "factures_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri("/api/v1/factures"), true).set_json(json!({"id": FACTURE_PRISE})) },
    // 6.9 — la facture d'acompte, tant que le devis est accepté (avant sa transformation ci-dessous) :
    // le profil livré offre le type ; un compte sans pays choisi ne se le voit pas proposer.
    Scenario { operation_id: "acomptes_offre_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/acomptes/offre"), false) },
    Scenario { operation_id: "acomptes_offre_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri("/api/v1/acomptes/offre"), false) },
    Scenario { operation_id: "acomptes_creer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri("/api/v1/acomptes"), false).set_json(json!({"id": ACOMPTE, "devis_id": j.devis_a_envoyer})) },
    Scenario { operation_id: "acomptes_creer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri("/api/v1/acomptes"), true).set_json(json!({"id": "42", "devis_id": j.devis_a_envoyer})) },
    Scenario { operation_id: "acomptes_creer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri("/api/v1/acomptes"), true).set_json(json!({"id": ACOMPTE, "type_document": "facture"})) },
    Scenario { operation_id: "acomptes_creer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri("/api/v1/acomptes"), true).set_json(json!({"id": ACOMPTE, "devis_id": INCONNU})) },
    // Un brouillon de devis ne permet pas d'acompte ; un compte sans pays choisi n'a pas ce type.
    Scenario { operation_id: "acomptes_creer", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri("/api/v1/acomptes"), true).set_json(json!({"id": ACOMPTE, "devis_id": j.devis_incomplet})) },
    Scenario { operation_id: "acomptes_creer", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri("/api/v1/acomptes"), true).set_json(json!({"id": ACOMPTE})) },
    Scenario { operation_id: "acomptes_creer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri("/api/v1/acomptes"), true).set_json(json!({"id": FACTURE_PRISE, "devis_id": j.devis_a_envoyer})) },
    Scenario { operation_id: "acomptes_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri("/api/v1/acomptes"), true).set_json(json!({"id": ACOMPTE, "devis_id": j.devis_a_envoyer})) },
    // Rejouée : la même facture d'acompte ; elle se lit comme une facture, son type en plus.
    Scenario { operation_id: "acomptes_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri("/api/v1/acomptes"), true).set_json(json!({"id": ACOMPTE, "devis_id": j.devis_a_envoyer})) },
    Scenario { operation_id: "factures_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{ACOMPTE}")), false) },
    Scenario { operation_id: "acomptes_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri("/api/v1/acomptes"), true).set_json(json!({"id": ACOMPTE_SANS_DEVIS})) },
    Scenario { operation_id: "devis_transformer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/facture", j.devis_a_envoyer)), true).set_json(json!({"facture_id": FACTURE_PRISE})) },
    Scenario { operation_id: "devis_transformer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/facture", j.devis_a_envoyer)), false).set_json(json!({"facture_id": FACTURE_CONVERTIE})) },
    Scenario { operation_id: "devis_transformer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/facture", j.devis_a_envoyer)), true).set_json(json!({"facture_id": "42"})) },
    Scenario { operation_id: "devis_transformer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{INCONNU}/facture")), true).set_json(json!({"facture_id": FACTURE_CONVERTIE})) },
    Scenario { operation_id: "devis_transformer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/facture", j.devis_a_envoyer)), true).set_json(json!({"facture_id": FACTURE_CONVERTIE})) },
    // Un brouillon de devis ne se transforme pas.
    Scenario { operation_id: "devis_transformer", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/facture", j.devis_incomplet)), true).set_json(json!({"facture_id": FACTURE_CONVERTIE})) },
    Scenario { operation_id: "devis_transformer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/facture", j.devis_a_envoyer)), true).set_json(json!({"facture_id": FACTURE_CONVERTIE})) },
    // Rejouée (double appui, réponse perdue) : la même facture ; sous un autre identifiant : déjà transformé.
    Scenario { operation_id: "devis_transformer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/facture", j.devis_a_envoyer)), true).set_json(json!({"facture_id": FACTURE_CONVERTIE})) },
    Scenario { operation_id: "devis_transformer", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{}/facture", j.devis_a_envoyer)), true).set_json(json!({"facture_id": FACTURE_PRISE})) },
    // Converti : toujours lisible, dans la fiche comme dans la liste ; la facture née porte sa trace.
    Scenario { operation_id: "devis_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/devis/{}", j.devis_a_envoyer)), false) },
    Scenario { operation_id: "devis_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/devis"), false) },
    Scenario { operation_id: "factures_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}")), false) },
    // 6.3 — émettre une facture : FACTURE_CONVERTIE (née du devis accepté ci-dessus, complète, version 1) ;
    // FACTURE_PRISE (brouillon vide, version 1) ; FACTURE_SANS_PAYS (compte sans pays choisi).
    Scenario { operation_id: "factures_creer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri("/api/v1/factures"), true).set_json(json!({"id": FACTURE_SANS_PAYS})) },
    Scenario { operation_id: "factures_avertir", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avertissement")), false) },
    Scenario { operation_id: "factures_avertir", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{INCONNU}/avertissement")), true) },
    Scenario { operation_id: "factures_avertir", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avertissement")), true) },
    Scenario { operation_id: "factures_avertir", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_SANS_PAYS}/avertissement")), true) },
    Scenario { operation_id: "factures_emettre", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/emission")), false).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_emettre", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/emission")), true).set_json(json!({})) },
    Scenario { operation_id: "factures_emettre", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{INCONNU}/emission")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_emettre", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/emission")), true).set_json(json!({"version": 1})) },
    // Un brouillon vide : chaque manque nommé, rien n'est émis.
    Scenario { operation_id: "factures_emettre", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_PRISE}/emission")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_emettre", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/emission")), true).set_json(json!({"version": 7})) },
    // L'avertissement montré (sa trace gardée), puis l'émission ; rejouée : déjà émise.
    Scenario { operation_id: "factures_avertir", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avertissement")), true) },
    Scenario { operation_id: "factures_emettre", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/emission")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_emettre", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/emission")), true).set_json(json!({"version": 2})) },
    Scenario { operation_id: "factures_avertir", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avertissement")), true) },
    // Émise : ni modifiée, ni supprimée, ni complétée (409, la facture en ligne).
    Scenario { operation_id: "factures_modifier", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::put().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}")), true).set_json(json!({"version": 2})) },
    Scenario { operation_id: "factures_supprimer", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}")), true).set_json(json!({"version": 2})) },
    Scenario { operation_id: "factures_marquer_envoyee", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/envoi")), false).set_json(json!({"version": 2})) },
    Scenario { operation_id: "factures_marquer_envoyee", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/envoi")), true).set_json(json!({})) },
    Scenario { operation_id: "factures_marquer_envoyee", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{INCONNU}/envoi")), true).set_json(json!({"version": 2})) },
    Scenario { operation_id: "factures_marquer_envoyee", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/envoi")), true).set_json(json!({"version": 2})) },
    // Un brouillon ne se marque pas envoyé.
    Scenario { operation_id: "factures_marquer_envoyee", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_PRISE}/envoi")), true).set_json(json!({"version": 1})) },
    Scenario { operation_id: "factures_marquer_envoyee", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/envoi")), true).set_json(json!({"version": 2})) },
    Scenario { operation_id: "factures_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}")), false) },
    Scenario { operation_id: "factures_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/factures"), false) },
    // 6.6 — les paiements de FACTURE_CONVERTIE (émise, envoyée) ; FACTURE_PRISE reste un brouillon.
    Scenario { operation_id: "factures_paiements_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_PRISE}/paiements")), false) },
    Scenario { operation_id: "factures_paiements_lister", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{INCONNU}/paiements")), false) },
    Scenario { operation_id: "factures_paiements_lister", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/paiements")), false) },
    Scenario { operation_id: "factures_noter_paiement", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/paiements")), false).set_json(paiement_valide(PAIEMENT, "1500")) },
    Scenario { operation_id: "factures_noter_paiement", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/paiements")), true).set_json(json!({"id": PAIEMENT, "date": "2999-01-01", "somme": "0", "moyen": "hors_du_profil"})) },
    Scenario { operation_id: "factures_noter_paiement", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{INCONNU}/paiements")), true).set_json(paiement_valide(PAIEMENT, "1500")) },
    Scenario { operation_id: "factures_noter_paiement", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/paiements")), true).set_json(paiement_valide(PAIEMENT, "1500")) },
    Scenario { operation_id: "factures_noter_paiement", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_PRISE}/paiements")), true).set_json(paiement_valide(PAIEMENT, "1500")) },
    // Story 6.11 — la facture émise se remet comme un devis : son fichier (200) ; un brouillon (409,
    // facture en ligne) ; absente ou d'un autre compte (404) ; au-delà de la borne (422). La remise :
    // déposée (202), sans jeton (403), brouillon (409), client sans adresse (422 : FACTURE_CONVERTIE),
    // envois épuisés (429), absente ou d'un autre compte (404) ; les envois se lisent.
    Scenario { operation_id: "factures_fichier_obtenir", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/fichier")), false) },
    Scenario { operation_id: "factures_fichier_obtenir", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_PRISE}/fichier")), false) },
    Scenario { operation_id: "factures_fichier_obtenir", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{INCONNU}/fichier")), false) },
    Scenario { operation_id: "factures_fichier_obtenir", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/fichier")), false) },
    Scenario { operation_id: "factures_fichier_obtenir", statut: 422, app: AppKind::Bornee, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/fichier")), false) },
    Scenario { operation_id: "factures_remettre", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{}/remise", j.facture_remise)), false) },
    Scenario { operation_id: "factures_remettre", statut: 202, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{}/remise", j.facture_remise)), true) },
    Scenario { operation_id: "factures_remettre", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_PRISE}/remise")), true) },
    Scenario { operation_id: "factures_remettre", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/remise")), true) },
    Scenario { operation_id: "factures_remettre", statut: 429, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{}/remise", j.facture_remise_freine)), true) },
    Scenario { operation_id: "factures_remettre", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{INCONNU}/remise")), true) },
    Scenario { operation_id: "factures_remettre", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/factures/{}/remise", j.facture_remise)), true) },
    Scenario { operation_id: "factures_remises_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{}/remises", j.facture_remise)), false) },
    Scenario { operation_id: "factures_remises_lister", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/factures/{}/remises", j.facture_remise)), false) },
    Scenario { operation_id: "factures_noter_paiement", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/paiements")), true).set_json(paiement_valide(PAIEMENT, "1500")) },
    // Rejouée : le même paiement, rien de plus ; le même identifiant pour une autre somme : 400.
    Scenario { operation_id: "factures_noter_paiement", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/paiements")), true).set_json(paiement_valide(PAIEMENT, "1500")) },
    Scenario { operation_id: "factures_noter_paiement", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/paiements")), true).set_json(paiement_valide(PAIEMENT, "1600")) },
    Scenario { operation_id: "factures_paiements_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/paiements")), false) },
    Scenario { operation_id: "factures_contre_passer", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/contre-passation")), false).set_json(json!({"id": CONTRE_PASSATION, "paiement": PAIEMENT})) },
    Scenario { operation_id: "factures_contre_passer", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/contre-passation")), true).set_json(json!({"paiement": PAIEMENT})) },
    Scenario { operation_id: "factures_contre_passer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/contre-passation")), true).set_json(json!({"id": CONTRE_PASSATION, "paiement": INCONNU})) },
    Scenario { operation_id: "factures_contre_passer", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/contre-passation")), true).set_json(json!({"id": CONTRE_PASSATION, "paiement": PAIEMENT})) },
    Scenario { operation_id: "factures_contre_passer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/contre-passation")), true).set_json(json!({"id": CONTRE_PASSATION, "paiement": PAIEMENT})) },
    Scenario { operation_id: "factures_contre_passer", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/contre-passation")), true).set_json(json!({"id": CONTRE_PASSATION, "paiement": PAIEMENT})) },
    // Déjà contre-passé : refus nommé ; une contre-passation ne se contre-passe pas.
    Scenario { operation_id: "factures_contre_passer", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/contre-passation")), true).set_json(json!({"id": CONTRE_PASSATION_REFUSEE, "paiement": PAIEMENT})) },
    Scenario { operation_id: "factures_contre_passer", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/contre-passation")), true).set_json(json!({"id": CONTRE_PASSATION_REFUSEE, "paiement": CONTRE_PASSATION})) },    // Story 1.5 : la copie des données du compte de l'envoi (devis et facture émis, paiements) ; le
    // 401 est généré ; l'accès croisé a son contrôle écrit (`controle_copie`).
    Scenario { operation_id: "compte_copie_obtenir", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/compte/copie"), false) },
    // 6.5 — les avoirs de FACTURE_CONVERTIE (émise, envoyée) ; FACTURE_PRISE reste un brouillon.
    Scenario { operation_id: "factures_avoirs_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_PRISE}/avoirs")), false) },
    Scenario { operation_id: "factures_avoirs_lister", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{INCONNU}/avoirs")), false) },
    Scenario { operation_id: "factures_avoirs_lister", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs")), false) },
    Scenario { operation_id: "factures_avoirs_avertir", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs/avertissement")), false).set_json(json!({"avoir": AVOIR})) },
    Scenario { operation_id: "factures_avoirs_avertir", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs/avertissement")), true).set_json(json!({"avoir": "pas-un-uuid"})) },
    Scenario { operation_id: "factures_avoirs_avertir", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs/avertissement")), true).set_json(json!({"avoir": AVOIR})) },
    Scenario { operation_id: "factures_avoirs_avertir", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_PRISE}/avoirs/avertissement")), true).set_json(json!({"avoir": AVOIR})) },
    Scenario { operation_id: "factures_avoirs_avertir", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs/avertissement")), true).set_json(json!({"avoir": AVOIR})) },
    Scenario { operation_id: "factures_avoirs_emettre", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs")), false).set_json(avoir_valide(AVOIR, "0.5")) },
    Scenario { operation_id: "factures_avoirs_emettre", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs")), true).set_json(json!({"id": AVOIR, "motif": "Essai", "lignes": []})) },
    Scenario { operation_id: "factures_avoirs_emettre", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs")), true).set_json(avoir_valide(AVOIR, "0.5")) },
    Scenario { operation_id: "factures_avoirs_emettre", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_PRISE}/avoirs")), true).set_json(avoir_valide(AVOIR, "0.5")) },
    Scenario { operation_id: "factures_avoirs_emettre", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs")), true).set_json(avoir_valide(AVOIR, "999999")) },
    Scenario { operation_id: "factures_avoirs_emettre", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs")), true).set_json(avoir_valide(AVOIR, "0.5")) },
    // Rejouée : le même avoir, rien de plus.
    Scenario { operation_id: "factures_avoirs_emettre", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs")), true).set_json(avoir_valide(AVOIR, "0.5")) },
    Scenario { operation_id: "factures_avoirs_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs")), false) },
    Scenario { operation_id: "factures_avoirs_fichier_obtenir", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs/fichier?avoir={AVOIR}")), false) },
    Scenario { operation_id: "factures_avoirs_fichier_obtenir", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs/fichier?avoir={AVOIR}&autre=1")), false) },
    Scenario { operation_id: "factures_avoirs_fichier_obtenir", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs/fichier?avoir={INCONNU}")), false) },
    Scenario { operation_id: "factures_avoirs_fichier_obtenir", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs/fichier?avoir={AVOIR}")), false) },
    Scenario { operation_id: "factures_avoirs_fichier_obtenir", statut: 422, app: AppKind::Bornee, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs/fichier?avoir={AVOIR}")), false) },
    // 6.4 — l'annulation de FACTURE_CONVERTIE (l'avoir du reste), puis plus aucun paiement.
    Scenario { operation_id: "factures_avoirs_avertir", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/avoirs/avertissement")), true).set_json(json!({"avoir": ANNULATION})) },
    Scenario { operation_id: "factures_annuler", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/annulation")), false).set_json(json!({"id": ANNULATION, "motif": "Émise par erreur"})) },
    Scenario { operation_id: "factures_annuler", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/annulation")), true).set_json(json!({"id": "pas-un-uuid", "motif": "Émise par erreur"})) },
    Scenario { operation_id: "factures_annuler", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/annulation")), true).set_json(json!({"id": ANNULATION, "motif": "Émise par erreur"})) },
    Scenario { operation_id: "factures_annuler", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_PRISE}/annulation")), true).set_json(json!({"id": ANNULATION, "motif": "Émise par erreur"})) },
    Scenario { operation_id: "factures_annuler", statut: 201, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/annulation")), true).set_json(json!({"id": ANNULATION, "motif": "Émise par erreur"})) },
    Scenario { operation_id: "factures_annuler", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/annulation")), true).set_json(json!({"id": ANNULATION, "motif": "Émise par erreur"})) },
    // Déjà annulée : refus nommé ; un paiement de plus aussi (sous le verrou de la facture).
    Scenario { operation_id: "factures_annuler", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/annulation")), true).set_json(json!({"id": ANNULATION_REFUSEE, "motif": "Encore"})) },
    Scenario { operation_id: "factures_noter_paiement", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/paiements")), true).set_json(paiement_valide(PAIEMENT_REFUSE, "1")) },
    // 6.8 — le registre des avoirs du compte de l'envoi (deux avoirs, ci-dessus) ; un compte sans pays : non proposé.
    Scenario { operation_id: "avoirs_registre_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/avoirs/registre?du=2000-01-01&au=2999-12-31"), false) },
    Scenario { operation_id: "avoirs_registre_lire", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/avoirs/registre?du=2026-12-31&au=2026-01-01"), false) },
    Scenario { operation_id: "avoirs_registre_lire", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri("/api/v1/avoirs/registre"), false) },
    Scenario { operation_id: "avoirs_registre_fichier_obtenir", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/avoirs/registre/fichier?du=2000-01-01&au=2999-12-31&forme=pdf"), false) },
    Scenario { operation_id: "avoirs_registre_fichier_obtenir", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/avoirs/registre/fichier?du=2026-01-01&au=2026-12-31&forme=docx"), false) },
    Scenario { operation_id: "avoirs_registre_fichier_obtenir", statut: 422, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri("/api/v1/avoirs/registre/fichier?du=2026-01-01&au=2026-12-31&forme=csv"), false) },
    // Story 7.5 : l'export d'une période pour son comptable (une période de 366 jours autour d'aujourd'hui ; 367 jours : refusée).
    Scenario { operation_id: "export_comptable_obtenir", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&export_autour_d_aujourd_hui()), false) },
    Scenario { operation_id: "export_comptable_obtenir", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri("/api/v1/export-comptable?du=2026-01-01&au=2027-01-02"), false) },
    // 5.7 — le lien de consultation d'une facture émise ou d'un avoir (compte de l'envoi) : obtenu,
    // vu parmi les liens en cours, retiré ; ouvert sans compte, son fichier ; les refus.
    Scenario { operation_id: "factures_obtenir_lien", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/lien")), false).set_json(json!({})) },
    Scenario { operation_id: "factures_obtenir_lien", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/lien")), true).set_json(json!({})) },
    Scenario { operation_id: "factures_obtenir_lien", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/lien")), true).set_json(json!({"avoir": AVOIR})) },
    Scenario { operation_id: "factures_obtenir_lien", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/lien")), true).set_json(json!({"avoir": INCONNU})) },
    Scenario { operation_id: "factures_obtenir_lien", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{INCONNU}/lien")), true).set_json(json!({})) },
    Scenario { operation_id: "factures_obtenir_lien", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/lien")), true).set_json(json!({})) },
    Scenario { operation_id: "factures_obtenir_lien", statut: 409, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{FACTURE_PRISE}/lien")), true).set_json(json!({})) },
    Scenario { operation_id: "factures_liens_lister", statut: 200, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/liens")), false) },
    Scenario { operation_id: "factures_liens_lister", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{INCONNU}/liens")), false) },
    Scenario { operation_id: "factures_liens_lister", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::get().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/liens")), false) },
    Scenario { operation_id: "factures_retirer_lien", statut: 403, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/lien")), false) },
    Scenario { operation_id: "factures_retirer_lien", statut: 400, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/lien?autre=1")), true) },
    Scenario { operation_id: "factures_retirer_lien", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_autre, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/lien")), true) },
    Scenario { operation_id: "factures_retirer_lien", statut: 404, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/lien?avoir={INCONNU}")), true) },
    Scenario { operation_id: "factures_retirer_lien", statut: 204, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/lien?avoir={AVOIR}")), true) },
    Scenario { operation_id: "factures_retirer_lien", statut: 204, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/lien")), true) },
    Scenario { operation_id: "factures_retirer_lien", statut: 204, app: AppKind::Normale, requete: |j| porte(&j.session_envoi, at::TestRequest::delete().uri(&format!("/api/v1/factures/{FACTURE_CONVERTIE}/lien")), true) },
    Scenario { operation_id: "lien_document_consulter", statut: 200, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/document/consulter").set_json(json!({"jeton": j.jeton_document})) },
    Scenario { operation_id: "lien_document_consulter", statut: 200, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/document/consulter").set_json(json!({"jeton": j.jeton_document_epuise})) },
    Scenario { operation_id: "lien_document_consulter", statut: 404, app: AppKind::Normale, requete: |_| at::TestRequest::post().uri("/api/v1/public/document/consulter").set_json(json!({"jeton": "0".repeat(64)})) },
    Scenario { operation_id: "lien_document_consulter", statut: 404, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/document/consulter").set_json(json!({"jeton": j.lien_client})) },
    Scenario { operation_id: "lien_document_consulter", statut: 404, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/public/document/consulter").set_json(json!({"jeton": "pas-un-jeton"})) },
    Scenario { operation_id: "lien_document_consulter", statut: 503, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/public/document/consulter").set_json(json!({"jeton": "0".repeat(64)})) },
    Scenario { operation_id: "lien_document_fichier", statut: 200, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/document/fichier").set_json(json!({"jeton": j.jeton_document})) },
    Scenario { operation_id: "lien_document_fichier", statut: 404, app: AppKind::Normale, requete: |_| at::TestRequest::post().uri("/api/v1/public/document/fichier").set_json(json!({"jeton": "0".repeat(64)})) },
    Scenario { operation_id: "lien_document_fichier", statut: 422, app: AppKind::Bornee, requete: |j| at::TestRequest::post().uri("/api/v1/public/document/fichier").set_json(json!({"jeton": j.jeton_document})) },
    Scenario { operation_id: "lien_document_fichier", statut: 429, app: AppKind::Normale, requete: |j| at::TestRequest::post().uri("/api/v1/public/document/fichier").set_json(json!({"jeton": j.jeton_document_epuise})) },
    Scenario { operation_id: "lien_document_fichier", statut: 503, app: AppKind::Degradee, requete: |_| at::TestRequest::post().uri("/api/v1/public/document/fichier").set_json(json!({"jeton": "0".repeat(64)})) },
];

/// Story 4.12 : l'identifiant du brouillon refait par les scénarios.
const REFAIT: &str = "0190f3a2-7b1c-7d4e-8f00-00000000412a";

/// Story 5.5 : les routes ouvertes sans compte (`/api/v1/public/…`) n'ont pas de propriétaire, le
/// générateur de 1.4 ne les nourrit pas ; chacune est nommée ici avec son contrôle écrit (partie
/// vivante, `controle_public`). Une route publique nouvelle sans contrôle fait échouer, nommée.
const PUBLIQUES_CONTROLEES: &[&str] = &["lien_consulter", "lien_demander_code", "lien_repondre", "lien_document_consulter", "lien_document_fichier"];

/// Story 1.5 : une route de compte sans `{id}` qui rend un fichier (pas une liste JSON) échappe au
/// générateur de 1.4 ; chacune est nommée ici avec son contrôle écrit : la copie, `controle_copie` ;
/// le logo de l'entreprise, le scénario écrit `logo_lire` 404 depuis `session_autre`. Une route
/// nouvelle de cette sorte sans contrôle fait échouer, nommée. Le fichier du registre des avoirs
/// (6.8, rapprochement des deux voies de S11) : contrôle écrit à la suite de celui de la copie.
/// L'export comptable (7.5) : contrôle écrit à la suite de celui du registre.
const FICHIERS_DU_COMPTE_CONTROLES: &[&str] = &["compte_copie_obtenir", "logo_lire", "avoirs_registre_fichier_obtenir", "export_comptable_obtenir"];

/// Story 7.5 : l'adresse de l'export d'une période de 366 jours, bornes comprises, qui contient
/// aujourd'hui quel que soit le fuseau (elle commence cinq mois avant, finit sept mois après) : aucune date n'est écrite en dur.
fn export_autour_d_aujourd_hui() -> String {
    use domaine::calendrier::{moins_jours, plus_jours};
    let j = adaptateurs::profils::date_du_jour();
    let du = moins_jours(j, 150).expect("début");
    let au = plus_jours(du, 365).expect("fin");
    format!("/api/v1/export-comptable?du={du}&au={au}")
}

#[test] // @negative @security — 1.5 : toute route de compte qui rend un fichier du compte entier est nommée avec un contrôle écrit
fn fichiers_du_compte_controles() {
    let doc = document();
    let manques: Vec<String> = operations(&doc)
        .into_iter()
        .filter(|(id, methode, chemin, op)| {
            de_compte(id) && methode == "get" && !chemin.contains('{') && op["responses"]["200"]["content"].get("application/json").is_none() && !FICHIERS_DU_COMPTE_CONTROLES.contains(&id.as_str())
        })
        .map(|(id, _, chemin, _)| format!("{id} (GET {chemin}) : fichier du compte sans contrôle écrit d'accès croisé"))
        .collect();
    assert!(manques.is_empty(), "{}", manques.join(" ; "));
    for id in FICHIERS_DU_COMPTE_CONTROLES {
        assert!(operations(&doc).iter().any(|(i, ..)| i == id), "{id} nommé sans route");
    }
}

/// Story 1.5 : la copie d'un compte, relue (archive complète) : (octets de `donnees.json`, données).
/// Macro : le type du service de test d'actix n'est pas nommable ici.
macro_rules! copie_relue {
    ($app:expr, $session:expr) => {{
        let rep = at::call_service($app, porte($session, at::TestRequest::get().uri("/api/v1/compte/copie"), false).to_request()).await;
        assert_eq!(rep.status().as_u16(), 200, "copie : statut");
        let entete = |n: &str| rep.headers().get(n).map(|v| v.to_str().unwrap().to_string());
        assert_eq!(entete("content-type").as_deref(), Some("application/zip"));
        assert_eq!(entete("cache-control").as_deref(), Some("no-store"));
        let disposition = entete("content-disposition").unwrap_or_default();
        assert!(disposition.starts_with("attachment; filename=\"copie-donnees-") && disposition.ends_with(".zip\""), "copie : {disposition}");
        let octets = at::read_body(rep).await;
        let archive = adaptateurs::archive::relire(&octets).unwrap_or_else(|e| panic!("copie : archive incomplète : {e}"));
        let donnees = archive.entree("donnees.json").expect("donnees.json").octets.clone();
        let schema: Value = serde_json::from_slice(&archive.entree("schema/donnees.schema.json").expect("schéma").octets).unwrap();
        assert_eq!(schema, serde_json::from_str::<Value>(&df_http::copie::schema_copie()).unwrap(), "copie : le schéma de l'archive est celui du code");
        let v: Value = serde_json::from_slice(&donnees).unwrap();
        let validateur = jsonschema::validator_for(&schema).expect("schéma de la copie");
        let erreurs: Vec<String> = validateur.iter_errors(&v).map(|e| e.to_string()).collect();
        assert!(erreurs.is_empty(), "copie : donnees.json hors de son schéma : {}", erreurs.join(" ; "));
        (donnees, v)
    }};
}

/// Le texte porte-t-il un identifiant (UUID : 8-4-4-4-12 chiffres hexadécimaux) ?
fn porte_un_identifiant(texte: &str) -> bool {
    texte.split(|c: char| !(c.is_ascii_hexdigit() || c == '-')).any(|mot| {
        let parts: Vec<&str> = mot.split('-').collect();
        parts.len() == 5 && parts.iter().map(|p| p.len()).eq([8, 4, 4, 4, 12])
    })
}

#[test] // @negative @security — 5.5 : toute route publique du lien est nommée avec un contrôle écrit
fn routes_publiques_controlees() {
    let doc = document();
    let manques: Vec<String> = operations(&doc)
        .into_iter()
        .filter(|(id, _, chemin, _)| chemin.starts_with("/api/v1/public/") && !PUBLIQUES_CONTROLEES.contains(&id.as_str()))
        .map(|(id, methode, chemin, _)| format!("{id} ({} {chemin}) : route ouverte sans compte, sans contrôle écrit", methode.to_uppercase()))
        .collect();
    assert!(manques.is_empty(), "{}", manques.join(" ; "));
    assert!(porte_un_identifiant("x 0190f3a2-7b1c-7d4e-8f00-0123456789ad y") && !porte_un_identifiant("D-1 2026-11-19 1500"), "témoin du détecteur");
}

/// Story 5.6 : les codes déposés dans la file pour un compte, lus dans sa transaction (aucune route ne
/// rend le corps d'un courriel).
async fn codes_du_compte(pool: &sqlx::PgPool, compte: &str) -> Vec<String> {
    let mut tx = adaptateurs::proprietaire::transaction_proprietaire(pool, compte).await.unwrap();
    let corps: Vec<String> = sqlx::query_scalar("SELECT corps FROM courriel_sortant WHERE sorte = 'code_reponse'").fetch_all(&mut *tx).await.unwrap();
    corps
        .iter()
        .filter_map(|c| c.lines().map(str::trim).find(|l| l.len() == 6 && l.bytes().all(|b| b.is_ascii_digit())).map(str::to_string))
        .collect()
}

/// Le code déposé depuis `avant` (différence de multiensembles : deux codes égaux restent distincts).
async fn nouveau_code(pool: &sqlx::PgPool, compte: &str, avant: &[String]) -> String {
    let mut apres = codes_du_compte(pool, compte).await;
    for c in avant {
        if let Some(i) = apres.iter().position(|x| x == c) {
            apres.remove(i);
        }
    }
    assert_eq!(apres.len(), 1, "un code déposé de plus");
    apres.remove(0)
}

/// Un code de six chiffres qui n'est aucun de ceux donnés.
fn code_faux(codes: &[String]) -> String {
    (0..).map(|n: u32| format!("{:06}", n * 7919 % 1_000_000)).find(|c| !codes.contains(c)).unwrap()
}

/// Story 4.13 : identifiants fixes des prestations et du brouillon du jeu (le compte des clients est
/// neuf à chaque jeu : aucune collision d'un jeu à l'autre).
const PRESTATION: &str = "0190f3a2-7b1c-7d4e-8f00-00000000413a";
const PRESTATION_A_SUPPRIMER: &str = "0190f3a2-7b1c-7d4e-8f00-00000000413b";
const DEVIS_PRESTATION: &str = "0190f3a2-7b1c-7d4e-8f00-00000000413c";
/// Story 6.2 : identifiants fixes des brouillons de facture du jeu (comptes neufs à chaque jeu).
const FACTURE: &str = "0190f3a2-7b1c-7d4e-8f00-00000000620a";
const FACTURE_A_SUPPRIMER: &str = "0190f3a2-7b1c-7d4e-8f00-00000000620b";
const FACTURE_RETRAIT: &str = "0190f3a2-7b1c-7d4e-8f00-00000000620c";
/// Story 6.1 : la facture née d'un devis accepté, et un identifiant déjà pris par une autre.
const FACTURE_CONVERTIE: &str = "0190f3a2-7b1c-7d4e-8f00-00000000610a";
const FACTURE_PRISE: &str = "0190f3a2-7b1c-7d4e-8f00-00000000610b";
/// Story 6.9 : une facture d'acompte née du devis accepté, et une autre sans devis.
const ACOMPTE: &str = "0190f3a2-7b1c-7d4e-8f00-00000000690a";
const ACOMPTE_SANS_DEVIS: &str = "0190f3a2-7b1c-7d4e-8f00-00000000690b";
/// Story 6.3 : un brouillon de facture d'un compte sans pays choisi.
const FACTURE_SANS_PAYS: &str = "0190f3a2-7b1c-7d4e-8f00-00000000630a";
/// Story 6.6 : un paiement de FACTURE_CONVERTIE, sa contre-passation, une seconde refusée.
const PAIEMENT: &str = "0190f3a2-7b1c-7d4e-8f00-00000000660a";
const CONTRE_PASSATION: &str = "0190f3a2-7b1c-7d4e-8f00-00000000660b";
const CONTRE_PASSATION_REFUSEE: &str = "0190f3a2-7b1c-7d4e-8f00-00000000660c";
/// Story 6.5 : l'avoir émis sur FACTURE_CONVERTIE par les scénarios.
const AVOIR: &str = "0190f3a2-7b1c-7d4e-8f00-00000000650a";
/// Story 6.4 : l'avoir du reste qui annule FACTURE_CONVERTIE, un second refusé, un paiement refusé.
const ANNULATION: &str = "0190f3a2-7b1c-7d4e-8f00-00000000640a";
const ANNULATION_REFUSEE: &str = "0190f3a2-7b1c-7d4e-8f00-00000000640b";
const PAIEMENT_REFUSE: &str = "0190f3a2-7b1c-7d4e-8f00-00000000640c";

/// Un avoir valide : la première ligne de la facture, la quantité donnée, un motif.
fn avoir_valide(id: &str, quantite: &str) -> serde_json::Value {
    json!({"id": id, "motif": "Erreur de quantité", "lignes": [{"ligne": 0, "quantite": quantite}]})
}

/// Story 6.6 : un paiement valide sur le profil du compte de l'envoi (moyen lu du catalogue : FIS1).
fn paiement_valide(id: &str, somme: &str) -> Value {
    let date = adaptateurs::profils::date_du_jour();
    let (pays, _) = regime_envoyable();
    let moyen = application::paiements::moyens_offerts(adaptateurs::reglage::catalogue_livre(), &pays, date).remove(0).cle;
    json!({"id": id, "date": date.to_string(), "somme": somme, "moyen": moyen, "note": "Reçu au comptoir"})
}

/// Une base arrêtée : rien n'écoute sur ce port ; l'attente d'une connexion est bornée.
fn etat_degrade() -> AppState {
    use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
    let options = PgConnectOptions::new().host("127.0.0.1").port(1).username("personne").password("x");
    let pool = PgPoolOptions::new().acquire_timeout(std::time::Duration::from_secs(2)).connect_lazy_with(options);
    AppState { adresse_publique: Some(BASE.into()), ..AppState::new(pool) }
}

/// Adresse publique d'essai (base des liens des courriels).
const BASE: &str = "https://devis.exemple.invalid";

macro_rules! application {
    ($etat:expr) => {
        at::init_service(App::new().app_data(web::Data::new($etat)).configure(socle).configure(configure))
    };
}

fn de_compte(operation_id: &str) -> bool {
    df_http::catalogue::ROUTES.iter().any(|r| r.operation_id == operation_id && r.portee == df_http::catalogue::Portee::Compte)
}

// --- Story 1.4 : générateur de scénarios d'accès croisé ---------------------------------------------
//
// Produit depuis le document, **sans que personne ait à les écrire** : pour chaque route de compte
// qui porte un identifiant (`{id}`), un cas « A tente la donnée de B » par méthode (lecture,
// modification, suppression…) ; la donnée de B est créée par la route de création sœur (`POST` sur
// le chemin sans `{id}`, avec l'exemple du document, identifiant tiré à neuf). Pour chaque liste de
// compte (`GET` sans `{id}` qui rend un tableau, ou un objet qui porte un tableau, quel qu'il soit),
// un cas « A ne voit rien de B ». Une route à identifiant que le générateur ne sait pas nourrir le
// fait **échouer** : jamais un saut muet. Story S4 (S4V1-E1, correction de S3V1-E19) : une liste
// qu'un compte vide ne lit pas (elle déclare un 404 : ressource unique du compte, comme le réglage
// « pays et régime ») n'en sort pas ; elle est **nommée** dans `PREPAREES`, avec sa préparation et
// ses assertions propres, ou elle fait échouer le gate.

/// Un cas d'accès croisé : A joue `methode chemin` (corps : l'exemple du document) sur une donnée de B.
#[derive(Debug, Clone, PartialEq)]
struct Croise {
    operation_id: String,
    methode: String,
    chemin: String,
    corps: Option<Value>,
    /// Chemin de la création sœur, et son exemple (qui porte « id »).
    creation: String,
    exemple_creation: Value,
    /// Story 4.7 (S6VA) : la lecture qui relit la donnée de B avant et après — le `GET` du chemin
    /// lui-même, ou, pour une action sans lecture (`POST …/{id}/envoi`), celui de sa ressource :
    /// relire une action sans `GET` comparerait deux 404 et ne prouverait rien.
    lecture: String,
}

/// Plan produit : les cas à identifiant, les listes (operation_id, chemin) à contrôler, et parmi
/// elles celles qu'un compte vide ne lit pas (404 déclaré), à préparer.
#[derive(Debug, Default)]
struct PlanCroise {
    cas: Vec<Croise>,
    listes: Vec<(String, String)>,
    a_preparer: Vec<(String, String)>,
}

/// Les listes qu'un compte vide ne lit pas, que le générateur sait préparer (A et B posent chacun leur
/// donnée) et contrôler par leurs propres assertions (`controler_preparee`). Toute autre liste qui
/// déclare un 404 est un manque nommé.
const PREPAREES: &[&str] = &["reglage_lire", "identifiants_lire"];

fn plan_croise(doc: &Value, de_compte: impl Fn(&str) -> bool) -> Result<PlanCroise, Vec<String>> {
    let ops = operations(doc);
    let mut plan = PlanCroise::default();
    let mut manques = Vec::new();
    for (id, methode, chemin, op) in &ops {
        if !de_compte(id) {
            continue;
        }
        // Un paramètre de chemin que le générateur ne sait pas nourrir (autre que `{id}`) : un manque
        // nommé, jamais une route laissée de côté.
        let autres: Vec<&str> = chemin.split('/').filter(|s| s.starts_with('{') && *s != "{id}").collect();
        if !autres.is_empty() {
            manques.push(format!("{id} ({} {chemin}) : paramètre de chemin {} que le générateur ne sait pas nourrir", methode.to_uppercase(), autres.join(", ")));
            continue;
        }
        if !chemin.contains("{id}") {
            if methode == "get" && est_une_liste(doc, &op["responses"]["200"]["content"]["application/json"]["schema"]) {
                if op["responses"].get("404").is_some() {
                    if PREPAREES.contains(&id.as_str()) {
                        plan.a_preparer.push((id.clone(), chemin.clone()));
                    } else {
                        manques.push(format!("{id} (GET {chemin}) : liste qu'un compte vide ne lit pas (404 déclaré), sans préparation nommée dans PREPAREES"));
                        continue;
                    }
                }
                plan.listes.push((id.clone(), chemin.clone()));
            }
            continue;
        }
        // Création sœur : celle du chemin qui précède `{id}` (une sous-ressource, `…/{id}/identifiants`,
        // est nourrie par la création de sa ressource : story 3.4).
        let parent = chemin.split("/{id}").next().unwrap_or_default().to_string();
        let creation = ops.iter().find(|(_, m, c, o)| {
            m == "post" && *c == parent && o.get("requestBody").and_then(contenu_json).and_then(|j| j["example"].get("id")).is_some()
        });
        let Some((_, _, _, op_creation)) = creation else {
            manques.push(format!("{id} ({} {chemin}) : aucune création sœur (POST {parent} dont l'exemple porte « id ») pour la nourrir", methode.to_uppercase()));
            continue;
        };
        let lisible = |c: &str| ops.iter().any(|(_, m, x, _)| m == "get" && x == c);
        let ressource = format!("{parent}/{{id}}");
        let lecture = if lisible(chemin) {
            chemin.clone()
        } else if lisible(&ressource) {
            ressource
        } else {
            manques.push(format!("{id} ({} {chemin}) : aucune lecture (GET {chemin} ou GET {ressource}) pour relire la donnée de B", methode.to_uppercase()));
            continue;
        };
        plan.cas.push(Croise {
            lecture,
            operation_id: id.clone(),
            methode: methode.clone(),
            chemin: chemin.clone(),
            corps: op.get("requestBody").and_then(contenu_json).map(|j| j["example"].clone()),
            creation: parent,
            exemple_creation: op_creation["requestBody"]["content"]["application/json"]["example"].clone(),
        });
    }
    if manques.is_empty() { Ok(plan) } else { Err(manques) }
}

/// Une réponse de liste : un tableau, ou un objet qui porte un tableau (`{"clients": [...]}`,
/// `{"declarations": ["…"]}`) ; les `$ref` locales sont suivies. Règle de 1.4, rétablie (S4V1-E1) :
/// un tableau de clés est une liste comme un autre, aucune réponse en liste n'échappe au contrôle.
fn est_une_liste(doc: &Value, schema: &Value) -> bool {
    let schema = match schema["$ref"].as_str().and_then(|r| r.strip_prefix("#/components/schemas/")) {
        Some(nom) => &doc["components"]["schemas"][nom],
        None => schema,
    };
    schema["type"] == "array"
        || schema["properties"].as_object().is_some_and(|p| p.values().any(|v| v["type"] == "array"))
}

/// Un document d'essai : une ressource « choses » de compte, avec ou sans création, et une suppression
/// (le service n'a pas encore de route DELETE à identifiant : le témoin la porte).
fn document_d_essai(avec_creation: bool) -> Value {
    let corps = json!({"content": {"application/json": {"schema": {"type": "object"}, "example": {"version": 1, "nom": "x"}}}});
    let mut paths = json!({
        "/api/v1/choses": {"get": {"operationId": "choses_lister", "responses": {"200": {"content": {"application/json": {"schema": {"type": "array"}}}}}}},
        "/api/v1/choses/{id}": {
            "get": {"operationId": "chose_lire", "responses": {"200": {}, "404": {}}},
            "put": {"operationId": "chose_modifier", "requestBody": corps, "responses": {"200": {}, "404": {}}},
            "delete": {"operationId": "chose_supprimer", "responses": {"204": {}, "404": {}}}
        }
    });
    if avec_creation {
        paths["/api/v1/choses"]["post"] = json!({"operationId": "chose_creer", "requestBody": {"content": {"application/json": {"schema": {"type": "object"}, "example": {"id": INCONNU, "nom": "x"}}}}, "responses": {"201": {}}});
    }
    json!({"paths": paths})
}

#[test] // @security — chaque route de compte à identifiant du document a son cas croisé, chaque liste le sien
fn generateur_couvre_chaque_route_a_identifiant() {
    let doc = document();
    let plan = plan_croise(&doc, de_compte).unwrap_or_else(|m| panic!("routes à identifiant sans cas croisé : {}", m.join(" ; ")));
    let attendues: Vec<String> = operations(&doc)
        .into_iter()
        .filter(|(id, _, chemin, _)| de_compte(id) && chemin.contains("{id}"))
        .map(|(id, ..)| id)
        .collect();
    assert!(!attendues.is_empty(), "aucune route à identifiant : le générateur ne prouverait rien");
    for id in &attendues {
        assert!(plan.cas.iter().any(|c| &c.operation_id == id), "{id} : aucun cas croisé produit");
    }
    // S6VA : une action sans lecture propre relit la donnée de B par sa ressource (jamais deux 404).
    let envoi = plan.cas.iter().find(|c| c.operation_id == "devis_envoyer").expect("l'envoi d'un devis a son cas croisé");
    assert_eq!((envoi.lecture.as_str(), envoi.creation.as_str()), ("/api/v1/devis/{id}", "/api/v1/devis"));
    for op in ["devis_noter_reponse", "devis_annuler"] {
        let c = plan.cas.iter().find(|c| c.operation_id == op).unwrap_or_else(|| panic!("{op} : aucun cas croisé"));
        assert_eq!(c.lecture.as_str(), "/api/v1/devis/{id}", "{op}");
    }
    for c in &plan.cas {
        assert!(!c.lecture.ends_with("/envoi") && !c.lecture.ends_with("/reponse") && !c.lecture.ends_with("/annulation"), "{} : relu par une action", c.operation_id);
    }
    assert!(plan.listes.iter().any(|(id, _)| id == "clients_lister"), "la liste des clients n'est pas contrôlée");
    assert!(plan.listes.iter().any(|(id, _)| id == "devis_lister"), "la liste des devis n'est pas contrôlée");
    assert!(plan.listes.iter().any(|(id, _)| id == "accueil_lire"), "l'accueil n'est pas contrôlé");
    assert!(plan.listes.iter().any(|(id, _)| id == "profils_lister"), "les profils ne sont pas contrôlés");
    // S4V1-E1 : le réglage (un tableau de clés, ressource unique du compte) est une liste, nommée et
    // préparée ; il n'en sort plus.
    assert!(plan.listes.iter().any(|(id, _)| id == "reglage_lire"), "le réglage n'est pas contrôlé");
    assert!(plan.a_preparer.iter().any(|(id, _)| id == "reglage_lire"), "le réglage n'est pas préparé");
    assert!(plan.a_preparer.iter().any(|(id, _)| id == "identifiants_lire"), "les identifiants ne sont pas préparés");
    for (id, _) in &plan.a_preparer {
        assert!(PREPAREES.contains(&id.as_str()), "{id} : préparé sans être nommé");
    }
}

#[test] // @negative — une liste qu'un compte vide ne lit pas (404), sans préparation : manque nommé
fn generateur_refuse_une_liste_a_preparer_inconnue() {
    let mut doc = document_d_essai(true);
    doc["paths"]["/api/v1/reglage-d-essai"] = json!({"get": {"operationId": "reglage_d_essai_lire", "responses": {
        "200": {"content": {"application/json": {"schema": {"type": "object", "properties": {"cles": {"type": "array", "items": {"type": "string"}}}}}}},
        "404": {}
    }}});
    let manques = plan_croise(&doc, |_| true).expect_err("une liste à préparer inconnue ne doit pas passer");
    assert!(manques.len() == 1 && manques[0].starts_with("reglage_d_essai_lire (GET /api/v1/reglage-d-essai) : liste qu'un compte vide ne lit pas"), "{manques:?}");
}

#[test] // @edge — un objet qui ne porte qu'un tableau de clés est une liste (règle de 1.4 rétablie)
fn generateur_tient_un_tableau_de_cles_pour_une_liste() {
    let mut doc = document_d_essai(true);
    doc["paths"]["/api/v1/cles"] = json!({"get": {"operationId": "cles_lire", "responses": {
        "200": {"content": {"application/json": {"schema": {"type": "object", "properties": {"version": {"type": "integer"}, "cles": {"type": "array", "items": {"type": "string"}}}}}}}
    }}});
    let plan = plan_croise(&doc, |_| true).unwrap();
    assert!(plan.listes.iter().any(|(id, _)| id == "cles_lire"), "{:?}", plan.listes);
    assert!(plan.a_preparer.is_empty());
}

#[test] // @edge @negative — S6VA : une action sans lecture se relit par sa ressource ; sans aucune
        // lecture, elle est un manque nommé (jamais deux 404 comparés)
fn generateur_relit_une_action_par_sa_ressource() {
    let mut doc = document_d_essai(true);
    doc["paths"]["/api/v1/choses/{id}/action"] = json!({"post": {"operationId": "chose_agir", "responses": {"200": {}, "404": {}}}});
    let plan = plan_croise(&doc, |_| true).unwrap();
    assert_eq!(plan.cas.iter().find(|c| c.operation_id == "chose_agir").unwrap().lecture, "/api/v1/choses/{id}");
    let mut sans = doc.clone();
    sans["paths"]["/api/v1/choses/{id}"].as_object_mut().unwrap().remove("get");
    let manques = plan_croise(&sans, |_| true).expect_err("une action sans aucune lecture ne doit pas passer");
    assert!(manques.iter().any(|m| m.starts_with("chose_agir (POST /api/v1/choses/{id}/action) : aucune lecture")), "{manques:?}");
}

#[test] // @negative — une route à identifiant que le générateur ne sait pas nourrir fait échouer, nommée
fn generateur_refuse_une_route_sans_creation() {
    let manques = plan_croise(&document_d_essai(false), |_| true).expect_err("une route sans création ne doit pas passer");
    assert_eq!(manques.len(), 3, "{manques:?}");
    assert!(manques.iter().any(|m| m.starts_with("chose_supprimer (DELETE /api/v1/choses/{id})")), "{manques:?}");
}

#[test] // @edge — une route nouvelle (suppression comprise) reçoit son cas sans être écrite ; publique : aucun
fn generateur_produit_pour_une_route_nouvelle() {
    let plan = plan_croise(&document_d_essai(true), |_| true).unwrap();
    let mut methodes: Vec<&str> = plan.cas.iter().map(|c| c.methode.as_str()).collect();
    methodes.sort();
    assert_eq!(methodes, ["delete", "get", "put"]);
    assert!(plan.cas.iter().all(|c| c.creation == "/api/v1/choses"));
    assert_eq!(plan.cas.iter().find(|c| c.methode == "put").unwrap().corps, Some(json!({"version": 1, "nom": "x"})));
    assert_eq!(plan.listes, vec![("choses_lister".to_string(), "/api/v1/choses".to_string())]);
    let public = plan_croise(&document_d_essai(true), |_| false).unwrap();
    // Un identifiant sous un autre nom n'échappe pas au générateur : il le refuse, nommé.
    let mut autre_nom = document_d_essai(true);
    autre_nom["paths"]["/api/v1/choses/{chose_id}"] = json!({"get": {"operationId": "chose_par_autre_nom", "responses": {"200": {}, "404": {}}}});
    let manques = plan_croise(&autre_nom, |_| true).expect_err("un paramètre {chose_id} ne doit pas passer");
    assert!(manques.len() == 1 && manques[0].starts_with("chose_par_autre_nom (GET /api/v1/choses/{chose_id}) : paramètre de chemin {chose_id}"), "{manques:?}");
    assert!(public.cas.is_empty() && public.listes.is_empty(), "une route publique n'a pas de propriétaire");
}

// --- Partie statique ---------------------------------------------------------------------------

#[test] // @happy — chaque opération a un operationId (nom de méthode des clients générés)
fn operations_ont_un_operation_id() {
    let doc = document();
    for (id, methode, chemin, _) in operations(&doc) {
        assert!(!id.is_empty(), "{methode} {chemin} sans operationId");
    }
}

#[test] // @edge — « exemple manquant » ou non conforme : chaque réponse JSON a un exemple conforme
fn reponses_json_ont_un_exemple_conforme() {
    let doc = document();
    let mut manquants = Vec::new();
    for (id, _, _, op) in operations(&doc) {
        for (statut, reponse) in op["responses"].as_object().unwrap() {
            if let Some(json) = contenu_json(reponse) {
                match json.get("example") {
                    None => manquants.push(format!("exemple manquant : {id} {statut}")),
                    Some(ex) => valider(&doc, &json["schema"], ex)
                        .unwrap_or_else(|e| panic!("exemple non conforme : {id} {statut} : {e}")),
                }
            }
        }
    }
    assert!(manquants.is_empty(), "{}", manquants.join("\n"));
}

#[test] // @edge — chaque corps de requête JSON déclare un exemple conforme à son schéma
fn corps_de_requete_ont_un_exemple_conforme() {
    let doc = document();
    for (id, _, _, op) in operations(&doc) {
        if let Some(json) = op.get("requestBody").and_then(contenu_json) {
            let ex = json.get("example").unwrap_or_else(|| panic!("exemple manquant : {id} requête"));
            valider(&doc, &json["schema"], ex).unwrap_or_else(|e| panic!("exemple de requête non conforme : {id} : {e}"));
        }
    }
}

#[test] // @edge — témoin : le validateur refuse bien un exemple non conforme à son schéma
fn validateur_refuse_un_exemple_non_conforme() {
    let doc = document();
    let schema = json!({"$ref": "#/components/schemas/EtatServiceVue"});
    assert!(valider(&doc, &schema, &json!({"statut": "ok", "base": "oui", "horodatage": "h"})).is_err());
    assert!(valider(&doc, &json!({"$ref": "#/components/schemas/Erreur"}), &json!({"message": "sans code"})).is_err());
}

#[test] // @security — aucun schéma n'expose un champ secret, par nom
fn schemas_sans_champ_secret() {
    let texte = df_http::openapi::document();
    for interdit in CHAMPS_INTERDITS {
        assert!(!texte.contains(interdit), "{interdit} présent dans le contrat");
    }
}

/// Codes de réponse déclarés par le document sans scénario, écrit ou généré.
fn sans_scenario(doc: &Value) -> Vec<String> {
    let mut manquants = Vec::new();
    for (id, _, _, op) in operations(doc) {
        let corps_json = op.get("requestBody").and_then(contenu_json).is_some();
        for statut in op["responses"].as_object().unwrap().keys() {
            let code: u16 = statut.parse().unwrap_or(0);
            let couvert = SCENARIOS.iter().any(|s| s.operation_id == id && s.statut == code)
                || (code == 400 && corps_json) // généré : champ inconnu
                || (code == 401 && de_compte(&id)); // généré : sans session
            if !couvert {
                manquants.push(format!("{id} {statut}"));
            }
        }
    }
    manquants
}

#[test] // @negative — témoin : un code déclaré sans scénario est bien relevé
fn code_declare_sans_scenario_releve() {
    let mut doc = document();
    doc["paths"]["/api/v1/sante"]["get"]["responses"]["418"] = json!({"description": "sans scénario"});
    assert_eq!(sans_scenario(&doc), vec!["sante_obtenir 418".to_string()]);
}

#[test] // @negative — chaque code de réponse déclaré a un scénario, écrit ou généré (sinon : oubli)
fn codes_declares_ont_un_scenario() {
    let doc = document();
    let ops = operations(&doc);
    let manquants = sans_scenario(&doc);
    assert!(manquants.is_empty(), "codes déclarés sans scénario : {}", manquants.join(", "));
    for s in SCENARIOS {
        assert!(ops.iter().any(|(id, ..)| id == s.operation_id), "scénario orphelin : {}", s.operation_id);
        assert!(
            ops.iter().any(|(id, _, _, op)| id == s.operation_id && op["responses"].get(s.statut.to_string()).is_some()),
            "scénario {} {} : code non déclaré dans le contrat",
            s.operation_id,
            s.statut
        );
    }
}

#[actix_web::test]
// @security — généré : pour chaque opération publique à corps JSON, un champ inconnu, y compris un
// champ « propriétaire », vaut 400 validation_champ_inconnu, avant le cas d'usage (base arrêtée : rien
// lu). Une route de compte lit la session d'abord : la même preuve y est jouée sur la base réelle,
// session ouverte (partie vivante, `jouer`).
async fn champ_inconnu_refuse_sur_chaque_corps() {
    let doc = document();
    let app = application!(etat_degrade()).await;
    let mut n = 0;
    for (id, methode, chemin, op) in operations(&doc) {
        let Some(json) = op.get("requestBody").and_then(contenu_json) else { continue };
        // Une route de compte répond 401 avant de lire le corps (test suivant) ; son corps est
        // éprouvé sur la base réelle, avec une session (partie vivante, `jouer`).
        if de_compte(&id) {
            continue;
        }
        for intrus in ["champ_inconnu_contrat", "proprietaire", "compte_id", "compte"] {
            let mut corps = json["example"].clone();
            corps[intrus] = json!("00000000-0000-4000-8000-0000000000aa");
            let req = at::TestRequest::default()
                .method(methode.to_uppercase().parse().unwrap())
                .uri(&chemin.replace("{id}", INCONNU))
                .set_json(&corps)
                .to_request();
            let rep = at::call_service(&app, req).await;
            assert_eq!(rep.status().as_u16(), 400, "{id} : champ « {intrus} » accepté");
            let erreur: Value = at::read_body_json(rep).await;
            assert_eq!(erreur["code"], "validation_champ_inconnu", "{id} ({intrus})");
        }
        n += 1;
    }
    assert!(n > 0, "aucune opération à corps JSON : le test ne prouverait rien");
}

#[actix_web::test]
// @security — généré : chaque route de portée « Compte », sans session, ou avec un cookie inconnu, et
// quel que soit le corps envoyé, vaut 401 non_authentifie, avant toute lecture du corps.
async fn sans_session_401_sur_chaque_route_de_compte() {
    let doc = document();
    let app = application!(etat_degrade()).await;
    let mut n = 0;
    for (id, methode, chemin, _) in operations(&doc) {
        if !de_compte(&id) {
            continue;
        }
        for cookie in [None, Some("pas-un-secret")] {
            let mut req = at::TestRequest::default()
                .method(methode.to_uppercase().parse().unwrap())
                .uri(&chemin.replace("{id}", INCONNU))
                .insert_header(("content-type", "application/json"))
                .set_payload(r#"{"compte_id": "00000000-0000-4000-8000-0000000000aa", "corps": "quelconque"}"#);
            if let Some(c) = cookie {
                req = req.cookie(actix_web::cookie::Cookie::new("df_session", c));
            }
            let rep = at::call_service(&app, req.to_request()).await;
            assert_eq!(rep.status().as_u16(), 401, "{id} ({cookie:?})");
            let erreur: Value = at::read_body_json(rep).await;
            assert_eq!(erreur["code"], "non_authentifie", "{id}");
        }
        n += 1;
    }
    assert!(n > 0, "aucune route de compte : le test ne prouverait rien");
}

#[actix_web::test] // @happy — les scénarios joués sans base produisent le code déclaré, corps conforme
async fn scenarios_sans_base() {
    jouer(&[AppKind::Degradee]).await;
}

// --- Partie vivante (base réelle) ---------------------------------------------------------------

#[actix_web::test]
#[ignore = "base réelle : jouée par le gate contrat (harness/run-contract.sh)"]
// @happy — chaque scénario produit le code déclaré et un corps conforme au schéma
async fn scenarios_exerces_et_conformes() {
    jouer(&[AppKind::Normale, AppKind::Degradee]).await;
}

/// Un compte actif neuf (adresse unique) : son identifiant, et le secret de sa session ouverte par
/// l'API (macro : le type du service de test d'actix n'est pas nommable ici).
macro_rules! compte_et_session {
    ($app:expr, $pool:expr, $hacheur:expr) => {{
        use domaine::identite::Hacheur;
        let adresse = format!("contrat-{}@exemple.invalid", uuid::Uuid::new_v4());
        let compte = adaptateurs::compte::DepotComptesSqlx::new($pool.clone())
            .creer_actif_pour_essai(&domaine::identite::Adresse::new(&adresse).unwrap(), &$hacheur.hacher(MDP).await.unwrap(), adaptateurs::temps::maintenant())
            .await
            .unwrap();
        let rep = at::call_service($app, at::TestRequest::post().uri("/api/v1/session").set_json(json!({"adresse": adresse, "mot_de_passe": MDP})).to_request()).await;
        let session = rep.response().cookies().find(|c| c.name() == "df_session").expect("cookie de session").value().to_string();
        (compte, session)
    }};
}

/// Story 5.5 — contrôle des routes du lien, sur la base réelle (macro : le type du service de test
/// n'est pas nommable). Un devis neuf du compte de l'envoi, son lien tiré deux fois : le dernier
/// ouvre le devis, sans aucun identifiant, hors cache, sans indexation ; l'ancien, un jeton inconnu,
/// de forme étrangère ou vide répondent **octet pour octet** la même chose (404), freinés ; ouvrir le
/// lien ne change rien au devis ; un autre compte ne tire pas son lien.
macro_rules! controle_public {
    ($app:expr, $jeu:expr) => {{
        let (app, j) = ($app, &$jeu);
        let x = uuid::Uuid::new_v4().to_string();
        for (uri, corps, attendu) in [("/api/v1/devis".to_string(), devis_envoyable(&x, &j.client_envoi), 201), (format!("/api/v1/devis/{x}/envoi"), json!({"version": 1}), 200)] {
            assert_eq!(at::call_service(app, porte(&j.session_envoi, at::TestRequest::post().uri(&uri), true).set_json(&corps).to_request()).await.status().as_u16(), attendu, "contrôle public : {uri}");
        }
        let tirer = || porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{x}/lien")), true).to_request();
        let jeton = |v: Value| v["lien"].as_str().unwrap().split('#').nth(1).unwrap().to_string();
        let ancien = jeton(at::read_body_json(at::call_service(app, tirer()).await).await);
        let nouveau = jeton(at::read_body_json(at::call_service(app, tirer()).await).await);
        assert_ne!(ancien, nouveau, "lien_consulter : un nouveau lien à chaque demande");
        let rep = at::call_service(app, porte(&j.session_autre, at::TestRequest::post().uri(&format!("/api/v1/devis/{x}/lien")), true).to_request()).await;
        assert_eq!(rep.status().as_u16(), 404, "un autre compte tire le lien du devis");
        let lire = || porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/devis/{x}")), false).to_request();
        let avant = at::read_body(at::call_service(app, lire()).await).await;
        let ouvrir = |t: &str| at::TestRequest::post().uri("/api/v1/public/devis/consulter").set_json(json!({"jeton": t})).to_request();
        let rep = at::call_service(app, ouvrir(&nouveau)).await;
        assert_eq!(rep.status().as_u16(), 200, "lien_consulter : le dernier lien");
        assert_eq!(rep.headers().get("cache-control").map(|v| v.to_str().unwrap()), Some("no-store"));
        assert_eq!(rep.headers().get("x-robots-tag").map(|v| v.to_str().unwrap()), Some("noindex"));
        let texte = String::from_utf8(at::read_body(rep).await.to_vec()).unwrap();
        assert!(!porte_un_identifiant(&texte), "lien_consulter : la réponse porte un identifiant : {texte}");
        for interdit in [x.as_str(), j.client_envoi.as_str(), nouveau.as_str()] {
            assert!(!texte.contains(interdit), "lien_consulter : {interdit} rendu");
        }
        let v: Value = serde_json::from_str(&texte).unwrap();
        assert!(v["etat"] == "envoye" && v["peut_repondre"] == true && v["contenu"]["lignes"][0]["designation"] == "Pose", "{v}");
        let mut corps_404 = Vec::new();
        for t in [ancien.as_str(), &"0".repeat(64), "pas-un-jeton", ""] {
            let debut = std::time::Instant::now();
            let rep = at::call_service(app, ouvrir(t)).await;
            assert!(debut.elapsed() >= std::time::Duration::from_millis(df_http::lien::FREIN_MS), "lien_consulter : « {t} » non freiné");
            assert_eq!(rep.status().as_u16(), 404, "lien_consulter : « {t} »");
            corps_404.push(at::read_body(rep).await);
        }
        assert!(corps_404.windows(2).all(|w| w[0] == w[1]), "lien_consulter : les refus diffèrent");
        assert_eq!(avant, at::read_body(at::call_service(app, lire()).await).await, "ouvrir le lien a changé le devis");
        // Story 5.6 — un lien inconnu, remplacé, de forme étrangère ou vide : demander un code ou
        // répondre reçoit la même réponse (octet pour octet) que l'ouvrir, freinée.
        let demander = |t: &str| at::TestRequest::post().uri("/api/v1/public/devis/code").set_json(json!({"jeton": t})).to_request();
        let repondre = |t: &str, c: &str, r: &str| at::TestRequest::post().uri("/api/v1/public/devis/reponse").set_json(json!({"jeton": t, "code": c, "reponse": r})).to_request();
        for t in [ancien.as_str(), &"0".repeat(64), "pas-un-jeton", ""] {
            for req in [demander(t), repondre(t, "123456", "accepte")] {
                let debut = std::time::Instant::now();
                let rep = at::call_service(app, req).await;
                assert!(debut.elapsed() >= std::time::Duration::from_millis(df_http::lien::FREIN_MS), "5.6 : « {t} » non freiné");
                assert_eq!(rep.status().as_u16(), 404, "5.6 : « {t} »");
                assert_eq!(at::read_body(rep).await, corps_404[0], "5.6 : un refus diffère de celui de l'ouverture");
            }
        }
        // Le client de ce devis n'a pas d'adresse électronique : aucun code, refus nommé, rien de changé.
        let rep = at::call_service(app, demander(&nouveau)).await;
        assert_eq!(rep.status().as_u16(), 409, "5.6 : sans adresse");
        let e: Value = at::read_body_json(rep).await;
        assert_eq!(e["message"], domaine::lien::REFUS_SANS_ADRESSE);
        assert_eq!(avant, at::read_body(at::call_service(app, lire()).await).await, "demander un code a changé le devis");
        // Deux devis dont le client a une adresse : Y et Z, chacun son lien et son code.
        let pool = adaptateurs::connect_pool().await.unwrap();
        let mut liens = Vec::new();
        for _ in 0..2 {
            let d = uuid::Uuid::new_v4().to_string();
            for (uri, corps, attendu) in [("/api/v1/devis".to_string(), devis_envoyable(&d, &j.client_adresse), 201), (format!("/api/v1/devis/{d}/envoi"), json!({"version": 1}), 200)] {
                assert_eq!(at::call_service(app, porte(&j.session_envoi, at::TestRequest::post().uri(&uri), true).set_json(&corps).to_request()).await.status().as_u16(), attendu, "5.6 : {uri}");
            }
            let t = jeton(at::read_body_json(at::call_service(app, porte(&j.session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{d}/lien")), true).to_request()).await).await);
            let avant = codes_du_compte(&pool, &j.compte_envoi).await;
            let rep = at::call_service(app, demander(&t)).await;
            assert_eq!(rep.status().as_u16(), 202, "5.6 : code demandé");
            assert_eq!(rep.headers().get("cache-control").map(|v| v.to_str().unwrap()), Some("no-store"));
            let code = nouveau_code(&pool, &j.compte_envoi, &avant).await;
            liens.push((d, t, code));
        }
        let ((y, ty, cy), (z, tz, cz)) = (liens[0].clone(), liens[1].clone());
        // Le code de Y ne vaut pas pour le lien de Z (compté comme un essai faux).
        if cy != cz {
            assert_eq!(at::call_service(app, repondre(&tz, &cy, "accepte")).await.status().as_u16(), 422, "5.6 : le code d'un autre lien");
        }
        // Z : essais faux jusqu'au bout ; puis même le bon code est refusé, rien n'est écrit.
        let lire_d = |d: &str| porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/devis/{d}")), false).to_request();
        let z_avant = at::read_body(at::call_service(app, lire_d(&z)).await).await;
        let faux = code_faux(&[cy.clone(), cz.clone()]);
        for _ in 0..domaine::lien::CODE_ESSAIS_MAX {
            let _ = at::call_service(app, repondre(&tz, &faux, "accepte")).await;
        }
        assert_eq!(at::call_service(app, repondre(&tz, &cz, "accepte")).await.status().as_u16(), 429, "5.6 : essais épuisés, même le bon code");
        assert_eq!(z_avant, at::read_body(at::call_service(app, lire_d(&z)).await).await, "5.6 : essais refusés, devis changé");
        // Y : quatre essais faux et un code mal formé (non compté), puis le bon code : la réponse passe.
        for _ in 0..(domaine::lien::CODE_ESSAIS_MAX - 1) {
            assert_eq!(at::call_service(app, repondre(&ty, &faux, "accepte")).await.status().as_u16(), 422);
        }
        let rep = at::call_service(app, repondre(&ty, "12a", "accepte")).await;
        assert_eq!(rep.status().as_u16(), 422, "5.6 : code mal formé");
        let rep = at::call_service(app, repondre(&ty, &cy, "accepte")).await;
        assert_eq!(rep.status().as_u16(), 200, "5.6 : le bon code après un code mal formé (non compté)");
        assert_eq!(rep.headers().get("cache-control").map(|v| v.to_str().unwrap()), Some("no-store"));
        let texte = String::from_utf8(at::read_body(rep).await.to_vec()).unwrap();
        assert!(!porte_un_identifiant(&texte) && !texte.contains(&y), "5.6 : la réponse porte un identifiant : {texte}");
        let v: Value = serde_json::from_str(&texte).unwrap();
        assert!(v["etat"] == "accepte" && v["peut_repondre"] == false, "{v}");
        // Le professionnel lit la réponse « par le lien » ; une seconde réponse ne change rien.
        let pro: Value = at::read_body_json(at::call_service(app, lire_d(&y)).await).await;
        assert!(pro["etat"] == "accepte" && pro["envoi"]["reponse"]["par_le_lien"] == true, "{pro}");
        let y_apres = at::read_body(at::call_service(app, lire_d(&y)).await).await;
        assert_eq!(at::call_service(app, repondre(&ty, &cy, "refuse")).await.status().as_u16(), 409, "5.6 : seconde réponse");
        assert_eq!(y_apres, at::read_body(at::call_service(app, lire_d(&y)).await).await, "5.6 : la seconde réponse a changé le devis");
        // Story 5.7 — le lien de consultation d'une facture émise : tiré deux fois, le dernier ouvre
        // le document (aucun identifiant, hors cache, sans indexation) et rend son fichier, celui de
        // la version à remettre au bit près ; l'ancien, un inconnu, une forme étrangère, un jeton
        // d'acceptation de devis répondent octet pour octet comme les refus de 5.5, freinés, à
        // l'ouverture comme au fichier ; ouvrir et télécharger ne changent rien à la facture ; un
        // autre compte ne tire ni ne retire ce lien ; retiré, il ne mène plus à rien.
        let f = uuid::Uuid::new_v4().to_string();
        let f = f.as_str();
        let mut corps_f = devis_envoyable(f, &j.client_adresse);
        let o = corps_f.as_object_mut().unwrap();
        o.remove("validite");
        o.insert("echeance".into(), json!("2099-12-31"));
        for (uri, corps, attendu) in [("/api/v1/factures".to_string(), corps_f, 201), (format!("/api/v1/factures/{f}/avertissement"), json!({}), 200), (format!("/api/v1/factures/{f}/emission"), json!({"version": 1}), 200)] {
            let r = porte(&j.session_envoi, at::TestRequest::post().uri(&uri), true).set_json(corps);
            assert_eq!(at::call_service(app, r.to_request()).await.status().as_u16(), attendu, "5.7 : facture du contrôle : {uri}");
        }
        let tirer_doc = |session: &str| porte(session, at::TestRequest::post().uri(&format!("/api/v1/factures/{f}/lien")), true).set_json(json!({})).to_request();
        let jeton_doc = |v: Value| v["lien"].as_str().unwrap().split("#document-").nth(1).unwrap().to_string();
        let rep = at::call_service(app, tirer_doc(&j.session_envoi)).await;
        assert_eq!(rep.headers().get("cache-control").map(|v| v.to_str().unwrap()), Some("no-store"), "5.7 : le lien remis ne se garde pas en cache");
        let ancien_doc = jeton_doc(at::read_body_json(rep).await);
        let v: Value = at::read_body_json(at::call_service(app, tirer_doc(&j.session_envoi)).await).await;
        assert!(v["valable_jusqu_au"].as_str().is_some_and(|d| d.len() == 10), "5.7 : {v}");
        let nouveau_doc = jeton_doc(v);
        assert_ne!(ancien_doc, nouveau_doc, "5.7 : un nouveau lien à chaque demande");
        assert_eq!(at::call_service(app, tirer_doc(&j.session_autre)).await.status().as_u16(), 404, "5.7 : un autre compte tire le lien de la facture");
        let retirer_doc = |session: &str| porte(session, at::TestRequest::delete().uri(&format!("/api/v1/factures/{f}/lien")), true).to_request();
        assert_eq!(at::call_service(app, retirer_doc(&j.session_autre)).await.status().as_u16(), 404, "5.7 : un autre compte retire le lien de la facture");
        let lire_f = || porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{f}")), false).to_request();
        let facture_avant = at::read_body(at::call_service(app, lire_f()).await).await;
        let ouvrir_doc = |t: &str| at::TestRequest::post().uri("/api/v1/public/document/consulter").set_json(json!({"jeton": t})).to_request();
        let fichier_doc = |t: &str| at::TestRequest::post().uri("/api/v1/public/document/fichier").set_json(json!({"jeton": t})).to_request();
        let rep = at::call_service(app, ouvrir_doc(&nouveau_doc)).await;
        assert_eq!(rep.status().as_u16(), 200, "lien_document_consulter : le dernier lien");
        assert_eq!(rep.headers().get("cache-control").map(|v| v.to_str().unwrap()), Some("no-store"));
        assert_eq!(rep.headers().get("x-robots-tag").map(|v| v.to_str().unwrap()), Some("noindex"));
        let texte = String::from_utf8(at::read_body(rep).await.to_vec()).unwrap();
        assert!(!porte_un_identifiant(&texte), "lien_document_consulter : la réponse porte un identifiant : {texte}");
        for interdit in [f, j.client_adresse.as_str(), j.compte_envoi.as_str(), nouveau_doc.as_str()] {
            assert!(!texte.contains(interdit), "lien_document_consulter : {interdit} rendu");
        }
        let v: Value = serde_json::from_str(&texte).unwrap();
        assert!(v["type_document"] == "facture" && v["lignes"][0]["designation"] == "Pose" && v["avoirs"] == 0 && v["reference"].is_string(), "{v}");
        let rep = at::call_service(app, fichier_doc(&nouveau_doc)).await;
        assert_eq!(rep.status().as_u16(), 200, "lien_document_fichier : le dernier lien");
        assert_eq!(rep.headers().get("content-type").map(|v| v.to_str().unwrap()), Some("application/pdf"));
        assert_eq!(rep.headers().get("cache-control").map(|v| v.to_str().unwrap()), Some("no-store"));
        assert_eq!(rep.headers().get("x-robots-tag").map(|v| v.to_str().unwrap()), Some("noindex"));
        assert!(rep.headers().get("content-disposition").is_some_and(|v| v.to_str().unwrap().starts_with("attachment; filename=\"facture-")), "lien_document_fichier : pièce à enregistrer");
        let par_lien = at::read_body(rep).await;
        let du_compte = at::read_body(at::call_service(app, porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{f}/fichier")), false).to_request()).await).await;
        assert!(par_lien.starts_with(b"%PDF-") && par_lien == du_compte, "lien_document_fichier : le fichier du lien n'est pas celui de la version à remettre");
        for t in [ancien_doc.as_str(), &"0".repeat(64), "pas-un-jeton", "", nouveau.as_str()] {
            for (nom, req) in [("consulter", ouvrir_doc(t)), ("fichier", fichier_doc(t))] {
                let debut = std::time::Instant::now();
                let rep = at::call_service(app, req).await;
                assert!(debut.elapsed() >= std::time::Duration::from_millis(df_http::lien::FREIN_MS), "5.7 {nom} : « {t} » non freiné");
                assert_eq!(rep.status().as_u16(), 404, "5.7 {nom} : « {t} »");
                assert_eq!(rep.headers().get("cache-control").map(|v| v.to_str().unwrap()), Some("no-store"), "5.7 {nom}");
                assert_eq!(at::read_body(rep).await, corps_404[0], "5.7 {nom} : un refus diffère de celui du lien d'un devis");
            }
        }
        // Le jeton d'un document n'ouvre rien par les routes du lien d'un devis.
        let rep = at::call_service(app, ouvrir(&nouveau_doc)).await;
        assert_eq!(rep.status().as_u16(), 404, "5.7 : un jeton de consultation ouvre la route du devis");
        assert_eq!(facture_avant, at::read_body(at::call_service(app, lire_f()).await).await, "5.7 : ouvrir le lien ou en obtenir le fichier a changé la facture");
        let liens_f: Value = at::read_body_json(at::call_service(app, porte(&j.session_envoi, at::TestRequest::get().uri(&format!("/api/v1/factures/{f}/liens")), false).to_request()).await).await;
        assert!(liens_f["liens"].as_array().is_some_and(|l| l.len() == 1 && l[0]["avoir"].is_null() && l[0]["perime"] == false), "5.7 : {liens_f}");
        assert!(!liens_f.to_string().contains(&nouveau_doc), "5.7 : la liste des liens rend le jeton");
        assert_eq!(at::call_service(app, retirer_doc(&j.session_envoi)).await.status().as_u16(), 204, "5.7 : retrait");
        for req in [ouvrir_doc(&nouveau_doc), fichier_doc(&nouveau_doc)] {
            let rep = at::call_service(app, req).await;
            assert_eq!(rep.status().as_u16(), 404, "5.7 : lien retiré");
            assert_eq!(at::read_body(rep).await, corps_404[0], "5.7 : le refus d'un lien retiré diffère");
        }
        println!("  routes publiques contrôlées : {}", PUBLIQUES_CONTROLEES.join(", "));
    }};
}

async fn jouer(applications: &[AppKind]) {
    let doc = document();
    let normale = if applications.contains(&AppKind::Normale) {
        let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
        adaptateurs::migrations::up(&pool).await.expect("migrations");
        Some(application!(AppState { adresse_publique: Some(BASE.into()), ..AppState::new(pool) }).await)
    } else {
        None
    };
    let degradee = application!(etat_degrade()).await;
    // Story 5.1 : la même base, une borne de fichier de 1 Kio (aucun devis rendu n'y tient).
    let bornee = if normale.is_some() {
        let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
        Some(at::init_service(App::new().app_data(web::Data::new(AppState::new(pool))).app_data(web::Data::new(df_http::fichier::BorneFichier(1024))).configure(socle).configure(configure)).await)
    } else {
        None
    };
    let jeu = match &normale {
        Some(app) => {
            // Un compte actif d'essai (aucune route ne crée de compte avant la story 1.1), sa session
            // ouverte par l'API, un lien de nouveau mot de passe.
            let pool = adaptateurs::connect_pool().await.unwrap();
            let hacheur = adaptateurs::crypto::HacheurArgon2::new();
            use domaine::identite::{Hacheur, LiensUniques};
            let adresse = format!("contrat-{}@exemple.invalid", uuid::Uuid::new_v4());
            let compte = adaptateurs::compte::DepotComptesSqlx::new(pool.clone())
                .creer_actif_pour_essai(&domaine::identite::Adresse::new(&adresse).unwrap(), &hacheur.hacher(MDP).await.unwrap(), adaptateurs::temps::maintenant())
                .await
                .unwrap();
            let lien = adaptateurs::jetons::LiensSqlx::new(pool.clone())
                .creer(&compte, domaine::identite::UsageLien::NouveauMotDePasse, adaptateurs::temps::maintenant(), adaptateurs::temps::maintenant() + 3600)
                .await
                .unwrap();
            let rep = at::call_service(app, at::TestRequest::post().uri("/api/v1/session").set_json(json!({"adresse": adresse, "mot_de_passe": MDP})).to_request()).await;
            let session = rep.response().cookies().find(|c| c.name() == "df_session").expect("cookie de session").value().to_string();
            // Une inscription demandée par l'API ; son lien est lu dans la file, dans la transaction du
            // compte en attente (aucune route ne rend le corps d'un courriel).
            let inscrit = format!("contrat-{}@exemple.invalid", uuid::Uuid::new_v4());
            let rep = at::call_service(app, at::TestRequest::post().uri("/api/v1/inscription").set_json(json!({"adresse": inscrit})).to_request()).await;
            assert_eq!(rep.status().as_u16(), 202, "inscription du jeu");
            let attente: String = sqlx::query_scalar("SELECT id::text FROM compte WHERE adresse = $1").bind(&inscrit).fetch_one(&pool).await.unwrap();
            let mut tx = adaptateurs::proprietaire::transaction_proprietaire(&pool, &attente).await.unwrap();
            let corps: String = sqlx::query_scalar("SELECT corps FROM courriel_sortant WHERE compte_id = $1::uuid").bind(&attente).fetch_one(&mut *tx).await.unwrap();
            let confirmation = corps.split('#').nth(1).unwrap()[..64].to_string();
            // Story 1.3 : des comptes à part, chacun avec sa session ouverte par l'API ; l'un verrouillé.
            let (_, session_mdp) = compte_et_session!(app, pool, hacheur);
            let (_, session_fermeture) = compte_et_session!(app, pool, hacheur);
            let (verrou, session_verrou) = compte_et_session!(app, pool, hacheur);
            let (_, session_corps) = compte_et_session!(app, pool, hacheur);
            // Stories 3.1 à 3.3 : le compte des clients, une fiche posée par l'API ; un autre compte.
            let (_, session_clients) = compte_et_session!(app, pool, hacheur);
            let (_, session_autre) = compte_et_session!(app, pool, hacheur);
            let client = uuid::Uuid::new_v4().to_string();
            let rep = at::call_service(app, porte(&session_clients, at::TestRequest::post().uri("/api/v1/clients"), true).set_json(json!({"id": client, "nom": "Client du jeu", "type": "entreprise"})).to_request()).await;
            assert_eq!(rep.status().as_u16(), 201, "fiche du jeu");
            // Story 4.1 : un brouillon du jeu, rattaché à cette fiche.
            let devis = uuid::Uuid::new_v4().to_string();
            let rep = at::call_service(app, porte(&session_clients, at::TestRequest::post().uri("/api/v1/devis"), true).set_json(json!({"id": devis, "client_id": client, "lignes": [{"designation": "Ligne du jeu", "quantite": "1"}]})).to_request()).await;
            assert_eq!(rep.status().as_u16(), 201, "brouillon du jeu");
            let devis_a_supprimer = uuid::Uuid::new_v4().to_string();
            let rep = at::call_service(app, porte(&session_clients, at::TestRequest::post().uri("/api/v1/devis"), true).set_json(json!({"id": devis_a_supprimer})).to_request()).await;
            assert_eq!(rep.status().as_u16(), 201, "brouillon du jeu à supprimer");
            // Story 2.2 : un compte dont l'entreprise est décrite.
            let (_, session_reglage) = compte_et_session!(app, pool, hacheur);
            let rep = at::call_service(app, porte(&session_reglage, at::TestRequest::put().uri("/api/v1/entreprise"), true).set_json(json!({"nom": "Atelier du réglage"})).to_request()).await;
            assert_eq!(rep.status().as_u16(), 200, "entreprise du jeu");
            // Story S4 : le compte du logo.
            let (_, session_logo) = compte_et_session!(app, pool, hacheur);
            // Story 4.7 : le compte de l'envoi, posé par l'API ; un devis envoyé par le jeu.
            let (compte_envoi, session_envoi) = compte_et_session!(app, pool, hacheur);
            let client_envoi = uuid::Uuid::new_v4().to_string();
            let (devis_a_envoyer, devis_envoye, devis_incomplet) = (uuid::Uuid::new_v4().to_string(), uuid::Uuid::new_v4().to_string(), uuid::Uuid::new_v4().to_string());
            let devis_lien = uuid::Uuid::new_v4().to_string();
            for (methode, uri, corps, attendu) in [
                ("PUT", "/api/v1/entreprise".to_string(), json!({"nom": "Atelier de l'envoi"}), 200),
                ("PUT", "/api/v1/entreprise/pays-et-regime".to_string(), reglage_envoyable(1), 200),
                ("POST", "/api/v1/clients".to_string(), json!({"id": client_envoi, "nom": "Client de l'envoi", "type": "entreprise"}), 201),
                ("POST", "/api/v1/devis".to_string(), devis_envoyable(&devis_a_envoyer, &client_envoi), 201),
                ("POST", "/api/v1/devis".to_string(), devis_envoyable(&devis_envoye, &client_envoi), 201),
                ("POST", "/api/v1/devis".to_string(), json!({"id": devis_incomplet, "client_id": client_envoi}), 201),
                ("POST", format!("/api/v1/devis/{devis_envoye}/envoi"), json!({"version": 1}), 200),
                ("POST", "/api/v1/devis".to_string(), devis_envoyable(&devis_lien, &client_envoi), 201),
                ("POST", format!("/api/v1/devis/{devis_lien}/envoi"), json!({"version": 1}), 200),
            ] {
                let r = porte(&session_envoi, at::TestRequest::default().method(methode.parse().unwrap()).uri(&uri), true).set_json(&corps).to_request();
                let rep = at::call_service(app, r).await;
                assert_eq!(rep.status().as_u16(), attendu, "jeu de l'envoi : {methode} {uri}");
            }
            // Story 3.7 : le compte du retrait, posé par l'API.
            let (_, session_retrait) = compte_et_session!(app, pool, hacheur);
            let (client_cite, client_libre, devis_sans_client) = (uuid::Uuid::new_v4().to_string(), uuid::Uuid::new_v4().to_string(), uuid::Uuid::new_v4().to_string());
            for (uri, corps) in [
                ("/api/v1/clients", json!({"id": client_cite, "nom": "Client cité", "type": "entreprise"})),
                ("/api/v1/clients", json!({"id": client_libre, "nom": "Client libre", "type": "particulier"})),
                ("/api/v1/devis", json!({"id": uuid::Uuid::new_v4().to_string(), "client_id": client_cite})),
                ("/api/v1/devis", json!({"id": devis_sans_client})),
            ] {
                let rep = at::call_service(app, porte(&session_retrait, at::TestRequest::post().uri(uri), true).set_json(&corps).to_request()).await;
                assert_eq!(rep.status().as_u16(), 201, "jeu du retrait : {uri}");
            }
            // Story 5.5 : le lien du devis, tiré par l'API ; son jeton suit le `#`.
            let rep = at::call_service(app, porte(&session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{devis_lien}/lien")), true).to_request()).await;
            assert_eq!(rep.status().as_u16(), 200, "lien du jeu");
            let corps: Value = at::read_body_json(rep).await;
            let lien_client = corps["lien"].as_str().unwrap().split('#').nth(1).unwrap().to_string();
            // Story 5.6 : un client avec adresse ; quatre devis envoyés, leurs liens tirés par l'API.
            let client_adresse = uuid::Uuid::new_v4().to_string();
            let rep = at::call_service(app, porte(&session_envoi, at::TestRequest::post().uri("/api/v1/clients"), true).set_json(json!({"id": client_adresse, "nom": "Client du code", "type": "entreprise", "adresse_electronique": "client-du-code@exemple.invalid"})).to_request()).await;
            assert_eq!(rep.status().as_u16(), 201, "client du code");
            let mut jetons = Vec::new();
            for _ in 0..4 {
                let d = uuid::Uuid::new_v4().to_string();
                for (uri, corps, attendu) in [("/api/v1/devis".to_string(), devis_envoyable(&d, &client_adresse), 201), (format!("/api/v1/devis/{d}/envoi"), json!({"version": 1}), 200), (format!("/api/v1/devis/{d}/lien"), json!(null), 200)] {
                    let mut r = porte(&session_envoi, at::TestRequest::post().uri(&uri), true);
                    if !corps.is_null() {
                        r = r.set_json(&corps);
                    }
                    let rep = at::call_service(app, r.to_request()).await;
                    assert_eq!(rep.status().as_u16(), attendu, "jeu du code : {uri}");
                    if attendu == 200 && uri.ends_with("/lien") {
                        let v: Value = at::read_body_json(rep).await;
                        jetons.push(v["lien"].as_str().unwrap().split('#').nth(1).unwrap().to_string());
                    }
                }
            }
            let (jeton_reponse, jeton_code, jeton_demandes, jeton_essais) = (jetons[0].clone(), jetons[1].clone(), jetons[2].clone(), jetons[3].clone());
            let demander = |t: &str| at::TestRequest::post().uri("/api/v1/public/devis/code").set_json(json!({"jeton": t})).to_request();
            let avant = codes_du_compte(&pool, &compte_envoi).await;
            assert_eq!(at::call_service(app, demander(&jeton_reponse)).await.status().as_u16(), 202, "code du jeu");
            let code_reponse = nouveau_code(&pool, &compte_envoi, &avant).await;
            for _ in 0..domaine::lien::CODE_DEMANDES_MAX {
                assert_eq!(at::call_service(app, demander(&jeton_demandes)).await.status().as_u16(), 202, "demandes du jeu");
            }
            assert_eq!(at::call_service(app, demander(&jeton_essais)).await.status().as_u16(), 202, "code à épuiser");
            let faux = code_faux(&codes_du_compte(&pool, &compte_envoi).await);
            for _ in 0..domaine::lien::CODE_ESSAIS_MAX {
                let r = at::TestRequest::post().uri("/api/v1/public/devis/reponse").set_json(json!({"jeton": jeton_essais, "code": faux, "reponse": "accepte"})).to_request();
                let statut = at::call_service(app, r).await.status().as_u16();
                assert!(statut == 422 || statut == 429, "essai faux du jeu : {statut}");
            }
            // Story 5.4 : deux devis envoyés au client qui a une adresse ; le second épuise ses envois.
            let (devis_remise, devis_remise_freine) = (uuid::Uuid::new_v4().to_string(), uuid::Uuid::new_v4().to_string());
            for d in [&devis_remise, &devis_remise_freine] {
                for (uri, corps, attendu) in [("/api/v1/devis".to_string(), Some(devis_envoyable(d, &client_adresse)), 201), (format!("/api/v1/devis/{d}/envoi"), Some(json!({"version": 1})), 200)] {
                    let r = porte(&session_envoi, at::TestRequest::post().uri(&uri), true).set_json(corps.unwrap());
                    assert_eq!(at::call_service(app, r.to_request()).await.status().as_u16(), attendu, "jeu de la remise : {uri}");
                }
            }
            for _ in 0..domaine::remise::REMISES_PAR_HEURE {
                let r = porte(&session_envoi, at::TestRequest::post().uri(&format!("/api/v1/devis/{devis_remise_freine}/remise")), true).to_request();
                assert_eq!(at::call_service(app, r).await.status().as_u16(), 202, "envois du jeu");
            }
            // Story 6.11 : deux factures émises au client qui a une adresse (créées, l'avertissement
            // montré, émises) ; la seconde épuise ses envois de l'heure.
            let (facture_remise, facture_remise_freine) = (uuid::Uuid::new_v4().to_string(), uuid::Uuid::new_v4().to_string());
            for f in [&facture_remise, &facture_remise_freine] {
                let mut corps = devis_envoyable(f, &client_adresse);
                let o = corps.as_object_mut().unwrap();
                o.remove("validite");
                o.insert("echeance".into(), json!("2099-12-31"));
                for (uri, corps, attendu) in [("/api/v1/factures".to_string(), corps, 201), (format!("/api/v1/factures/{f}/avertissement"), json!({}), 200), (format!("/api/v1/factures/{f}/emission"), json!({"version": 1}), 200)] {
                    let r = porte(&session_envoi, at::TestRequest::post().uri(&uri), true).set_json(corps);
                    assert_eq!(at::call_service(app, r.to_request()).await.status().as_u16(), attendu, "jeu de la remise d'une facture : {uri}");
                }
            }
            for _ in 0..domaine::remise::REMISES_PAR_HEURE {
                let r = porte(&session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{facture_remise_freine}/remise")), true).to_request();
                assert_eq!(at::call_service(app, r).await.status().as_u16(), 202, "envois du jeu (facture)");
            }
            // Story 5.7 : le lien de consultation de chacune, tiré par l'API ; les fichiers de la seconde
            // sont épuisés (le compteur de la fenêtre posé à sa borne, en base : table globale).
            let mut jetons_document = Vec::new();
            for f in [&facture_remise, &facture_remise_freine] {
                let rep = at::call_service(app, porte(&session_envoi, at::TestRequest::post().uri(&format!("/api/v1/factures/{f}/lien")), true).set_json(json!({})).to_request()).await;
                assert_eq!(rep.status().as_u16(), 200, "lien de consultation du jeu");
                let v: Value = at::read_body_json(rep).await;
                jetons_document.push(v["lien"].as_str().unwrap().split("#document-").nth(1).unwrap().to_string());
            }
            let (jeton_document, jeton_document_epuise) = (jetons_document[0].clone(), jetons_document[1].clone());
            let n = sqlx::query("UPDATE lien_document SET fichiers_compte = $1, fichiers_depuis = CURRENT_TIMESTAMP WHERE empreinte = $2 AND usage = 'consultation'")
                .bind(i32::try_from(domaine::consultation::FICHIERS_PAR_FENETRE_DEFAUT).unwrap())
                .bind(adaptateurs::jetons::empreinte(&jeton_document_epuise))
                .execute(&pool)
                .await
                .unwrap()
                .rows_affected();
            assert_eq!(n, 1, "compteur du lien épuisé");
            Jeu { adresse, session, lien, confirmation, session_mdp, session_fermeture, session_verrou, verrou, session_corps, session_clients, session_autre, client, devis, devis_a_supprimer, session_reglage, session_logo, session_envoi, devis_a_envoyer, devis_envoye, devis_incomplet, session_retrait, client_cite, client_libre, devis_sans_client, client_envoi, devis_lien, lien_client,
                compte_envoi, client_adresse, jeton_reponse, code_reponse, jeton_code, jeton_demandes, jeton_essais, devis_remise, devis_remise_freine, facture_remise, facture_remise_freine, jeton_document, jeton_document_epuise }
        }
        None => Jeu {
            adresse: String::new(),
            session: String::new(),
            lien: String::new(),
            confirmation: String::new(),
            session_mdp: String::new(),
            session_fermeture: String::new(),
            session_verrou: String::new(),
            verrou: String::new(),
            session_corps: String::new(),
            session_clients: String::new(),
            session_autre: String::new(),
            client: INCONNU.into(),
            devis: INCONNU.into(),
            devis_a_supprimer: INCONNU.into(),
            session_reglage: String::new(),
            session_logo: String::new(),
            session_envoi: String::new(),
            devis_a_envoyer: INCONNU.into(),
            devis_envoye: INCONNU.into(),
            devis_incomplet: INCONNU.into(),
            session_retrait: String::new(),
            client_cite: INCONNU.into(),
            client_libre: INCONNU.into(),
            devis_sans_client: INCONNU.into(),
            client_envoi: INCONNU.into(),
            devis_lien: INCONNU.into(),
            lien_client: "0".repeat(64),
            compte_envoi: String::new(),
            client_adresse: INCONNU.into(),
            jeton_reponse: "0".repeat(64),
            code_reponse: "000000".into(),
            jeton_code: "0".repeat(64),
            jeton_demandes: "0".repeat(64),
            jeton_essais: "0".repeat(64),
            devis_remise: INCONNU.into(),
            devis_remise_freine: INCONNU.into(),
            facture_remise: INCONNU.into(),
            facture_remise_freine: INCONNU.into(),
            jeton_document: "0".repeat(64),
            jeton_document_epuise: "0".repeat(64),
        },
    };
    // Stories 1.3 et 2.1 : sur la base réelle, chaque route de compte à corps JSON refuse un champ inconnu (et
    // un champ « propriétaire ») avant le cas d'usage, une session étant ouverte.
    if let Some(app) = &normale {
        let mut n = 0;
        for (id, methode, chemin, op) in operations(&doc) {
            let Some(json) = op.get("requestBody").and_then(contenu_json) else { continue };
            if !de_compte(&id) {
                continue;
            }
            for intrus in ["champ_inconnu_contrat", "proprietaire", "compte_id", "compte"] {
                let mut corps = json["example"].clone();
                corps[intrus] = json!("00000000-0000-4000-8000-0000000000aa");
                let req = porte(&jeu.session_corps, at::TestRequest::default().method(methode.to_uppercase().parse().unwrap()).uri(&chemin.replace("{id}", INCONNU)), true)
                    .set_json(&corps)
                    .to_request();
                let rep = at::call_service(app, req).await;
                assert_eq!(rep.status().as_u16(), 400, "{id} : champ « {intrus} » accepté sur une route de compte");
                let erreur: Value = at::read_body_json(rep).await;
                assert_eq!(erreur["code"], "validation_champ_inconnu", "{id} ({intrus})");
            }
            n += 1;
        }
        assert!(n > 0, "aucune route de compte à corps JSON : le contrôle ne prouverait rien");
        println!("  routes de compte à corps : {n}, champ inconnu refusé avec une session");
    }
    // Story 1.4 : scénarios d'accès croisé produits par le générateur, joués sur la base réelle. B
    // crée sa donnée par la route sœur ; A tente chaque route à identifiant sur elle : la réponse est
    // exactement celle d'une donnée absente (même code, même corps), et la donnée de B est inchangée ;
    // les listes de A ne montrent rien de B.
    if let Some(app) = &normale {
        let plan = plan_croise(&doc, de_compte).unwrap_or_else(|m| panic!("générateur de scénarios croisés : {}", m.join(" ; ")));
        let pool = adaptateurs::connect_pool().await.unwrap();
        let hacheur = adaptateurs::crypto::HacheurArgon2::new();
        let (_, session_a) = compte_et_session!(app, pool, hacheur);
        let (_, session_b) = compte_et_session!(app, pool, hacheur);
        let ecrit = |m: &str| m != "get";
        let appeler = |session: &str, methode: &str, uri: String, corps: &Option<Value>| {
            let r = porte(session, at::TestRequest::default().method(methode.to_uppercase().parse().unwrap()).uri(&uri), ecrit(methode));
            match corps { Some(c) => r.set_json(c), None => r }.to_request()
        };
        let mut de_b: Vec<String> = Vec::new();
        let mut joues_croises = 0;
        for cas in &plan.cas {
            // Une donnée neuve de B pour chaque cas : une suppression ou une modification réussie à
            // tort se verrait sur elle seule.
            let id_b = uuid::Uuid::new_v4().to_string();
            let mut exemple = cas.exemple_creation.clone();
            exemple["id"] = json!(id_b);
            let rep = at::call_service(app, appeler(&session_b, "post", cas.creation.clone(), &Some(exemple))).await;
            assert!(rep.status().is_success(), "{} : B ne crée pas sa donnée ({})", cas.operation_id, rep.status());
            de_b.push(id_b.clone());
            let lire_b = || appeler(&session_b, "get", cas.lecture.replace("{id}", &id_b), &None);
            let avant = at::read_body(at::call_service(app, lire_b()).await).await;
            let croise = at::call_service(app, appeler(&session_a, &cas.methode, cas.chemin.replace("{id}", &id_b), &cas.corps)).await;
            let (code_croise, corps_croise) = (croise.status().as_u16(), at::read_body(croise).await);
            let absent = at::call_service(app, appeler(&session_a, &cas.methode, cas.chemin.replace("{id}", INCONNU), &cas.corps)).await;
            let (code_absent, corps_absent) = (absent.status().as_u16(), at::read_body(absent).await);
            assert_eq!(code_croise, code_absent, "{} : A obtient {code_croise} sur la donnée de B, {code_absent} sur une absente", cas.operation_id);
            assert_eq!(corps_croise, corps_absent, "{} : le corps diffère d'une donnée absente", cas.operation_id);
            assert!((400..500).contains(&code_croise), "{} : A obtient {code_croise} sur la donnée de B", cas.operation_id);
            let apres = at::read_body(at::call_service(app, lire_b()).await).await;
            assert_eq!(avant, apres, "{} : la donnée de B a changé", cas.operation_id);
            joues_croises += 1;
        }
        for (id, chemin) in &plan.listes {
            if plan.a_preparer.iter().any(|(p, _)| p == id) {
                match id.as_str() {
                    // S4V1-E1 — le réglage « pays et régime » (ressource unique du compte, tableau de
                    // clés) : B pose le sien, A ne le voit jamais, ni absent, ni vide, ni par un conflit.
                    "reglage_lire" => {
                        let (_, sa) = compte_et_session!(app, pool, hacheur);
                        let (_, sb) = compte_et_session!(app, pool, hacheur);
                        let ecrire = |s: &str, uri: &str, corps: Value| appeler(s, "put", uri.to_string(), &Some(corps));
                        let lire = |s: &str| appeler(s, "get", chemin.clone(), &None);
                        let vide = json!({"version": 1, "pays": null, "regime": null, "declarations": []});
                        assert_eq!(at::call_service(app, ecrire(&sb, "/api/v1/entreprise", json!({"nom": "Entreprise de B"}))).await.status().as_u16(), 200, "{id} : entreprise de B");
                        assert_eq!(at::call_service(app, ecrire(&sb, chemin, reglage_valide(1))).await.status().as_u16(), 200, "{id} : réglage de B");
                        let b_avant = at::read_body(at::call_service(app, lire(&sb)).await).await;
                        let rep = at::call_service(app, lire(&sa)).await;
                        assert_eq!(rep.status().as_u16(), 404, "{id} : A sans entreprise lit autre chose qu'une donnée absente");
                        let corps: Value = at::read_body_json(rep).await;
                        assert_eq!(corps["code"], "introuvable", "{id} : {corps}");
                        assert_eq!(at::call_service(app, ecrire(&sa, "/api/v1/entreprise", json!({"nom": "Entreprise de A"}))).await.status().as_u16(), 200, "{id} : entreprise de A");
                        let a: Value = at::read_body_json(at::call_service(app, lire(&sa)).await).await;
                        assert_eq!(a, vide, "{id} : A lit autre chose que son réglage vide");
                        let rep = at::call_service(app, ecrire(&sa, chemin, reglage_valide(2))).await;
                        assert_eq!(rep.status().as_u16(), 409, "{id} : A écrit depuis la version de B");
                        let conflit: Value = at::read_body_json(rep).await;
                        assert_eq!(conflit["en_ligne"]["donnee"], vide, "{id} : le conflit de A montre une autre version que la sienne");
                        let a: Value = at::read_body_json(at::call_service(app, lire(&sa)).await).await;
                        assert_eq!(a, vide, "{id} : le réglage de A a changé");
                        assert_eq!(b_avant, at::read_body(at::call_service(app, lire(&sb)).await).await, "{id} : le réglage de B a changé");
                    }
                    // Story 2.4 — les identifiants de l'entreprise : B déclare une valeur à lui, A ne
                    // la voit jamais (absente, vide, ni dans un conflit) ; celle de B ne change pas.
                    "identifiants_lire" => {
                        let (_, sa) = compte_et_session!(app, pool, hacheur);
                        let (_, sb) = compte_et_session!(app, pool, hacheur);
                        let ecrire = |s: &str, uri: &str, corps: Value| appeler(s, "put", uri.to_string(), &Some(corps));
                        let lire = |s: &str| appeler(s, "get", chemin.clone(), &None);
                        let de_b = uuid::Uuid::new_v4().to_string();
                        for (session, nom) in [(&sb, "Entreprise de B"), (&sa, "Entreprise de A")] {
                            assert_eq!(at::call_service(app, ecrire(session, "/api/v1/entreprise", json!({"nom": nom}))).await.status().as_u16(), 200, "{id} : entreprise");
                            assert_eq!(at::call_service(app, ecrire(session, "/api/v1/entreprise/pays-et-regime", reglage_valide(1))).await.status().as_u16(), 200, "{id} : réglage");
                        }
                        let rep = at::call_service(app, ecrire(&sb, chemin, json!({"version": 1, "identifiants": [identifiant_valide(&de_b)]}))).await;
                        assert_eq!(rep.status().as_u16(), 200, "{id} : identifiants de B");
                        let b_avant = at::read_body(at::call_service(app, lire(&sb)).await).await;
                        let a: Value = at::read_body_json(at::call_service(app, lire(&sa)).await).await;
                        assert!(a["identifiants"] == json!([]) && a["version"] == 1 && !a.to_string().contains(&de_b), "{id} : A lit {a}");
                        let rep = at::call_service(app, ecrire(&sa, chemin, json!({"version": 2, "identifiants": []}))).await;
                        assert_eq!(rep.status().as_u16(), 409, "{id} : A écrit depuis la version de B");
                        let conflit: Value = at::read_body_json(rep).await;
                        assert!(conflit["en_ligne"]["donnee"]["identifiants"] == json!([]) && !conflit.to_string().contains(&de_b), "{id} : conflit de A {conflit}");
                        assert_eq!(b_avant, at::read_body(at::call_service(app, lire(&sb)).await).await, "{id} : les identifiants de B ont changé");
                        let (_, vide) = compte_et_session!(app, pool, hacheur);
                        assert_eq!(at::call_service(app, lire(&vide)).await.status().as_u16(), 404, "{id} : un compte sans entreprise lit autre chose qu'une donnée absente");
                    }
                    autre => panic!("{autre} : liste nommée dans PREPAREES sans contrôle écrit"),
                }
                joues_croises += 1;
                continue;
            }
            let rep = at::call_service(app, appeler(&session_a, "get", chemin.clone(), &None)).await;
            assert_eq!(rep.status().as_u16(), 200, "{id} : liste de A");
            let liste: Value = at::read_body_json(rep).await;
            let texte = liste.to_string();
            for x in &de_b {
                assert!(!texte.contains(x.as_str()), "{id} : la liste de A montre une donnée de B ({x})");
            }
            joues_croises += 1;
        }
        assert!(joues_croises > 0, "aucun scénario croisé produit : le générateur ne prouverait rien");
        println!("  scénarios croisés (1.4) : {} route(s) à identifiant, {} liste(s), produits par le générateur", plan.cas.len(), plan.listes.len());
        let preparees: Vec<&str> = plan.a_preparer.iter().map(|(id, _)| id.as_str()).collect();
        println!("  listes préparées (ressource unique du compte) : {}", preparees.join(", "));
    }
    // Story 5.5 : contrôle écrit de chaque route ouverte sans compte (PUBLIQUES_CONTROLEES).
    if let Some(app) = &normale {
        controle_public!(app, jeu);
    }
    // Story 1.3 : le compte du scénario 429 est verrouillé ici, au plus près de son usage.
    if normale.is_some() {
        use domaine::identite::DepotComptes;
        let pool = adaptateurs::connect_pool().await.unwrap();
        for _ in 0..5 {
            adaptateurs::compte::DepotComptesSqlx::new(pool.clone()).noter_echec(&jeu.verrou, adaptateurs::temps::maintenant()).await.unwrap();
        }
    }
    let mut joues = 0;
    for s in SCENARIOS.iter().filter(|s| applications.contains(&s.app) || (s.app == AppKind::Bornee && applications.contains(&AppKind::Normale))) {
        let req = (s.requete)(&jeu).to_request();
        let rep = match s.app {
            AppKind::Normale => at::call_service(normale.as_ref().unwrap(), req).await,
            AppKind::Degradee => at::call_service(&degradee, req).await,
            AppKind::Bornee => at::call_service(bornee.as_ref().unwrap(), req).await,
        };
        assert_eq!(rep.status().as_u16(), s.statut, "{} {} : statut", s.operation_id, s.statut);
        if let Some(schema) = schema_reponse(&doc, s.operation_id, s.statut) {
            let corps: Value = at::read_body_json(rep).await;
            valider(&doc, schema, &corps).unwrap_or_else(|e| panic!("{} {} : corps non conforme : {e}", s.operation_id, s.statut));
        }
        joues += 1;
    }
    assert!(joues > 0);
    println!("  scénarios : {joues} joué(s)");
    // Story 1.5 (contrôle écrit, FICHIERS_DU_COMPTE_CONTROLES) : la copie du compte de l'envoi porte
    // ses documents émis, complète et conforme à son schéma ; celle d'un autre compte n'en porte
    // aucun identifiant ; aucun secret (empreinte de mot de passe, jeton) dans l'une ni l'autre.
    if let Some(app) = &normale {
        let (texte_a, a) = copie_relue!(app, &jeu.session_envoi);
        let (texte_b, _) = copie_relue!(app, &jeu.session_autre);
        let (texte_a, texte_b) = (String::from_utf8(texte_a).unwrap(), String::from_utf8(texte_b).unwrap());
        let documents = a["documents_emis"].as_array().cloned().unwrap_or_default();
        assert!(documents.iter().any(|d| d["origine_id"] == json!(jeu.devis_envoye)), "copie : le devis envoyé du jeu manque");
        assert!(documents.iter().all(|d| d["fichier"].is_string() || d["motif_absence"].is_string()), "copie : un document sans fichier ni motif");
        let mut ids: Vec<String> = documents.iter().filter_map(|d| d["id"].as_str().map(String::from)).collect();
        ids.extend(a["clients"].as_array().into_iter().flatten().filter_map(|c| c["id"].as_str().map(String::from)));
        ids.extend(a["brouillons"].as_array().into_iter().flatten().filter_map(|c| c["id"].as_str().map(String::from)));
        assert!(ids.len() > 2, "copie : le compte de l'envoi devrait porter des données");
        for x in &ids {
            assert!(!texte_b.contains(x.as_str()), "copie : un autre compte voit {x}");
        }
        for secret in ["$argon2", "df_session", "jeton_lien", "mot_de_passe"] {
            assert!(!texte_a.contains(secret) && !texte_b.contains(secret), "copie : « {secret} » dans une copie");
        }
        println!("  copie (1.5) : {} identifiant(s) du compte, aucun dans la copie d'un autre compte", ids.len());
    }
    // Story 6.8 (contrôle écrit, FICHIERS_DU_COMPTE_CONTROLES) : le fichier du registre du compte de
    // l'envoi porte ses avoirs (les scénarios en ont émis deux) ; celui d'un autre compte, qui a
    // choisi son pays, n'en porte aucune ligne (ou n'est pas rendu, si sa règle n'exige pas de registre).
    if let Some(app) = &normale {
        let lire = |session: &str| porte(session, at::TestRequest::get().uri("/api/v1/avoirs/registre/fichier?du=2000-01-01&au=2999-12-31&forme=csv"), false).to_request();
        let rep = at::call_service(app, lire(&jeu.session_envoi)).await;
        assert_eq!(rep.status().as_u16(), 200, "registre : statut");
        let du_compte = String::from_utf8(at::read_body(rep).await.to_vec()).unwrap();
        let lignes: Vec<&str> = du_compte.lines().skip(1).filter(|l| !l.trim().is_empty()).collect();
        assert!(lignes.len() >= 2, "registre : les deux avoirs du compte de l'envoi manquent : {du_compte}");
        for session in [&jeu.session_reglage, &jeu.session_autre] {
            let rep = at::call_service(app, lire(session)).await;
            let statut = rep.status().as_u16();
            assert!(statut == 200 || statut == 422, "registre d'un autre compte : statut {statut}");
            let autre = String::from_utf8_lossy(&at::read_body(rep).await).to_string();
            for l in &lignes {
                assert!(!autre.contains(l), "registre : un autre compte voit « {l} »");
            }
        }
        println!("  registre des avoirs (6.8) : {} ligne(s) du compte, aucune dans le fichier d'un autre compte", lignes.len());
    }
    // Story 7.5 (contrôle écrit, FICHIERS_DU_COMPTE_CONTROLES) : l'export du compte de l'envoi est une
    // archive complète, dont le tableau porte ses factures et ses avoirs (les scénarios en ont émis) ;
    // celui d'un autre compte, sur la même période, ne porte aucune de ses lignes ni aucun de ses
    // fichiers ; le compte fermé par les scénarios (1.6) n'est plus joignable par sa session.
    if let Some(app) = &normale {
        let lire = |session: &str| porte(session, at::TestRequest::get().uri(&export_autour_d_aujourd_hui()), false).to_request();
        let rep = at::call_service(app, lire(&jeu.session_envoi)).await;
        assert_eq!(rep.status().as_u16(), 200, "export : statut");
        let disposition = rep.headers().get("content-disposition").and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
        assert!(disposition.starts_with("attachment; filename=\"export-comptable-") && disposition.ends_with(".zip\""), "export : nom « {disposition} »");
        let du_compte = adaptateurs::archive::relire(&at::read_body(rep).await).expect("export : archive complète");
        assert_eq!(du_compte.manifeste["format"], "devis-factures.export-comptable");
        let tableau = String::from_utf8(du_compte.entree("documents.csv").expect("export : tableau").octets.clone()).unwrap();
        let lignes: Vec<&str> = tableau.split("\r\n").skip(1).filter(|l| !l.trim().is_empty()).collect();
        assert!(lignes.iter().any(|l| l.starts_with("facture;")) && lignes.iter().any(|l| l.starts_with("avoir;")), "export : factures et avoirs du compte de l'envoi attendus : {tableau}");
        assert!(lignes.iter().all(|l| !l.starts_with("devis;")), "export : un devis dans le tableau");
        assert_eq!(du_compte.manifeste["documents"].as_u64(), Some(lignes.len() as u64), "export : une ligne par document");
        let fichiers: Vec<&str> = du_compte.entrees.iter().map(|e| e.nom.as_str()).filter(|n| n.starts_with("documents/")).collect();
        assert!(!fichiers.is_empty(), "export : aucun fichier présentable");
        for session in [&jeu.session_reglage, &jeu.session_autre] {
            let rep = at::call_service(app, lire(session)).await;
            assert_eq!(rep.status().as_u16(), 200, "export d'un autre compte : statut");
            let autre = adaptateurs::archive::relire(&at::read_body(rep).await).expect("export d'un autre compte : archive complète");
            let texte = String::from_utf8(autre.entree("documents.csv").unwrap().octets.clone()).unwrap();
            for l in &lignes {
                assert!(!texte.contains(l), "export : un autre compte voit « {l} »");
            }
            // Les fichiers d'un autre compte ne sont jamais ceux du compte de l'envoi (octets différents).
            for e in autre.entrees.iter().filter(|e| e.nom.starts_with("documents/")) {
                assert!(du_compte.entrees.iter().all(|x| x.octets != e.octets), "export : un autre compte reçoit le fichier « {} »", e.nom);
            }
        }
        let rep = at::call_service(app, lire(&jeu.session_fermeture)).await;
        assert_eq!(rep.status().as_u16(), 401, "export : la session d'un compte fermé (1.6) ne vaut plus");
        println!("  export comptable (7.5) : {} ligne(s) et {} fichier(s) du compte, aucun dans l'export d'un autre compte ; compte fermé : 401", lignes.len(), fichiers.len());
    }
    // Story 7.2 (contrôle écrit, 1.4) : le compte de l'envoi a émis ; son suivi montre son devis, celui
    // d'un autre compte n'en montre rien (ni identifiant, ni référence).
    if let Some(app) = &normale {
        let lire = |session: &str| porte(session, at::TestRequest::get().uri("/api/v1/documents"), false).to_request();
        let du_compte: Value = at::read_body_json(at::call_service(app, lire(&jeu.session_envoi)).await).await;
        let documents = du_compte["documents"].as_array().cloned().unwrap_or_default();
        assert!(documents.iter().any(|d| d["devis_id"] == json!(jeu.devis_envoye)), "suivi : le devis envoyé du jeu manque");
        let autre: Value = at::read_body_json(at::call_service(app, lire(&jeu.session_autre)).await).await;
        let texte = autre.to_string();
        for d in &documents {
            for champ in ["document_id", "devis_id", "reference"] {
                if let Some(v) = d[champ].as_str() {
                    assert!(!texte.contains(v), "suivi : un autre compte voit {champ} {v}");
                }
            }
        }
    }
}
