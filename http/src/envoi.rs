//! Story 4.7 — envoyer un devis : la route `POST /api/v1/devis/{id}/envoi`, et ce que les routes des
//! devis montrent d'un devis émis (son état, sa référence, son client et ses montants tels que
//! l'instantané les a figés). Portée « Compte » : un devis d'un autre compte répond exactement comme
//! un devis absent (404). Aucun courriel n'est déposé : l'envoi rend le devis émis, référencé.
//! Écrit à neuf (les routes des brouillons ne gagnent que des points d'accroche).
use std::collections::HashMap;

use actix_web::{web, HttpResponse};
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::identite_coeur::identite;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::chiffrage::{Chiffrage, Montants, PrelevementChiffre, RegleDesLignes, TaxeChiffree};
use application::devis::LireBrouillon;
use application::emission::LireDocumentEmis;
use application::envoi::{EnvoyerDevis, ErreurEnvoi, MESSAGE_DEJA_ENVOYE};
use application::identite::Contexte;
use application::ErreurApplication;
use domaine::devis::BrouillonEnLigne;
use domaine::envoi::{est_expire, EnvoiDevis, EtatDuDevis};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

use crate::auth::ContexteHttp;
use crate::devis::{montants_vue, regle, vue_chiffree, BrouillonVue, EtatDevis};
use crate::erreurs::{reponse, EnLigne, Erreur, ErreurConflit};
use crate::AppState;

/// Le document émis d'un devis envoyé.
#[derive(Serialize, ToSchema)]
pub struct EnvoiVue {
    #[schema(example = "0190f3a2-7b1c-7d4e-8f00-0123456789ad")]
    document_id: String,
    /// La référence attribuée à l'envoi (préfixe réglé et rang ; le rang seul sans préfixe).
    #[schema(example = "D-1")]
    reference: Option<String>,
    /// Date d'émission, au fuseau du profil.
    #[schema(example = "2026-11-19")]
    emis_le: String,
    /// Story 4.8 : envoyé, sa validité passée — déduit à la lecture, jamais gardé (le jour même de
    /// la validité, il n'est pas expiré).
    expire: bool,
    /// Story 4.8 : la réponse notée du client, s'il y en a une.
    reponse: Option<crate::reponse::ReponseVue>,
}

/// Envoyer un devis : la version du brouillon que l'écran a montrée.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EnvoiEntree {
    #[schema(example = 1)]
    version: Option<u64>,
}

fn etat_vue(e: EtatDuDevis) -> Result<EtatDevis, ErreurApplication> {
    match e {
        EtatDuDevis::Brouillon => Ok(EtatDevis::Brouillon),
        EtatDuDevis::Envoye => Ok(EtatDevis::Envoye),
        EtatDuDevis::Accepte => Ok(EtatDevis::Accepte),
        EtatDuDevis::Refuse => Ok(EtatDevis::Refuse),
        EtatDuDevis::Annule => Ok(EtatDevis::Annule),
        // Story 6.1 : transformé en facture (lève S6VA-E7).
        EtatDuDevis::Converti => Ok(EtatDevis::Converti),
    }
}

fn entier(v: &Value) -> Option<i64> {
    v.as_i64()
}

fn texte(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

fn prelevements(v: &Value) -> Vec<PrelevementChiffre> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| Some(PrelevementChiffre { id: texte(&p["id"])?, libelle: texte(&p["libelle"])?, assiette: entier(&p["assiette"])?, taux: texte(&p["taux"]), montant: entier(&p["montant"])? }))
        .collect()
}

/// Les montants **scellés** (instantané, FR-036) : rien n'est recalculé ; le libellé d'un traitement
/// est celui de la règle du compte, sa clé s'il n'y est plus (écart S6VA-E6).
pub(crate) fn montants_scelles(i: &Value, regle: Option<&RegleDesLignes>) -> Option<Montants> {
    let m = &i["montants"];
    Some(Montants {
        nets: m["nets"].as_array()?.iter().filter_map(entier).collect(),
        total_hors_taxe: entier(&m["total_hors_taxe"])?,
        taxes: m["taxes"]
            .as_array()?
            .iter()
            .filter_map(|t| {
                let traitement = texte(&t["traitement"])?;
                let libelle = regle.and_then(|r| r.libelle(&traitement)).unwrap_or(&traitement).to_string();
                Some(TaxeChiffree { libelle, traitement, taux: texte(&t["taux"]), base: entier(&t["base"])?, taxe: entier(&t["taxe"]) })
            })
            .collect(),
        total_toutes_taxes: entier(&m["total_toutes_taxes"]),
        ajoutes_au_du: prelevements(&m["ajoutes_au_du"]),
        total_du: entier(&m["total_du"]),
        retenues: prelevements(&m["retenues"]),
        net_a_payer: entier(&m["net_a_payer"]),
        non_calcule: m["non_calcule"].as_array().into_iter().flatten().filter_map(texte).collect(),
    })
}

/// Le nom du client tel que l'instantané l'a figé.
pub(crate) fn client_scelle(i: &Value) -> Option<String> {
    i["parties"]["client"]["champs"].as_array()?.iter().find(|c| c[0] == "nom").and_then(|c| texte(&c[1]))
}

/// La vue d'un devis : un brouillon, chiffré à la date du jour ; un devis émis, tel que son instantané
/// l'a figé (client, montants), avec son état et son document.
pub(crate) async fn vue_du_devis(etat: &AppState, ctx: &Contexte, b: &BrouillonEnLigne) -> Result<BrouillonVue, ErreurApplication> {
    let mut v = vue_chiffree(etat, ctx, b).await?;
    let e = DepotEnvoiSqlx::new(etat.pool.clone()).etat(&ctx.compte_id, &b.id).await?;
    let Some(e) = e.filter(|e| e.etat != EtatDuDevis::Brouillon) else { return Ok(v) };
    let document = e.document.ok_or_else(|| ErreurApplication::Depot("devis émis sans document".into()))?;
    let doc = LireDocumentEmis { documents: &DepotDocumentsEmisSqlx::new(etat.pool.clone()) }.executer(ctx, &document).await?;
    let i: Value = serde_json::from_str(&doc.instantane).map_err(|_| ErreurApplication::Depot("instantané illisible".into()))?;
    let reference = match (&doc.serie, doc.rang) {
        (Some(s), Some(r)) => Some(adaptateurs::envoi::reference(s, r)),
        _ => None,
    };
    let regle = regle(etat, ctx).await?;
    let montants = montants_scelles(&i, regle.as_ref()).zip(regle.as_ref()).and_then(|(m, r)| montants_vue(&Chiffrage { montants: Some(m), manquants: Vec::new() }, r));
    let expire = est_expire(e.etat, b.brouillon.donnee.validite(), adaptateurs::profils::date_du_jour());
    let reponse = domaine::reponse::SuiviDevis::reponse(&adaptateurs::reponse::DepotSuiviSqlx::new(etat.pool.clone()), &ctx.compte_id, &document)
        .await?
        .map(|r| crate::reponse::ReponseVue { sens: r.sens.cle().into(), notee_le: r.notee_le, par_le_lien: r.par_le_lien });
    v.emis(etat_vue(e.etat)?, EnvoiVue { document_id: doc.id, reference, emis_le: doc.emis_le, expire, reponse }, client_scelle(&i), montants);
    Ok(v)
}

/// L'état, la référence et l'expiration de chaque devis de la liste.
pub(crate) async fn etats_de_la_liste(etat: &AppState, ctx: &Contexte, liste: &[BrouillonEnLigne]) -> Result<HashMap<String, (EtatDevis, Option<String>, bool)>, ErreurApplication> {
    let validites: HashMap<&str, _> = liste.iter().map(|b| (b.id.as_str(), b.brouillon.donnee.validite())).collect();
    let jour = adaptateurs::profils::date_du_jour();
    DepotEnvoiSqlx::new(etat.pool.clone())
        .etats(&ctx.compte_id)
        .await?
        .into_iter()
        .map(|(id, e, reference)| {
            let expire = est_expire(e, validites.get(id.as_str()).copied().flatten(), jour);
            Ok((id, (etat_vue(e)?, reference, expire)))
        })
        .collect()
}

/// Un conflit qui porte le devis en ligne, sous sa vue.
pub(crate) async fn conflit(etat: &AppState, ctx: &Contexte, id: &str, message: &str) -> HttpResponse {
    let d = DepotDevisSqlx::new(etat.pool.clone());
    match (LireBrouillon { devis: &d }).executer(ctx, id).await {
        Ok(b) => match vue_du_devis(etat, ctx, &b).await.map(|v| serde_json::to_value(&v)) {
            Ok(Ok(donnee)) => HttpResponse::Conflict().json(ErreurConflit { code: "conflit".into(), message: message.into(), en_ligne: EnLigne { version: b.brouillon.version.valeur(), donnee } }),
            Ok(Err(_)) => reponse(&ErreurApplication::Depot("vue du conflit".into())),
            Err(e) => reponse(&e),
        },
        Err(e) => reponse(&e),
    }
}

/// Modifier ou supprimer un devis émis : 409, avec le devis en ligne ; `None` pour un brouillon (ou
/// un devis absent : la route suit son cours et répond 404).
pub(crate) async fn deja_envoye(etat: &AppState, ctx: &Contexte, id: &str) -> Option<HttpResponse> {
    match DepotEnvoiSqlx::new(etat.pool.clone()).etat(&ctx.compte_id, id).await {
        Ok(Some(e)) if e.etat != EtatDuDevis::Brouillon => Some(conflit(etat, ctx, id, MESSAGE_DEJA_ENVOYE).await),
        Ok(_) => None,
        Err(e) => Some(reponse(&e.into())),
    }
}

const EXEMPLE_ENVOYE: &str = r#"{"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ac", "version": 2, "etat": "envoye", "a_rattacher": false, "client": {"id": "0190f3a2-7b1c-7d4e-8f00-0123456789ab", "nom": "Awa Diallo"}, "lignes": [{"designation": "Pose de carrelage", "quantite": "12.5", "unite": "m²", "traitement_impossible": false}], "validite": "2026-12-31", "notes": null, "conditions": null, "cree_le": "2026-11-19T08:30:00Z", "modifie_le": "2026-11-19T09:00:00Z", "montants": null, "manquants": [], "exclusions": [], "indicatif": false, "envoi": {"document_id": "0190f3a2-7b1c-7d4e-8f00-0123456789ad", "reference": "D-1", "emis_le": "2026-11-19", "expire": false, "reponse": null}}"#;

#[utoipa::path(
    post, path = "/api/v1/devis/{id}/envoi", operation_id = "devis_envoyer", tag = "devis",
    summary = "Envoyer un devis",
    description = "Écriture : l'en-tête X-DF-CSRF recopie le cookie anti-falsification. Depuis la version du brouillon que l'écran a montrée : un brouillon complet est émis — référence attribuée, contenu figé (instantané scellé par le cœur, mentions que le profil fait porter à un devis à ce régime), « envoyé ». Il ne se modifie plus et ne se supprime plus. Un brouillon incomplet (client à rattacher, aucune ligne, prix ou traitement non renseigné, identifiant exigé absent, identité de l'entreprise non décrite) est refusé (422) avec chaque manque nommé ; rien n'est émis, aucune référence consommée. Aucun courriel n'est déposé.",
    security(("session" = [])),
    params(("id" = String, Path, description = "Identifiant du brouillon (UUID)")),
    request_body(content = EnvoiEntree, example = json!({"version": 1})),
    responses(
        (status = 200, description = "Devis envoyé : sa référence, son contenu figé", body = BrouillonVue, example = json!(serde_json::from_str::<serde_json::Value>(EXEMPLE_ENVOYE).unwrap())),
        (status = 400, description = "Version absente ou nulle, ou champ inconnu", body = Erreur,
            example = json!({"code": "corps_invalide", "message": "Le corps de la requête est invalide.", "details": ["Une modification doit dire de quelle version elle part."]})),
        (status = 401, description = "Aucune session vivante", body = Erreur,
            example = json!({"code": "non_authentifie", "message": "Authentification requise."})),
        (status = 403, description = "Jeton anti-falsification absent ou invalide", body = Erreur,
            example = json!({"code": "anti_falsification", "message": "Jeton anti-falsification absent ou invalide."})),
        (status = 404, description = "Devis introuvable (absent, ou d'un autre compte)", body = Erreur,
            example = json!({"code": "introuvable", "message": "Ressource introuvable."})),
        (status = 409, description = "Le brouillon a changé entre-temps, ou il est déjà envoyé : rien n'est émis ; voici le devis en ligne", body = ErreurConflit,
            example = json!({"code": "conflit", "message": MESSAGE_DEJA_ENVOYE, "en_ligne": {"version": 2, "donnee": serde_json::from_str::<serde_json::Value>(EXEMPLE_ENVOYE).unwrap()}})),
        (status = 422, description = "Brouillon incomplet, ou émission refusée par le profil : chaque manque nommé, rien n'est émis", body = Erreur,
            example = json!({"code": "devis_incomplet", "message": "Ce devis ne peut pas encore être envoyé.", "details": ["Le client est à rattacher.", "Ligne 1 : le prix n'est pas renseigné."]})),
    )
)]
pub async fn envoyer(etat: web::Data<AppState>, ctx: ContexteHttp, id: web::Path<String>, corps: web::Json<EnvoiEntree>) -> HttpResponse {
    let p = etat.pool.clone();
    let (devis, envoi, logos, reglages) = (DepotDevisSqlx::new(p.clone()), DepotEnvoiSqlx::new(p.clone()), DepotLogosSqlx::new(p.clone()), DepotReglagesSqlx::new(p.clone()));
    let (numerotations, entreprises, identifiants, clients) = (DepotNumerotationSqlx::new(p.clone()), DepotEntreprisesSqlx::new(p.clone()), DepotIdentifiantsSqlx::new(p.clone()), DepotClientsSqlx::new(p));
    let document = adaptateurs::envoi::nouvel_identifiant();
    let cas = EnvoyerDevis {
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
    };
    match cas.executer(&ctx.0, &id, corps.version, &document).await {
        Ok(_) => match (LireBrouillon { devis: &devis }).executer(&ctx.0, &id).await {
            Ok(b) => match vue_du_devis(&etat, &ctx.0, &b).await {
                Ok(v) => HttpResponse::Ok().json(v),
                Err(e) => reponse(&e),
            },
            Err(e) => reponse(&e),
        },
        Err(ErreurEnvoi::Incomplet(manques)) => HttpResponse::UnprocessableEntity().json(Erreur::new("devis_incomplet", "Ce devis ne peut pas encore être envoyé.").avec_details(manques)),
        Err(ErreurEnvoi::Refusee(r)) => HttpResponse::UnprocessableEntity().json(Erreur::new("devis_incomplet", "Ce devis ne peut pas encore être envoyé.").avec_details(vec![r.to_string()])),
        Err(ErreurEnvoi::Perime(message)) => conflit(&etat, &ctx.0, &id, &message).await,
        Err(ErreurEnvoi::Application(e)) => reponse(&e),
    }
}
