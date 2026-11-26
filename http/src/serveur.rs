//! Réglages du serveur HTTP lus de l'environnement (banc de montée en charge, défaut 2 :
//! `docs/pilotage/montee-en-charge.md`).
//!
//! **`DF_HTTP_KEEP_ALIVE_S`** — durée, en secondes, pendant laquelle une connexion HTTP/1.1 reste
//! ouverte sans requête. Le défaut d'actix-http 3.13.5 est de 5 s : un client (ou le relais de
//! l'hébergeur) qui réutilise sa connexion après un silence de cet ordre l'envoie au moment où le
//! serveur la ferme ; un `POST` ou un `DELETE` échoue alors (« EOF »), sans être rejoué. La règle :
//! le serveur doit garder la connexion **plus longtemps** que ses clients, pour que ce soit toujours
//! le client qui la ferme. Défaut retenu : **120 s**, au-dessus des délais d'inactivité courants des
//! clients et des relais (hypothèses écrites dans le rapport du banc). `0` désactive le keep-alive
//! (une connexion par requête) ; absente ou vide : le défaut ; au-delà d'une heure, ou illisible :
//! refus de démarrer (78).
//!
//! `client_request_timeout` (5 s par défaut) n'est **pas** réglé : dans actix-http 3.13.5, il ne
//! borne que l'arrivée des en-têtes de la **première** requête d'une connexion
//! (`h1/dispatcher.rs`, minuteur armé une seule fois) ; il ne joue pas sur une connexion réutilisée.
use std::time::Duration;

/// Variable d'environnement du keep-alive.
pub const VARIABLE_KEEP_ALIVE: &str = "DF_HTTP_KEEP_ALIVE_S";
/// Défaut du keep-alive, en secondes.
pub const KEEP_ALIVE_DEFAUT_S: u64 = 120;
/// Plafond accepté, en secondes.
pub const KEEP_ALIVE_MAX_S: u64 = 3600;

/// Le keep-alive d'une valeur lue (absente ou vide : le défaut, comme les réglages de l'identité).
/// Le message d'erreur nomme la variable, jamais la valeur reçue.
pub fn keep_alive(valeur: Option<&str>) -> Result<Duration, String> {
    let v = valeur.map(str::trim).unwrap_or("");
    if v.is_empty() {
        return Ok(Duration::from_secs(KEEP_ALIVE_DEFAUT_S));
    }
    match v.parse::<u64>() {
        Ok(s) if s <= KEEP_ALIVE_MAX_S => Ok(Duration::from_secs(s)),
        _ => Err(format!("{VARIABLE_KEEP_ALIVE} invalide : un nombre entier de secondes, de 0 à {KEEP_ALIVE_MAX_S}, est attendu")),
    }
}

/// Le keep-alive lu de l'environnement.
pub fn keep_alive_depuis_env() -> Result<Duration, String> {
    keep_alive(std::env::var(VARIABLE_KEEP_ALIVE).ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy — absent ou vide : 120 s ; une valeur lue est prise telle quelle
    fn defaut_et_valeur() {
        assert_eq!(keep_alive(None), Ok(Duration::from_secs(120)));
        assert_eq!(keep_alive(Some("")), Ok(Duration::from_secs(120)));
        assert_eq!(keep_alive(Some("  ")), Ok(Duration::from_secs(120)));
        assert_eq!(keep_alive(Some("75")), Ok(Duration::from_secs(75)));
        assert_eq!(keep_alive(Some(" 3600 ")), Ok(Duration::from_secs(3600)));
    }

    #[test] // @edge — 0 désactive le keep-alive (actix ferme après chaque réponse)
    fn zero() {
        assert_eq!(keep_alive(Some("0")), Ok(Duration::ZERO));
    }

    #[test] // @negative — illisible ou trop grande : refus, qui nomme la variable sans la valeur
    fn refus() {
        for v in ["abc", "-1", "1.5", "3601", "99999999999999999999"] {
            let e = keep_alive(Some(v)).unwrap_err();
            assert!(e.contains(VARIABLE_KEEP_ALIVE), "{e}");
            assert!(!e.contains(v), "la valeur reçue n'est pas répétée : {e}");
        }
    }
}
