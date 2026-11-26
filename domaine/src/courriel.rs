//! File des courriels du service (S0.10, ADR-010) — **Rust pur**. Un cas d'usage ne fait que
//! **déposer** un message, dans la même transaction que son écriture métier ; une tâche du serveur
//! l'envoie. Le texte vient d'un **gabarit fixe** : rien de saisi par un tiers n'y entre ; seul le
//! lien, tiré par le service, est inséré.
#![allow(async_fn_in_trait)]

use crate::identite::Adresse;
use crate::RepoError;

/// Les sortes de messages du socle. Chaque story qui en ajoute une ajoute son gabarit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SorteCourriel {
    /// Confirmer son adresse (inscription, story 1.1).
    Confirmation,
    /// Choisir un nouveau mot de passe (story 1.3).
    NouveauMotDePasse,
    /// Une inscription demandée pour une adresse qui a déjà un compte (story 1.1) : sans lien.
    CompteExistant,
    /// Le code qui permet au client de répondre à un devis par son lien (story 5.6) : sans lien.
    CodeReponse,
    /// Un document émis remis au client, son fichier en pièce jointe (story 5.4) : sans lien.
    RemiseDocument,
    /// L'avertissement d'une violation de données, déposé par la commande d'exploitation
    /// (story 8.1) : sans lien.
    AvertissementViolation,
}

impl SorteCourriel {
    pub fn as_str(&self) -> &'static str {
        match self {
            SorteCourriel::Confirmation => "confirmation",
            SorteCourriel::NouveauMotDePasse => "nouveau_mot_de_passe",
            SorteCourriel::CompteExistant => "compte_existant",
            SorteCourriel::CodeReponse => "code_reponse",
            SorteCourriel::RemiseDocument => "remise_document",
            SorteCourriel::AvertissementViolation => "avertissement_violation",
        }
    }
}

/// L'adresse publique du service (configuration, jamais la requête), sans « / » final : en HTTPS, ou
/// en clair vers la machine même (harnais, répétition du déploiement). Toute autre forme est refusée.
pub fn base_valide(base: &str) -> Result<&str, RepoError> {
    let base = base.trim_end_matches('/');
    let locale = ["http://127.0.0.1", "http://localhost", "http://[::1]"].iter().any(|p| base.starts_with(p));
    if !(base.starts_with("https://") || locale) || base.len() <= "https://".len()
        || base.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(RepoError("adresse publique du service mal formée".into()));
    }
    Ok(base)
}

/// Le message « un compte existe déjà » (story 1.1), **sans lien ni secret** : il propose de se
/// connecter, ou « mot de passe oublié » depuis la page de connexion. Texte fixe.
pub fn message_compte_existant(destinataire: Adresse, base: &str) -> Result<Message, RepoError> {
    let base = base_valide(base)?;
    let corps = format!(
        "Bonjour,\n\nQuelqu'un a demandé à créer un compte avec cette adresse, qui en a déjà un.\n\nPour vous connecter, ou choisir un nouveau mot de passe si vous l'avez oublié (« Mot de passe oublié »), ouvrez :\n\n{base}/app/connexion/\n\nSi vous n'êtes pas à l'origine de cette demande, ignorez ce message : rien n'a changé sur votre compte.\n\nDevis-Factures\n"
    );
    Ok(Message { sorte: SorteCourriel::CompteExistant, destinataire, sujet: "Vous avez déjà un compte".to_string(), corps })
}

/// Le message du code de réponse (story 5.6), **sans lien** : seul le code, tiré par le service (six
/// chiffres), entre dans le gabarit ; rien du devis ni de l'entreprise (un tiers ne peut rien y
/// glisser). Toute autre forme de code est refusée.
pub fn message_code(destinataire: Adresse, code: &str) -> Result<Message, RepoError> {
    if !crate::lien::code_bien_forme(code) {
        return Err(RepoError("code mal formé".into()));
    }
    let corps = format!(
        "Bonjour,\n\nVoici le code qui vous permet de répondre au devis que vous avez ouvert par son lien :\n\n{code}\n\nCe code est personnel et vaut dix minutes. Saisissez-le sur la page du devis.\nSi vous n'êtes pas à l'origine de cette demande, ignorez ce message : rien n'a changé.\n\nDevis-Factures\n"
    );
    Ok(Message { sorte: SorteCourriel::CodeReponse, destinataire, sujet: "Votre code pour répondre au devis".to_string(), corps })
}

/// L'avertissement d'une violation de données (story 8.1), **sans lien ni secret** : un texte
/// fixe, où seule entre la référence du signalement, écrite par l'exploitant et bornée à des lettres
/// sans accent, des chiffres et des tirets. Rien de ce qui a été touché n'y est décrit, aucun délai
/// n'y est écrit. **Texte provisoire** : sa version définitive se valide avec le juriste (R11).
pub fn message_violation(destinataire: Adresse, signalement: &str) -> Result<Message, RepoError> {
    if signalement.is_empty() || signalement.len() > crate::violation::SIGNALEMENT_MAX || !signalement.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err(RepoError("référence de signalement mal formée".into()));
    }
    let corps = format!(
        "Bonjour,\n\nNous avons constaté un incident de sécurité qui a touché des données de votre compte Devis-Factures.\n\nRéférence de l'incident : {signalement}\n\nNous vous prévenons parce que vous êtes responsable des données de vos clients : il vous revient de juger s'il faut les en informer, ou en informer une autorité.\n\nCe message ne contient aucun lien et ne vous demande aucun mot de passe.\n\nDevis-Factures\n"
    );
    Ok(Message { sorte: SorteCourriel::AvertissementViolation, destinataire, sujet: "Incident de sécurité sur vos données".to_string(), corps })
}

/// Un message prêt à déposer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub sorte: SorteCourriel,
    pub destinataire: Adresse,
    pub sujet: String,
    pub corps: String,
}

/// Le message d'une sorte, depuis son **gabarit fixe**. `base` est l'adresse publique du service
/// (configuration, jamais la requête) ; `secret` le jeton du lien, 64 caractères hexadécimaux.
/// Toute autre forme est refusée : un tiers ne peut rien glisser dans le texte.
pub fn message(sorte: SorteCourriel, destinataire: Adresse, base: &str, secret: &str) -> Result<Message, RepoError> {
    if secret.len() != 64 || !secret.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(RepoError("jeton de lien mal formé".into()));
    }
    let base = base_valide(base)?;
    let (sujet, chemin, intro, duree) = match sorte {
        SorteCourriel::Confirmation => (
            "Confirmez votre adresse",
            "app/confirmer/",
            "Pour confirmer votre adresse et choisir votre mot de passe, ouvrez ce lien :",
            "24 heures",
        ),
        SorteCourriel::NouveauMotDePasse => (
            "Choisir un nouveau mot de passe",
            "app/mot-de-passe/",
            "Pour choisir un nouveau mot de passe, ouvrez ce lien :",
            "une heure",
        ),
        SorteCourriel::CompteExistant | SorteCourriel::CodeReponse | SorteCourriel::RemiseDocument | SorteCourriel::AvertissementViolation => return Err(RepoError("ce message ne porte pas de lien".into())),
    };
    let corps = format!(
        "Bonjour,\n\n{intro}\n\n{base}/{chemin}#{secret}\n\nCe lien est personnel, utilisable une seule fois, valable {duree}.\nSi vous n'êtes pas à l'origine de cette demande, ignorez ce message.\n\nDevis-Factures\n"
    );
    Ok(Message { sorte, destinataire, sujet: sujet.to_string(), corps })
}

/// Port de la file des courriels.
pub trait BoiteEnvoi {
    /// Dépose un message pour le compte, seul (sa propre transaction du propriétaire). Les
    /// adaptateurs offrent aussi le dépôt **dans** une transaction ouverte par une écriture métier.
    async fn deposer(&self, compte_id: &str, message: &Message) -> Result<String, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a() -> Adresse {
        Adresse::new("awa@exemple.invalid").unwrap()
    }
    const S: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test] // @happy — un gabarit par sorte, le lien inséré après le # (jamais envoyé au serveur avec la page)
    fn gabarit() {
        let m = message(SorteCourriel::Confirmation, a(), "https://devis.exemple.invalid/", S).unwrap();
        assert_eq!(m.sujet, "Confirmez votre adresse");
        assert!(m.corps.contains(&format!("https://devis.exemple.invalid/app/confirmer/#{S}")));
        assert!(message(SorteCourriel::NouveauMotDePasse, a(), "https://x.invalid", S).unwrap().corps.contains("une heure"));
    }

    #[test] // @negative — jeton mal formé, adresse publique en clair ou piégée : refusés
    fn refus() {
        assert!(message(SorteCourriel::Confirmation, a(), "https://x.invalid", "court").is_err());
        assert!(message(SorteCourriel::Confirmation, a(), "http://x.invalid", S).is_err());
        assert!(message(SorteCourriel::Confirmation, a(), "https://x.invalid\nBcc: y@z", S).is_err());
    }

    #[test] // @happy — « un compte existe déjà » (1.1) : texte fixe, renvoie à la connexion, sans lien secret
    fn compte_existant() {
        let m = message_compte_existant(a(), "https://devis.exemple.invalid/").unwrap();
        assert_eq!(m.sorte.as_str(), "compte_existant");
        assert!(m.corps.contains("https://devis.exemple.invalid/app/connexion/") && m.corps.contains("Mot de passe oublié"));
        assert!(!m.corps.contains('#'), "aucun jeton dans ce message");
        let autre = message_compte_existant(Adresse::new("b@c.invalid").unwrap(), "https://devis.exemple.invalid").unwrap();
        assert_eq!(m.corps, autre.corps);
    }

    #[test] // @negative — adresse publique piégée refusée ; la sorte sans lien ne passe pas par `message`
    fn compte_existant_refus() {
        assert!(message_compte_existant(a(), "http://x.invalid").is_err());
        assert!(message_compte_existant(a(), "https://x.invalid/\r\nBcc: y@z").is_err());
        assert!(message(SorteCourriel::CompteExistant, a(), "https://x.invalid", S).is_err());
        assert!(base_valide("https://").is_err() && base_valide("ftp://x.invalid").is_err());
        assert_eq!(base_valide("http://[::1]:8080/").unwrap(), "http://[::1]:8080", "la machine même, en IPv6 (répétition du déploiement)");
    }

    #[test] // @security — le texte est fixe : seul le lien change d'un message à l'autre
    fn texte_fixe() {
        let autre = "f".repeat(64);
        let m1 = message(SorteCourriel::NouveauMotDePasse, a(), "https://x.invalid", S).unwrap();
        let m2 = message(SorteCourriel::NouveauMotDePasse, Adresse::new("b@c.invalid").unwrap(), "https://x.invalid", &autre).unwrap();
        assert_eq!(m1.corps.replace(S, ""), m2.corps.replace(&autre, ""));
        assert_eq!(m1.sujet, m2.sujet);
    }

    #[test] // story 8.1 — l'avertissement d'une violation : gabarit fixe, la référence seule, aucun lien ; référence piégée refusée
    fn avertissement_violation() {
        let m = message_violation(a(), "V-2026-001").unwrap();
        assert_eq!(m.sorte.as_str(), "avertissement_violation");
        assert!(m.corps.contains("V-2026-001") && !m.corps.contains("http") && !m.corps.contains('#'));
        let autre = message_violation(Adresse::new("b@c.invalid").unwrap(), "V-2026-002").unwrap();
        assert_eq!(m.corps.replace("V-2026-001", ""), autre.corps.replace("V-2026-002", ""), "texte fixe");
        assert_eq!(m.sujet, autre.sujet);
        assert!(!m.corps.chars().any(|c| c.is_ascii_digit() && !"V-2026-001".contains(c)), "aucun nombre : ni durée, ni nombre de lignes");
        for faux in ["", "a b", "x\nBcc: y@z", &"a".repeat(65), "réf"] {
            assert!(message_violation(a(), faux).is_err(), "{faux:?}");
        }
        assert!(message(SorteCourriel::AvertissementViolation, a(), "https://x.invalid", S).is_err());
    }

    #[test] // story 5.6 — le message du code : gabarit fixe, le code seul, aucun lien ; un code mal formé est refusé
    fn code_de_reponse() {
        let m = message_code(a(), "042917").unwrap();
        assert_eq!(m.sorte.as_str(), "code_reponse");
        assert!(m.corps.contains("\n042917\n") && !m.corps.contains("http") && !m.corps.contains('#'));
        for faux in ["42917", "0429171", "04291a", "042917\nBcc: y@z"] {
            assert!(message_code(a(), faux).is_err(), "{faux:?}");
        }
        assert!(message(SorteCourriel::CodeReponse, a(), "https://x.invalid", S).is_err());
    }
}
