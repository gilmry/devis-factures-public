//! Effacer à l'échéance (story 1.7, ADR-017, points 4 à 6) — **Rust pur**. Ce module porte
//! l'**interrupteur** de la tâche (éteinte par défaut), la **décision** document par document
//! (garder, allonger l'échéance, effacer), l'**ordre** d'effacement, et le port de la tâche ;
//! l'adaptateur applique le plan d'un compte **en une seule transaction**.
//!
//! - Rien ne s'efface sans échéance écrite, ni si la durée du profil au jour du passage (P11) est
//!   « non renseignée ».
//! - Durée **allongée** depuis la fermeture : une échéance plus tardive est écrite, rien n'est
//!   effacé à ce passage. **Raccourcie** : l'échéance écrite est gardée (elle ne recule jamais ;
//!   appliquer un raccourcissement est une décision humaine).
//! - Un document échu **reste** tant qu'un document qui le cite reste ; on efface les citants avant
//!   les cités.
//! - « Échu » se lit **dans la base** (la plus tardive des échéances strictement antérieure à sa
//!   date du jour) : c'est elle qui refuse ou laisse effacer, pas l'horloge du programme.
#![allow(async_fn_in_trait)]

use crate::calendrier::plus_mois;
use crate::fermeture::Echeance;
use crate::RepoError;

/// Le réglage d'environnement qui allume la tâche. Absent ou vide : éteinte.
pub const VARIABLE_EFFACEMENT: &str = "DF_EFFACEMENT_A_ECHEANCE";
/// La **seule** valeur qui allume, à la lettre près (ni espace, ni majuscule, ni synonyme).
pub const VALEUR_ALLUMEE: &str = "allumee";

/// L'interrupteur de la tâche. **Éteinte par défaut** : allumer sur une instance qui porte de
/// vraies données efface pour de bon des documents (point irréversible, arbitrage humain).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Interrupteur {
    #[default]
    Eteinte,
    Allumee,
}

impl Interrupteur {
    /// Lit une valeur du réglage. Absente ou vide : éteinte. [`VALEUR_ALLUMEE`], exactement :
    /// allumée. Toute autre valeur est **refusée et nommée** : une faute de frappe n'allume jamais,
    /// et ne laisse pas croire non plus qu'on a allumé.
    pub fn lire(valeur: Option<&str>) -> Result<Self, String> {
        match valeur {
            None | Some("") => Ok(Self::Eteinte),
            Some(v) if v == VALEUR_ALLUMEE => Ok(Self::Allumee),
            Some(autre) => Err(format!("{VARIABLE_EFFACEMENT} : valeur inconnue « {autre} » (absente : éteinte ; pour allumer, exactement : {VALEUR_ALLUMEE})")),
        }
    }

    pub fn est_allumee(&self) -> bool {
        matches!(self, Self::Allumee)
    }
}

/// Ce que la tâche sait d'un document émis d'un compte fermé, relu en base à chaque passage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentConserve {
    pub id: String,
    /// Le document qu'il cite (avoir → facture, facture → devis), s'il en cite un.
    pub cite: Option<String>,
    /// La plus tardive des échéances écrites pour lui, avec sa durée et son départ ; rien : aucune
    /// échéance (durée non renseignée à l'émission ou à la fermeture), il ne s'efface jamais.
    pub echeance: Option<Echeance>,
    /// La base dit que cette échéance est **strictement antérieure** à sa date du jour.
    pub echu: bool,
    /// Durée de conservation du profil du document au jour du passage (P11) ; rien : non renseignée.
    pub duree_du_jour: Option<u32>,
}

/// Le sort d'un document à ce passage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Garder,
    /// La durée du profil s'est allongée : cette échéance, plus tardive, est à écrire.
    Allonger(Echeance),
    /// Échu, durée du jour relue : effaçable, si ceux qui le citent le sont aussi ([`plan`]).
    Effacer,
}

/// Le sort d'un document, pris seul.
pub fn sort(d: &DocumentConserve) -> Sort {
    let (Some(ecrite), Some(du_jour)) = (d.echeance, d.duree_du_jour) else { return Sort::Garder };
    if !d.echu {
        return Sort::Garder;
    }
    if du_jour > ecrite.duree_mois {
        // Allongée : même départ, durée du jour. Hors du calendrier : on garde, sans rien écrire.
        return match plus_mois(ecrite.depart, du_jour) {
            Some(nouvelle) if nouvelle > ecrite.echeance => Sort::Allonger(Echeance { echeance: nouvelle, duree_mois: du_jour, depart: ecrite.depart }),
            _ => Sort::Garder,
        };
    }
    Sort::Effacer
}

/// Ce qu'un passage fait d'un compte : les échéances à écrire, puis les documents à effacer **dans
/// l'ordre** (un document qui en cite un autre passe avant lui).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    pub a_allonger: Vec<(String, Echeance)>,
    pub a_effacer: Vec<String>,
}

/// Le plan d'un compte. Un document effaçable **reste** si un document qui le cite reste (non échu,
/// allongé, sans échéance) : la règle se propage le long des citations.
pub fn plan(documents: &[DocumentConserve]) -> Plan {
    let mut a_allonger = Vec::new();
    let mut candidats: Vec<&DocumentConserve> = Vec::new();
    for d in documents {
        match sort(d) {
            Sort::Garder => {}
            Sort::Allonger(e) => a_allonger.push((d.id.clone(), e)),
            Sort::Effacer => candidats.push(d),
        }
    }
    // Retirer, jusqu'à ne plus rien retirer, tout candidat cité par un document qui reste.
    loop {
        let avant = candidats.len();
        let restent: Vec<&str> = documents.iter().filter(|d| !candidats.iter().any(|c| c.id == d.id)).filter_map(|d| d.cite.as_deref()).collect();
        candidats.retain(|c| !restent.contains(&c.id.as_str()));
        if candidats.len() == avant {
            break;
        }
    }
    // Citants d'abord : on sort, tour après tour, ceux que plus aucun candidat restant ne cite.
    let mut a_effacer = Vec::with_capacity(candidats.len());
    while !candidats.is_empty() {
        let cites: Vec<&str> = candidats.iter().filter_map(|c| c.cite.as_deref()).collect();
        let (libres, tenus): (Vec<&DocumentConserve>, Vec<&DocumentConserve>) = candidats.iter().partition(|c| !cites.contains(&c.id.as_str()));
        if libres.is_empty() {
            // Citations en boucle : impossible par construction ; on n'efface pas ce qu'on ne sait pas ordonner.
            break;
        }
        a_effacer.extend(libres.iter().map(|c| c.id.clone()));
        candidats = tenus;
    }
    Plan { a_allonger, a_effacer }
}

/// Ce qu'un passage a fait d'un compte. Des nombres, aucun identifiant, aucune donnée personnelle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BilanCompte {
    pub documents_effaces: u32,
    pub echeances_allongees: u32,
    /// Le dernier document est parti : la ligne du compte, et son adresse de contact, aussi.
    pub compte_efface: bool,
}

/// Port de la tâche d'effacement. Rien n'est gardé en mémoire d'un passage à l'autre : tout se
/// relit en base.
pub trait EffacementsAEcheance {
    /// Les comptes à l'état « fermé ».
    async fn comptes_fermes(&self) -> Result<Vec<String>, RepoError>;
    /// Applique le [`plan`] du compte **en une seule transaction** (tout, ou rien) : échéances
    /// allongées écrites ; lignes rattachées, documents (citants d'abord), échéances et images plus
    /// citées effacés ; une ligne de journal par document ; la ligne du compte avec le dernier
    /// document. Rien pour un compte absent ou qui n'est pas fermé.
    async fn effacer_echus(&self, compte_id: &str, maintenant: i64) -> Result<BilanCompte, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use coeur::commun::DateCalendaire;

    fn j(t: &str) -> DateCalendaire {
        DateCalendaire::analyser(t).unwrap()
    }

    fn e(depart: &str, mois: u32) -> Echeance {
        Echeance { echeance: plus_mois(j(depart), mois).unwrap(), duree_mois: mois, depart: j(depart) }
    }

    fn doc(id: &str, cite: Option<&str>, echeance: Option<Echeance>, echu: bool, du_jour: Option<u32>) -> DocumentConserve {
        DocumentConserve { id: id.into(), cite: cite.map(Into::into), echeance, echu, duree_du_jour: du_jour }
    }

    #[test] // @happy — échu, durée du jour égale à la durée écrite : effacé ; citants avant cités
    fn happy_echu_efface_dans_l_ordre() {
        let devis = doc("devis", None, Some(e("2010-01-10", 12)), true, Some(12));
        let facture = doc("facture", Some("devis"), Some(e("2010-02-10", 12)), true, Some(12));
        let avoir = doc("avoir", Some("facture"), Some(e("2010-03-10", 12)), true, Some(12));
        assert_eq!(sort(&facture), Sort::Effacer);
        // Quel que soit l'ordre de lecture, l'avoir part avant la facture, la facture avant le devis.
        for ordre in [[&devis, &facture, &avoir], [&avoir, &devis, &facture], [&facture, &avoir, &devis]] {
            let p = plan(&ordre.map(Clone::clone));
            assert_eq!(p.a_effacer, vec!["avoir", "facture", "devis"]);
            assert!(p.a_allonger.is_empty());
        }
    }

    #[test] // @negative — pas échu, sans échéance, durée du jour non renseignée : gardé ; interrupteur : seule la valeur exacte allume
    fn negative_rien_ne_s_efface_sans_echeance_passee() {
        assert_eq!(sort(&doc("a", None, Some(e("2010-01-10", 12)), false, Some(12))), Sort::Garder, "pas échu");
        assert_eq!(sort(&doc("a", None, None, true, Some(12))), Sort::Garder, "sans échéance");
        assert_eq!(sort(&doc("a", None, Some(e("2010-01-10", 12)), true, None)), Sort::Garder, "durée du jour non renseignée");
        assert_eq!(plan(&[doc("a", None, None, true, None)]), Plan::default());
        assert_eq!(Interrupteur::lire(None), Ok(Interrupteur::Eteinte));
        assert_eq!(Interrupteur::lire(Some("")), Ok(Interrupteur::Eteinte));
        assert_eq!(Interrupteur::default(), Interrupteur::Eteinte);
        assert_eq!(Interrupteur::lire(Some(VALEUR_ALLUMEE)), Ok(Interrupteur::Allumee));
        for v in ["Allumee", "ALLUMEE", " allumee", "allumee ", "allumée", "1", "oui", "true", "on", "eteinte", "0", "non"] {
            let refus = Interrupteur::lire(Some(v)).unwrap_err();
            assert!(refus.contains(VARIABLE_EFFACEMENT) && refus.contains(v), "{v} : {refus}");
        }
    }

    #[test] // @edge — durée allongée : échéance plus tardive, même départ, rien d'effacé ; raccourcie : gardée telle quelle, effacé ; hors calendrier
    fn edge_duree_allongee_puis_raccourcie() {
        let allongee = doc("a", None, Some(e("2010-01-31", 12)), true, Some(120));
        assert_eq!(sort(&allongee), Sort::Allonger(Echeance { echeance: j("2020-01-31"), duree_mois: 120, depart: j("2010-01-31") }));
        let p = plan(std::slice::from_ref(&allongee));
        assert_eq!((p.a_allonger.len(), p.a_effacer.len()), (1, 0));
        // Une fois l'échéance allongée écrite et passée à son tour : plus rien à écrire, on efface.
        let relue = doc("a", None, Some(e("2010-01-31", 120)), true, Some(120));
        assert_eq!(sort(&relue), Sort::Effacer);
        // Raccourcie : l'échéance écrite (la plus longue) reste la règle ; rien n'est écrit.
        assert_eq!(sort(&doc("a", None, Some(e("2010-01-31", 240)), false, Some(120))), Sort::Garder);
        assert_eq!(sort(&doc("a", None, Some(e("2000-01-31", 240)), true, Some(120))), Sort::Effacer);
        // Allongée au-delà du calendrier : aucune échéance juste à écrire, on garde.
        assert_eq!(sort(&doc("a", None, Some(e("9990-01-01", 12)), true, Some(1200))), Sort::Garder);
        // Pas échu : l'allongement n'est écrit que lorsqu'il empêche un effacement.
        assert_eq!(sort(&doc("a", None, Some(e("2010-01-31", 12)), false, Some(120))), Sort::Garder);
    }

    #[test] // @security — un document échu reste tant qu'un citant reste, le long de la chaîne ; boucle : rien
    fn security_jamais_un_document_encore_cite() {
        let devis = doc("devis", None, Some(e("2010-01-10", 12)), true, Some(12));
        let facture = doc("facture", Some("devis"), Some(e("2010-02-10", 12)), true, Some(12));
        // L'avoir n'est pas échu : la facture qu'il cite reste, donc le devis qu'elle cite reste.
        let avoir = doc("avoir", Some("facture"), Some(e("2010-03-10", 12)), false, Some(12));
        assert_eq!(plan(&[devis.clone(), facture.clone(), avoir]).a_effacer, Vec::<String>::new());
        // L'avoir est allongé : même retenue, et son échéance s'écrit.
        let allonge = doc("avoir", Some("facture"), Some(e("2010-03-10", 12)), true, Some(24));
        let p = plan(&[devis.clone(), facture.clone(), allonge]);
        assert_eq!((p.a_effacer.len(), p.a_allonger.len()), (0, 1));
        // Un autre document du compte, que personne ne retient, part seul.
        let libre = doc("libre", None, Some(e("2010-01-10", 12)), true, Some(12));
        let sans_echeance = doc("avoir", Some("facture"), None, false, Some(12));
        assert_eq!(plan(&[devis, facture, sans_echeance, libre]).a_effacer, vec!["libre"]);
        // Citations en boucle (impossible en base) : rien n'est effacé, rien ne tourne sans fin.
        let a = doc("a", Some("b"), Some(e("2010-01-10", 12)), true, Some(12));
        let b = doc("b", Some("a"), Some(e("2010-01-10", 12)), true, Some(12));
        assert_eq!(plan(&[a, b]).a_effacer, Vec::<String>::new());
    }
}
