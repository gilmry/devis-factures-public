//! Lecture des réglages de l'identité dans l'environnement (E68 ; ADR-005, amendement 2). Chaque
//! variable est facultative : absente ou vide, le défaut de l'ADR-005 vaut. Une valeur illisible
//! (pas un entier, zéro, hors bornes) ou un jeu incohérent fait **refuser le démarrage** (78), la
//! variable nommée.
use domaine::reglages::ReglagesIdentite;

/// Les variables, dans l'ordre d'AGENTS.md : nom, ce qu'elle règle.
pub const VARIABLES: [(&str, &str); 8] = [
    ("DF_SESSION_DUREE_S", "durée d'une session, glissante, en secondes"),
    ("DF_LIEN_CONFIRMATION_DUREE_S", "validité du lien de confirmation de l'adresse, en secondes"),
    ("DF_LIEN_MOT_DE_PASSE_DUREE_S", "validité du lien de nouveau mot de passe, en secondes"),
    ("DF_INSCRIPTION_ESPACEMENT_S", "espacement minimal de deux messages d'inscription pour une adresse, en secondes"),
    ("DF_INSCRIPTION_ENVOIS_PAR_JOUR", "messages d'inscription au plus par adresse sur 24 heures"),
    ("DF_VERROU_ECHECS", "échecs de connexion avant le verrou"),
    ("DF_VERROU_INITIAL_S", "premier verrou, doublé à chaque échec de plus, en secondes"),
    ("DF_VERROU_MAX_S", "verrou le plus long, en secondes"),
];

/// Un entier positif écrit en chiffres, ou rien (variable absente ou vide).
fn entier(lire: &impl Fn(&str) -> Option<String>, nom: &str) -> Result<Option<u64>, String> {
    let Some(brut) = lire(nom) else { return Ok(None) };
    let t = brut.trim();
    if t.is_empty() {
        return Ok(None);
    }
    match t.parse::<u64>() {
        Ok(n) if n >= 1 && t.bytes().all(|b| b.is_ascii_digit()) => Ok(Some(n)),
        _ => Err(format!("{nom} illisible : un entier positif est attendu ({})", decrire(nom))),
    }
}

fn decrire(nom: &str) -> &'static str {
    VARIABLES.iter().find(|(n, _)| *n == nom).map(|(_, d)| *d).unwrap_or("")
}

/// Les réglages depuis une source de variables (l'environnement en service, une table en test).
pub fn depuis(lire: impl Fn(&str) -> Option<String>) -> Result<ReglagesIdentite, String> {
    let mut r = ReglagesIdentite::default();
    let duree = |nom: &str, cible: &mut i64| -> Result<(), String> {
        if let Some(n) = entier(&lire, nom)? {
            *cible = i64::try_from(n).ok().filter(|v| *v <= domaine::reglages::DUREE_MAX_S).ok_or_else(|| {
                format!("{nom} illisible : au plus {} secondes (dix ans)", domaine::reglages::DUREE_MAX_S)
            })?;
        }
        Ok(())
    };
    duree("DF_SESSION_DUREE_S", &mut r.session_duree_s)?;
    duree("DF_LIEN_CONFIRMATION_DUREE_S", &mut r.lien_confirmation_s)?;
    duree("DF_LIEN_MOT_DE_PASSE_DUREE_S", &mut r.lien_mot_de_passe_s)?;
    duree("DF_INSCRIPTION_ESPACEMENT_S", &mut r.envoi_espacement_s)?;
    duree("DF_VERROU_INITIAL_S", &mut r.verrou_initial_s)?;
    duree("DF_VERROU_MAX_S", &mut r.verrou_max_s)?;
    let nombre = |nom: &str| -> Result<Option<u64>, String> {
        match entier(&lire, nom)? {
            Some(n) if n > domaine::reglages::NOMBRE_MAX => {
                Err(format!("{nom} illisible : au plus {}", domaine::reglages::NOMBRE_MAX))
            }
            autre => Ok(autre),
        }
    };
    if let Some(n) = nombre("DF_INSCRIPTION_ENVOIS_PAR_JOUR")? {
        r.envois_par_jour = n as usize;
    }
    if let Some(n) = nombre("DF_VERROU_ECHECS")? {
        r.echecs_avant_verrou = n as u32;
    }
    r.verifier().map_err(|e| format!("réglages de l'identité incohérents : {e} (DF_VERROU_INITIAL_S, DF_VERROU_MAX_S…)"))?;
    Ok(r)
}

/// Les réglages depuis l'environnement du programme.
pub fn depuis_env() -> Result<ReglagesIdentite, String> {
    depuis(|nom| std::env::var(nom).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn avec(paires: &[(&str, &str)]) -> Result<ReglagesIdentite, String> {
        let t: HashMap<String, String> = paires.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        depuis(move |k| t.get(k).cloned())
    }

    #[test] // @happy — aucune variable : les défauts de l'ADR-005 ; chaque variable posée est prise
    fn happy_defauts_puis_valeurs() {
        assert_eq!(avec(&[]), Ok(ReglagesIdentite::ADR_005));
        let r = avec(&[
            ("DF_SESSION_DUREE_S", "43200"),
            ("DF_LIEN_CONFIRMATION_DUREE_S", "7200"),
            ("DF_LIEN_MOT_DE_PASSE_DUREE_S", "1800"),
            ("DF_INSCRIPTION_ESPACEMENT_S", "600"),
            ("DF_INSCRIPTION_ENVOIS_PAR_JOUR", "3"),
            ("DF_VERROU_ECHECS", "10"),
            ("DF_VERROU_INITIAL_S", "30"),
            ("DF_VERROU_MAX_S", "900"),
        ])
        .unwrap();
        assert_eq!(
            r,
            ReglagesIdentite {
                session_duree_s: 43200,
                lien_confirmation_s: 7200,
                lien_mot_de_passe_s: 1800,
                envoi_espacement_s: 600,
                envois_par_jour: 3,
                echecs_avant_verrou: 10,
                verrou_initial_s: 30,
                verrou_max_s: 900,
            }
        );
    }

    #[test] // @negative — valeur illisible : refus qui nomme la variable
    fn negative_valeur_illisible() {
        for (nom, valeur) in [
            ("DF_SESSION_DUREE_S", "trente jours"),
            ("DF_SESSION_DUREE_S", "0"),
            ("DF_LIEN_CONFIRMATION_DUREE_S", "-5"),
            ("DF_LIEN_MOT_DE_PASSE_DUREE_S", "1.5"),
            ("DF_INSCRIPTION_ENVOIS_PAR_JOUR", "cinq"),
            ("DF_VERROU_ECHECS", "+5"),
            ("DF_VERROU_MAX_S", "99999999999999999999999"),
        ] {
            let e = avec(&[(nom, valeur)]).unwrap_err();
            assert!(e.starts_with(&format!("{nom} illisible")), "{nom}={valeur} : {e}");
        }
    }

    #[test] // @edge — vide vaut absent (le .env d'exemple porte des valeurs vides) ; bornes ; incohérence
    fn edge_vide_bornes_et_coherence() {
        assert_eq!(avec(&[("DF_SESSION_DUREE_S", ""), ("DF_VERROU_ECHECS", "  ")]), Ok(ReglagesIdentite::ADR_005));
        assert_eq!(avec(&[("DF_SESSION_DUREE_S", " 60 ")]).unwrap().session_duree_s, 60);
        assert!(avec(&[("DF_SESSION_DUREE_S", &domaine::reglages::DUREE_MAX_S.to_string())]).is_ok());
        assert!(avec(&[("DF_SESSION_DUREE_S", &(domaine::reglages::DUREE_MAX_S + 1).to_string())]).unwrap_err().contains("dix ans"));
        assert!(avec(&[("DF_VERROU_ECHECS", "1001")]).unwrap_err().starts_with("DF_VERROU_ECHECS illisible"));
        assert!(avec(&[("DF_VERROU_INITIAL_S", "7200")]).unwrap_err().contains("incohérents"));
    }

    #[test] // @security — le refus ne recopie pas la valeur reçue (elle pourrait être un secret mal placé)
    fn security_refus_sans_la_valeur() {
        let e = avec(&[("DF_SESSION_DUREE_S", "mot-de-passe-colle-ici")]).unwrap_err();
        assert!(!e.contains("mot-de-passe-colle-ici"), "{e}");
        assert_eq!(VARIABLES.len(), 8);
        assert!(VARIABLES.iter().all(|(n, _)| n.starts_with("DF_")));
    }
}
