//! Remettre un document émis par courriel (story 5.4 ; ADR-012, amendement 2 ; ADR-010, amendement 3).
//! Le message porte le **fichier PDF du document en pièce jointe**, nommé `<type>-<reference>.pdf`, et
//! **aucun lien** (N14 : défaut appliqué). La file garde l'identifiant du document, jamais le fichier :
//! la tâche d'envoi le fabrique depuis l'instantané au moment de l'envoi, le joint, ne le garde pas.
//! Le texte vient d'un **gabarit fixe** : seuls entrent le nom de l'entreprise (celle du compte, qui
//! envoie) et la référence du document, sans caractère de contrôle. Les réponses du client vont à
//! l'adresse confirmée du compte (défaut O6), posée en adresse de réponse.
use crate::courriel::{Message, SorteCourriel};
use crate::identite::Adresse;
use crate::RepoError;

/// Remises par courriel permises pour un même document, par heure glissante (envois répétés freinés).
pub const REMISES_PAR_HEURE: u32 = 5;

pub const REFUS_SANS_ADRESSE: &str = "Ce client n'a pas d'adresse électronique : renseignez-la sur sa fiche, puis demandez l'envoi. Rien n'a été envoyé.";
pub const REFUS_ADRESSE_INVALIDE: &str = "L'adresse électronique de ce client n'est pas valable : corrigez-la sur sa fiche, puis demandez l'envoi. Rien n'a été envoyé.";
pub const REFUS_SANS_CLIENT: &str = "Ce document n'a pas de client à qui l'envoyer. Rien n'a été envoyé.";

/// Le libellé d'un type de document dans le message (clé générique → mot du produit).
fn libelle(type_document: &str) -> &'static str {
    match type_document {
        "devis" => "le devis",
        "facture" => "la facture",
        "facture_acompte" => "la facture d'acompte",
        "avoir" => "l'avoir",
        _ => "le document",
    }
}

/// Un texte du professionnel qui entre dans le gabarit : sans caractère de contrôle (aucun en-tête
/// injectable, aucune ligne ajoutée), espaces réduits, borné.
fn propre(texte: &str, max: usize) -> String {
    let t: String = texte.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

/// Le message de remise d'un document, depuis son gabarit fixe.
pub fn message_remise(destinataire: Adresse, entreprise: &str, type_document: &str, reference: Option<&str>) -> Result<Message, RepoError> {
    let entreprise = propre(entreprise, 120);
    if entreprise.is_empty() {
        return Err(RepoError("entreprise sans nom".into()));
    }
    let reference = reference.map(|r| propre(r, 64)).filter(|r| !r.is_empty());
    let quoi = libelle(type_document);
    let designation = match &reference {
        Some(r) => format!("{quoi} {r}"),
        None => quoi.to_string(),
    };
    let mut sujet = designation.clone();
    if let Some(premiere) = sujet.get(0..1) {
        sujet = premiere.to_uppercase() + &sujet[1..];
    }
    let sujet = propre(&format!("{sujet} — {entreprise}"), 200);
    let corps = format!(
        "Bonjour,\n\nVeuillez trouver en pièce jointe {designation}, de la part de {entreprise}.\n\nPour toute question, répondez simplement à ce message : votre réponse parviendra à {entreprise}.\n\nMessage envoyé par Devis-Factures pour le compte de {entreprise}.\n"
    );
    Ok(Message { sorte: SorteCourriel::RemiseDocument, destinataire, sujet, corps })
}

/// L'état d'une remise demandée, lu dans la file et dans sa trace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EtatRemise {
    /// Déposée, pas encore partie.
    EnAttente,
    /// Partie : la trace est écrite (`trace_remise`), avec son moment.
    Faite { le: String },
    /// Abandonnée : la raison, en catégorie (jamais la réponse du serveur distant).
    Echouee { raison: String },
}

/// Une remise par courriel d'un document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remise {
    pub destinataire: String,
    pub demandee_le: String,
    pub etat: EtatRemise,
}

/// Ce qu'il faut pour remettre un document par courriel : le destinataire (lu dans la fiche du client
/// au jour de la demande ; s'il n'en a plus, l'adresse figée à l'émission), le nom de l'entreprise,
/// l'adresse confirmée du compte (réponses), et les remises déjà demandées dans l'heure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparationRemise {
    pub destinataire: Option<String>,
    pub a_un_client: bool,
    pub entreprise: String,
    pub repondre_a: Option<String>,
    pub dans_l_heure: u32,
}

/// Port des remises par courriel, dans la transaction du propriétaire.
pub trait DepotRemises {
    async fn preparer(&self, compte: &str, document: &str) -> Result<PreparationRemise, RepoError>;
    /// Dépose le message dans la file avec l'identifiant du document (jamais le fichier).
    async fn deposer(&self, compte: &str, document: &str, message: &Message, repondre_a: Option<&str>) -> Result<String, RepoError>;
    /// Les remises du document, les plus récentes d'abord.
    async fn lister(&self, compte: &str, document: &str) -> Result<Vec<Remise>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a() -> Adresse {
        Adresse::new("client@exemple.invalid").unwrap()
    }

    #[test] // @happy — gabarit fixe : la référence et l'entreprise, aucun lien
    fn happy_gabarit() {
        let m = message_remise(a(), "Atelier Awa", "devis", Some("D-7")).unwrap();
        assert_eq!(m.sorte, SorteCourriel::RemiseDocument);
        assert_eq!(m.sujet, "Le devis D-7 — Atelier Awa");
        assert!(m.corps.contains("en pièce jointe le devis D-7, de la part de Atelier Awa"));
        assert!(!m.corps.contains("http") && !m.corps.contains("://"));
    }

    #[test] // @negative — entreprise sans nom : rien n'est préparé
    fn negative_sans_entreprise() {
        assert!(message_remise(a(), "  \n ", "devis", Some("1")).is_err());
    }

    #[test] // @edge — sans référence ; type d'un autre document
    fn edge_sans_reference() {
        assert_eq!(message_remise(a(), "E", "devis", None).unwrap().sujet, "Le devis — E");
        assert!(message_remise(a(), "E", "facture_acompte", Some("A-1")).unwrap().corps.contains("la facture d'acompte A-1"));
    }

    #[test] // @security — un nom d'entreprise piégé n'ajoute ni en-tête ni ligne
    fn security_entete_non_injectable() {
        let m = message_remise(a(), "Atelier\r\nBcc: x@y.invalid", "devis", Some("D-1\nX: y")).unwrap();
        assert!(!m.sujet.chars().any(char::is_control), "{:?}", m.sujet);
        assert!(!m.corps.contains("\nBcc") && !m.corps.contains("\nX: y"));
    }
}
