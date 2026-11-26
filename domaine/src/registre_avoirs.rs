//! Story 6.8 — le registre des avoirs (P13 `registre_avoirs` ; G4, G7) : une ligne par avoir émis,
//! les colonnes du profil dans son ordre, tirées des **instantanés seuls** (la fiche du client
//! modifiée depuis ne change rien). Une colonne dont la donnée n'est pas collectée (R9 : pièces) est
//! marquée « non collectée ». Un profil qui n'exige pas de registre ne le propose pas.
pub use coeur::emission::{registre_avoirs, ColonneRegistre, SorteColonne};

use coeur::commun::DateCalendaire;

use crate::RepoError;

/// La case d'une donnée que le service ne collecte pas.
pub const NON_COLLECTEE: &str = "non collectée";
/// Période mal formée, ou à l'envers.
pub const MESSAGE_PERIODE: &str = "La période s'écrit du AAAA-MM-JJ au AAAA-MM-JJ, la première date avant la seconde.";
/// Le profil n'exige pas de registre des avoirs : il n'est pas proposé.
pub const MESSAGE_NON_EXIGE: &str = "La règle de votre pays n'exige pas de registre des avoirs.";

/// Un avoir émis du compte, tel que son instantané l'a figé (ce que le registre peut montrer).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvoirDuRegistre {
    pub reference: Option<String>,
    pub emis_le: String,
    pub motif: Option<String>,
    pub origine_reference: String,
    pub origine_emise_le: String,
    /// Les champs du client figés (champ, valeur), dans l'ordre de l'instantané.
    pub client: Vec<(String, String)>,
}

/// Le registre : les libellés des colonnes (ceux du profil) et une ligne de cases par avoir.
/// `exige` faux : le profil n'en exige pas, rien d'autre (il n'est pas proposé).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registre {
    pub exige: bool,
    pub du: String,
    pub au: String,
    pub colonnes: Vec<String>,
    pub lignes: Vec<Vec<String>>,
}

/// Bornes par défaut d'une période non dite : tout le registre.
pub const DEPUIS_TOUJOURS: &str = "1900-01-01";
pub const JUSQU_A_TOUJOURS: &str = "9999-12-31";

/// La période demandée, lue : deux dates, la première au plus la seconde (absente : tout).
pub fn periode(du: Option<&str>, au: Option<&str>) -> Result<(DateCalendaire, DateCalendaire), String> {
    match (DateCalendaire::analyser(du.unwrap_or(DEPUIS_TOUJOURS)), DateCalendaire::analyser(au.unwrap_or(JUSQU_A_TOUJOURS))) {
        (Ok(d), Ok(a)) if d.to_string() <= a.to_string() => Ok((d, a)),
        _ => Err(MESSAGE_PERIODE.into()),
    }
}

/// Les champs d'identité du client (tout sauf ses contacts).
const CONTACTS: [&str; 3] = ["courriel", "telephone", "adresse"];

fn joindre(champs: impl Iterator<Item = String>) -> String {
    let v: Vec<String> = champs.filter(|c| !c.trim().is_empty()).collect();
    if v.is_empty() {
        NON_COLLECTEE.into()
    } else {
        v.join(" ; ")
    }
}

/// La case d'un avoir pour une colonne, depuis son instantané seul.
pub fn case(a: &AvoirDuRegistre, sorte: SorteColonne) -> String {
    match sorte {
        SorteColonne::DatesEtReferences => format!("avoir {} du {} ; facture {} du {}", a.reference.as_deref().unwrap_or("—"), a.emis_le, a.origine_reference, a.origine_emise_le),
        SorteColonne::Motif => a.motif.clone().filter(|m| !m.trim().is_empty()).unwrap_or_else(|| NON_COLLECTEE.into()),
        SorteColonne::IdentiteClient => joindre(a.client.iter().filter(|(k, _)| !CONTACTS.contains(&k.as_str())).map(|(_, v)| v.clone())),
        SorteColonne::Contacts => joindre(a.client.iter().filter(|(k, _)| CONTACTS.contains(&k.as_str())).map(|(_, v)| v.clone())),
        SorteColonne::Pieces | SorteColonne::NonCollectee => NON_COLLECTEE.into(),
    }
}

/// Le registre de ces avoirs, sur ces colonnes.
pub fn registre(du: &str, au: &str, colonnes: &[ColonneRegistre], avoirs: &[AvoirDuRegistre]) -> Registre {
    Registre {
        exige: true,
        du: du.into(),
        au: au.into(),
        colonnes: colonnes.iter().map(|c| c.libelle.clone()).collect(),
        lignes: avoirs.iter().map(|a| colonnes.iter().map(|c| case(a, c.sorte)).collect()).collect(),
    }
}

/// Le registre en fichier structuré (CSV, séparateur `;`, guillemets doublés) : les mêmes cases que
/// le registre affiché.
pub fn csv(r: &Registre) -> String {
    let cellule = |c: &str| format!("\"{}\"", c.replace('"', "\"\""));
    let ligne = |l: &[String]| l.iter().map(|c| cellule(c)).collect::<Vec<_>>().join(";");
    let mut s = ligne(&r.colonnes);
    for l in &r.lignes {
        s.push_str("\r\n");
        s.push_str(&ligne(l));
    }
    s.push_str("\r\n");
    s
}

/// Port de lecture : les avoirs émis du compte, émis dans la période (bornes comprises), le plus
/// ancien d'abord, dans la transaction du propriétaire.
pub trait DepotRegistreAvoirs {
    async fn avoirs(&self, compte: &str, du: DateCalendaire, au: DateCalendaire) -> Result<Vec<AvoirDuRegistre>, RepoError>;
}

/// Port du rendu imprimable du registre (décision T13 : le moteur de 5.1).
pub trait RenduRegistre {
    async fn rendre_registre(&self, r: &Registre) -> Result<Vec<u8>, crate::rendu::ErreurRendu>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn avoir() -> AvoirDuRegistre {
        AvoirDuRegistre {
            reference: Some("A-1".into()),
            emis_le: "2026-11-21".into(),
            motif: Some("Erreur \"de\" quantité".into()),
            origine_reference: "F-3".into(),
            origine_emise_le: "2026-11-20".into(),
            client: vec![("nom".into(), "Awa Essai".into()), ("courriel".into(), "awa@exemple.invalid".into())],
        }
    }

    fn colonnes() -> Vec<ColonneRegistre> {
        [SorteColonne::DatesEtReferences, SorteColonne::Motif, SorteColonne::IdentiteClient, SorteColonne::Contacts, SorteColonne::Pieces]
            .iter()
            .enumerate()
            .map(|(i, s)| ColonneRegistre { libelle: format!("colonne {i}"), sorte: *s })
            .collect()
    }

    #[test] // @happy — une ligne par avoir, les colonnes dans l'ordre donné, tirées de l'instantané
    fn happy_registre_et_export() {
        let r = registre("2026-01-01", "2026-12-31", &colonnes(), &[avoir(), avoir()]);
        assert_eq!(r.lignes.len(), 2);
        assert_eq!(r.lignes[0], ["avoir A-1 du 2026-11-21 ; facture F-3 du 2026-11-20", "Erreur \"de\" quantité", "Awa Essai", "awa@exemple.invalid", NON_COLLECTEE]);
        let c = csv(&r);
        assert!(c.starts_with("\"colonne 0\";\"colonne 1\""));
        assert!(c.contains("\"Erreur \"\"de\"\" quantité\""), "guillemets doublés");
        assert_eq!(c.lines().count(), 3);
    }

    #[test] // @negative — période mal formée ou à l'envers
    fn negative_periode() {
        assert!(periode(Some("2026-01-01"), Some("2026-12-31")).is_ok());
        assert!(periode(None, None).is_ok(), "absente : tout le registre");
        for (d, a) in [("2026-13-01", "2026-12-31"), ("2026-12-31", "2026-01-01"), ("hier", "2026-01-01")] {
            assert_eq!(periode(Some(d), Some(a)).unwrap_err(), MESSAGE_PERIODE, "{d} {a}");
        }
    }

    #[test] // @edge — aucun avoir : les colonnes seules ; donnée absente : « non collectée »
    fn edge_vide_et_non_collectee() {
        let r = registre("2026-01-01", "2026-01-31", &colonnes(), &[]);
        assert!(r.lignes.is_empty() && csv(&r).lines().count() == 1);
        let a = AvoirDuRegistre { motif: None, client: vec![], ..avoir() };
        assert_eq!(case(&a, SorteColonne::Motif), NON_COLLECTEE);
        assert_eq!(case(&a, SorteColonne::Contacts), NON_COLLECTEE);
    }

    #[test] // @security — aucune pièce n'est jamais montrée (R9, NF-13), même si un champ l'imitait
    fn security_pieces_jamais_collectees() {
        let a = AvoirDuRegistre { client: vec![("piece".into(), "copie".into())], ..avoir() };
        assert_eq!(case(&a, SorteColonne::Pieces), NON_COLLECTEE);
        assert_eq!(case(&a, SorteColonne::NonCollectee), NON_COLLECTEE);
    }
}
