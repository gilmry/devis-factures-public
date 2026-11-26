//! L'émission (S0.19 ; ADR-016, points 5 à 7, garanties G1, G3, G4 ; ADR-017, points 2, 4 et 5).
//!
//! Émettre, c'est **sceller** : le cœur reçoit la demande (type, parties, lignes, textes écrits par
//! le service), la date calendaire d'émission dans le fuseau P14 (donnée par l'`Horloge`, hors du
//! cœur : le cœur ne lit pas l'horloge), le rang que tient le compteur verrouillé et l'identité du
//! cœur ; il contrôle, calcule, et rend un [`DocumentEmis`] dont l'instantané est écrit une fois
//! pour toutes (texte canonique) avec son empreinte. Rien n'y est relu ailleurs ensuite (G4).
//!
//! Ce qui vient du profil, à la date d'émission : les types offerts (P7), qui attribue le numéro
//! (P8), la durée de conservation (P11, en mois ; **vide** si « non renseigné »), le fuseau (P14),
//! l'état de raccordement du dispositif (P12). **Aucune valeur de pays n'est écrite ici.**
//!
//! États d'émission : « émis » ; « en attente de certification » et « refusé par le dispositif »
//! (ADR-016, point 7), portés par le socle et employés par **aucun** profil livré (leur dispositif
//! n'est pas raccordé). Le port [`EmissionCertifiee`] n'a pas d'adaptateur.
mod avertissement;
pub mod avoir;
mod canonique;
mod interdictions;
mod mentions;
pub mod montants;
pub mod numerotation;

pub use avertissement::{avertissement_d_emission, etat_raccordement, EtatRaccordement, PROVENANCE_AVERTISSEMENT};
pub use avoir::{registre_avoirs, ColonneRegistre, SorteColonne, couverte, regle_avoir, reste_a_crediter, sceller_avoir, AvoirAnterieur, DemandeAvoir, FactureOrigine, LigneCreditee, LigneOrigine, Plafond, ProvenanceRegle, RegleAvoir};
pub use canonique::J;
pub use montants::{ArrondiScelle, MontantsScelles, PrelevementScelle, TaxeScellee};
pub use mentions::mentions_du_document;
pub use interdictions::{controler as controler_interdictions, interdictions_du_regime, interdictions_touchees, Contenu, LigneDeTaxe, INTERDICTIONS_CONNUES};

use crate::calcul::{calculer, LigneSaisie, Parties};
use crate::commun::{sha256_hex, DateCalendaire, Identifiant, Montant};
use crate::profil::{Brut, Profil, Resolution, Valeur};
use std::fmt;

/// Version du cœur homologable (celle de son manifeste et de la tête de son journal, S0.17).
pub const VERSION_DU_COEUR: &str = env!("CARGO_PKG_VERSION");

/// Les types de documents du socle (P7 dit lesquels un profil offre). Clés génériques, jamais un
/// libellé ni un code de pays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TypeDocument {
    Devis,
    Facture,
    FactureAcompte,
    Avoir,
}

impl TypeDocument {
    pub const TOUS: [TypeDocument; 4] = [Self::Devis, Self::Facture, Self::FactureAcompte, Self::Avoir];

    pub fn cle(&self) -> &'static str {
        match self {
            Self::Devis => "devis",
            Self::Facture => "facture",
            Self::FactureAcompte => "facture_acompte",
            Self::Avoir => "avoir",
        }
    }

    pub fn lire(cle: &str) -> Option<Self> {
        Self::TOUS.into_iter().find(|t| t.cle() == cle)
    }
}

/// États d'émission (ADR-016, point 7). Les deux derniers ne sont atteints par aucun profil livré.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EtatEmission {
    Emis,
    EnAttenteDeCertification,
    RefuseParLeDispositif,
}

impl EtatEmission {
    pub const TOUS: [EtatEmission; 3] = [Self::Emis, Self::EnAttenteDeCertification, Self::RefuseParLeDispositif];

    pub fn cle(&self) -> &'static str {
        match self {
            Self::Emis => "emis",
            Self::EnAttenteDeCertification => "en_attente_de_certification",
            Self::RefuseParLeDispositif => "refuse_par_le_dispositif",
        }
    }

    pub fn lire(cle: &str) -> Option<Self> {
        Self::TOUS.into_iter().find(|e| e.cle() == cle)
    }
}

/// Qui attribue le numéro (P8, ADR-016 point 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttribuePar {
    Service,
    Dispositif,
}

/// Le numéro attribué par le service : sa série et son rang dans la série.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numero {
    pub serie: String,
    pub rang: u64,
}

impl Numero {
    /// Le préfixe réglé par le professionnel (story 2.3), s'il y en a un : il nomme la série.
    pub fn prefixe(&self) -> Option<&str> {
        numerotation::prefixe_de_serie(&self.serie)
    }

    /// La référence visible : le préfixe éventuel, suivi du rang.
    pub fn reference(&self) -> String {
        numerotation::reference(&self.serie, self.rang)
    }
}

/// La date d'émission, telle que l'`Horloge` la donne : date calendaire dans le fuseau P14, nom du
/// fuseau et version de la base des fuseaux qui ont servi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateEmission {
    pub date: DateCalendaire,
    pub fuseau: String,
    pub base_des_fuseaux: String,
}

/// L'identité du cœur qui scelle : sa version et son empreinte (S0.17), posées dans l'instantané.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentiteCoeur {
    pub version: String,
    pub empreinte: String,
}

/// Un texte que le service écrit sur le document (mention, libellé du gabarit), avec, s'il vient du
/// profil, l'emplacement de la valeur (« P7 mentions arrete_x »). Le contrôle des interdictions
/// (G8) porte sur tous ces textes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TexteEcrit {
    pub texte: String,
    pub provenance: Option<String>,
}

/// Une ligne du document : la désignation saisie et ce que la chaîne de calcul lit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneEmise {
    pub designation: String,
    pub saisie: LigneSaisie,
}

/// Le client au moment de l'émission : son identifiant (la colonne `client`, sans clé étrangère)
/// et ce que l'instantané garde de sa fiche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientEmis {
    pub id: Identifiant,
    pub champs: Vec<(String, String)>,
}

/// Ce que l'on demande d'émettre. **Aucun numéro** : la référence n'est jamais choisie par l'écran
/// ni par l'appelant, elle vient du compteur (G3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemandeEmission {
    pub type_document: TypeDocument,
    /// Régime et déclarations de l'émetteur, qualités et identifiants présents du client.
    pub parties: Parties,
    /// Identité de l'émetteur au jour de l'émission (champ, valeur), dans l'ordre du gabarit.
    pub emetteur: Vec<(String, String)>,
    pub client: Option<ClientEmis>,
    pub lignes: Vec<LigneEmise>,
    /// Mentions et libellés que le service écrit.
    pub textes: Vec<TexteEcrit>,
    /// Le document d'origine (la facture d'un avoir, le devis d'une facture).
    pub document_origine: Option<Identifiant>,
    /// Empreinte du logo figé à l'émission (S4), s'il y en a un.
    pub logo: Option<String>,
}

/// Story 4.7 : ce que l'émetteur écrit lui-même sur le document et que l'instantané garde (G4) pour
/// être relu et repris (4.12) : l'unité de chaque ligne, dans l'ordre des lignes ; la date de
/// validité, les notes et les conditions ; le motif de chaque exclusion déclarée, dans l'ordre de
/// `Parties::exclusions`. **Texte libre de l'émetteur** : il n'est pas contrôlé contre les
/// interdictions (limite nommée, ADR-016, point 4) ; il ne s'écrit dans l'instantané que présent,
/// de sorte qu'un document sans complément garde l'instantané de 0.2.1, octet pour octet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Complements {
    /// Vide, ou une entrée par ligne.
    pub unites: Vec<Option<String>>,
    pub validite: Option<DateCalendaire>,
    pub notes: Option<String>,
    pub conditions: Option<String>,
    /// Au plus un motif par exclusion déclarée.
    pub motifs: Vec<String>,
    /// Story 6.10 : le texte de l'avertissement de non-certification **vu** par l'émetteur avant de
    /// confirmer (écrit par le service à la confirmation, jamais par l'écran). Exigé, mot pour mot,
    /// pour une facture, une facture d'acompte ou un avoir tant que le dispositif du profil est
    /// « requis, non raccordé » ; gardé dans l'instantané avec sa provenance, seulement présent.
    pub avertissement_vu: Option<String>,
}

/// Ce que l'émission reçoit de l'extérieur du cœur, au moment de sceller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scellement {
    /// Identifiant du document émis (tiré par le service).
    pub id: Identifiant,
    pub date: DateEmission,
    /// Le rang que le compteur verrouillé attribuerait (dernier + 1). Il n'est consommé que si le
    /// profil dit que le service attribue le numéro, et seulement si l'émission aboutit.
    pub rang_suivant: u64,
    pub coeur: IdentiteCoeur,
    /// Story 2.3 : le préfixe que le professionnel a réglé pour ce type, lu **sous le verrou** du
    /// compteur (le réglage du jour de l'émission) ; `None` : la forme du socle.
    pub prefixe: Option<String>,
}

/// Refus d'émettre : **rien n'est émis et aucune référence n'est consommée**. Chaque refus nomme
/// sa raison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusEmission {
    /// Document incomplet (aucune ligne, émetteur sans nom…).
    Incomplet(String),
    /// Le profil n'offre pas ce type de document à cette date (P7).
    TypeNonOffert(String),
    /// Le profil ne permet pas de sceller (valeur manquante, forme inconnue, fuseau qui ne
    /// correspond pas).
    Profil(String),
    /// La chaîne de calcul refuse (traitement inconnu, non permis au régime…).
    Calcul(String),
    /// Ce qu'un profil interdit ne s'émet pas (G8, S0.20) : le code de l'interdiction et le régime.
    Interdiction { code: String, regime: String, detail: String },
    /// Story 6.10 : l'avertissement de non-certification du profil n'a pas été vu (appel direct, ou
    /// texte révisé depuis qu'il a été montré) : la clé du type de document.
    AvertissementNonVu(String),
    /// Story 6.5 : un avoir que le socle ou le profil refuse (P13) : `motif_exige`, `contenu`,
    /// `plafond`, `origine` ; et ce qui le touche.
    Avoir { code: String, detail: String },
}

impl fmt::Display for RefusEmission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Incomplet(m) => write!(f, "document incomplet : {m}"),
            Self::TypeNonOffert(t) => write!(f, "type de document non offert par le profil à cette date : « {t} »"),
            Self::Profil(m) => write!(f, "profil : {m}"),
            Self::Calcul(m) => write!(f, "calcul : {m}"),
            Self::Interdiction { code, regime, detail } => {
                write!(f, "interdit par le profil au régime « {regime} » : {code} ({detail})")
            }
            Self::AvertissementNonVu(t) => {
                write!(f, "l'avertissement du profil n'a pas été montré avant l'émission de ce document (« {t} ») : rien n'est émis")
            }
            Self::Avoir { code, detail } => write!(f, "avoir refusé ({code}) : {detail}"),
        }
    }
}

impl std::error::Error for RefusEmission {}

/// Un document émis. Il ne se construit que par [`sceller`] ; ses champs ne changent plus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentEmis {
    id: Identifiant,
    type_document: TypeDocument,
    numero: Option<Numero>,
    etat: EtatEmission,
    emis_le: DateCalendaire,
    fuseau: String,
    base_des_fuseaux: String,
    conservation_mois: Option<u32>,
    client: Option<Identifiant>,
    document_origine: Option<Identifiant>,
    profil_code: String,
    profil_revision: u32,
    profil_empreinte: String,
    coeur: IdentiteCoeur,
    monnaie: String,
    total_du: Option<i64>,
    net_a_payer: Option<i64>,
    logo: Option<String>,
    /// 6.5 : les montants scellés, ceux du bloc `montants` de l'instantané.
    montants: MontantsScelles,
    instantane: String,
    empreinte_contenu: String,
}

impl DocumentEmis {
    pub fn id(&self) -> &Identifiant {
        &self.id
    }
    pub fn type_document(&self) -> TypeDocument {
        self.type_document
    }
    pub fn numero(&self) -> Option<&Numero> {
        self.numero.as_ref()
    }
    pub fn etat(&self) -> EtatEmission {
        self.etat
    }
    /// Date calendaire d'émission, dans le fuseau P14 du profil de l'émetteur.
    pub fn emis_le(&self) -> DateCalendaire {
        self.emis_le
    }
    /// Nom du fuseau (P14) et version de la base des fuseaux qui ont servi à dater l'émission.
    pub fn fuseau(&self) -> &str {
        &self.fuseau
    }
    pub fn base_des_fuseaux(&self) -> &str {
        &self.base_des_fuseaux
    }
    /// Durée P11 du jour d'émission, en mois ; `None` si P11 est « non renseigné » (ADR-017).
    pub fn conservation_mois(&self) -> Option<u32> {
        self.conservation_mois
    }
    pub fn client(&self) -> Option<&Identifiant> {
        self.client.as_ref()
    }
    pub fn document_origine(&self) -> Option<&Identifiant> {
        self.document_origine.as_ref()
    }
    pub fn profil_code(&self) -> &str {
        &self.profil_code
    }
    pub fn profil_revision(&self) -> u32 {
        self.profil_revision
    }
    pub fn profil_empreinte(&self) -> &str {
        &self.profil_empreinte
    }
    pub fn coeur(&self) -> &IdentiteCoeur {
        &self.coeur
    }
    /// Code de la monnaie (P1), tel que le profil le donne.
    pub fn monnaie(&self) -> &str {
        &self.monnaie
    }
    /// Total dû, en unités mineures ; `None` s'il n'est pas calculé (G7).
    pub fn total_du(&self) -> Option<i64> {
        self.total_du
    }
    /// Net à payer attendu, en unités mineures, s'il existe (une retenue s'applique).
    pub fn net_a_payer(&self) -> Option<i64> {
        self.net_a_payer
    }
    /// Les montants scellés (le bloc `montants` de l'instantané).
    pub fn montants(&self) -> &MontantsScelles {
        &self.montants
    }
    /// Empreinte du logo figé, citée par l'instantané (S4).
    pub fn logo(&self) -> Option<&str> {
        self.logo.as_deref()
    }
    /// L'instantané, texte canonique : ce qui sera relu, toujours identique.
    pub fn instantane(&self) -> &str {
        &self.instantane
    }
    /// Empreinte SHA-256 de l'instantané.
    pub fn empreinte_contenu(&self) -> &str {
        &self.empreinte_contenu
    }
}

/// Port d'un dispositif d'émission certifiée (ADR-016, point 6). **Aucun adaptateur** : aucun
/// profil livré n'a de dispositif raccordé. Une demande est rejouable sans doublon.
pub trait EmissionCertifiee {
    fn demander(&self, document: &DocumentEmis) -> Result<ReponseDispositif, RefusDispositif>;
}

/// Ce que renvoie un dispositif : un numéro (quand il attribue) et ses éléments de sécurité.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReponseDispositif {
    pub numero: Option<String>,
    pub elements: Vec<(String, String)>,
}

/// Refus du dispositif : définitif (le document passe « refusé par le dispositif ») ou à rejouer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusDispositif {
    Definitif(String),
    ARejouer(String),
}

// --- Lectures du profil à la date d'émission -------------------------------------------------

fn renseignee<'a>(profil: &'a Profil, parametre: &str, cle: &str, id: Option<&str>, date: DateCalendaire) -> Option<&'a Valeur> {
    match profil.resoudre(parametre, cle, id, date) {
        Resolution::Renseignee(v) => Some(v),
        Resolution::NonRenseignee(_) => None,
    }
}

fn textes_de(b: Option<&Brut>) -> Vec<String> {
    b.and_then(Brut::liste).unwrap_or(&[]).iter().filter_map(|x| x.texte().map(str::to_string)).collect()
}

/// Les types offerts par le profil à `date` (P7).
pub fn types_offerts(profil: &Profil, date: DateCalendaire) -> Vec<String> {
    renseignee(profil, "P7", "types_offerts", None, date).map(|v| textes_de(v.contenu().champ("types"))).unwrap_or_default()
}

/// Qui attribue le numéro à `date` (P8) : la clé `attribue_par`, ou à défaut le champ du même nom
/// porté par `numero_unique`. Une valeur absente ou inconnue est un refus (on ne devine pas).
pub fn attribue_par(profil: &Profil, date: DateCalendaire) -> Result<AttribuePar, RefusEmission> {
    let lu = renseignee(profil, "P8", "attribue_par", None, date)
        .and_then(|v| v.contenu().champ("attribue_par").and_then(Brut::texte))
        .or_else(|| renseignee(profil, "P8", "numero_unique", None, date).and_then(|v| v.contenu().champ("attribue_par").and_then(Brut::texte)));
    match lu {
        Some("service") => Ok(AttribuePar::Service),
        Some("dispositif") => Ok(AttribuePar::Dispositif),
        Some(autre) => Err(RefusEmission::Profil(format!("P8 : attribution du numéro inconnue du socle : « {autre} »"))),
        None => Err(RefusEmission::Profil("P8 : qui attribue le numéro n'est pas renseigné".into())),
    }
}

/// La durée de conservation P11 à `date`, en mois ; `None` si elle est « non renseignée » (G7).
pub fn conservation_mois(profil: &Profil, date: DateCalendaire) -> Result<Option<u32>, RefusEmission> {
    let Some(v) = renseignee(profil, "P11", "conservation", None, date) else { return Ok(None) };
    let c = v.contenu();
    let mois = match (c.champ("duree_mois").and_then(Brut::entier), c.champ("duree_ans").and_then(Brut::entier)) {
        (Some(m), _) => Some(m),
        (None, Some(a)) => a.checked_mul(12),
        (None, None) => return Ok(None), // la valeur ne dit pas de durée : rien n'est inventé
    };
    match mois.and_then(|m| u32::try_from(m).ok()).filter(|m| *m > 0) {
        Some(m) => Ok(Some(m)),
        None => Err(RefusEmission::Profil("P11 : durée de conservation hors bornes".into())),
    }
}

/// L'état d'émission au scellement : « en attente de certification » seulement si le dispositif
/// du profil est raccordé (P12) et que le type a un code du dispositif (P7) ; sinon « émis ».
pub fn etat_initial(profil: &Profil, type_document: TypeDocument, date: DateCalendaire) -> EtatEmission {
    let raccorde = renseignee(profil, "P12", "etat_raccordement", None, date)
        .and_then(|v| v.contenu().champ("etat").and_then(Brut::texte))
        == Some("raccorde");
    let concerne = renseignee(profil, "P7", "codes_dispositif_types", None, date).is_some_and(|v| v.contenu().champ(type_document.cle()).is_some());
    if raccorde && concerne {
        EtatEmission::EnAttenteDeCertification
    } else {
        EtatEmission::Emis
    }
}

/// La série d'un type à `date` (P8, `series`) : le défaut du socle est « une suite par type de
/// document, sans remise à zéro » (en attendant R5) ; toute autre forme est refusée.
pub fn serie(profil: &Profil, type_document: TypeDocument, date: DateCalendaire) -> Result<String, RefusEmission> {
    let forme = renseignee(profil, "P8", "series", None, date)
        .or_else(|| profil.defaut_du_socle("P8", "series", None))
        .and_then(|v| v.contenu().champ("series").and_then(Brut::texte));
    match forme {
        None | Some("une_suite_par_type_de_document") => Ok(type_document.cle().to_string()),
        Some(autre) => Err(RefusEmission::Profil(format!("P8 : forme de série non prise en charge par le socle : « {autre} »"))),
    }
}

// --- Sceller ---------------------------------------------------------------------------------

fn montant(m: &Montant) -> J {
    J::Entier(m.unites_mineures())
}

pub(crate) fn valeur_resolue(v: &Valeur) -> J {
    J::Objet(vec![
        ("parametre", J::texte(v.parametre())),
        ("cle", J::texte(v.cle())),
        ("id", J::option_texte(v.id())),
        ("origine", J::texte(match v.origine() {
            crate::profil::Origine::Source => "source",
            crate::profil::Origine::Choix => "choix",
            crate::profil::Origine::DefautDuSocle => "defaut_du_socle",
            crate::profil::Origine::Produit => "produit",
        })),
        ("source", J::option_texte(v.source())),
        ("decide_par", J::option_texte(v.decide_par())),
    ])
}

fn champs(c: &[(String, String)]) -> J {
    J::Liste(c.iter().map(|(k, v)| J::Liste(vec![J::texte(k), J::texte(v)])).collect())
}

/// Scelle un document : contrôle, calcule à la date d'émission, attribue le numéro si le service
/// l'attribue, écrit l'instantané et son empreinte. Un refus ne consomme rien.
pub fn sceller(profil: &Profil, demande: &DemandeEmission, s: &Scellement) -> Result<DocumentEmis, RefusEmission> {
    sceller_complete(profil, demande, &Complements::default(), s)
}

/// [`sceller`], avec ce que l'émetteur écrit lui-même ([`Complements`], story 4.7).
pub fn sceller_complete(profil: &Profil, demande: &DemandeEmission, complements: &Complements, s: &Scellement) -> Result<DocumentEmis, RefusEmission> {
    if demande.type_document == TypeDocument::Avoir && demande.document_origine.is_some() {
        // 6.5 : un avoir rattaché à une facture passe par `sceller_avoir` (contenu, motif, plafond).
        return Err(RefusEmission::Avoir { code: "origine".into(), detail: "un avoir rattaché à une facture se scelle par sceller_avoir".into() });
    }
    sceller_interne(profil, demande, complements, s, None)
}

/// Le scellement commun ; `avoir` : l'avoir préparé par [`avoir::sceller_avoir`] (calcul à la date de
/// la facture, plafond, solde par différence, objet `avoir` de l'instantané).
pub(crate) fn sceller_interne(profil: &Profil, demande: &DemandeEmission, complements: &Complements, s: &Scellement, avoir: Option<&avoir::AvoirPrepare<'_>>) -> Result<DocumentEmis, RefusEmission> {
    let date = s.date.date;
    if !complements.unites.is_empty() && complements.unites.len() != demande.lignes.len() {
        return Err(RefusEmission::Incomplet("une unité par ligne, ou aucune".into()));
    }
    if complements.motifs.len() > demande.parties.exclusions.len() {
        return Err(RefusEmission::Incomplet("un motif sans exclusion déclarée".into()));
    }
    // Complétude.
    if demande.lignes.is_empty() {
        return Err(RefusEmission::Incomplet("aucune ligne".into()));
    }
    if !demande.emetteur.iter().any(|(k, v)| k == "nom" && !v.trim().is_empty()) {
        return Err(RefusEmission::Incomplet("l'émetteur n'a pas de nom".into()));
    }
    if demande.lignes.iter().any(|l| l.designation.trim().is_empty()) {
        return Err(RefusEmission::Incomplet("une ligne n'a pas de désignation".into()));
    }
    if demande.parties.regime.trim().is_empty() {
        return Err(RefusEmission::Incomplet("le régime de l'émetteur n'est pas dit".into()));
    }
    // Le fuseau qui a servi est celui du profil à la date d'émission (P14).
    match profil.fuseau(date) {
        Some(f) if f == s.date.fuseau => {}
        Some(f) => return Err(RefusEmission::Profil(format!("P14 : date donnée dans le fuseau « {} », le profil dit « {f} »", s.date.fuseau))),
        None => return Err(RefusEmission::Profil("P14 : fuseau non renseigné à la date d'émission".into())),
    }
    // Type offert (P7).
    let cle_type = demande.type_document.cle();
    if !types_offerts(profil, date).iter().any(|t| t == cle_type) {
        return Err(RefusEmission::TypeNonOffert(cle_type.into()));
    }
    // Story 6.10 : l'avertissement exigé à la date d'émission a été vu, mot pour mot.
    let avertissement = avertissement::controler(profil, demande.type_document, date, complements.avertissement_vu.as_deref())?;
    // Calcul à la date d'émission.
    let saisies: Vec<LigneSaisie> = demande.lignes.iter().map(|l| l.saisie.clone()).collect();
    let date_calcul = avoir.map_or(date, |a| a.date_calcul);
    let calcul = calculer(profil, &demande.parties, &saisies, date_calcul).map_err(|e| RefusEmission::Calcul(e.to_string()))?;
    let calcules = MontantsScelles::de(&calcul);
    let montants_scelles = match avoir {
        Some(a) if a.solde => avoir::par_difference(a, &calcules),
        _ => calcules,
    };
    if let Some(a) = avoir {
        avoir::controler_plafond(a, &montants_scelles)?;
    }
    // Interdictions du régime du jour (G8, S0.20) : avant de sceller, sur tout ce qui est écrit.
    let contenu = Contenu::depuis(&calcul, demande);
    controler_interdictions(profil, &demande.parties.regime, date, &contenu)?;
    // Numéro (P8), conservation (P11), état (P12).
    let numero = match attribue_par(profil, date)? {
        AttribuePar::Service => Some(Numero { serie: numerotation::serie_reglee(profil, demande.type_document, date, s.prefixe.as_deref())?, rang: s.rang_suivant }),
        AttribuePar::Dispositif => None,
    };
    if numero.as_ref().is_some_and(|n| n.rang == 0) {
        return Err(RefusEmission::Profil("rang de numéro nul : le compteur commence à 1".into()));
    }
    let conservation = conservation_mois(profil, date)?;
    let etat = etat_initial(profil, demande.type_document, date);

    // Valeurs du profil qui ont servi, résolues à la date.
    let mut resolues = Vec::new();
    for (p, c, id) in [
        ("P1", "monnaie", None),
        ("P3", "regime", Some(demande.parties.regime.as_str())),
        ("P7", "types_offerts", None),
        ("P8", "attribue_par", None),
        ("P8", "numero_unique", None),
        ("P11", "conservation", None),
        ("P12", "etat_raccordement", None),
        ("P14", "fuseau", None),
    ] {
        if let Some(v) = renseignee(profil, p, c, id, date) {
            resolues.push(valeur_resolue(v));
        }
    }

    let mut instantane = vec![
        ("forme", J::Entier(1)),
        ("id", J::texte(s.id.as_str())),
        ("type", J::texte(cle_type)),
        ("numero", numero.as_ref().map_or(J::Nul, |n| {
            let mut champs = vec![("serie", J::texte(&n.serie)), ("rang", J::Entier(n.rang as i64))];
            // Story 2.3 : préfixe et référence, seulement quand un préfixe est réglé (sans réglage,
            // l'instantané reste celui de S0.19, octet pour octet).
            if let Some(p) = n.prefixe() {
                champs.push(("prefixe", J::texte(p)));
                champs.push(("reference", J::texte(&n.reference())));
            }
            J::Objet(champs)
        })),
        ("etat_au_scellement", J::texte(etat.cle())),
        ("emission", J::Objet(vec![
            ("date", J::Texte(date.to_string())),
            ("fuseau", J::texte(&s.date.fuseau)),
            ("base_des_fuseaux", J::texte(&s.date.base_des_fuseaux)),
        ])),
        ("conservation_mois", J::option_entier(conservation.map(i64::from))),
        ("profil", J::Objet(vec![
            ("code", J::texte(profil.code())),
            ("revision", J::Entier(i64::from(profil.revision()))),
            ("empreinte", J::texte(profil.empreinte())),
        ])),
        ("coeur", J::Objet(vec![("version", J::texte(&s.coeur.version)), ("empreinte", J::texte(&s.coeur.empreinte))])),
        ("valeurs_resolues", J::Liste(resolues)),
        ("parties", J::Objet(vec![
            ("regime", J::texte(&demande.parties.regime)),
            ("declarations_emetteur", J::Liste(demande.parties.declarations_emetteur.iter().map(|x| J::texte(x)).collect())),
            ("emetteur", champs(&demande.emetteur)),
            ("client", demande.client.as_ref().map_or(J::Nul, |c| J::Objet(vec![("id", J::texte(c.id.as_str())), ("champs", champs(&c.champs))]))),
            ("qualites_client", J::Liste(demande.parties.qualites_client.iter().map(|x| J::texte(x)).collect())),
            ("identifiants_client", J::Liste(demande.parties.identifiants_client.iter().map(|x| J::texte(x)).collect())),
            // S4V1-E22 : ce qui a retiré un prélèvement du calcul, pour que le montant scellé se redérive.
            ("exclusions", J::Liste(demande.parties.exclusions.iter().enumerate().map(|(i, e)| {
                let mut x = vec![("prelevement", J::texte(&e.prelevement)), ("sorte", J::texte(e.sorte.cle()))];
                // 4.7 : le motif, seulement présent (sans motif, la forme de 0.2.1).
                if let Some(m) = complements.motifs.get(i) {
                    x.push(("motif", J::texte(m)));
                }
                J::Objet(x)
            }).collect())),
        ])),
        ("lignes", J::Liste(demande.lignes.iter().zip(&montants_scelles.nets).enumerate().map(|(i, (l, net))| {
            let mut x = vec![
                ("designation", J::texte(&l.designation)),
                ("prix_unitaire", montant(&l.saisie.prix_unitaire)),
                ("quantite", J::Texte(l.saisie.quantite.to_string())),
            ];
            // 4.7 : l'unité, seulement présente.
            if let Some(Some(u)) = complements.unites.get(i) {
                x.push(("unite", J::texte(u)));
            }
            x.extend([
                ("remise", l.saisie.remise.as_ref().map_or(J::Nul, montant)),
                ("traitement", J::texte(&l.saisie.traitement)),
                ("operation", J::option_texte(l.saisie.operation.as_deref())),
                ("net", J::Entier(*net)),
            ]);
            J::Objet(x)
        }).collect())),
        ("montants", montants_scelles.ecrire()),
        ("textes", J::Liste(demande.textes.iter().map(|t| J::Objet(vec![("texte", J::texte(&t.texte)), ("provenance", J::option_texte(t.provenance.as_deref()))])).collect())),
        ("document_origine", J::option_texte(demande.document_origine.as_ref().map(Identifiant::as_str))),
        ("logo", J::option_texte(demande.logo.as_deref())),
    ];
    // 4.7 : validité, notes et conditions de l'émetteur, seulement présentes.
    if let Some(v) = complements.validite {
        instantane.push(("validite", J::Texte(v.to_string())));
    }
    if let Some(n) = &complements.notes {
        instantane.push(("notes", J::texte(n)));
    }
    if let Some(c) = &complements.conditions {
        instantane.push(("conditions", J::texte(c)));
    }
    // 6.10 : l'avertissement vu, seulement présent (un devis, ou un profil sans dispositif requis,
    // garde l'instantané de 0.3.0, octet pour octet).
    if let Some(a) = &avertissement {
        instantane.push(("avertissement_vu", J::Objet(vec![("texte", J::texte(&a.texte)), ("provenance", J::option_texte(a.provenance.as_deref()))])));
    }
    // 6.5 : l'avoir rattaché à sa facture, seulement présent.
    if let Some(a) = avoir {
        instantane.push(("avoir", avoir::objet(a)));
    }
    let instantane = J::Objet(instantane).ecrire();
    let empreinte_contenu = sha256_hex(instantane.as_bytes());
    Ok(DocumentEmis {
        id: s.id.clone(),
        type_document: demande.type_document,
        numero,
        etat,
        emis_le: date,
        fuseau: s.date.fuseau.clone(),
        base_des_fuseaux: s.date.base_des_fuseaux.clone(),
        conservation_mois: conservation,
        client: demande.client.as_ref().map(|c| c.id.clone()),
        document_origine: demande.document_origine.clone(),
        profil_code: profil.code().to_string(),
        profil_revision: profil.revision(),
        profil_empreinte: profil.empreinte().to_string(),
        coeur: s.coeur.clone(),
        monnaie: calcul.monnaie().code().to_string(),
        total_du: montants_scelles.total_du,
        net_a_payer: montants_scelles.net_a_payer,
        logo: demande.logo.clone(),
        montants: montants_scelles,
        instantane,
        empreinte_contenu,
    })
}

#[cfg(test)]
mod tests;
