//! Réglages de l'identité (E68 ; ADR-005, amendement 2 : « chacun un réglage de l'environnement ») :
//! durées et plafonds. Le domaine porte les valeurs, leurs défauts (ceux de l'ADR-005) et leur
//! cohérence ; la lecture de l'environnement est faite par le programme (`df_http::reglages`), qui
//! les **installe une fois, au démarrage**, avant toute requête. Sans installation (tests), les
//! défauts valent.
use std::sync::OnceLock;

/// Durées (secondes) et plafonds de l'identité.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReglagesIdentite {
    /// Durée d'une session, glissante (défaut : 30 jours, O9).
    pub session_duree_s: i64,
    /// Validité du lien de confirmation de l'adresse (défaut : 24 heures).
    pub lien_confirmation_s: i64,
    /// Validité du lien de nouveau mot de passe (défaut : une heure).
    pub lien_mot_de_passe_s: i64,
    /// Espacement minimal de deux messages d'inscription pour une adresse (défaut : 15 minutes).
    pub envoi_espacement_s: i64,
    /// Messages d'inscription au plus par adresse sur 24 heures glissantes (défaut : 5).
    pub envois_par_jour: usize,
    /// Échecs de connexion avant le verrou (défaut : 5).
    pub echecs_avant_verrou: u32,
    /// Premier verrou, doublé à chaque échec de plus (défaut : une minute).
    pub verrou_initial_s: i64,
    /// Verrou le plus long (défaut : une heure).
    pub verrou_max_s: i64,
}

/// Plus longue durée acceptée pour un réglage : dix ans (au-delà, une faute de frappe).
pub const DUREE_MAX_S: i64 = 10 * 365 * 24 * 3600;
/// Plus grand nombre accepté pour un plafond.
pub const NOMBRE_MAX: u64 = 1000;

impl ReglagesIdentite {
    /// Les valeurs de l'ADR-005 (amendement 2) et du défaut O9.
    pub const ADR_005: Self = Self {
        session_duree_s: 30 * 24 * 3600,
        lien_confirmation_s: 24 * 3600,
        lien_mot_de_passe_s: 3600,
        envoi_espacement_s: 15 * 60,
        envois_par_jour: 5,
        echecs_avant_verrou: 5,
        verrou_initial_s: 60,
        verrou_max_s: 3600,
    };

    /// Cohérence d'un jeu de réglages : chaque valeur au moins 1 et dans ses bornes, et un premier
    /// verrou qui ne dépasse pas le plus long. Rend la règle non tenue.
    pub fn verifier(&self) -> Result<(), String> {
        let durees = [
            ("durée de session", self.session_duree_s),
            ("validité du lien de confirmation", self.lien_confirmation_s),
            ("validité du lien de nouveau mot de passe", self.lien_mot_de_passe_s),
            ("espacement des messages d'inscription", self.envoi_espacement_s),
            ("premier verrou", self.verrou_initial_s),
            ("verrou le plus long", self.verrou_max_s),
        ];
        for (nom, v) in durees {
            if !(1..=DUREE_MAX_S).contains(&v) {
                return Err(format!("{nom} : de 1 à {DUREE_MAX_S} secondes"));
            }
        }
        let nombres = [("messages d'inscription par jour", self.envois_par_jour as u64), ("échecs avant le verrou", self.echecs_avant_verrou as u64)];
        for (nom, v) in nombres {
            if !(1..=NOMBRE_MAX).contains(&v) {
                return Err(format!("{nom} : de 1 à {NOMBRE_MAX}"));
            }
        }
        if self.verrou_initial_s > self.verrou_max_s {
            return Err("le premier verrou dépasse le verrou le plus long".into());
        }
        Ok(())
    }

    /// Une session utilisée est prolongée au plus une fois par pas : une heure, ou le 720e de la
    /// durée si elle est courte (30 jours : une heure), une seconde au moins.
    pub fn pas_de_prolongation_s(&self) -> i64 {
        (self.session_duree_s / 720).clamp(1, 3600)
    }

    /// Durée du verrou après `echecs` échecs (à partir du seuil) : le premier verrou, doublé à
    /// chaque échec de plus, plafonné au plus long ; sans débordement.
    pub fn duree_du_verrou(&self, echecs: u32) -> i64 {
        let rang = echecs.saturating_sub(self.echecs_avant_verrou).min(30);
        self.verrou_initial_s.saturating_mul(1i64 << rang).min(self.verrou_max_s)
    }
}

impl Default for ReglagesIdentite {
    fn default() -> Self {
        Self::ADR_005
    }
}

static ACTUELS: OnceLock<ReglagesIdentite> = OnceLock::new();

/// Installe les réglages du programme, une seule fois, au démarrage. Un jeu incohérent est refusé ;
/// une seconde installation aussi (les réglages ne changent pas en cours de route).
pub fn installer(reglages: ReglagesIdentite) -> Result<(), String> {
    reglages.verifier()?;
    ACTUELS.set(reglages).map_err(|_| "réglages de l'identité déjà installés".to_string())
}

/// Les réglages en vigueur : ceux installés au démarrage, sinon les défauts de l'ADR-005.
pub fn identite() -> &'static ReglagesIdentite {
    ACTUELS.get_or_init(ReglagesIdentite::default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy — les défauts sont ceux de l'ADR-005 et ils sont cohérents
    fn happy_defauts_de_l_adr() {
        let r = ReglagesIdentite::default();
        assert_eq!((r.session_duree_s, r.lien_confirmation_s, r.lien_mot_de_passe_s), (2_592_000, 86_400, 3600));
        assert_eq!((r.envoi_espacement_s, r.envois_par_jour), (900, 5));
        assert_eq!((r.echecs_avant_verrou, r.verrou_initial_s, r.verrou_max_s), (5, 60, 3600));
        assert_eq!(r.verifier(), Ok(()));
        assert_eq!(r.pas_de_prolongation_s(), 3600);
    }

    #[test] // @negative — valeur nulle, hors bornes, ou premier verrou plus long que le dernier : refus nommé
    fn negative_reglages_incoherents() {
        let base = ReglagesIdentite::default();
        let r = ReglagesIdentite { session_duree_s: 0, ..base };
        assert!(r.verifier().unwrap_err().contains("durée de session"));
        let r = ReglagesIdentite { envois_par_jour: 0, ..base };
        assert!(r.verifier().unwrap_err().contains("par jour"));
        let r = ReglagesIdentite { lien_confirmation_s: DUREE_MAX_S + 1, ..base };
        assert!(r.verifier().is_err());
        let r = ReglagesIdentite { verrou_initial_s: 7200, ..base };
        assert!(r.verifier().unwrap_err().contains("premier verrou"));
    }

    #[test] // @edge — verrou doublé puis plafonné, sans débordement même avec de grandes valeurs
    fn edge_duree_du_verrou() {
        let r = ReglagesIdentite::default();
        assert_eq!([5, 6, 7, 11, 12, 40].map(|e| r.duree_du_verrou(e)), [60, 120, 240, 3600, 3600, 3600]);
        let grand = ReglagesIdentite { verrou_initial_s: DUREE_MAX_S, verrou_max_s: DUREE_MAX_S, ..r };
        assert_eq!(grand.duree_du_verrou(u32::MAX), DUREE_MAX_S);
        let court = ReglagesIdentite { session_duree_s: 60, ..r };
        assert_eq!(court.pas_de_prolongation_s(), 1);
    }

    #[test] // @security — une seconde installation est refusée : les réglages ne changent pas en route
    fn security_installation_unique() {
        let r = ReglagesIdentite::default();
        let premiere = installer(r);
        assert!(premiere.is_ok() || premiere == Err("réglages de l'identité déjà installés".to_string()));
        assert_eq!(installer(r), Err("réglages de l'identité déjà installés".into()));
        assert_eq!(*identite(), r);
        assert!(installer(ReglagesIdentite { session_duree_s: 0, ..r }).unwrap_err().contains("durée de session"));
    }
}
