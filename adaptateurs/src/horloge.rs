//! Horloge calendaire (S0.19 ; ADR-016, point 3, P14) : la date d'émission est la **date
//! calendaire dans le fuseau P14 du profil de l'émetteur**, calculée ici, hors du cœur, par `jiff`
//! et sa base IANA **embarquée** (`tzdb-bundle-always` : jamais celle du système, jamais le fuseau
//! de la base de données ni la variable `TZ`). Elle rend aussi le nom du fuseau et la version de la
//! base qui ont servi, que l'instantané inscrit. Le cœur ne lit pas l'horloge : il reçoit la date.
use coeur::commun::DateCalendaire;
use coeur::emission::DateEmission;
use coeur::profil::Profil;
use domaine::emission::HorlogeCalendaire;

/// Version de la base des fuseaux embarquée, telle qu'inscrite dans l'instantané.
pub fn base_des_fuseaux() -> String {
    format!("tzdata {} (jiff-tzdb {})", jiff_tzdb::VERSION.unwrap_or("inconnue"), env!("DF_JIFF_TZDB_VERSION"))
}

/// L'horloge du service : l'instant du système, ou un instant fixé (tests et répétitions).
#[derive(Debug, Clone, Copy, Default)]
pub struct HorlogeDuFuseau {
    instant: Option<jiff::Timestamp>,
}

impl HorlogeDuFuseau {
    /// L'horloge du système.
    pub fn systeme() -> Self {
        Self { instant: None }
    }

    /// Une horloge arrêtée à l'instant donné, écrit en temps universel (`2026-10-24T22:30:00Z`).
    pub fn a_l_instant(texte: &str) -> Result<Self, String> {
        texte.parse::<jiff::Timestamp>().map(|t| Self { instant: Some(t) }).map_err(|_| format!("instant mal formé : « {texte} »"))
    }

    fn maintenant(&self) -> jiff::Timestamp {
        self.instant.unwrap_or_else(jiff::Timestamp::now)
    }
}

fn date_de(d: jiff::civil::Date) -> DateCalendaire {
    DateCalendaire::analyser(&d.to_string()).expect("jiff rend une date AAAA-MM-JJ valide")
}

impl HorlogeCalendaire for HorlogeDuFuseau {
    fn date_d_emission(&self, profil: &Profil) -> Result<DateEmission, String> {
        let instant = self.maintenant();
        // Le fuseau en vigueur se lit au jour universel ; le cœur vérifie qu'il est encore celui du
        // profil à la date calendaire rendue.
        let jour_universel = date_de(instant.to_zoned(jiff::tz::TimeZone::UTC).date());
        let nom = profil
            .fuseau(jour_universel)
            .ok_or_else(|| format!("profil {} : P14 fuseau non renseigné", profil.code()))?;
        let zone = jiff::tz::db()
            .get(nom)
            .map_err(|_| format!("profil {} : P14 fuseau « {nom} » inconnu de la base embarquée", profil.code()))?;
        Ok(DateEmission { date: date_de(instant.to_zoned(zone).date()), fuseau: nom.to_string(), base_des_fuseaux: base_des_fuseaux() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../profils/fixtures/fr.toml");

    fn fixture() -> Profil {
        Profil::depuis_texte(FIXTURE).unwrap()
    }
    fn livre() -> Profil {
        Profil::depuis_texte(coeur_adaptateurs::catalogue::PROFILS_LIVRES[0].1).unwrap()
    }
    fn date(p: &Profil, instant: &str) -> String {
        HorlogeDuFuseau::a_l_instant(instant).unwrap().date_d_emission(p).unwrap().date.to_string()
    }

    #[test] // @happy — date, nom du fuseau du profil et version de la base
    fn happy_date_fuseau_et_base() {
        let p = fixture();
        let d = HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap().date_d_emission(&p).unwrap();
        assert_eq!(d.date.to_string(), "2026-11-19");
        assert_eq!(Some(d.fuseau.as_str()), p.fuseau(d.date));
        assert!(d.base_des_fuseaux.starts_with("tzdata 20"), "{}", d.base_des_fuseaux);
    }

    #[test] // @edge — 23 h 30 à l'heure du fuseau de la fixture (qui change d'heure), le soir du changement :
            // date du fuseau, pas celle du temps universel ni de la base
    fn edge_changement_d_heure() {
        let p = fixture();
        // 24 octobre 2026, heure d'été (+02:00) : 23 h 30 locale = 21 h 30 universelle.
        assert_eq!(date(&p, "2026-10-24T21:30:00Z"), "2026-10-24");
        // 00 h 30 locale le 25 (encore +02:00) : le jour universel est encore le 24.
        assert_eq!(date(&p, "2026-10-24T22:30:00Z"), "2026-10-25");
        // 25 octobre, soir du retour à l'heure d'hiver (+01:00) : 23 h 30 locale = 22 h 30 universelle.
        assert_eq!(date(&p, "2026-10-25T22:30:00Z"), "2026-10-25");
        assert_eq!(date(&p, "2026-10-25T23:30:00Z"), "2026-10-26");
        // Printemps : 29 mars 2026, la nuit où l'heure avance.
        assert_eq!(date(&p, "2026-03-28T23:30:00Z"), "2026-03-29");
    }

    #[test] // @edge — profil livré (fuseau à décalage fixe, en avance sur le temps universel) : passé minuit
            // local, la date est le lendemain du jour universel
    fn edge_profil_livre_apres_minuit_local() {
        let p = livre();
        assert_eq!(date(&p, "2026-11-19T22:59:59Z"), "2026-11-19");
        assert_eq!(date(&p, "2026-11-19T23:30:00Z"), "2026-11-20");
    }

    #[test] // @negative — fuseau inconnu de la base embarquée : erreur nommée ; instant mal formé
    fn negative_fuseau_inconnu() {
        let nom = fixture().fuseau(DateCalendaire::analyser("2026-11-19").unwrap()).unwrap().to_string();
        let p = Profil::depuis_texte(&FIXTURE.replace(&format!("nom = \"{nom}\""), "nom = \"Zone/Inconnue\"")).unwrap();
        let e = HorlogeDuFuseau::a_l_instant("2026-11-19T10:00:00Z").unwrap().date_d_emission(&p).unwrap_err();
        assert!(e.contains("Zone/Inconnue") && e.contains("P14"), "{e}");
        assert!(HorlogeDuFuseau::a_l_instant("hier soir").is_err());
    }

    #[test] // @security — la version inscrite est celle de la base embarquée, pas celle du système
    fn security_version_de_la_base_embarquee() {
        let v = base_des_fuseaux();
        assert!(v.contains(jiff_tzdb::VERSION.expect("la base embarquée porte sa version")), "{v}");
        assert!(v.contains(env!("DF_JIFF_TZDB_VERSION")));
    }
}
