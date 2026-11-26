//! Paiements reçus (story 6.6 ; FR-055, part « paiement » ; P10) : la **liste des moyens de
//! paiement** que le profil nomme (P10 `moyens_de_paiement`), à la date du paiement. Le service ne
//! connaît aucun moyen par lui-même : un moyen hors de la liste du profil est refusé ; un profil qui
//! n'en nomme aucun ne permet aucun paiement (G7, rien n'est inventé).
//!
//! Le cœur ne garde rien : le paiement est une écriture de l'adaptateur (table en ajout seul). Seules
//! les règles qui dépendent du profil sont ici.
//!
//! Story 6.13 (FR-055, part « droit » ; FR-071) : le **droit sur l'encaissement** qu'un paiement fait
//! naître (P9, `prelevement` de nature `droit_sur_encaissement`), calculé avec les valeurs du profil
//! **à la date du paiement**. Il n'entre dans aucun total du document : la facture ne change pas.
use crate::commun::DateCalendaire;
use crate::emission::{valeur_resolue, J};
use crate::profil::{Brut, EtatPrelevement, Profil, Resolution};

/// Un moyen de paiement du profil : sa clé (gardée avec le paiement) et son libellé (montré).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoyenDePaiement {
    pub cle: String,
    pub libelle: String,
}

/// Les moyens de paiement du profil à `date`, dans l'ordre du profil. Non renseigné : aucun. Une
/// entrée sans clé ou sans libellé est ignorée (le chargement du profil l'a déjà refusée).
pub fn moyens_de_paiement(profil: &Profil, date: DateCalendaire) -> Vec<MoyenDePaiement> {
    let Resolution::Renseignee(v) = profil.resoudre("P10", "moyens_de_paiement", None, date) else { return Vec::new() };
    v.contenu()
        .champ("liste")
        .and_then(Brut::liste)
        .unwrap_or_default()
        .iter()
        .filter_map(|m| Some(MoyenDePaiement { cle: m.champ("cle")?.texte()?.to_string(), libelle: m.champ("libelle")?.texte()?.to_string() }))
        .collect()
}

/// Le moyen de clé `cle` s'il est dans la liste du profil à `date`.
pub fn moyen(profil: &Profil, date: DateCalendaire, cle: &str) -> Option<MoyenDePaiement> {
    moyens_de_paiement(profil, date).into_iter().find(|m| m.cle == cle)
}

/// Un droit sur l'encaissement né d'un paiement : l'identifiant du prélèvement au profil, son
/// libellé (lu au profil), son montant en unités mineures, la règle d'attente que le profil écrit
/// pour plusieurs paiements (nommée à l'écran), et les valeurs qui ont servi (texte canonique,
/// gardé avec le paiement).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DroitNe {
    pub id: String,
    pub libelle: String,
    pub montant: i64,
    pub regle_attente: Option<String>,
    pub valeurs: String,
}

/// Ce qu'il faut savoir du paiement et de sa facture pour dire si un droit naît.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaiementPourDroit<'a> {
    /// Date du paiement : les valeurs du profil sont lues à cette date.
    pub date: DateCalendaire,
    /// Clé du moyen (P10).
    pub moyen: &'a str,
    /// Somme du paiement, en unités mineures (une contre-passation, négative, ne fait rien naître).
    pub montant: i64,
    /// Décimales de la monnaie de la facture (les montants du profil sont écrits en unités).
    pub decimales: u8,
    /// Total toutes taxes de la facture (instantané) ; `None` : non calculé.
    pub total_toutes_taxes: Option<i64>,
    /// Les droits déjà nés sur cette facture (identifiants au profil), hors paiements contre-passés.
    pub deja_nes: &'a [String],
}

/// Les droits sur l'encaissement que ce paiement fait naître. Un droit naît si, au profil à la date
/// du paiement : le prélèvement est de nature `droit_sur_encaissement`, **actif** (« déclaré,
/// inactif » : aucun effet) ; sa condition nomme un moyen de paiement et c'est celui-ci (un
/// prélèvement qui ne dit pas quel moyen le déclenche : aucun droit, G7) ; la facture n'est pas
/// dispensée (total toutes taxes connu et au moins égal au seuil, s'il y en a un ; inconnu : aucun
/// droit, G7) ; son montant est écrit (`montant_fixe`, en unités ; sinon : aucun droit, G7) ; et,
/// s'il ne vaut qu'une fois `par` facture, il n'est pas déjà né sur elle.
pub fn droits_sur_encaissement(profil: &Profil, p: &PaiementPourDroit) -> Vec<DroitNe> {
    if p.montant <= 0 {
        return Vec::new();
    }
    let unite = 10i64.checked_pow(u32::from(p.decimales)).unwrap_or(i64::MAX);
    let mut nes = Vec::new();
    for id in profil.ids("P9", "prelevement") {
        let Resolution::Renseignee(v) = profil.resoudre("P9", "prelevement", Some(id), p.date) else { continue };
        let c = v.contenu();
        if c.champ("nature").and_then(Brut::texte) != Some("droit_sur_encaissement") || v.etat() != Some(EtatPrelevement::Actif) {
            continue;
        }
        if c.champ("condition").and_then(|x| x.champ("moyen_de_paiement")).and_then(Brut::texte) != Some(p.moyen) {
            continue;
        }
        if let Some(seuil) = c.champ("dispense_facture_ttc_inferieure_a").and_then(Brut::entier) {
            match p.total_toutes_taxes {
                Some(t) if (t as i128) >= seuil as i128 * unite as i128 => {}
                _ => continue,
            }
        }
        let Some(montant) = c.champ("montant_fixe").and_then(Brut::entier).and_then(|m| m.checked_mul(unite)) else { continue };
        if c.champ("par").and_then(Brut::texte) == Some("facture") && p.deja_nes.iter().any(|d| d == id) {
            continue;
        }
        let libelle = c.champ("libelle").and_then(Brut::texte).unwrap_or(id).to_string();
        let mut servies = vec![valeur_resolue(v)];
        let regle_attente = match profil.resoudre("P9", "plusieurs_paiements", Some(id), p.date) {
            Resolution::Renseignee(r) => {
                servies.push(valeur_resolue(r));
                r.contenu().champ("texte").and_then(Brut::texte).map(str::to_string)
            }
            Resolution::NonRenseignee(source) => {
                let defaut = profil.defaut_du_socle("P9", "plusieurs_paiements", Some(id));
                servies.extend(defaut.map(valeur_resolue));
                // La règle d'attente écrite (sa clé, lue comme un texte), sinon le texte de la valeur.
                defaut.or(source).and_then(|r| r.contenu().champ("regle").and_then(Brut::texte).map(|k| k.replace('_', " ")).or_else(|| r.contenu().champ("texte").and_then(Brut::texte).map(str::to_string)))
            }
        };
        nes.push(DroitNe { id: id.to_string(), libelle, montant, regle_attente, valeurs: J::Liste(servies).ecrire() });
    }
    nes
}

#[cfg(test)]
mod tests;
