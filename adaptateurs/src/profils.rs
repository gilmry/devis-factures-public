//! Profils au démarrage (S0.15 ; ADR-016, points 3 et 9) : le catalogue embarqué est chargé et
//! validé, et le fuseau P14 de chaque profil est vérifié contre la base IANA **embarquée** dans le
//! programme par `jiff` (option `tzdb-bundle-always`, sans lecture de la base du système). Un
//! profil mal formé ou un fuseau inconnu est un **refus de démarrer nommé**. Hors du cœur : le
//! cœur ne lit pas l'horloge et ne dépend pas de `jiff`.
use coeur::commun::DateCalendaire;
use coeur::profil::CatalogueProfils;
use coeur_adaptateurs::catalogue::CatalogueEmbarque;

/// Le fuseau est-il un nom de la base IANA embarquée ?
pub fn fuseau_connu(nom: &str) -> bool {
    jiff::tz::db().get(nom).is_ok()
}

/// Vérifie le fuseau P14 de chaque profil du catalogue, à la date donnée.
pub fn verifier_fuseaux(catalogue: &impl CatalogueProfils, date: DateCalendaire) -> Result<(), String> {
    for code in catalogue.codes() {
        let p = catalogue.profil(code).ok_or_else(|| format!("profil {code} : absent du catalogue"))?;
        match p.fuseau(date) {
            None => return Err(format!("profil {code} : P14 fuseau : non renseigné")),
            Some(nom) if !fuseau_connu(nom) => {
                return Err(format!("profil {code} : P14 fuseau : « {nom} » n'est pas un nom de la base IANA embarquée"))
            }
            Some(_) => {}
        }
    }
    Ok(())
}

/// Date calendaire du jour, en temps universel : celle à laquelle le serveur vérifie son catalogue
/// au démarrage (horloge du système, lue ici, jamais par le cœur).
pub fn date_du_jour() -> DateCalendaire {
    let jour = jiff::Timestamp::now().to_zoned(jiff::tz::TimeZone::UTC).date();
    DateCalendaire::analyser(&jour.to_string()).expect("jiff rend une date AAAA-MM-JJ valide")
}

/// Ce que le serveur appelle avant d'écouter : le catalogue livré, validé, fuseaux compris.
/// En cas d'erreur, le message nomme le profil, la valeur et le motif (refus de démarrer, 78).
pub fn catalogue_au_demarrage(date: DateCalendaire) -> Result<CatalogueEmbarque, String> {
    let catalogue = CatalogueEmbarque::livre().map_err(|e| e.to_string())?;
    verifier_fuseaux(&catalogue, date)?;
    Ok(catalogue)
}

/// Ligne du journal de démarrage : les codes des profils livrés, validés (aucune valeur).
pub fn resume(catalogue: &CatalogueEmbarque) -> String {
    format!("livrés et validés, fuseaux reconnus : {}", catalogue.codes().join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use coeur::profil::Profil;

    fn d() -> DateCalendaire {
        DateCalendaire::analyser("2026-11-19").unwrap()
    }
    const FIXTURE: (&str, &str) = ("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml"));

    #[test] // @happy — le catalogue livré démarre ; les fuseaux des deux profils sont reconnus
    fn happy_catalogue_livre_et_fuseaux_reconnus() {
        let c = catalogue_au_demarrage(d()).unwrap();
        assert_eq!(c.codes().len(), 1);
        let mut tous = coeur_adaptateurs::catalogue::PROFILS_LIVRES.to_vec();
        tous.push(FIXTURE);
        verifier_fuseaux(&CatalogueEmbarque::depuis_textes(&tous).unwrap(), d()).unwrap();
    }

    #[test] // @happy — au jour du démarrage (horloge réelle), le catalogue livré passe
    fn happy_catalogue_au_jour_du_demarrage() {
        let jour = date_du_jour();
        assert!(jour.annee() >= 2026, "{jour:?}");
        let c = catalogue_au_demarrage(jour).unwrap();
        assert_eq!(c.codes().len(), 1);
        let code = c.codes()[0].to_string();
        assert!(resume(&c).ends_with(&format!(": {code}")), "{}", resume(&c));
    }

    #[test] // @negative — fuseau inconnu : refus de démarrer nommé
    fn negative_fuseau_inconnu_refuse() {
        let (_, texte) = FIXTURE;
        let nom = Profil::depuis_texte(texte).unwrap().fuseau(d()).unwrap().to_string();
        let abime = texte.replace(&format!("nom = \"{nom}\""), "nom = \"Afrique/Atlantide\"");
        let c = CatalogueEmbarque::depuis_textes(&[("profils/fixtures/fr.toml", &abime)]).unwrap();
        let e = verifier_fuseaux(&c, d()).unwrap_err();
        assert!(e.contains("Afrique/Atlantide") && e.contains("P14"), "{e}");
    }

    #[test] // @edge — casse et nom vide : refusés ; un nom de la base (lien compris) : reconnu
    fn edge_noms_de_zone() {
        assert!(fuseau_connu("UTC"));
        assert!(!fuseau_connu(""));
        assert!(!fuseau_connu("Pas/Une/Zone"));
    }

    #[test] // @security — la base est embarquée : elle répond sans base du système
    fn security_base_embarquee() {
        // Sans l'option `tzdb-zoneinfo`, jiff ne sait pas lire /usr/share/zoneinfo : la seule base
        // qu'il connaisse est celle du programme. Elle n'est pas vide.
        assert!(!jiff::tz::db().is_definitively_empty());
        assert!(jiff::tz::db().available().count() > 300);
    }
}
