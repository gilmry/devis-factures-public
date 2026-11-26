//! Suivi d'activité (story 7.1, FR-060) — **pas un domaine** : des lectures, sans règle propre
//! (architecture, Couche 1, « le suivi d'activité n'est pas un domaine »). L'accueil montre les plus
//! récents de mes brouillons et de mes clients, et dit si l'identité de l'entreprise est décrite
//! (guide d'un compte neuf). Le port est une seule lecture, faite dans une seule transaction du
//! propriétaire par l'adaptateur : l'accueil est une vue cohérente, **du seul compte donné**.
#![allow(async_fn_in_trait)]

use coeur::commun::DateCalendaire;

use crate::devis::ClientDuBrouillon;
use crate::envoi::{est_expire, EtatDuDevis};
use crate::RepoError;

/// Combien de brouillons et de clients l'accueil montre, au plus.
pub const RECENTS: usize = 5;

/// Un brouillon récent : son client à jour (ou aucun : « à rattacher »), son nombre de lignes et sa
/// date de création.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrouillonRecent {
    pub id: String,
    pub client: Option<ClientDuBrouillon>,
    pub lignes: usize,
    pub cree_le: String,
}

/// Un client récent (le plus récemment créé ou modifié d'abord).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientRecent {
    pub id: String,
    pub nom: String,
}

/// L'accueil d'un compte : le plus récent d'abord, au plus `RECENTS` de chaque.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Accueil {
    pub brouillons: Vec<BrouillonRecent>,
    pub clients: Vec<ClientRecent>,
    /// L'identité de l'entreprise est-elle enregistrée (2.1) ?
    pub entreprise_decrite: bool,
    /// Le pays et le régime sont-ils choisis (2.2) ?
    pub pays_choisi: bool,
    /// Story 7.4 : les devis envoyés sans réponse (ni expirés), la validité la plus proche d'abord,
    /// au plus `RECENTS` ; posés par le cas d'usage, depuis le suivi (7.2).
    pub en_attente: Vec<DocumentSuivi>,
    /// Story 7.4 : combien attendent en tout (l'écran dit qu'il y en a d'autres).
    pub en_attente_total: usize,
    /// Story 7.4 : les documents émis les plus récents, au plus `RECENTS`.
    pub documents_recents: Vec<DocumentSuivi>,
    /// Story 6.7 : les factures à encaisser (non payées ou payées en partie), la plus ancienne
    /// d'abord, au plus `RECENTS`, et combien en tout.
    pub a_encaisser: Vec<DocumentSuivi>,
    pub a_encaisser_total: usize,
}

impl Accueil {
    /// Un compte neuf : rien d'enregistré ; l'écran le guide vers ses premières actions.
    pub fn est_neuf(&self) -> bool {
        self.brouillons.is_empty() && self.clients.is_empty() && !self.entreprise_decrite && self.documents_recents.is_empty()
    }

    /// Story 7.4 : pose ce qui attend une action et les documents récents, depuis les documents du
    /// suivi (le plus récent d'abord). Attend : un devis **envoyé** (ni répondu, ni expiré, ni annulé),
    /// la validité la plus proche d'abord (sans validité : à la fin), au plus `combien`. Story 6.7 : à
    /// part, les factures non payées ou payées en partie, la plus ancienne d'abord, au plus `combien`.
    pub fn completer(&mut self, documents: &[DocumentSuivi], combien: usize) {
        let mut a_encaisser: Vec<&DocumentSuivi> = documents.iter().filter(|d| matches!(d.etat, EtatSuivi::NonPayee | EtatSuivi::PayeeEnPartie)).collect();
        a_encaisser.reverse();
        self.a_encaisser_total = a_encaisser.len();
        self.a_encaisser = a_encaisser.into_iter().take(combien).cloned().collect();
        let mut attente: Vec<&DocumentSuivi> = documents.iter().filter(|d| d.etat == EtatSuivi::Envoye).collect();
        attente.sort_by_key(|d| d.document.devis.as_ref().and_then(|x| x.validite).map_or((1, None), |v| (0, Some(v))));
        self.en_attente_total = attente.len();
        self.en_attente = attente.into_iter().take(combien).cloned().collect();
        self.documents_recents = documents.iter().take(combien).cloned().collect();
    }
}

/// Lecture de l'accueil : `combien` brouillons et `combien` clients au plus, le plus récent d'abord.
pub trait LecturesAccueil {
    async fn accueil(&self, compte: &str, combien: usize) -> Result<Accueil, RepoError>;
}

// --- Story 7.2 : le suivi des documents émis ------------------------------------------------------

/// Les types de document du suivi, sous leur clé (celle de `document_emis.type_document`).
pub const TYPES_DE_DOCUMENT: [&str; 4] = ["devis", "facture", "facture_acompte", "avoir"];

/// Le devis d'un document émis : son identifiant (la fiche s'ouvre par lui), son état gardé et sa
/// validité. Un document émis sans devis (facture, avoir) n'en a pas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevisDuDocument {
    pub id: String,
    pub etat: EtatDuDevis,
    pub validite: Option<DateCalendaire>,
}

/// Un document émis tel que le suivi le lit : son type, sa référence, son client **tel que
/// l'instantané le porte** (jamais la fiche d'aujourd'hui), sa date d'émission, et son devis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentLu {
    pub id: String,
    pub type_document: String,
    pub reference: Option<String>,
    pub client: Option<String>,
    pub emis_le: String,
    pub devis: Option<DevisDuDocument>,
    /// Story 6.7 : une facture émise, ce qu'elle attend et ce qu'elle a reçu ; `None` : un document
    /// qui ne s'encaisse pas (devis, avoir).
    pub encaissement: Option<EncaissementDuDocument>,
    /// Story 7.3 : la monnaie et le total dû de l'instantané (`None` : instantané sans montants).
    pub montants: Option<MontantsDuDocument>,
    /// Story 6.7 : la facture dont ce document est l'émission (sa fiche s'ouvre par cet identifiant).
    pub facture_id: Option<String>,
}

/// Story 7.3 : la monnaie d'un document émis et son total dû (`None` : non calculé, G7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MontantsDuDocument {
    pub monnaie: String,
    pub total_du: Option<i64>,
}

/// Story 6.7 : le net à payer attendu d'une facture (lu dans son instantané ; `None` : non calculé,
/// G7) et la somme reçue (paiements moins contre-passations), dans la monnaie de la facture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncaissementDuDocument {
    pub monnaie: String,
    /// N12 (6.5) : l'attendu de la facture moins celui de ses avoirs émis.
    pub attendu: Option<i64>,
    pub recu: i64,
    /// 6.4 : la facture est couverte par ses avoirs (déduit, jamais gardé).
    pub annulee: bool,
}

impl EncaissementDuDocument {
    /// L'état de paiement, déduit (6.7) ; `None` : attendu non calculé.
    pub fn etat(&self) -> Option<crate::paiements::EtatDePaiement> {
        crate::paiements::EtatDePaiement::de(self.attendu, self.recu)
    }

    /// Le reste dû (zéro une fois payée) ; `None` : attendu non calculé.
    pub fn reste(&self) -> Option<i64> {
        Some(self.etat()?.reste(self.attendu?))
    }
}

/// L'état qu'affiche le suivi. « Expiré » n'est pas gardé : il se lit (S6VA-E11) — un devis envoyé
/// dont la validité est passée. Une facture émise porte son état de paiement (6.7) : non payée, payée
/// en partie, payée ; un document sans devis ni paiement attendu est « émis ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatSuivi {
    Emis,
    Envoye,
    Accepte,
    Refuse,
    Expire,
    Annule,
    Converti,
    NonPayee,
    PayeeEnPartie,
    Payee,
}

impl EtatSuivi {
    pub const TOUS: [EtatSuivi; 10] =
        [Self::Emis, Self::Envoye, Self::Accepte, Self::Refuse, Self::Expire, Self::Annule, Self::Converti, Self::NonPayee, Self::PayeeEnPartie, Self::Payee];

    pub fn cle(&self) -> &'static str {
        match self {
            Self::Emis => "emis",
            Self::Envoye => "envoye",
            Self::Accepte => "accepte",
            Self::Refuse => "refuse",
            Self::Expire => "expire",
            Self::Annule => "annule",
            Self::Converti => "converti",
            Self::NonPayee => "non_payee",
            Self::PayeeEnPartie => "payee_en_partie",
            Self::Payee => "payee",
        }
    }

    pub fn lire(cle: &str) -> Option<Self> {
        Self::TOUS.into_iter().find(|e| e.cle() == cle)
    }

    /// L'état d'un document à la date donnée : celui de son devis, « expiré » s'il est envoyé et que
    /// sa validité est passée (le jour même, il ne l'est pas) ; une facture, son état de paiement
    /// (6.7) ; sinon, « émis ».
    pub fn de(d: &DocumentLu, aujourd_hui: DateCalendaire) -> Self {
        let Some(devis) = &d.devis else {
            use crate::paiements::EtatDePaiement as P;
            // 6.4 : une facture couverte par ses avoirs est annulée, quels que soient ses paiements.
            if d.encaissement.as_ref().is_some_and(|e| e.annulee) {
                return Self::Annule;
            }
            return match d.encaissement.as_ref().and_then(EncaissementDuDocument::etat) {
                Some(P::NonPayee) => Self::NonPayee,
                Some(P::EnPartie { .. }) => Self::PayeeEnPartie,
                Some(P::Payee { .. }) => Self::Payee,
                None => Self::Emis,
            };
        };
        if est_expire(devis.etat, devis.validite, aujourd_hui) {
            return Self::Expire;
        }
        match devis.etat {
            // Un devis émis n'est jamais un brouillon ; s'il l'était, il ne serait qu'« émis ».
            EtatDuDevis::Brouillon => Self::Emis,
            EtatDuDevis::Envoye => Self::Envoye,
            EtatDuDevis::Accepte => Self::Accepte,
            EtatDuDevis::Refuse => Self::Refuse,
            EtatDuDevis::Annule => Self::Annule,
            EtatDuDevis::Converti => Self::Converti,
        }
    }
}

/// Un document du suivi, avec son état du jour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSuivi {
    pub document: DocumentLu,
    pub etat: EtatSuivi,
}

// --- Story 7.3 : les sommes en jeu ----------------------------------------------------------------

/// Les sommes en jeu (FR-062), calculées par le service seul, dans la monnaie du profil du compte :
/// le reste à encaisser (net à payer attendu de chaque facture non payée ou payée en partie, moins ses
/// paiements ; un trop-perçu ne retranche rien), et à part le total dû des devis envoyés sans réponse
/// (ni expirés). Un document dont la somme n'est pas calculée (valeur « non renseignée », G7) ou dans
/// une autre monnaie n'est pas compté : il est laissé de côté, et compté comme tel.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SommesEnJeu {
    pub reste_a_encaisser: i64,
    pub factures: usize,
    pub devis_sans_reponse: i64,
    pub devis: usize,
    pub laisses_de_cote: usize,
}

impl SommesEnJeu {
    /// Les sommes en jeu des documents du suivi, dans la monnaie `monnaie` (aucune : rien n'est
    /// compté, tout ce qui serait en jeu est laissé de côté).
    pub fn de(documents: &[DocumentSuivi], monnaie: Option<&str>) -> Self {
        let mut s = SommesEnJeu::default();
        for d in documents {
            match d.etat {
                EtatSuivi::NonPayee | EtatSuivi::PayeeEnPartie => {
                    let e = d.document.encaissement.as_ref();
                    match e.filter(|e| Some(e.monnaie.as_str()) == monnaie).and_then(EncaissementDuDocument::reste) {
                        Some(r) => {
                            s.reste_a_encaisser += r;
                            s.factures += 1;
                        }
                        None => s.laisses_de_cote += 1,
                    }
                }
                // Une facture dont l'attendu n'est pas calculé reste « émise » : laissée de côté.
                EtatSuivi::Emis if d.document.encaissement.is_some() => s.laisses_de_cote += 1,
                EtatSuivi::Envoye => {
                    let m = d.document.montants.as_ref();
                    match m.filter(|m| Some(m.monnaie.as_str()) == monnaie).and_then(|m| m.total_du) {
                        Some(t) => {
                            s.devis_sans_reponse += t;
                            s.devis += 1;
                        }
                        None => s.laisses_de_cote += 1,
                    }
                }
                _ => {}
            }
        }
        s
    }
}

/// Lecture des documents émis du compte, le plus récent d'abord (date d'émission, puis référence).
pub trait LecturesDocuments {
    async fn documents(&self, compte: &str) -> Result<Vec<DocumentLu>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jour(s: &str) -> DateCalendaire {
        DateCalendaire::analyser(s).unwrap()
    }

    fn doc(etat: Option<EtatDuDevis>, validite: Option<&str>) -> DocumentLu {
        DocumentLu {
            id: "d".into(),
            type_document: "devis".into(),
            reference: Some("D-2026-1".into()),
            client: Some("Awa".into()),
            emis_le: "2026-11-19".into(),
            devis: etat.map(|etat| DevisDuDocument { id: "x".into(), etat, validite: validite.map(jour) }),
            encaissement: None,
            montants: None,
            facture_id: None,
        }
    }

    #[test] // @happy (7.2) — l'état du devis, tel quel ; un document sans devis est « émis »
    fn etat_suivi_du_devis() {
        let j = jour("2026-11-19");
        assert_eq!(EtatSuivi::de(&doc(Some(EtatDuDevis::Envoye), Some("2026-12-01")), j), EtatSuivi::Envoye);
        assert_eq!(EtatSuivi::de(&doc(Some(EtatDuDevis::Accepte), Some("2026-01-01")), j), EtatSuivi::Accepte, "accepté : jamais expiré");
        assert_eq!(EtatSuivi::de(&doc(Some(EtatDuDevis::Annule), None), j), EtatSuivi::Annule);
        assert_eq!(EtatSuivi::de(&doc(None, None), j), EtatSuivi::Emis);
    }

    #[test] // @happy (6.7) — une facture porte son état de paiement ; attendu non calculé : « émis »
    fn etat_suivi_d_une_facture() {
        let j = jour("2026-11-19");
        let f = |attendu: Option<i64>, recu: i64| DocumentLu {
            type_document: "facture".into(),
            encaissement: Some(EncaissementDuDocument { monnaie: "ZZZ".into(), attendu, recu, annulee: false }),
            ..doc(None, None)
        };
        assert_eq!(EtatSuivi::de(&f(Some(100), 0), j), EtatSuivi::NonPayee);
        assert_eq!(EtatSuivi::de(&f(Some(100), 40), j), EtatSuivi::PayeeEnPartie);
        assert_eq!(f(Some(100), 40).encaissement.unwrap().reste(), Some(60));
        assert_eq!(EtatSuivi::de(&f(Some(100), 150), j), EtatSuivi::Payee);
        assert_eq!(EtatSuivi::de(&f(None, 0), j), EtatSuivi::Emis);
        let mut a = Accueil::default();
        a.completer(&[DocumentSuivi { etat: EtatSuivi::de(&f(Some(100), 40), j), document: f(Some(100), 40) }, DocumentSuivi { etat: EtatSuivi::Payee, document: f(Some(100), 100) }], RECENTS);
        assert_eq!(a.a_encaisser_total, 1, "une facture payée en partie est à encaisser ; payée, non");
        assert_eq!(a.en_attente_total, 0, "une facture n'attend pas de réponse comme un devis");
    }

    #[test] // @edge (6.4) — une facture couverte par ses avoirs est « annulée », même payée en partie
    fn etat_suivi_d_une_facture_annulee() {
        let j = jour("2026-11-21");
        let f = |recu: i64| DocumentLu {
            type_document: "facture".into(),
            encaissement: Some(EncaissementDuDocument { monnaie: "ZZZ".into(), attendu: Some(0), recu, annulee: true }),
            ..doc(None, None)
        };
        assert_eq!(EtatSuivi::de(&f(0), j), EtatSuivi::Annule);
        assert_eq!(EtatSuivi::de(&f(40), j), EtatSuivi::Annule, "ses paiements restent, elle est annulée");
    }

    fn en_jeu(etat: EtatSuivi, monnaie: &str, total: Option<i64>, attendu: Option<i64>, recu: i64) -> DocumentSuivi {
        let facture = !matches!(etat, EtatSuivi::Envoye);
        DocumentSuivi {
            etat,
            document: DocumentLu {
                encaissement: facture.then(|| EncaissementDuDocument { monnaie: monnaie.into(), attendu, recu, annulee: false }),
                montants: Some(MontantsDuDocument { monnaie: monnaie.into(), total_du: total }),
                ..doc(None, None)
            },
        }
    }

    #[test] // @happy (7.3) — reste à encaisser et devis sans réponse, comparés à un calcul attendu
    fn sommes_en_jeu_d_un_compte_fourni() {
        let docs = [
            en_jeu(EtatSuivi::NonPayee, "ZZZ", Some(1000), Some(1000), 0),
            en_jeu(EtatSuivi::PayeeEnPartie, "ZZZ", Some(500), Some(400), 150),
            en_jeu(EtatSuivi::Payee, "ZZZ", Some(300), Some(300), 300),
            en_jeu(EtatSuivi::Envoye, "ZZZ", Some(700), None, 0),
            en_jeu(EtatSuivi::Accepte, "ZZZ", Some(900), None, 0),
        ];
        let s = SommesEnJeu::de(&docs, Some("ZZZ"));
        assert_eq!(s, SommesEnJeu { reste_a_encaisser: 1000 + 250, factures: 2, devis_sans_reponse: 700, devis: 1, laisses_de_cote: 0 });
    }

    #[test] // @negative (7.3) — aucun document : sommes nulles ; aucune monnaie : rien n'est compté
    fn sommes_en_jeu_vides() {
        assert_eq!(SommesEnJeu::de(&[], Some("ZZZ")), SommesEnJeu::default());
        let s = SommesEnJeu::de(&[en_jeu(EtatSuivi::NonPayee, "ZZZ", Some(10), Some(10), 0)], None);
        assert_eq!((s.reste_a_encaisser, s.laisses_de_cote), (0, 1));
    }

    #[test] // @edge (7.3) — net à payer (retenue) compté, pas le total ; trop-perçu : rien ; non calculé ou autre monnaie : laissé de côté
    fn sommes_en_jeu_bords() {
        let docs = [
            en_jeu(EtatSuivi::NonPayee, "ZZZ", Some(1000), Some(950), 0),
            en_jeu(EtatSuivi::Payee, "ZZZ", Some(100), Some(100), 180),
            en_jeu(EtatSuivi::Emis, "ZZZ", None, None, 0),
            en_jeu(EtatSuivi::Envoye, "ZZZ", None, None, 0),
            en_jeu(EtatSuivi::NonPayee, "YYY", Some(10), Some(10), 0),
        ];
        let s = SommesEnJeu::de(&docs, Some("ZZZ"));
        assert_eq!(s, SommesEnJeu { reste_a_encaisser: 950, factures: 1, devis_sans_reponse: 0, devis: 0, laisses_de_cote: 3 });
    }

    #[test] // @edge (7.2) — validité passée d'un jour : expiré ; le jour même : envoyé ; sans validité : envoyé
    fn etat_suivi_expire() {
        let j = jour("2026-11-19");
        assert_eq!(EtatSuivi::de(&doc(Some(EtatDuDevis::Envoye), Some("2026-11-18")), j), EtatSuivi::Expire);
        assert_eq!(EtatSuivi::de(&doc(Some(EtatDuDevis::Envoye), Some("2026-11-19")), j), EtatSuivi::Envoye);
        assert_eq!(EtatSuivi::de(&doc(Some(EtatDuDevis::Envoye), None), j), EtatSuivi::Envoye);
    }

    #[test] // @negative, @security (7.2) — une clé inconnue n'est aucun état ; chaque clé se relit
    fn cles_d_etat() {
        assert_eq!(EtatSuivi::lire("brouillon"), None, "un brouillon n'est pas un document émis");
        assert_eq!(EtatSuivi::lire("<script>"), None);
        for e in EtatSuivi::TOUS {
            assert_eq!(EtatSuivi::lire(e.cle()), Some(e));
        }
    }

    #[test] // @happy, @edge — un compte sans rien est neuf ; un seul élément suffit à ne plus l'être
    fn compte_neuf() {
        assert!(Accueil::default().est_neuf());
        let un_client = Accueil { clients: vec![ClientRecent { id: "x".into(), nom: "Awa".into() }], ..Default::default() };
        assert!(!un_client.est_neuf());
        assert!(!Accueil { entreprise_decrite: true, ..Default::default() }.est_neuf());
    }

    fn suivi(n: usize, etat: EtatSuivi, validite: Option<&str>) -> DocumentSuivi {
        let mut d = doc(Some(EtatDuDevis::Envoye), validite);
        d.id = format!("doc-{n}");
        DocumentSuivi { document: d, etat }
    }

    #[test] // @happy (7.4) — attendent : les seuls envoyés, la validité la plus proche d'abord ; récents : dans l'ordre lu
    fn completer_attente_et_recents() {
        let docs = vec![
            suivi(1, EtatSuivi::Envoye, Some("2026-12-31")),
            suivi(2, EtatSuivi::Accepte, Some("2026-11-20")),
            suivi(3, EtatSuivi::Envoye, None),
            suivi(4, EtatSuivi::Envoye, Some("2026-11-19")),
            suivi(5, EtatSuivi::Expire, Some("2026-11-01")),
        ];
        let mut a = Accueil::default();
        a.completer(&docs, RECENTS);
        let ids: Vec<&str> = a.en_attente.iter().map(|d| d.document.id.as_str()).collect();
        assert_eq!(ids, ["doc-4", "doc-1", "doc-3"]);
        assert_eq!(a.en_attente_total, 3);
        assert_eq!(a.documents_recents.len(), 5);
        assert!(!a.est_neuf(), "un compte qui a émis n'est pas neuf");
    }

    #[test] // @negative (7.4) — accepté, refusé, expiré, annulé : rien n'attend
    fn rien_n_attend() {
        let docs: Vec<DocumentSuivi> = [EtatSuivi::Accepte, EtatSuivi::Refuse, EtatSuivi::Expire, EtatSuivi::Annule].into_iter().enumerate().map(|(n, e)| suivi(n, e, None)).collect();
        let mut a = Accueil::default();
        a.completer(&docs, RECENTS);
        assert!(a.en_attente.is_empty() && a.en_attente_total == 0);
    }

    #[test] // @edge (7.4) — nombreux devis sans réponse : au plus `combien`, le total dit ; aucun document : rien
    fn nombreux_et_aucun() {
        let docs: Vec<DocumentSuivi> = (0..40).map(|n| suivi(n, EtatSuivi::Envoye, Some("2026-12-01"))).collect();
        let mut a = Accueil::default();
        a.completer(&docs, RECENTS);
        assert_eq!((a.en_attente.len(), a.en_attente_total, a.documents_recents.len()), (RECENTS, 40, RECENTS));
        let mut vide = Accueil::default();
        vide.completer(&[], RECENTS);
        assert_eq!(vide, Accueil::default(), "l'accueil de 7.1, inchangé");
    }
}
