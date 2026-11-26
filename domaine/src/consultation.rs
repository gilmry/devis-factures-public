//! Le lien de consultation d'un document émis (story 5.7, ADR-019) : le professionnel demande le lien
//! d'une facture, d'une facture d'acompte ou d'un avoir **émis** ; le client l'ouvre sans compte, voit
//! **ce** document tel que son instantané le porte, et en télécharge le fichier. C'est le mécanisme du
//! lien d'acceptation (5.5), sans le code : jeton de 32 octets après le `#`, empreinte seule en base,
//! même table globale `lien_document`, usage `consultation`, un lien par document et par usage.
//!
//! Ce que le domaine en sait : pour quel document un lien se demande, jusqu'à quand il vaut (une
//! date calendaire, lue au fuseau du profil), et la borne des fichiers fabriqués par lien (fenêtre
//! fixe). Redemander remplace le lien (l'ancien cesse de valoir, le compteur repart) ; retirer
//! l'efface. Un lien inconnu, faux, retiré, remplacé ou périmé : la même absence.
use coeur::commun::DateCalendaire;

use crate::calendrier::plus_jours;
use crate::rendu::DocumentARemettre;
use crate::RepoError;

/// Durée de validité d'un lien de consultation, en jours, par défaut (ADR-019, point 3 ; défaut
/// réversible, question R20 ; réglable par l'environnement).
pub const VALIDITE_JOURS_DEFAUT: u32 = 30;
/// Fichiers fabriqués au plus par lien et par fenêtre, par défaut (ADR-019, point 4 ; réglable).
pub const FICHIERS_PAR_FENETRE_DEFAUT: u32 = 20;
/// Durée de la fenêtre du compteur des fichiers : 24 heures, **fixe** (elle s'ouvre au premier
/// fichier fabriqué).
pub const FENETRE_FICHIERS_SECONDES: i64 = 86_400;

pub const REFUS_LIEN_DEVIS: &str = "Un devis a son propre lien, celui par lequel le client répond : demandez-le depuis le devis.";
pub const REFUS_LIEN_EN_ATTENTE: &str = "Ce document attend sa certification : il ne se remet pas encore, son lien ne se demande pas.";
pub const REFUS_LIEN_REFUSE: &str = "Ce document a été refusé par le dispositif de certification : il ne se remet pas, son lien ne se demande pas.";
pub const REFUS_LIEN_TYPE: &str = "Ce document n'a pas de lien de consultation.";
pub const REFUS_LIEN_BROUILLON: &str = "Un brouillon de facture n'a pas de lien : émettez d'abord la facture.";
pub const REFUS_TROP_DE_FICHIERS: &str = "Ce document a été téléchargé trop de fois aujourd'hui par ce lien : réessayez demain. Il reste lisible sur cette page.";

/// Un lien de consultation se demande-t-il pour ce document émis ? Une facture, une facture d'acompte
/// ou un avoir (clés génériques), à l'état « émis » : un document qui attend sa certification, ou que
/// le dispositif a refusé, n'est pas imprimable (ADR-016, point 7) ; un devis a son lien d'acceptation.
pub fn consultation_permise(type_document: &str, etat: &str) -> Result<(), &'static str> {
    match type_document {
        "facture" | "facture_acompte" | "avoir" => {}
        "devis" => return Err(REFUS_LIEN_DEVIS),
        _ => return Err(REFUS_LIEN_TYPE),
    }
    match etat {
        "emis" => Ok(()),
        "refuse_par_le_dispositif" => Err(REFUS_LIEN_REFUSE),
        _ => Err(REFUS_LIEN_EN_ATTENTE),
    }
}

/// Le dernier jour où un lien créé `cree_le` vaut : `jours` jours plus tard (ce jour compris).
pub fn valable_jusqu_au(cree_le: DateCalendaire, jours: u32) -> Option<DateCalendaire> {
    plus_jours(cree_le, jours)
}

/// Le lien vaut encore : jusqu'au jour de son échéance compris, à la date du jour du profil (P14).
pub fn lien_vaut(valable_jusqu_au: DateCalendaire, aujourd_hui: DateCalendaire) -> bool {
    aujourd_hui <= valable_jusqu_au
}

/// Les fichiers fabriqués par un lien, comptés par fenêtre fixe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FichiersComptes {
    /// Début de la fenêtre en cours (secondes) : le premier fichier fabriqué.
    pub depuis: Option<i64>,
    pub nombre: u32,
}

/// Un fichier de plus est-il permis ? Rend le compte après lui : la fenêtre en cours poursuivie, ou
/// une fenêtre neuve si la précédente est finie (le compteur repart à un). `None` : la borne est
/// atteinte dans la fenêtre en cours.
pub fn fichier_permis(c: FichiersComptes, maintenant: i64, max: u32) -> Option<FichiersComptes> {
    match c.depuis {
        Some(debut) if maintenant - debut < FENETRE_FICHIERS_SECONDES => (c.nombre < max).then_some(FichiersComptes { depuis: Some(debut), nombre: c.nombre + 1 }),
        _ => (max >= 1).then_some(FichiersComptes { depuis: Some(maintenant), nombre: 1 }),
    }
}

/// Le document que vise une demande de lien : la facture `facture` du compte, ou l'un de ses avoirs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentVise {
    /// Aucune facture de ce compte sous cet identifiant, ou aucun avoir de cette facture.
    Absent,
    /// La facture est encore un brouillon : rien d'émis.
    Brouillon,
    /// Le document émis : son identifiant, son type et son état d'émission.
    Emis { document: String, type_document: String, etat: String },
}

/// Issue d'un tirage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueTirage {
    /// Le jeton tiré, remis une seule fois (son empreinte seule est gardée) ; la trace est écrite.
    Tire(String),
    /// Aucun document émis de ce compte sous cet identifiant.
    Absent,
    /// Le document n'admet pas de lien : rien n'est écrit, ni lien ni trace.
    Refuse(&'static str),
}

/// Un lien en cours, tel que le professionnel le voit sur la fiche (jamais le jeton).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LienEnCours {
    /// L'avoir visé ; `None` : la facture elle-même.
    pub avoir: Option<String>,
    pub cree_le: String,
    pub valable_jusqu_au: DateCalendaire,
}

/// Un document lu par son lien de consultation, dans la transaction du propriétaire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentParLien {
    /// Le compte du professionnel (jamais rendu au client).
    pub compte: String,
    pub document: DocumentARemettre,
    /// La date d'émission, au fuseau du profil.
    pub emis_le: String,
    /// Le nombre d'avoirs émis qui citent ce document (une facture) ; rien d'autre d'eux.
    pub avoirs: u32,
    pub valable_jusqu_au: DateCalendaire,
}

/// Issue du comptage d'un fichier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueFichier {
    /// Compté : le fichier peut être fabriqué.
    Permis,
    /// Le lien n'existe pas (ou plus).
    Absent,
    /// La borne de la fenêtre en cours est atteinte.
    Epuise,
}

/// Port des liens de consultation.
pub trait LiensDeConsultation {
    /// Le document émis de la facture `facture` du compte, ou de son avoir `avoir`.
    async fn viser(&self, compte: &str, facture: &str, avoir: Option<&str>) -> Result<DocumentVise, RepoError>;
    /// Tire un nouveau jeton pour le document émis `document` du compte : la ligne du lien est créée,
    /// ou son empreinte et ses dates remplacées et son compteur remis à zéro (l'ancien jeton cesse de
    /// valoir) ; une ligne `trace_remise` (voie « lien ») est écrite, dans la même transaction.
    async fn tirer(&self, compte: &str, document: &str, valable_jusqu_au: DateCalendaire, maintenant: i64) -> Result<IssueTirage, RepoError>;
    /// Retire le lien du document : la ligne est effacée. `false` : il n'y en avait pas.
    async fn retirer(&self, compte: &str, document: &str) -> Result<bool, RepoError>;
    /// Les liens de consultation en cours de la facture et de ses avoirs.
    async fn en_cours(&self, compte: &str, facture: &str) -> Result<Vec<LienEnCours>, RepoError>;
    /// Le document d'un jeton : lu par l'empreinte (table globale, avant de connaître le compte), puis
    /// dans la transaction du propriétaire. Inconnu, retiré, remplacé, d'un autre usage : `None`.
    async fn lire(&self, jeton: &str) -> Result<Option<DocumentParLien>, RepoError>;
    /// Compte un fichier de plus pour ce lien, la ligne verrouillée : deux demandes simultanées ne
    /// passent pas toutes deux la borne. Seule écriture qu'un lien permette.
    async fn compter_fichier(&self, jeton: &str, maintenant: i64, max: u32) -> Result<IssueFichier, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(t: &str) -> DateCalendaire {
        DateCalendaire::analyser(t).unwrap()
    }

    #[test] // @happy — facture, facture d'acompte, avoir émis : lien permis, valable trente jours
    fn happy_documents_permis() {
        for t in ["facture", "facture_acompte", "avoir"] {
            assert_eq!(consultation_permise(t, "emis"), Ok(()), "{t}");
        }
        let fin = valable_jusqu_au(j("2026-11-23"), VALIDITE_JOURS_DEFAUT).unwrap();
        assert_eq!(fin, j("2026-12-23"));
        assert!(lien_vaut(fin, j("2026-11-23")) && lien_vaut(fin, j("2026-12-01")));
        assert_eq!(fichier_permis(FichiersComptes::default(), 100, FICHIERS_PAR_FENETRE_DEFAUT), Some(FichiersComptes { depuis: Some(100), nombre: 1 }));
    }

    #[test] // @negative — devis, type inconnu, document en attente ou refusé par le dispositif : refus
            // nommés ; lien périmé ; vingt et unième fichier dans la fenêtre
    fn negative_refus() {
        assert_eq!(consultation_permise("devis", "emis"), Err(REFUS_LIEN_DEVIS));
        assert_eq!(consultation_permise("autre", "emis"), Err(REFUS_LIEN_TYPE));
        assert_eq!(consultation_permise("facture", "en_attente_de_certification"), Err(REFUS_LIEN_EN_ATTENTE));
        assert_eq!(consultation_permise("avoir", "refuse_par_le_dispositif"), Err(REFUS_LIEN_REFUSE));
        assert_eq!(consultation_permise("facture", ""), Err(REFUS_LIEN_EN_ATTENTE), "un état inconnu ne se remet pas");
        assert!(!lien_vaut(j("2026-12-23"), j("2026-12-24")));
        let mut c = FichiersComptes::default();
        for _ in 0..FICHIERS_PAR_FENETRE_DEFAUT {
            c = fichier_permis(c, 100, FICHIERS_PAR_FENETRE_DEFAUT).expect("permis");
        }
        assert_eq!(c.nombre, 20);
        assert_eq!(fichier_permis(c, 100 + FENETRE_FICHIERS_SECONDES - 1, FICHIERS_PAR_FENETRE_DEFAUT), None, "vingt et unième refusé");
    }

    #[test] // @edge — échéance le jour même ; fenêtre fixe : écoulée, le compteur repart à un, et elle
            // ne glisse pas ; durée nulle (le lien ne vaut que le jour de sa création)
    fn edge_echeance_et_fenetre() {
        let fin = valable_jusqu_au(j("2026-11-23"), 0).unwrap();
        assert!(lien_vaut(fin, j("2026-11-23")) && !lien_vaut(fin, j("2026-11-24")));
        let plein = FichiersComptes { depuis: Some(100), nombre: 20 };
        assert_eq!(fichier_permis(plein, 100 + FENETRE_FICHIERS_SECONDES, 20), Some(FichiersComptes { depuis: Some(100 + FENETRE_FICHIERS_SECONDES), nombre: 1 }));
        let en_cours = fichier_permis(FichiersComptes { depuis: Some(100), nombre: 3 }, 5000, 20).unwrap();
        assert_eq!(en_cours, FichiersComptes { depuis: Some(100), nombre: 4 }, "la fenêtre ne glisse pas : son début reste le premier fichier");
        assert_eq!(valable_jusqu_au(j("9999-12-31"), 30), None);
    }

    #[test] // @security — une borne nulle ne laisse rien fabriquer ; une horloge qui recule n'offre pas
            // de fichier au-delà de la borne ; aucun texte de refus ne nomme un compte ni un client
    fn security_bornes() {
        assert_eq!(fichier_permis(FichiersComptes::default(), 0, 0), None);
        assert_eq!(fichier_permis(FichiersComptes { depuis: Some(100), nombre: 0 }, 150, 0), None);
        assert_eq!(fichier_permis(FichiersComptes { depuis: Some(1000), nombre: 20 }, 10, 20), None, "horloge reculée : la fenêtre en cours tient");
        for m in [REFUS_LIEN_DEVIS, REFUS_LIEN_EN_ATTENTE, REFUS_LIEN_REFUSE, REFUS_LIEN_TYPE, REFUS_TROP_DE_FICHIERS] {
            assert!(!m.contains('@') && !m.contains("compte"), "{m}");
        }
    }
}
