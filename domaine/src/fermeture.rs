//! Fermer son compte (story 1.6, ADR-017, points 1 à 3 et 5) — **Rust pur**. Ce module porte la
//! règle de l'**échéance de conservation** d'un document émis et le port de la fermeture ;
//! l'adaptateur applique la fermeture **en une seule transaction**, table par table.
//!
//! - « Fermé » est définitif : un compte fermé ne se rouvre pas, la réinscription donne un compte neuf.
//! - Échéance d'un document : **durée** = la plus longue de la durée figée à l'émission et de la durée
//!   du profil au jour du calcul (P11) ; l'une des deux « non renseignée » : **pas d'échéance** (le
//!   document ne s'efface jamais, G7). **Point de départ** (défaut réversible, R19) = la plus tardive
//!   de l'émission, du dernier paiement et de l'émission du dernier document qui le cite.
#![allow(async_fn_in_trait)]

use coeur::commun::DateCalendaire;

use crate::calendrier::plus_mois;
use crate::RepoError;

/// Ce qu'il faut savoir d'un document émis pour dire jusqu'à quand il se garde.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentAConserver {
    /// Date d'émission (date calendaire au fuseau du profil, figée).
    pub emis_le: DateCalendaire,
    /// Durée de conservation figée à l'émission, en mois ; rien si le profil ne la renseignait pas.
    pub conservation_mois: Option<u32>,
    /// Date du dernier paiement enregistré sur lui (contre-passations comprises).
    pub dernier_paiement: Option<DateCalendaire>,
    /// Date d'émission du dernier document qui le cite (avoir, facture issue d'un devis).
    pub dernier_citant: Option<DateCalendaire>,
}

/// L'échéance retenue pour un document, avec ce qui l'a donnée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Echeance {
    /// Dernier jour de conservation : le document s'efface au plus tôt le lendemain (1.7).
    pub echeance: DateCalendaire,
    pub duree_mois: u32,
    pub depart: DateCalendaire,
}

/// L'échéance de conservation d'un document, la durée du profil au jour du calcul étant donnée
/// (`None` : « non renseignée »). Rien si l'une des deux durées manque, ou si la date sortirait du
/// calendrier : sans échéance, rien ne s'efface.
pub fn echeance(d: &DocumentAConserver, duree_du_jour: Option<u32>) -> Option<Echeance> {
    let duree_mois = d.conservation_mois?.max(duree_du_jour?);
    let depart = [Some(d.emis_le), d.dernier_paiement, d.dernier_citant].into_iter().flatten().max()?;
    Some(Echeance { echeance: plus_mois(depart, duree_mois)?, duree_mois, depart })
}

/// Ce que la fermeture annonce avant d'être confirmée : combien de documents émis seront gardés, et
/// la durée de conservation du profil du compte au jour de la demande (rien : non renseignée, ou
/// pays pas encore choisi).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApercuFermeture {
    pub documents_emis: u32,
    pub conservation_mois: Option<u32>,
}

/// Ce que la fermeture a fait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fermeture {
    /// Documents émis gardés, inchangés.
    pub documents_conserves: u32,
    /// Échéances écrites (un document sans durée renseignée n'en a pas).
    pub echeances_ecrites: u32,
    /// Aucun document émis : la ligne du compte est effacée aussi.
    pub compte_efface: bool,
}

/// Port de la fermeture : **une seule transaction** côté adaptateur (tout, ou rien).
pub trait FermeturesDeCompte {
    async fn apercu(&self, compte_id: &str) -> Result<ApercuFermeture, RepoError>;
    /// Ferme le compte s'il est **actif** : état « fermé », date posée, empreinte du mot de passe
    /// effacée, échecs et verrou remis à zéro, adresse déplacée vers l'adresse de contact ; sessions,
    /// liens, fiches, brouillons, messages en attente effacés ; documents émis et lignes rattachées
    /// gardés ; une échéance écrite par document ([`echeance`]). Sans document émis, la ligne du
    /// compte est effacée. Rien pour un compte absent ou qui n'est pas actif.
    async fn fermer(&self, compte_id: &str, maintenant: i64) -> Result<Option<Fermeture>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(t: &str) -> DateCalendaire {
        DateCalendaire::analyser(t).unwrap()
    }

    fn doc(emis: &str, mois: Option<u32>) -> DocumentAConserver {
        DocumentAConserver { emis_le: j(emis), conservation_mois: mois, dernier_paiement: None, dernier_citant: None }
    }

    #[test] // @happy — dix ans après l'émission, quand rien d'autre n'est arrivé au document
    fn happy_emission_plus_duree() {
        assert_eq!(
            echeance(&doc("2026-11-23", Some(120)), Some(120)),
            Some(Echeance { echeance: j("2036-11-23"), duree_mois: 120, depart: j("2026-11-23") })
        );
    }

    #[test] // @negative — une durée « non renseignée », figée ou du jour : aucune échéance
    fn negative_duree_non_renseignee() {
        assert_eq!(echeance(&doc("2026-11-23", None), Some(120)), None);
        assert_eq!(echeance(&doc("2026-11-23", Some(120)), None), None);
        assert_eq!(echeance(&doc("2026-11-23", None), None), None);
    }

    #[test] // @edge — point de départ le plus tardif ; durée la plus longue ; fin de mois ; hors calendrier
    fn edge_depart_et_duree() {
        let mut d = doc("2026-01-31", Some(120));
        d.dernier_paiement = Some(j("2026-03-15"));
        assert_eq!(echeance(&d, Some(120)).unwrap().depart, j("2026-03-15"));
        d.dernier_citant = Some(j("2026-06-30"));
        assert_eq!(echeance(&d, Some(120)).map(|e| (e.depart, e.echeance)), Some((j("2026-06-30"), j("2036-06-30"))));
        // Un paiement daté d'avant l'émission ne ramène pas le départ en arrière.
        let mut avant = doc("2026-06-01", Some(12));
        avant.dernier_paiement = Some(j("2026-01-01"));
        assert_eq!(echeance(&avant, Some(12)).unwrap().depart, j("2026-06-01"));
        // Durée révisée depuis l'émission : la plus longue vaut, dans les deux sens.
        assert_eq!(echeance(&doc("2026-11-23", Some(72)), Some(120)).map(|e| (e.duree_mois, e.echeance)), Some((120, j("2036-11-23"))));
        assert_eq!(echeance(&doc("2026-11-23", Some(120)), Some(72)).map(|e| e.duree_mois), Some(120));
        // Le 29 février, un mois plus tard dans une année ordinaire.
        assert_eq!(echeance(&doc("2028-02-29", Some(12)), Some(12)).unwrap().echeance, j("2029-02-28"));
        assert_eq!(echeance(&doc("9990-01-01", Some(1200)), Some(1)), None, "hors du calendrier : pas d'échéance, jamais une date fausse");
    }

    #[test] // @security — l'échéance n'est jamais avant l'émission augmentée de la durée figée (la base le refuserait)
    fn security_jamais_avant_la_duree_figee() {
        for (figee, du_jour) in [(1u32, 1u32), (12, 1), (1, 12), (120, 72), (72, 120), (600, 600)] {
            for (paiement, citant) in [(None, None), (Some("2020-01-01"), None), (None, Some("2031-05-31")), (Some("2027-02-28"), Some("2026-12-01"))] {
                let d = DocumentAConserver { emis_le: j("2026-11-30"), conservation_mois: Some(figee), dernier_paiement: paiement.map(j), dernier_citant: citant.map(j) };
                let e = echeance(&d, Some(du_jour)).unwrap();
                assert!(e.echeance >= plus_mois(d.emis_le, figee).unwrap(), "{figee}/{du_jour} {paiement:?} {citant:?} : {e:?}");
                assert!(e.depart >= d.emis_le && e.duree_mois >= figee);
            }
        }
    }
}
