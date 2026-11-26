//! Calcul sur les dates calendaires (stories 5.7, 1.6) : ajouter des jours, ajouter des mois. Le cœur
//! porte la date (`DateCalendaire`), pas son arithmétique : elle vit ici, en bibliothèque standard
//! seule, sans horloge ni fuseau (la date du jour est donnée par l'appelant, au fuseau du profil).
use coeur::commun::DateCalendaire;

/// Nombre de jours depuis le 1970-01-01 (calendrier grégorien proleptique).
fn jours_depuis_l_origine(d: DateCalendaire) -> i64 {
    let (a, m, j) = (i64::from(d.annee()), i64::from(d.mois()), i64::from(d.jour()));
    let a = if m <= 2 { a - 1 } else { a };
    let ere = a.div_euclid(400);
    let annee_de_l_ere = a.rem_euclid(400);
    let jour_de_l_annee = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + j - 1;
    let jour_de_l_ere = annee_de_l_ere * 365 + annee_de_l_ere / 4 - annee_de_l_ere / 100 + jour_de_l_annee;
    ere * 146_097 + jour_de_l_ere - 719_468
}

fn date_du_rang(rang: i64) -> Option<DateCalendaire> {
    let z = rang + 719_468;
    let ere = z.div_euclid(146_097);
    let jour_de_l_ere = z.rem_euclid(146_097);
    let annee_de_l_ere = (jour_de_l_ere - jour_de_l_ere / 1460 + jour_de_l_ere / 36_524 - jour_de_l_ere / 146_096) / 365;
    let jour_de_l_annee = jour_de_l_ere - (365 * annee_de_l_ere + annee_de_l_ere / 4 - annee_de_l_ere / 100);
    let mp = (5 * jour_de_l_annee + 2) / 153;
    let j = jour_de_l_annee - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let a = annee_de_l_ere + ere * 400 + i64::from(m <= 2);
    ecrire(a, m, j)
}

fn ecrire(a: i64, m: i64, j: i64) -> Option<DateCalendaire> {
    if !(1..=9999).contains(&a) {
        return None;
    }
    DateCalendaire::analyser(&format!("{a:04}-{m:02}-{j:02}")).ok()
}

/// Le nombre de jours de `du` à `au`, **bornes comprises** (story 7.5) : le même jour compte un jour ;
/// une fin avant le début rend zéro ou un nombre négatif.
pub fn jours_compris(du: DateCalendaire, au: DateCalendaire) -> i64 {
    jours_depuis_l_origine(au) - jours_depuis_l_origine(du) + 1
}

/// La date `jours` jours après `d` ; `None` si elle sort du calendrier porté (années 1 à 9999).
pub fn plus_jours(d: DateCalendaire, jours: u32) -> Option<DateCalendaire> {
    date_du_rang(jours_depuis_l_origine(d) + i64::from(jours))
}

/// La date `jours` jours avant `d` (story 7.5) ; `None` si elle sort du calendrier porté.
pub fn moins_jours(d: DateCalendaire, jours: u32) -> Option<DateCalendaire> {
    date_du_rang(jours_depuis_l_origine(d) - i64::from(jours))
}

/// La date `mois` mois après `d`, au même quantième ; un quantième qui n'existe pas dans le mois
/// d'arrivée (le 31 d'un mois de 30 jours, le 29 février d'une année ordinaire) est ramené au
/// **dernier jour de ce mois**. `None` si la date sort du calendrier porté.
pub fn plus_mois(d: DateCalendaire, mois: u32) -> Option<DateCalendaire> {
    let total = i64::from(d.annee()) * 12 + i64::from(d.mois()) - 1 + i64::from(mois);
    let (a, m) = (total.div_euclid(12), total.rem_euclid(12) + 1);
    (28..=i64::from(d.jour())).rev().chain(std::iter::once(i64::from(d.jour()))).find_map(|j| ecrire(a, m, j)).filter(|_| (1..=9999).contains(&a))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(t: &str) -> DateCalendaire {
        DateCalendaire::analyser(t).unwrap()
    }

    #[test] // @happy @edge — story 7.5 : jours comptés bornes comprises (bissextile, à l'envers) ; jours retranchés
    fn jours_compris_et_retranches() {
        assert_eq!(jours_compris(j("2026-11-01"), j("2026-11-30")), 30);
        assert_eq!(jours_compris(j("2026-11-23"), j("2026-11-23")), 1);
        assert_eq!(jours_compris(j("2028-01-01"), j("2028-12-31")), 366);
        assert_eq!(jours_compris(j("2027-01-01"), j("2027-12-31")), 365);
        assert_eq!(jours_compris(j("2026-11-23"), j("2026-11-22")), 0);
        assert_eq!(moins_jours(j("2026-03-01"), 1), Some(j("2026-02-28")));
        assert_eq!(moins_jours(j("2028-03-01"), 1), Some(j("2028-02-29")));
        assert_eq!(moins_jours(j("0001-01-01"), 1), None);
    }

    #[test] // @happy — trente jours plus tard ; douze mois plus tard
    fn happy_jours_et_mois() {
        assert_eq!(plus_jours(j("2026-11-23"), 30), Some(j("2026-12-23")));
        assert_eq!(plus_jours(j("2026-11-23"), 0), Some(j("2026-11-23")));
        assert_eq!(plus_mois(j("2026-11-23"), 12), Some(j("2027-11-23")));
        assert_eq!(plus_mois(j("2026-11-23"), 120), Some(j("2036-11-23")));
    }

    #[test] // @negative — une date qui sortirait du calendrier porté : rien, jamais une date fausse
    fn negative_hors_calendrier() {
        assert_eq!(plus_jours(j("9999-12-31"), 1), None);
        assert_eq!(plus_mois(j("9999-12-01"), 1), None);
        assert_eq!(plus_mois(j("9990-01-31"), u32::MAX), None);
    }

    #[test] // @edge — passage d'année, année bissextile, quantième absent du mois d'arrivée
    fn edge_fins_de_mois() {
        assert_eq!(plus_jours(j("2026-12-31"), 1), Some(j("2027-01-01")));
        assert_eq!(plus_jours(j("2028-02-28"), 1), Some(j("2028-02-29")));
        assert_eq!(plus_jours(j("2027-02-28"), 1), Some(j("2027-03-01")));
        assert_eq!(plus_jours(j("2000-01-01"), 366), Some(j("2001-01-01")));
        assert_eq!(plus_mois(j("2026-01-31"), 1), Some(j("2026-02-28")));
        assert_eq!(plus_mois(j("2028-01-31"), 1), Some(j("2028-02-29")));
        assert_eq!(plus_mois(j("2028-02-29"), 12), Some(j("2029-02-28")));
        assert_eq!(plus_mois(j("2026-10-31"), 1), Some(j("2026-11-30")));
        assert_eq!(plus_mois(j("2026-12-15"), 1), Some(j("2027-01-15")));
        assert_eq!(plus_mois(j("2026-05-31"), 0), Some(j("2026-05-31")));
    }

    #[test] // @security — l'aller par les jours revient par le rang : aucune dérive sur quatre siècles
    fn security_sans_derive() {
        let mut d = j("1900-01-01");
        for _ in 0..1500 {
            let suivant = plus_jours(d, 97).unwrap();
            assert!(suivant > d, "{d} → {suivant}");
            assert_eq!(jours_depuis_l_origine(suivant) - jours_depuis_l_origine(d), 97);
            d = suivant;
        }
        assert_eq!(jours_depuis_l_origine(j("1970-01-01")), 0);
        assert_eq!(jours_depuis_l_origine(j("2000-03-01")), 11_017);
    }
}
