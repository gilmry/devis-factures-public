//! Envoyer un devis (story 4.7) : la règle « brouillon complet », les états d'un devis et les ports
//! de l'envoi. Écrit à neuf.
//!
//! - **Brouillon complet** (story 4.7) : un client ; au moins une ligne ; chaque ligne avec son prix,
//!   dans la monnaie du pays, et son traitement de taxe (sauf traitement imposé par le régime) ; les
//!   exclusions déclarées encore permises ; les identifiants que le profil exige sur un devis. Chaque
//!   manque est nommé ; aucun n'est passé sous silence.
//! - **États** (architecture, « devis ») : `brouillon` → `envoye` (4.7) → `accepte` | `refuse`
//!   (4.8, 5.6) | `annule` (4.9) ; `accepte` → `converti` (6.1). « Expiré » ne se garde pas : il se
//!   déduit d'un devis envoyé dont la date de validité est passée (défaut N8).
//! - **L'envoi est une seule écriture** (port [`EnvoiDevis`]) : le brouillon verrouillé et vérifié
//!   (encore un brouillon, encore la version lue), le compteur, le scellement, le document émis, la
//!   transition ; un brouillon modifié ou supprimé entre-temps ne consomme aucune référence.
use coeur::commun::DateCalendaire;
use coeur::emission::{DocumentEmis, RefusEmission};

use crate::devis::{BrouillonDeDevis, RegleDeSaisie};
use crate::logo::Logo;
use crate::version::Version;
use crate::RepoError;

/// L'état d'un devis, tel que la base le garde.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatDuDevis {
    Brouillon,
    Envoye,
    Accepte,
    Refuse,
    Annule,
    Converti,
}

impl EtatDuDevis {
    pub fn cle(&self) -> &'static str {
        match self {
            Self::Brouillon => "brouillon",
            Self::Envoye => "envoye",
            Self::Accepte => "accepte",
            Self::Refuse => "refuse",
            Self::Annule => "annule",
            Self::Converti => "converti",
        }
    }

    pub fn lire(cle: &str) -> Option<Self> {
        [Self::Brouillon, Self::Envoye, Self::Accepte, Self::Refuse, Self::Annule, Self::Converti].into_iter().find(|e| e.cle() == cle)
    }
}

pub const MANQUE_CLIENT: &str = "Le devis n'a pas de client : il est « à rattacher ». Choisissez son client.";
pub const MANQUE_LIGNE: &str = "Le devis n'a aucune ligne.";
pub const MANQUE_PAYS: &str = "Votre pays et votre régime ne sont pas choisis (« Mon entreprise »).";

/// Ce qui manque à un brouillon pour s'envoyer, dans l'ordre : client, lignes (chacune nommée par
/// son rang), exclusions, puis les identifiants exigés (`identifiants_manquants`, noms du profil,
/// tirés par le cas d'usage). Sans règle (pays non choisi) : ce manque d'abord. Vide : complet.
pub fn manques_a_l_envoi(b: &BrouillonDeDevis, regle: Option<&RegleDeSaisie>, identifiants_manquants: &[String]) -> Vec<String> {
    let mut m = Vec::new();
    let Some(regle) = regle else {
        m.push(MANQUE_PAYS.to_string());
        if b.a_rattacher() {
            m.push(MANQUE_CLIENT.into());
        }
        return m;
    };
    if b.a_rattacher() {
        m.push(MANQUE_CLIENT.into());
    }
    if b.lignes().is_empty() {
        m.push(MANQUE_LIGNE.into());
    }
    for (i, l) in b.lignes().iter().enumerate() {
        let n = i + 1;
        match l.prix() {
            None => m.push(format!("Ligne {n} : le prix n'est pas renseigné.")),
            Some(p) if p.monnaie() != regle.monnaie.code => m.push(format!("Ligne {n} : le prix n'est pas dans la monnaie de votre pays.")),
            Some(_) => {}
        }
        if l.remise().is_some_and(|r| r.monnaie() != regle.monnaie.code) {
            m.push(format!("Ligne {n} : la remise n'est pas dans la monnaie de votre pays."));
        }
        if regle.impose.is_none() {
            match l.traitement() {
                Some(t) if regle.traitements.iter().any(|x| x == t) => {}
                Some(_) => m.push(format!("Ligne {n} : son traitement de taxe n'est plus offert à votre régime.")),
                None if regle.traitements.is_empty() => m.push(format!("Ligne {n} : la règle de votre pays ne donne aucun traitement de taxe à votre régime.")),
                None => m.push(format!("Ligne {n} : le traitement de taxe n'est pas renseigné.")),
            }
        }
    }
    for e in b.exclusions() {
        if !regle.exclusions.iter().any(|(p, s)| p == &e.prelevement && s == &e.sorte) {
            m.push(format!("L'exclusion déclarée « {} » ({}) n'est pas permise par la règle de votre pays : retirez-la.", e.prelevement, e.sorte));
        }
    }
    for nom in identifiants_manquants {
        m.push(format!("Identifiant exigé sur un devis, non renseigné : {nom}."));
    }
    m
}

/// Un devis envoyé dont la date de validité est passée est « expiré » (défaut N8) : le jour même de
/// sa validité, il ne l'est pas encore ; sans date de validité, il ne l'est jamais. `aujourd_hui` est
/// la date calendaire du fuseau du profil (P14), pas celle de la base.
pub fn est_expire(etat: EtatDuDevis, validite: Option<DateCalendaire>, aujourd_hui: DateCalendaire) -> bool {
    etat == EtatDuDevis::Envoye && validite.is_some_and(|v| v < aujourd_hui)
}

/// Issue de l'envoi d'un brouillon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueEnvoi {
    /// Envoyé : le document émis ; le devis est à l'état `envoye`, version suivante.
    Envoye(DocumentEmis),
    /// Le scellement refuse : rien n'est écrit, aucune référence consommée.
    Refuse(RefusEmission),
    /// Le devis n'est plus le brouillon lu (modifié, déjà envoyé) : rien n'est écrit.
    Perime,
    /// Aucun devis sous cet identifiant pour ce compte (supprimé juste avant, ou d'un autre).
    Absent,
}

/// L'état d'un devis en ligne : sa version, et son document émis une fois envoyé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EtatEnLigne {
    pub etat: EtatDuDevis,
    pub version: Version,
    pub document: Option<String>,
}

/// Port de l'envoi, **vu du seul compte donné**.
pub trait EnvoiDevis {
    /// Dans **une** transaction : verrouille le devis ; s'il n'est plus un brouillon à la version
    /// `depuis`, rend `Perime` (ou `Absent`) sans rien écrire ; sinon émet comme
    /// [`crate::emission::DepotDocumentsEmis::emettre`] (compteur verrouillé, `sceller` appelé sous
    /// le verrou avec le rang suivant, logo figé) et passe le devis à `envoye`, cité par son document.
    async fn envoyer<F>(&self, compte: &str, id: &str, depuis: Version, serie: &str, logo: Option<&Logo>, sceller: F) -> Result<IssueEnvoi, RepoError>
    where
        F: FnOnce(u64) -> Result<DocumentEmis, RefusEmission>;

    /// L'état d'un devis du compte ; `None` : absent, ou d'un autre compte.
    async fn etat(&self, compte: &str, id: &str) -> Result<Option<EtatEnLigne>, RepoError>;

    /// L'état de chaque devis du compte, par identifiant, avec la référence de son document émis
    /// (aucune pour un brouillon).
    async fn etats(&self, compte: &str) -> Result<Vec<(String, EtatDuDevis, Option<String>)>, RepoError>;
}

/// Le compte a-t-il déjà émis un document ? (R6 : le pays ne se change plus après.)
pub trait DocumentsDuCompte {
    async fn a_emis(&self, compte: &str) -> Result<bool, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devis::{Exclusion, LigneDevis, MonnaieDuCompte, MontantDeLigne};
    use coeur::commun::QuantiteExacte;

    const CLIENT: &str = "0190f3a2-7b1c-7d4e-8f00-0123456789ab";

    /// Règle d'essai, fictive (FIS1) : une monnaie, deux traitements, une exclusion permise.
    fn regle() -> RegleDeSaisie {
        RegleDeSaisie {
            monnaie: MonnaieDuCompte { code: "AAA".into(), decimales: 0 },
            traitements: vec!["t1".into(), "t2".into()],
            impose: None,
            natures: vec![],
            exclusions: vec![("p1".into(), "exclusion".into())],
        }
    }

    fn ligne(prix: Option<(i64, &str)>, traitement: Option<&str>) -> LigneDevis {
        LigneDevis::relue("Pose".into(), QuantiteExacte::analyser("2").unwrap(), None)
            .avec_prix(prix.map(|(u, m)| MontantDeLigne::relu(u, m.into())), None)
            .avec_traitement(traitement.map(Into::into), None)
    }

    fn complet() -> BrouillonDeDevis {
        BrouillonDeDevis::relu(Some(CLIENT.into()), vec![ligne(Some((1500, "AAA")), Some("t1"))], None, None, None)
    }

    #[test] // @happy — un brouillon complet ne manque de rien ; régime à traitement imposé : aucun traitement demandé
    fn happy_complet() {
        assert!(manques_a_l_envoi(&complet(), Some(&regle()), &[]).is_empty());
        let impose = RegleDeSaisie { impose: Some("t9".into()), traitements: vec![], ..regle() };
        let b = BrouillonDeDevis::relu(Some(CLIENT.into()), vec![ligne(Some((1, "AAA")), None)], None, None, None);
        assert!(manques_a_l_envoi(&b, Some(&impose), &[]).is_empty());
    }

    #[test] // @negative — chaque manque nommé : client, prix, traitement, identifiant exigé
    fn negative_chaque_manque_nomme() {
        let b = BrouillonDeDevis::relu(None, vec![ligne(None, None), ligne(Some((1, "AAA")), Some("t1"))], None, None, None);
        let m = manques_a_l_envoi(&b, Some(&regle()), &["Identifiant A".into()]);
        assert_eq!(m, vec![
            MANQUE_CLIENT.to_string(),
            "Ligne 1 : le prix n'est pas renseigné.".into(),
            "Ligne 1 : le traitement de taxe n'est pas renseigné.".into(),
            "Identifiant exigé sur un devis, non renseigné : Identifiant A.".into(),
        ]);
    }

    #[test] // @negative — aucune ligne ; pays non choisi
    fn negative_sans_ligne_et_sans_pays() {
        let b = BrouillonDeDevis::relu(Some(CLIENT.into()), vec![], None, None, None);
        assert_eq!(manques_a_l_envoi(&b, Some(&regle()), &[]), vec![MANQUE_LIGNE.to_string()]);
        assert_eq!(manques_a_l_envoi(&b, None, &[]), vec![MANQUE_PAYS.to_string()]);
    }

    #[test] // @edge — régime changé : traitement plus offert ; pays changé : prix d'une autre monnaie ; exclusion plus permise
    fn edge_regle_changee_depuis_le_brouillon() {
        let b = BrouillonDeDevis::relu(Some(CLIENT.into()), vec![ligne(Some((1, "BBB")), Some("t7"))], None, None, None)
            .avec_exclusions(vec![Exclusion { prelevement: "p2".into(), sorte: "exclusion".into(), motif: "m".into() }]);
        let m = manques_a_l_envoi(&b, Some(&regle()), &[]);
        assert_eq!(m.len(), 3, "{m:?}");
        assert!(m[0].contains("monnaie") && m[1].contains("plus offert") && m[2].contains("« p2 »"));
    }

    #[test] // @edge — « expiré » : le lendemain de la validité, pas le jour même ; jamais sans validité ni hors « envoyé »
    fn edge_expire() {
        let d = |t: &str| DateCalendaire::analyser(t).unwrap();
        assert!(!est_expire(EtatDuDevis::Envoye, Some(d("2026-11-19")), d("2026-11-19")));
        assert!(est_expire(EtatDuDevis::Envoye, Some(d("2026-11-19")), d("2026-11-20")));
        assert!(!est_expire(EtatDuDevis::Envoye, None, d("2030-01-01")));
        assert!(!est_expire(EtatDuDevis::Accepte, Some(d("2026-01-01")), d("2026-11-20")));
    }

    #[test] // @security — un état inconnu de la base ne se lit pas (on ne devine pas) ; aller-retour des clés
    fn security_etats() {
        for e in [EtatDuDevis::Brouillon, EtatDuDevis::Envoye, EtatDuDevis::Accepte, EtatDuDevis::Refuse, EtatDuDevis::Annule, EtatDuDevis::Converti] {
            assert_eq!(EtatDuDevis::lire(e.cle()), Some(e));
        }
        assert_eq!(EtatDuDevis::lire("expire"), None);
        assert_eq!(EtatDuDevis::lire("ENVOYE"), None);
    }
}
