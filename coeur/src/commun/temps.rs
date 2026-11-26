//! Dates : `DateCalendaire` (jour du calendrier grégorien) et `Horodatage` (instant ISO 8601 avec
//! son décalage). Le cœur ne lit pas l'horloge et ne connaît aucun fuseau : la date calendaire
//! d'une émission lui est donnée (ADR-016, point 3, P14).
use super::ErreurCommun;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateCalendaire {
    annee: u16,
    mois: u8,
    jour: u8,
}

fn bissextile(a: u16) -> bool {
    (a % 4 == 0 && a % 100 != 0) || a % 400 == 0
}

fn nombre(s: &str) -> Option<u16> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

impl DateCalendaire {
    /// Accepte `AAAA-MM-JJ`, année de 0001 à 9999 ; refuse une date qui n'existe pas.
    pub fn analyser(texte: &str) -> Result<Self, ErreurCommun> {
        let p: Vec<&str> = texte.split('-').collect();
        let forme = p.len() == 3 && p[0].len() == 4 && p[1].len() == 2 && p[2].len() == 2;
        let (a, m, j) = match (forme, p.first().and_then(|s| nombre(s)), p.get(1).and_then(|s| nombre(s)), p.get(2).and_then(|s| nombre(s))) {
            (true, Some(a), Some(m), Some(j)) => (a, m, j),
            _ => return Err(ErreurCommun::DateImpossible),
        };
        Self::depuis(a, m as u8, j as u8).ok_or(ErreurCommun::DateImpossible)
    }

    fn depuis(annee: u16, mois: u8, jour: u8) -> Option<Self> {
        let jours = match mois {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if bissextile(annee) => 29,
            2 => 28,
            _ => return None,
        };
        (annee >= 1 && jour >= 1 && jour <= jours).then_some(Self { annee, mois, jour })
    }

    pub fn annee(&self) -> u16 {
        self.annee
    }
    pub fn mois(&self) -> u8 {
        self.mois
    }
    pub fn jour(&self) -> u8 {
        self.jour
    }
}

impl fmt::Display for DateCalendaire {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.annee, self.mois, self.jour)
    }
}

/// Instant écrit `AAAA-MM-JJTHH:MM:SS[.fraction](Z|±HH:MM)`, gardé tel quel (chaîne ISO 8601).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Horodatage {
    texte: String,
    date: DateCalendaire,
}

impl Horodatage {
    pub fn analyser(texte: &str) -> Result<Self, ErreurCommun> {
        let mal = ErreurCommun::HorodatageMalForme;
        let (date, reste) = texte.split_once('T').ok_or(mal.clone())?;
        let date = DateCalendaire::analyser(date).map_err(|_| mal.clone())?;
        let (heure, decalage) = if let Some(h) = reste.strip_suffix('Z') {
            (h, None)
        } else if reste.len() > 6 && matches!(reste.as_bytes()[reste.len() - 6], b'+' | b'-') {
            (&reste[..reste.len() - 6], Some(&reste[reste.len() - 5..]))
        } else {
            return Err(mal);
        };
        let (hms, fraction) = match heure.split_once('.') {
            Some((h, f)) => (h, Some(f)),
            None => (heure, None),
        };
        let deux = |s: &str, max: u16| s.len() == 2 && nombre(s).is_some_and(|n| n <= max);
        let h: Vec<&str> = hms.split(':').collect();
        let ok_hms = h.len() == 3 && deux(h[0], 23) && deux(h[1], 59) && deux(h[2], 59);
        let ok_fraction = fraction.is_none_or(|f| (1..=9).contains(&f.len()) && f.bytes().all(|b| b.is_ascii_digit()));
        let ok_decalage = decalage.is_none_or(|d| {
            let p: Vec<&str> = d.split(':').collect();
            p.len() == 2 && deux(p[0], 23) && deux(p[1], 59)
        });
        if !(ok_hms && ok_fraction && ok_decalage) {
            return Err(mal);
        }
        Ok(Self { texte: texte.to_string(), date })
    }

    pub fn as_str(&self) -> &str {
        &self.texte
    }

    /// La date écrite dans l'horodatage (celle de son décalage).
    pub fn date(&self) -> DateCalendaire {
        self.date
    }
}
