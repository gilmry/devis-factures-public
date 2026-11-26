//! Le lien d'un devis remis au client (story 5.5, ADR-011) : le professionnel demande le lien d'un
//! devis envoyé ; le client l'ouvre sans compte et ne voit que **ce** devis, tel que son instantané
//! le porte. Le lien porte un jeton de 32 octets tiré au hasard, placé après le `#` de l'adresse ;
//! seule son empreinte est gardée (table globale `lien_document`, usage `acceptation`). Redemander le
//! lien en tire un nouveau : l'ancien cesse de valoir (le service ne peut pas redonner le même).
//!
//! Ce que le client voit dépend de l'état du devis : envoyé et sa validité non passée, le devis ;
//! sinon l'état seul (accepté, refusé, annulé, expiré), et il ne peut plus répondre (défaut O5 : le
//! lien vaut jusqu'à la date de validité du devis).
use coeur::commun::DateCalendaire;

use crate::envoi::{est_expire, EtatDuDevis};
use crate::reponse::SensReponse;
use crate::RepoError;

/// L'usage d'un lien de document : `acceptation` (le devis auquel le client répond, 5.5) ou
/// `consultation` (la facture ou l'avoir qu'il consulte et télécharge, 5.7 : `crate::consultation`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageDuLien {
    Acceptation,
    Consultation,
}

impl UsageDuLien {
    pub fn cle(&self) -> &'static str {
        match self {
            Self::Acceptation => "acceptation",
            Self::Consultation => "consultation",
        }
    }
}

pub const REFUS_LIEN_BROUILLON: &str = "Un brouillon n'a pas de lien : envoyez-le d'abord.";
pub const REFUS_LIEN_FIGE: &str = "Ce devis n'attend plus de réponse : son lien ne se demande plus.";
pub const REFUS_LIEN_EXPIRE: &str = "Ce devis est expiré : sa date de validité est passée, son lien ne se demande plus.";

/// Demander le lien d'un devis : seulement envoyé, et pas expiré (le lien vaut jusqu'à la validité).
pub fn lien_permis(etat: EtatDuDevis, validite: Option<DateCalendaire>, aujourd_hui: DateCalendaire) -> Result<(), &'static str> {
    match etat {
        EtatDuDevis::Brouillon => Err(REFUS_LIEN_BROUILLON),
        EtatDuDevis::Envoye if est_expire(etat, validite, aujourd_hui) => Err(REFUS_LIEN_EXPIRE),
        EtatDuDevis::Envoye => Ok(()),
        EtatDuDevis::Accepte | EtatDuDevis::Refuse | EtatDuDevis::Annule | EtatDuDevis::Converti => Err(REFUS_LIEN_FIGE),
    }
}

/// L'état d'un devis tel que le client le voit par son lien.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatParLien {
    /// Envoyé, sa validité non passée : le client voit le devis et peut répondre.
    Envoye,
    Accepte,
    Refuse,
    Annule,
    /// Envoyé, sa validité passée (déduit, jamais gardé).
    Expire,
}

impl EtatParLien {
    pub fn cle(&self) -> &'static str {
        match self {
            Self::Envoye => "envoye",
            Self::Accepte => "accepte",
            Self::Refuse => "refuse",
            Self::Annule => "annule",
            Self::Expire => "expire",
        }
    }

    /// Le lien vaut encore : le devis se montre, la réponse est possible.
    pub fn vaut(&self) -> bool {
        *self == Self::Envoye
    }
}

/// L'état vu par le lien, depuis l'état du devis et sa validité, à la date du jour du profil. Un
/// brouillon n'a pas de lien (rien) ; un devis converti se montre « accepté » (il l'a été).
pub fn etat_par_lien(etat: EtatDuDevis, validite: Option<DateCalendaire>, aujourd_hui: DateCalendaire) -> Option<EtatParLien> {
    match etat {
        EtatDuDevis::Brouillon => None,
        EtatDuDevis::Envoye if est_expire(etat, validite, aujourd_hui) => Some(EtatParLien::Expire),
        EtatDuDevis::Envoye => Some(EtatParLien::Envoye),
        EtatDuDevis::Accepte | EtatDuDevis::Converti => Some(EtatParLien::Accepte),
        EtatDuDevis::Refuse => Some(EtatParLien::Refuse),
        EtatDuDevis::Annule => Some(EtatParLien::Annule),
    }
}

/// Issue de la demande d'un lien.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueLien {
    /// Le jeton tiré, remis une seule fois (son empreinte seule est gardée).
    Tire(String),
    /// Aucun devis émis de ce compte sous cet identifiant.
    Absent,
}

/// Un devis lu par son lien : ce que le dépôt sait de lui, dans la transaction du propriétaire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevisParLien {
    /// Le compte du professionnel (jamais rendu au client : il ouvre la lecture du propriétaire).
    pub compte: String,
    pub etat: EtatDuDevis,
    pub validite: Option<DateCalendaire>,
    /// L'instantané du document émis, tel quel.
    pub instantane: String,
    /// La référence du document émis (préfixe et rang), s'il en a une.
    pub reference: Option<String>,
    /// La date d'émission, au fuseau du profil.
    pub emis_le: String,
}

/// Port des liens de document.
pub trait LiensDocument {
    /// Tire un nouveau jeton pour le devis `devis` du compte, envoyé : la ligne du lien est créée, ou
    /// son empreinte remplacée (l'ancien jeton cesse de valoir). Rend le jeton, une seule fois.
    async fn tirer(&self, compte: &str, devis: &str, usage: UsageDuLien, maintenant: i64) -> Result<IssueLien, RepoError>;
    /// Le devis d'un jeton : lu par l'empreinte (table globale, avant de connaître le compte), puis
    /// dans la transaction du propriétaire. Inconnu, remplacé : `None`.
    async fn lire(&self, jeton: &str, usage: UsageDuLien) -> Result<Option<DevisParLien>, RepoError>;
}

// --- Story 5.6 : le client accepte ou refuse par le lien, avec un code ---------------------------
//
// Le code (6 chiffres) part par la file des courriels à l'adresse électronique du client **telle que
// le devis l'a figée à l'envoi** (N3) ; il vaut quelques minutes, pour un petit nombre d'essais
// comptés en base ; les demandes de code sont elles-mêmes comptées. Seule une empreinte lente du code
// est gardée (ADR-011 amendée : l'empreinte des secrets longs ne suffit pas à 6 chiffres). La réponse
// est la transition `envoye` → `accepte` | `refuse`, faite une seule fois par une écriture
// conditionnelle ; sa trace (date, heure, adresse du code, version du devis, « par le lien ») va dans
// `reponse_devis`, en ajout seul.

/// Nombre de chiffres d'un code.
pub const CODE_CHIFFRES: usize = 6;
/// Durée de validité d'un code, en secondes (dix minutes).
pub const CODE_VALIDITE_SECONDES: i64 = 600;
/// Essais permis pour un code : au-delà, il faut en redemander un.
pub const CODE_ESSAIS_MAX: u32 = 5;
/// Demandes de code permises par lien dans une fenêtre d'une heure.
pub const CODE_DEMANDES_MAX: u32 = 5;
pub const CODE_FENETRE_SECONDES: i64 = 3600;

pub const MESSAGE_CODE_MAL_FORME: &str = "Le code reçu par courriel compte six chiffres.";
pub const REFUS_CODE_AUCUN: &str = "Aucun code n'est en cours pour ce lien : demandez-en un.";
pub const REFUS_CODE_PERIME: &str = "Ce code n'est plus valable : demandez-en un nouveau.";
pub const REFUS_CODE_EPUISE: &str = "Trop d'essais pour ce code : demandez-en un nouveau.";
pub const REFUS_TROP_DE_DEMANDES: &str = "Trop de codes demandés pour ce lien : réessayez dans une heure.";
pub const REFUS_SANS_ADRESSE: &str = "Ce devis ne porte pas d'adresse électronique du client : la réponse ne peut pas se faire par le lien. Répondez directement à l'entreprise.";

/// Pourquoi le client ne peut plus répondre, selon l'état vu par le lien.
pub fn message_ne_vaut_plus(vu: EtatParLien) -> &'static str {
    match vu {
        EtatParLien::Accepte => "Ce devis est déjà accepté : il n'attend plus de réponse.",
        EtatParLien::Refuse => "Ce devis est déjà refusé : il n'attend plus de réponse.",
        EtatParLien::Annule => "Ce devis est annulé par l'entreprise : il n'attend plus de réponse.",
        EtatParLien::Expire => "Ce devis est expiré : sa date de validité est passée, il n'attend plus de réponse.",
        EtatParLien::Envoye => "Ce devis attend votre réponse.",
    }
}

/// Un code bien formé : exactement six chiffres.
pub fn code_bien_forme(code: &str) -> bool {
    code.len() == CODE_CHIFFRES && code.bytes().all(|b| b.is_ascii_digit())
}

/// Le message d'un refus de code, avec les essais qui restent.
pub fn message_code_faux(restants: u32) -> String {
    match restants {
        1 => "Ce code n'est pas le bon : il reste un essai.".to_string(),
        n => format!("Ce code n'est pas le bon : il reste {n} essais."),
    }
}

/// Le code en cours d'un lien, tel que la base le garde (sans le code lui-même).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeEnCours {
    /// Instant (secondes) où il cesse de valoir.
    pub expire_le: i64,
    /// Essais déjà faits.
    pub essais: u32,
}

/// Pourquoi un code est refusé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusCode {
    /// Aucun code demandé (ou déjà servi) : aucune réponse sans code.
    Aucun,
    Perime,
    /// Les essais sont épuisés.
    Epuise,
    /// Faux ; il reste `restants` essais.
    Faux { restants: u32 },
}

impl RefusCode {
    pub fn message(&self) -> String {
        match self {
            Self::Aucun => REFUS_CODE_AUCUN.into(),
            Self::Perime => REFUS_CODE_PERIME.into(),
            Self::Epuise => REFUS_CODE_EPUISE.into(),
            Self::Faux { restants } => message_code_faux(*restants),
        }
    }
}

/// Un essai est-il permis ? (avant de comparer le code)
pub fn essai_permis(code: Option<&CodeEnCours>, maintenant: i64) -> Result<(), RefusCode> {
    let Some(c) = code else { return Err(RefusCode::Aucun) };
    if c.essais >= CODE_ESSAIS_MAX {
        return Err(RefusCode::Epuise);
    }
    if maintenant >= c.expire_le {
        return Err(RefusCode::Perime);
    }
    Ok(())
}

/// Après un essai faux (compté) : il reste des essais, ou c'est épuisé.
pub fn apres_echec(essais_faits: u32) -> RefusCode {
    match CODE_ESSAIS_MAX.saturating_sub(essais_faits) {
        0 => RefusCode::Epuise,
        restants => RefusCode::Faux { restants },
    }
}

/// Les demandes de code d'un lien, comptées par fenêtre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Demandes {
    /// Début de la fenêtre en cours (secondes), s'il y en a une.
    pub depuis: Option<i64>,
    pub nombre: u32,
}

/// Une demande de plus est-elle permise ? Rend le compte après elle (fenêtre ouverte ou poursuivie).
pub fn demande_permise(d: Demandes, maintenant: i64) -> Option<Demandes> {
    match d.depuis {
        Some(debut) if maintenant - debut < CODE_FENETRE_SECONDES => (d.nombre < CODE_DEMANDES_MAX).then_some(Demandes { depuis: Some(debut), nombre: d.nombre + 1 }),
        _ => Some(Demandes { depuis: Some(maintenant), nombre: 1 }),
    }
}

/// Issue d'une demande de code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueDemandeCode {
    /// Le code est déposé dans la file des courriels, vers l'adresse figée au devis.
    Deposee,
    Absent,
    /// Le devis n'attend plus de réponse : son état vu par le lien.
    NeVautPlus(EtatParLien),
    SansAdresse,
    TropDeDemandes,
}

/// Issue d'une réponse par le lien.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueReponseParLien {
    /// La transition est faite : le devis relu.
    Faite(DevisParLien),
    Absent,
    /// Le devis n'attend plus de réponse (répondu, annulé, expiré, ou une autre réponse a gagné).
    NeVautPlus(EtatParLien),
    Code(RefusCode),
}

/// Port des réponses par le lien : chaque opération dans **une** transaction du propriétaire, la
/// ligne du lien verrouillée.
pub trait ReponsesParLien {
    async fn demander_code(&self, jeton: &str, aujourd_hui: DateCalendaire, maintenant: i64) -> Result<IssueDemandeCode, RepoError>;
    async fn repondre(&self, jeton: &str, code: &str, sens: SensReponse, aujourd_hui: DateCalendaire, maintenant: i64) -> Result<IssueReponseParLien, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jour(s: &str) -> DateCalendaire {
        DateCalendaire::analyser(s).unwrap()
    }

    #[test] // @happy — un devis envoyé, avant sa validité ou sans validité : lien permis, devis montré
    fn envoye_lien_permis() {
        let auj = jour("2026-11-19");
        assert_eq!(lien_permis(EtatDuDevis::Envoye, Some(jour("2026-12-31")), auj), Ok(()));
        assert_eq!(lien_permis(EtatDuDevis::Envoye, None, auj), Ok(()));
        assert_eq!(etat_par_lien(EtatDuDevis::Envoye, None, auj), Some(EtatParLien::Envoye));
        assert!(EtatParLien::Envoye.vaut());
    }

    #[test] // @negative — brouillon, accepté, refusé, annulé, converti : aucun lien, refus nommé
    fn fige_sans_lien() {
        let auj = jour("2026-11-19");
        assert_eq!(lien_permis(EtatDuDevis::Brouillon, None, auj), Err(REFUS_LIEN_BROUILLON));
        for e in [EtatDuDevis::Accepte, EtatDuDevis::Refuse, EtatDuDevis::Annule, EtatDuDevis::Converti] {
            assert_eq!(lien_permis(e, None, auj), Err(REFUS_LIEN_FIGE), "{e:?}");
        }
        assert_eq!(etat_par_lien(EtatDuDevis::Brouillon, None, auj), None);
        for (e, vu) in [(EtatDuDevis::Accepte, EtatParLien::Accepte), (EtatDuDevis::Refuse, EtatParLien::Refuse), (EtatDuDevis::Annule, EtatParLien::Annule), (EtatDuDevis::Converti, EtatParLien::Accepte)] {
            assert_eq!(etat_par_lien(e, None, auj), Some(vu));
            assert!(!vu.vaut(), "{vu:?} : le client ne répond plus");
        }
    }

    #[test] // @edge — le jour même de la validité, le lien vaut ; le lendemain, « expiré », sans lien neuf
    fn jour_de_la_validite() {
        let v = Some(jour("2026-11-19"));
        assert_eq!(etat_par_lien(EtatDuDevis::Envoye, v, jour("2026-11-19")), Some(EtatParLien::Envoye));
        assert_eq!(lien_permis(EtatDuDevis::Envoye, v, jour("2026-11-19")), Ok(()));
        assert_eq!(etat_par_lien(EtatDuDevis::Envoye, v, jour("2026-11-20")), Some(EtatParLien::Expire));
        assert_eq!(lien_permis(EtatDuDevis::Envoye, v, jour("2026-11-20")), Err(REFUS_LIEN_EXPIRE));
    }

    #[test] // @security — seuls les états vus par le client ont une clé ; aucune ne nomme un état interne
    fn cles_vues_par_le_client() {
        let cles: Vec<&str> = [EtatParLien::Envoye, EtatParLien::Accepte, EtatParLien::Refuse, EtatParLien::Annule, EtatParLien::Expire].iter().map(EtatParLien::cle).collect();
        assert_eq!(cles, ["envoye", "accepte", "refuse", "annule", "expire"]);
        assert!(!cles.contains(&"brouillon") && !cles.contains(&"converti"));
        assert_eq!(UsageDuLien::Acceptation.cle(), "acceptation");
        assert_eq!(UsageDuLien::Consultation.cle(), "consultation");
    }

    #[test] // @happy (5.6) — un code bien formé, un essai permis, une demande permise
    fn code_essai_demande() {
        assert!(code_bien_forme("012345"));
        let c = CodeEnCours { expire_le: 1000, essais: 0 };
        assert_eq!(essai_permis(Some(&c), 999), Ok(()));
        assert_eq!(demande_permise(Demandes::default(), 10), Some(Demandes { depuis: Some(10), nombre: 1 }));
    }

    #[test] // @negative (5.6) — code mal formé, absent, périmé ; essais comptés jusqu'à l'épuisement
    fn code_refuse() {
        for faux in ["", "12345", "1234567", "12a456", "１２３４５６"] {
            assert!(!code_bien_forme(faux), "{faux}");
        }
        assert_eq!(essai_permis(None, 0), Err(RefusCode::Aucun));
        assert_eq!(essai_permis(Some(&CodeEnCours { expire_le: 1000, essais: 0 }), 1000), Err(RefusCode::Perime));
        assert_eq!(apres_echec(1), RefusCode::Faux { restants: CODE_ESSAIS_MAX - 1 });
        assert_eq!(apres_echec(CODE_ESSAIS_MAX), RefusCode::Epuise);
        assert_eq!(essai_permis(Some(&CodeEnCours { expire_le: 1000, essais: CODE_ESSAIS_MAX }), 0), Err(RefusCode::Epuise));
        assert_eq!(RefusCode::Faux { restants: 1 }.message(), "Ce code n'est pas le bon : il reste un essai.");
    }

    #[test] // @edge (5.6) — code demandé plusieurs fois : comptées dans la fenêtre, une fenêtre neuve après
    fn demandes_comptees() {
        let mut d = Demandes::default();
        for _ in 0..CODE_DEMANDES_MAX {
            d = demande_permise(d, 100).expect("permise");
        }
        assert_eq!(demande_permise(d, 100 + CODE_FENETRE_SECONDES - 1), None, "trop de demandes");
        assert_eq!(demande_permise(d, 100 + CODE_FENETRE_SECONDES), Some(Demandes { depuis: Some(100 + CODE_FENETRE_SECONDES), nombre: 1 }));
    }

    #[test] // @security (5.6) — aucun essai au-delà du nombre permis, même avant l'expiration ; aucune
            // réponse sans code demandé ; la fenêtre des demandes ne se rouvre pas avant l'heure
    fn essais_bornes() {
        let c = CodeEnCours { expire_le: i64::MAX, essais: CODE_ESSAIS_MAX };
        assert_eq!(essai_permis(Some(&c), 0), Err(RefusCode::Epuise));
        assert_eq!(essai_permis(None, i64::MIN), Err(RefusCode::Aucun));
        let plein = Demandes { depuis: Some(0), nombre: CODE_DEMANDES_MAX };
        assert_eq!(demande_permise(plein, CODE_FENETRE_SECONDES - 1), None);
        assert_eq!(CODE_CHIFFRES, 6);
    }
}
