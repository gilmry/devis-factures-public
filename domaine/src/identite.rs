//! Identité (S0.8) — **Rust pur**. Un compte = une personne (ADR-005) : son adresse, l'empreinte de
//! son mot de passe, son état, son verrou. Ni établissement, ni invitation, ni rôle, ni second
//! facteur (ADR-015, point 3). Règles écrites à neuf sur le modèle du domaine de Carnet
//! (`domaine/src/compte.rs` : verrou après 5 échecs, de plus en plus long ; mot de passe de 12 à
//! 128 caractères) ; ce fichier n'en recopie rien d'autre.
#![allow(async_fn_in_trait)]

use crate::RepoError;

pub const MOT_DE_PASSE_MIN: usize = 12;
pub const MOT_DE_PASSE_MAX: usize = 128;
/// Longueur maximale d'une adresse électronique, **en octets** (RFC 5321 : 254 ; architecture,
/// « Longueurs maximales des textes » : seule exception au compte en caractères).
pub const ADRESSE_MAX: usize = 254;
/// Défauts du verrou (ADR-005) ; les valeurs en vigueur sont des réglages (E68, `crate::reglages`).
pub const ECHECS_AVANT_VERROU: u32 = crate::reglages::ReglagesIdentite::ADR_005.echecs_avant_verrou;
/// Premier verrouillage (secondes), doublé à chaque échec de plus, plafonné à une heure.
pub const VERROU_INITIAL_S: i64 = crate::reglages::ReglagesIdentite::ADR_005.verrou_initial_s;
pub const VERROU_MAX_S: i64 = crate::reglages::ReglagesIdentite::ADR_005.verrou_max_s;

/// Adresse électronique **normalisée** (espaces retirés, minuscules) : c'est la clé du compte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adresse(String);

impl Adresse {
    pub fn new(brute: &str) -> Result<Self, Vec<String>> {
        let a = brute.trim().to_lowercase();
        let (locale, domaine) = a.split_once('@').unwrap_or(("", ""));
        let valide = !locale.is_empty()
            && domaine.contains('.')
            && !domaine.starts_with('.')
            && !domaine.ends_with('.')
            && !a[locale.len() + 1..].contains('@')
            && a.len() <= ADRESSE_MAX
            && !a.chars().any(|c| c.is_whitespace() || c.is_control());
        if valide { Ok(Self(a)) } else { Err(vec!["L'adresse électronique n'est pas valide.".to_string()]) }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Règle du mot de passe : de 12 à 128 caractères (comptés en caractères, pas en octets).
pub fn valider_mot_de_passe(mdp: &str) -> Result<(), Vec<String>> {
    let n = mdp.chars().count();
    if n < MOT_DE_PASSE_MIN {
        return Err(vec![format!("Le mot de passe doit compter au moins {MOT_DE_PASSE_MIN} caractères.")]);
    }
    if n > MOT_DE_PASSE_MAX {
        return Err(vec![format!("Le mot de passe ne peut dépasser {MOT_DE_PASSE_MAX} caractères.")]);
    }
    Ok(())
}

/// États d'un compte (ADR-005 et ADR-017) : en attente de confirmation, actif, fermé (définitif).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatCompte {
    EnAttente,
    Actif,
    Ferme,
}

impl EtatCompte {
    pub fn as_str(&self) -> &'static str {
        match self {
            EtatCompte::EnAttente => "en_attente",
            EtatCompte::Actif => "actif",
            EtatCompte::Ferme => "ferme",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "en_attente" => Some(EtatCompte::EnAttente),
            "actif" => Some(EtatCompte::Actif),
            "ferme" => Some(EtatCompte::Ferme),
            _ => None,
        }
    }
}

/// Un compte. L'empreinte du mot de passe n'en fait pas partie : elle ne sort du dépôt que pour la
/// vérification, jamais vers une vue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compte {
    pub id: String,
    pub adresse: Adresse,
    pub etat: EtatCompte,
    pub echecs: u32,
    pub verrouille_jusqua: Option<i64>,
}

impl Compte {
    pub fn est_verrouille(&self, maintenant: i64) -> bool {
        self.verrouille_jusqua.is_some_and(|f| maintenant < f)
    }

    /// Échec de connexion : à partir du 5e, verrou d'une minute, puis 2, 4… plafonné à une heure
    /// (défauts de l'ADR-005 ; réglages en vigueur : `crate::reglages`, E68).
    pub fn echec(&mut self, maintenant: i64) {
        let r = crate::reglages::identite();
        self.echecs = self.echecs.saturating_add(1);
        if self.echecs >= r.echecs_avant_verrou {
            self.verrouille_jusqua = Some(maintenant.saturating_add(r.duree_du_verrou(self.echecs)));
        }
    }

    /// Connexion réussie, ou mot de passe choisi par un lien : le compteur et le verrou tombent.
    pub fn succes(&mut self) {
        self.echecs = 0;
        self.verrouille_jusqua = None;
    }

    pub fn peut_se_connecter(&self) -> bool {
        self.etat == EtatCompte::Actif
    }
}

/// État d'une session : une seule valeur aujourd'hui ; la colonne garde la place du second facteur
/// sans rupture du contrat (ADR-014).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatSession {
    Complete,
}

impl EtatSession {
    pub fn as_str(&self) -> &'static str {
        "complete"
    }
    pub fn parse(s: &str) -> Option<Self> {
        (s == "complete").then_some(EtatSession::Complete)
    }
}

/// Une session lue par l'empreinte de son secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: String,
    pub compte_id: String,
    pub etat: EtatSession,
    pub expire_le: i64,
}

/// Usage d'un lien à usage unique (ADR-005) : confirmer l'adresse, choisir un nouveau mot de passe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageLien {
    Confirmation,
    NouveauMotDePasse,
}

impl UsageLien {
    pub fn as_str(&self) -> &'static str {
        match self {
            UsageLien::Confirmation => "confirmation",
            UsageLien::NouveauMotDePasse => "nouveau_mot_de_passe",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "confirmation" => Some(UsageLien::Confirmation),
            "nouveau_mot_de_passe" => Some(UsageLien::NouveauMotDePasse),
            _ => None,
        }
    }
}

// --- Ports (implémentés par les adaptateurs) ---------------------------------------------------

/// Dépôt des comptes. Table **globale** (le compte est la racine, ADR-015 point 4).
pub trait DepotComptes {
    /// Le compte d'une adresse et l'empreinte de son mot de passe.
    async fn par_adresse(&self, adresse: &Adresse) -> Result<Option<(Compte, Option<String>)>, RepoError>;
    async fn par_id(&self, id: &str) -> Result<Option<Compte>, RepoError>;
    /// Échec de connexion, **atomique** (le compte est relu et verrouillé dans la même transaction) :
    /// deux échecs au même instant comptent pour deux.
    async fn noter_echec(&self, id: &str, maintenant: i64) -> Result<(), RepoError>;
    async fn noter_succes(&self, id: &str) -> Result<(), RepoError>;
    /// Nouveau mot de passe : empreinte remplacée, verrou levé, sessions du compte fermées.
    async fn changer_mot_de_passe(&self, id: &str, empreinte: &str, maintenant: i64) -> Result<(), RepoError>;
}

/// Sessions : seule l'empreinte du secret est gardée.
pub trait Sessions {
    /// Ouvre une session ; rend le **secret** (32 octets en hexadécimal), remis une seule fois.
    async fn ouvrir(&self, compte_id: &str, maintenant: i64, expire_le: i64) -> Result<String, RepoError>;
    /// La session vivante d'un secret (ni fermée, ni échue).
    async fn resoudre(&self, secret: &str, maintenant: i64) -> Result<Option<Session>, RepoError>;
    /// Repousse l'échéance (session glissante).
    async fn prolonger(&self, id: &str, expire_le: i64) -> Result<(), RepoError>;
    async fn fermer(&self, id: &str, maintenant: i64) -> Result<(), RepoError>;
}

/// Liens à usage unique : seule l'empreinte du secret est gardée.
pub trait LiensUniques {
    /// Crée un lien ; rend le **secret**, remis une seule fois (dans un courriel, S0.10).
    async fn creer(&self, compte_id: &str, usage: UsageLien, maintenant: i64, expire_le: i64) -> Result<String, RepoError>;
    /// Consomme le lien d'un secret, **une seule fois** : rend le compte si le lien existe, a cet
    /// usage, n'est ni utilisé ni échu ; le marque utilisé dans la même écriture.
    async fn consommer(&self, secret: &str, usage: UsageLien, maintenant: i64) -> Result<Option<String>, RepoError>;
}

/// Hachage des mots de passe (Argon2id côté adaptateur). **Asynchrone** : le calcul est long
/// (des dizaines de millisecondes) ; l'adaptateur le fait hors du fil qui sert les requêtes.
pub trait Hacheur {
    async fn hacher(&self, mdp: &str) -> Result<String, RepoError>;
    /// Vérifie un mot de passe ; sans empreinte (compte inconnu), fait une **vérification factice**
    /// de même coût et rend `false`.
    async fn verifier(&self, mdp: &str, empreinte: Option<&str>) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compte() -> Compte {
        Compte { id: "c".into(), adresse: Adresse::new("a@b.ne").unwrap(), etat: EtatCompte::Actif, echecs: 0, verrouille_jusqua: None }
    }

    #[test] // @happy — adresse normalisée ; mot de passe de 12 à 128 caractères
    fn adresse_et_mot_de_passe() {
        assert_eq!(Adresse::new("  Awa@Exemple.INVALID ").unwrap().as_str(), "awa@exemple.invalid");
        assert!(valider_mot_de_passe(&"a".repeat(12)).is_ok());
        assert!(valider_mot_de_passe(&"é".repeat(128)).is_ok());
    }

    #[test] // @negative — adresse mal formée ; mot de passe trop court ou trop long
    fn refus() {
        for a in ["", "sans-arobase", "@b.ne", "a@", "a@b", "a@.ne", "a@b.ne.", "a b@c.ne", "a@b@c.ne"] {
            assert!(Adresse::new(a).is_err(), "{a}");
        }
        assert!(valider_mot_de_passe(&"a".repeat(11)).is_err());
        assert!(valider_mot_de_passe(&"a".repeat(129)).is_err());
    }

    #[test] // @edge — adresse très longue : 254 octets au plus (story 1.1), comptés en octets
    fn adresse_longue() {
        let locale = |n: usize| format!("{}@exemple.invalid", "a".repeat(n));
        assert!(Adresse::new(&locale(254 - "@exemple.invalid".len())).is_ok());
        assert!(Adresse::new(&locale(255 - "@exemple.invalid".len())).is_err());
        let accents = format!("{}@exemple.invalid", "é".repeat(120));
        assert!(accents.chars().count() < 254 && accents.len() > 254);
        assert!(Adresse::new(&accents).is_err(), "254 octets, pas 254 caractères");
    }

    #[test] // @edge — verrou au 5e échec, de plus en plus long, plafonné à une heure ; levé au succès
    fn verrou_progressif() {
        let mut c = compte();
        for _ in 0..4 {
            c.echec(1000);
        }
        assert!(!c.est_verrouille(1000));
        c.echec(1000);
        assert_eq!(c.verrouille_jusqua, Some(1060));
        c.echec(1000);
        assert_eq!(c.verrouille_jusqua, Some(1120));
        for _ in 0..20 {
            c.echec(1000);
        }
        assert_eq!(c.verrouille_jusqua, Some(1000 + VERROU_MAX_S));
        assert!(c.est_verrouille(1000 + VERROU_MAX_S - 1) && !c.est_verrouille(1000 + VERROU_MAX_S));
        c.succes();
        assert_eq!((c.echecs, c.verrouille_jusqua), (0, None));
    }

    #[test] // @security — seul un compte actif peut se connecter ; états relus tels quels
    fn etats() {
        let mut c = compte();
        for e in [EtatCompte::EnAttente, EtatCompte::Ferme] {
            c.etat = e;
            assert!(!c.peut_se_connecter());
            assert_eq!(EtatCompte::parse(e.as_str()), Some(e));
        }
        assert_eq!(EtatCompte::parse("direction"), None);
        assert_eq!(EtatSession::parse("inconnu"), None);
    }
}
