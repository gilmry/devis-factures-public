//! Arithmétique exacte du cœur : un intermédiaire entier large (`i128`) et **un seul arrondi**, à
//! la fin, selon la règle qu'on lui donne (ADR-016, point 4). Aucun nombre flottant.

/// Règle d'arrondi d'un résultat exact vers l'unité mineure. Le profil dit laquelle s'applique ;
/// à défaut, le défaut du socle (S0.16) la nomme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeArrondi {
    /// Au plus proche ; la demie s'éloigne de zéro (12,5 → 13 ; −12,5 → −13).
    AuPlusProcheDemieLoinDeZero,
    /// Vers zéro (12,9 → 12 ; −12,9 → −12).
    Troncature,
}

/// `numerateur / denominateur`, arrondi une fois. `denominateur` est strictement positif.
pub(crate) fn diviser_arrondi(numerateur: i128, denominateur: i128, mode: ModeArrondi) -> Option<i128> {
    if denominateur <= 0 {
        return None;
    }
    let quotient = numerateur / denominateur; // vers zéro
    let reste = numerateur % denominateur;
    Some(match mode {
        ModeArrondi::Troncature => quotient,
        ModeArrondi::AuPlusProcheDemieLoinDeZero => {
            if reste.checked_abs()?.checked_mul(2)? >= denominateur {
                quotient + numerateur.signum()
            } else {
                quotient
            }
        }
    })
}

/// 10 puissance `n`, pour les échelles bornées du cœur (au plus 6).
pub(crate) fn puissance_de_dix(n: u8) -> i128 {
    10i128.pow(n as u32)
}

/// Lit un décimal positif écrit `entier[(,|.)fraction]`, sans signe, sans exposant. Rend la
/// mantisse et l'échelle, ou `None` si le texte n'a pas cette forme ; les bornes de chiffres sont
/// contrôlées **avant** toute conversion, pour qu'un texte démesuré ne déborde jamais.
pub(crate) fn lire_decimal(texte: &str, max_entier: usize, max_fraction: usize) -> Result<(u64, u8), Lecture> {
    let (entier, fraction) = match texte.find([',', '.']) {
        Some(i) => (&texte[..i], Some(&texte[i + 1..])),
        None => (texte, None),
    };
    let chiffres = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !chiffres(entier) || fraction.is_some_and(|f| !chiffres(f)) {
        return Err(Lecture::MalForme);
    }
    let entier_utile = entier.trim_start_matches('0');
    let fraction = fraction.unwrap_or("");
    if entier_utile.len() > max_entier || fraction.len() > max_fraction {
        return Err(Lecture::HorsBornes);
    }
    let mut mantisse: u64 = 0;
    for b in entier_utile.bytes().chain(fraction.bytes()) {
        mantisse = mantisse.checked_mul(10).and_then(|m| m.checked_add((b - b'0') as u64)).ok_or(Lecture::HorsBornes)?;
    }
    Ok((mantisse, fraction.len() as u8))
}

pub(crate) enum Lecture {
    MalForme,
    HorsBornes,
}

/// Écrit `mantisse` à l'échelle `echelle` (séparateur « . »), zéros de la fraction gardés.
pub(crate) fn ecrire_decimal(mantisse: u64, echelle: u8, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    if echelle == 0 {
        return write!(f, "{mantisse}");
    }
    let p = 10u64.pow(echelle as u32);
    write!(f, "{}.{:0w$}", mantisse / p, mantisse % p, w = echelle as usize)
}
