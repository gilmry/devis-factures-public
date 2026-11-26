//! Story 7.5 — exporter les factures d'une période pour son comptable (FR-063 ; ADR-020). Ce que le
//! domaine en sait : la **période** (bornes comprises, au plus [`JOURS_MAX`] jours, jamais tronquée),
//! la **ligne d'export** (une par document émis, tirée de son instantané, sauf l'état de paiement,
//! déduit à la date de l'export : l'exception nommée de FR-063), la **règle des cellules** (vide pour
//! une valeur absente, `0` pour un montant nul, apostrophe devant un texte qu'un tableur prendrait
//! pour une formule) et le **tableau** (RFC 4180, séparateur `;`, UTF-8 avec marque d'ordre des
//! octets : défaut réversible, question R21). Le conteneur et son manifeste sont ceux de la copie
//! (`adaptateurs::archive`, story 1.5).
//!
//! Une seule source pour la forme (ADR-007) : [`LigneExport::cellules`] nomme chaque colonne à côté
//! de sa valeur ; [`colonnes`] en est tirée, le contrat la compare à
//! `openapi/export-comptable.colonnes.json`.
use coeur::commun::DateCalendaire;

use crate::calendrier::jours_compris;
use crate::logo::ImageFigee;
use crate::paiements::EtatDePaiement;
use crate::suivi::EtatSuivi;
use crate::RepoError;

/// Nom du format, en tête du manifeste (ADR-020, point 1).
pub const FORMAT: &str = "devis-factures.export-comptable";
/// Version du format : une colonne ajoutée **à la fin** la garde ; un retrait, un renommage ou un
/// changement d'ordre l'incrémente, et c'est une rupture soumise à un humain.
pub const VERSION_FORMAT: u32 = 1;
/// Le tableau, dans l'archive.
pub const FICHIER_TABLEAU: &str = "documents.csv";
/// Au plus ce nombre de jours par export, bornes comprises (ADR-020, point 3).
pub const JOURS_MAX: i64 = 366;
/// Les types de document exportés, sous leur clé de `document_emis.type_document` : pas les devis.
pub const TYPES_EXPORTES: [&str; 3] = ["facture", "facture_acompte", "avoir"];

pub const MESSAGE_PERIODE: &str = "La période s'écrit du AAAA-MM-JJ au AAAA-MM-JJ, deux dates réelles.";
pub const MESSAGE_A_L_ENVERS: &str = "La fin de la période ne peut pas précéder son début.";
pub const MESSAGE_TROP_LONGUE: &str = "La période dépasse 366 jours : exportez-la en plusieurs fois.";

/// La période d'un export : deux dates calendaires, comprises, la première au plus la seconde.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Periode {
    du: DateCalendaire,
    au: DateCalendaire,
}

impl Periode {
    /// Lit la période demandée. Refus nommés : une date mal formée ou qui n'existe pas, la fin avant
    /// le début, plus de [`JOURS_MAX`] jours (bornes comprises : du 1er janvier au 31 décembre d'une
    /// année bissextile, 366 jours, accepté).
    pub fn lire(du: &str, au: &str) -> Result<Self, Vec<String>> {
        let (Ok(du), Ok(au)) = (DateCalendaire::analyser(du), DateCalendaire::analyser(au)) else {
            return Err(vec![MESSAGE_PERIODE.into()]);
        };
        let jours = jours_compris(du, au);
        if jours < 1 {
            return Err(vec![MESSAGE_A_L_ENVERS.into()]);
        }
        if jours > JOURS_MAX {
            return Err(vec![MESSAGE_TROP_LONGUE.into()]);
        }
        Ok(Self { du, au })
    }

    pub fn du(&self) -> DateCalendaire {
        self.du
    }
    pub fn au(&self) -> DateCalendaire {
        self.au
    }
    /// Le nombre de jours, bornes comprises.
    pub fn jours(&self) -> i64 {
        jours_compris(self.du, self.au)
    }
    /// Une date d'émission (`AAAA-MM-JJ`) tombe-t-elle dans la période ?
    pub fn contient(&self, emis_le: &str) -> bool {
        DateCalendaire::analyser(emis_le).is_ok_and(|d| jours_compris(self.du, d) >= 1 && jours_compris(d, self.au) >= 1)
    }
}

/// `export-comptable-<du>-<au>.zip` (ADR-020, point 1).
pub fn nom_de_l_archive(p: &Periode) -> String {
    format!("export-comptable-{}-{}.zip", p.du, p.au)
}

/// Les montants tels que l'instantané les a figés (`montants`), au chiffre près : aucun n'est
/// recalculé (G4). `None` : la valeur n'est pas dans l'instantané (« non renseignée », ou sans objet).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MontantsFiges {
    pub monnaie: String,
    pub decimales: u8,
    pub total_hors_taxe: Option<i64>,
    /// La somme des taxes de l'instantané (`taxes[].taxe`) ; `None` dès qu'une seule n'est pas
    /// calculée (G7), `Some(0)` sans aucune ligne de taxe.
    pub total_taxe: Option<i64>,
    pub total_du: Option<i64>,
    /// Le net à payer attendu, **distinct** du total dû (une retenue) ; `None` : sans objet.
    pub net_a_payer: Option<i64>,
}

/// Un document émis de la période, tel que la lecture le rend : ses colonnes figées, ce que son
/// instantané porte, et ce qu'il faut pour déduire l'état de paiement (paiements reçus, avoirs émis).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentAExporter {
    pub id: String,
    /// Clé générique du type (`facture`, `facture_acompte`, `avoir`).
    pub type_document: String,
    /// État d'émission (`emis`, `en_attente_de_certification`…).
    pub etat_emission: String,
    pub reference: Option<String>,
    pub emis_le: String,
    /// La référence du document d'origine (la facture d'un avoir, le devis d'une facture).
    pub document_origine: Option<String>,
    /// Le nom du client, tel que l'instantané le porte.
    pub client: Option<String>,
    pub montants: Option<MontantsFiges>,
    /// La somme reçue (paiements moins contre-passations).
    pub recu: i64,
    /// Les avoirs émis qui citent ce document : leur nombre, la somme de leurs totaux dus et de
    /// leurs attendus (net à payer, sinon total dû).
    pub avoirs: u32,
    pub avoirs_total_du: i64,
    pub avoirs_attendu: i64,
    /// L'instantané et l'image figée, pour refaire le fichier présentable.
    pub instantane: String,
    pub logo: Option<ImageFigee>,
}

impl DocumentAExporter {
    /// Le document s'encaisse-t-il (une facture, une facture d'acompte) ?
    pub fn s_encaisse(&self) -> bool {
        self.type_document != "avoir"
    }

    /// L'état de paiement **à la date de l'export**, sous la clé du suivi (7.2) : une facture
    /// couverte par ses avoirs est « annulée » (6.4), quels que soient ses paiements ; sinon l'état
    /// se déduit de la somme reçue et de l'attendu après avoirs (6.7, N12). `None` : un avoir (il ne
    /// s'encaisse pas), ou un attendu non calculé (G7) : la cellule reste vide.
    pub fn etat_paiement(&self) -> Option<&'static str> {
        if !self.s_encaisse() {
            return None;
        }
        let m = self.montants.as_ref()?;
        if self.avoirs > 0 && m.total_du.is_some_and(|t| self.avoirs_total_du >= t) {
            return Some(EtatSuivi::Annule.cle());
        }
        let attendu = m.net_a_payer.or(m.total_du).map(|a| (a - self.avoirs_attendu).max(0));
        EtatDePaiement::de(attendu, self.recu).map(|e| e.cle())
    }
}

/// Tout ce que la lecture rend, d'**une seule transaction de lecture** : le pays du compte (pour
/// dater l'état de paiement au fuseau du profil) et les documents de la période, le plus ancien
/// d'abord.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DocumentsLus {
    pub pays: Option<String>,
    pub documents: Vec<DocumentAExporter>,
}

/// Port de lecture de l'export : les factures, factures d'acompte et avoirs émis du compte dont la
/// date d'émission tombe dans la période (bornes comprises), dans une seule transaction du
/// propriétaire, en lecture seule. Rien d'un autre compte.
pub trait DocumentsDeLaPeriode {
    async fn lire(&self, compte: &str, periode: &Periode) -> Result<DocumentsLus, RepoError>;
}

/// Une ligne du tableau : un document émis. Tout vient de l'instantané, sauf `etat_paiement`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LigneExport {
    pub type_document: String,
    pub reference: Option<String>,
    pub date_emission: String,
    pub document_origine: Option<String>,
    pub client: Option<String>,
    pub monnaie: Option<String>,
    pub decimales: Option<u8>,
    pub total_hors_taxe: Option<i64>,
    pub total_taxe: Option<i64>,
    pub total_du: Option<i64>,
    pub net_a_payer_attendu: Option<i64>,
    pub etat_paiement: Option<String>,
    /// Le chemin du fichier présentable dans l'archive ; `None` : il n'a pas pu être fabriqué.
    pub fichier: Option<String>,
    pub motif_absence_fichier: Option<String>,
}

impl LigneExport {
    /// La ligne d'un document, avec son fichier (ou son absence et son motif).
    pub fn de(d: &DocumentAExporter, fichier: Option<String>, motif_absence_fichier: Option<String>) -> Self {
        let m = d.montants.as_ref();
        Self {
            type_document: d.type_document.clone(),
            reference: d.reference.clone(),
            date_emission: d.emis_le.clone(),
            document_origine: d.document_origine.clone(),
            client: d.client.clone(),
            monnaie: m.map(|m| m.monnaie.clone()),
            decimales: m.map(|m| m.decimales),
            total_hors_taxe: m.and_then(|m| m.total_hors_taxe),
            total_taxe: m.and_then(|m| m.total_taxe),
            total_du: m.and_then(|m| m.total_du),
            net_a_payer_attendu: m.and_then(|m| m.net_a_payer),
            etat_paiement: d.etat_paiement().map(str::to_string),
            fichier,
            motif_absence_fichier,
        }
    }

    /// Chaque colonne, dans l'ordre du format, à côté de sa cellule : **la seule source** de la liste
    /// des colonnes. Les clés produites par le service (type, monnaie, état, chemin, motif) et les
    /// entiers ne sont jamais neutralisés ; les textes venus d'une saisie le sont.
    pub fn cellules(&self) -> Vec<(&'static str, String)> {
        let entier = |v: Option<i64>| v.map(|n| n.to_string()).unwrap_or_default();
        let cle = |v: &Option<String>| v.clone().unwrap_or_default();
        let saisi = |v: &Option<String>| v.as_deref().map(neutraliser).unwrap_or_default();
        vec![
            // La clé générique du type, écrite comme dans les noms de fichiers (`facture-acompte`).
            ("type", self.type_document.replace('_', "-")),
            ("reference", saisi(&self.reference)),
            ("date_emission", self.date_emission.clone()),
            ("document_origine", saisi(&self.document_origine)),
            ("client", saisi(&self.client)),
            ("monnaie", cle(&self.monnaie)),
            ("decimales", self.decimales.map(|d| d.to_string()).unwrap_or_default()),
            ("total_hors_taxe", entier(self.total_hors_taxe)),
            ("total_taxe", entier(self.total_taxe)),
            ("total_du", entier(self.total_du)),
            ("net_a_payer_attendu", entier(self.net_a_payer_attendu)),
            ("etat_paiement", cle(&self.etat_paiement)),
            ("fichier", cle(&self.fichier)),
            ("motif_absence_fichier", cle(&self.motif_absence_fichier)),
        ]
    }
}

/// Les colonnes du format, dans leur ordre : celles que [`LigneExport::cellules`] écrit.
pub fn colonnes() -> Vec<&'static str> {
    LigneExport::default().cellules().into_iter().map(|(c, _)| c).collect()
}

/// Un texte venu d'une saisie, rendu inoffensif pour un tableur : s'il commence par `=`, `+`, `-`,
/// `@`, une tabulation ou un retour chariot, il est précédé d'une apostrophe (ADR-020, point 2).
pub fn neutraliser(texte: &str) -> String {
    match texte.chars().next() {
        Some('=' | '+' | '-' | '@' | '\t' | '\r') => format!("'{texte}"),
        _ => texte.to_string(),
    }
}

/// Une cellule selon la RFC 4180 : entre guillemets si elle porte le séparateur, un guillemet ou une
/// fin de ligne ; guillemet doublé.
fn cellule(c: &str) -> String {
    if c.contains([';', '"', '\r', '\n']) {
        format!("\"{}\"", c.replace('"', "\"\""))
    } else {
        c.to_string()
    }
}

/// Le tableau : marque d'ordre des octets, la ligne des colonnes, puis une ligne par document ; fin
/// de ligne CRLF. Sans document : la seule ligne des colonnes (un export valide, et vide).
pub fn tableau(lignes: &[LigneExport]) -> Vec<u8> {
    let mut s = String::from('\u{feff}');
    s.push_str(&colonnes().join(";"));
    s.push_str("\r\n");
    for l in lignes {
        s.push_str(&l.cellules().iter().map(|(_, c)| cellule(c)).collect::<Vec<_>>().join(";"));
        s.push_str("\r\n");
    }
    s.into_bytes()
}

/// Le texte de `LISEZMOI.txt` : la période, la règle des montants, la règle des cellules vides, la
/// date à laquelle vaut `etat_paiement`, comment ouvrir le tableau, la version du format. Aucune
/// donnée du compte : seulement la période demandée, la date et le nombre de lignes.
pub fn lisezmoi(p: &Periode, etat_au: DateCalendaire, documents: usize) -> String {
    let contenu = match documents {
        0 => "Aucun document émis dans cette période : le tableau ne porte que la ligne de ses colonnes.".to_string(),
        1 => "Un document émis dans cette période.".to_string(),
        n => format!("{n} documents émis dans cette période."),
    };
    format!(
        "Export pour votre comptable — Devis-Factures\n\
         =============================================\n\n\
         Période : du {du} au {au}, les deux jours compris (date d'émission de chaque document).\n\
         {contenu}\n\
         Format « {FORMAT} », version {VERSION_FORMAT}.\n\n\
         Ce que contient cette archive :\n\
         - {FICHIER_TABLEAU} : le tableau, une ligne par facture ou par avoir émis dans la période.\n\
         - documents/ : le fichier PDF de chaque document, refait depuis son contenu figé à l'émission.\n\
           Un document qui n'a pas de fichier le dit dans le tableau (colonne « fichier » vide, et la\n\
           colonne « motif_absence_fichier »).\n\
         - manifeste.json : écrit en dernier, la liste de chaque fichier avec sa taille et son\n\
           empreinte SHA-256, et la marque « complet ». Une archive sans manifeste, ou dont une taille\n\
           ou une empreinte ne correspond pas, est incomplète : demandez un nouvel export.\n\n\
         Règle des montants : chaque montant est un nombre entier d'unités mineures, sans séparateur\n\
         décimal, tel que le document l'a figé à son émission ; aucun n'est recalculé. Les colonnes\n\
         « monnaie » et « decimales » de la ligne disent comment le lire : avec 2 décimales, 12345 se\n\
         lit 123,45 ; avec 0 décimale, 12345 se lit 12345. Les montants d'un avoir sont écrits tels\n\
         qu'il les porte, sans signe : ils viennent en déduction de la facture nommée dans la colonne\n\
         « document_origine ».\n\n\
         Règle des cellules vides : une cellule vide dit que la valeur n'est pas renseignée, ou n'a pas\n\
         d'objet pour ce document ; elle ne vaut jamais zéro. Un montant nul est écrit 0. La colonne\n\
         « net_a_payer_attendu » n'est remplie que s'il diffère du total dû.\n\n\
         État de paiement : la colonne « etat_paiement » est la seule qui ne vient pas du document\n\
         figé. Elle vaut au {etat_au}, jour de cet export : elle est déduite des paiements notés et des\n\
         avoirs émis à cette date (non_payee, payee_en_partie, payee, ou annule pour une facture que\n\
         ses avoirs couvrent en entier). Elle est vide pour un avoir.\n\n\
         Comment ouvrir le tableau : c'est un fichier CSV, séparateur point-virgule, encodage UTF-8.\n\
         À l'ouverture, déclarez les colonnes « reference » et « document_origine » comme du texte :\n\
         sinon un tableur peut transformer un numéro qui ressemble à un nombre ou à une date. Un texte\n\
         qui commencerait par un signe de formule est précédé d'une apostrophe.\n",
        du = p.du,
        au = p.au,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jour(s: &str) -> DateCalendaire {
        DateCalendaire::analyser(s).unwrap()
    }

    fn montants(total_du: Option<i64>, net: Option<i64>) -> MontantsFiges {
        MontantsFiges { monnaie: "UNI".into(), decimales: 2, total_hors_taxe: Some(10_000), total_taxe: Some(2_000), total_du, net_a_payer: net }
    }

    fn facture(total_du: Option<i64>, net: Option<i64>) -> DocumentAExporter {
        DocumentAExporter {
            id: "d".into(),
            type_document: "facture".into(),
            etat_emission: "emis".into(),
            reference: Some("F-2026-7".into()),
            emis_le: "2026-11-20".into(),
            document_origine: Some("D-2026-3".into()),
            client: Some("Awa Essai".into()),
            montants: Some(montants(total_du, net)),
            recu: 0,
            avoirs: 0,
            avoirs_total_du: 0,
            avoirs_attendu: 0,
            instantane: "{}".into(),
            logo: None,
        }
    }

    fn texte(lignes: &[LigneExport]) -> String {
        String::from_utf8(tableau(lignes)).unwrap()
    }

    #[test] // @happy — un mois : période lue, nom de l'archive ; la ligne d'une facture, colonnes dans l'ordre du format
    fn happy_periode_et_ligne() {
        let p = Periode::lire("2026-11-01", "2026-11-30").unwrap();
        assert_eq!((p.jours(), nom_de_l_archive(&p).as_str()), (30, "export-comptable-2026-11-01-2026-11-30.zip"));
        assert!(crate::copie::nom_sur(&nom_de_l_archive(&p)) && crate::copie::nom_sur(FICHIER_TABLEAU));
        assert_eq!(
            colonnes(),
            ["type", "reference", "date_emission", "document_origine", "client", "monnaie", "decimales", "total_hors_taxe", "total_taxe", "total_du", "net_a_payer_attendu", "etat_paiement", "fichier", "motif_absence_fichier"]
        );
        let l = LigneExport::de(&facture(Some(12_000), None), Some("documents/facture-F-2026-7.pdf".into()), None);
        let t = texte(&[l]);
        assert!(t.starts_with('\u{feff}'), "marque d'ordre des octets");
        let lignes: Vec<&str> = t.trim_start_matches('\u{feff}').split("\r\n").collect();
        assert_eq!(lignes[0], colonnes().join(";"));
        assert_eq!(lignes[1], "facture;F-2026-7;2026-11-20;D-2026-3;Awa Essai;UNI;2;10000;2000;12000;;non_payee;documents/facture-F-2026-7.pdf;");
        assert_eq!(lignes[2], "", "chaque ligne finit par CRLF");
    }

    #[test] // @negative — période mal formée, date impossible, fin avant le début, 367 jours : refusées, nommées
    fn negative_periodes_refusees() {
        for (du, au) in [("", "2026-11-30"), ("2026-11-01", "30/11/2026"), ("2026-02-30", "2026-03-01"), ("2026-11-1", "2026-11-30")] {
            assert_eq!(Periode::lire(du, au), Err(vec![MESSAGE_PERIODE.to_string()]), "{du} {au}");
        }
        assert_eq!(Periode::lire("2026-11-30", "2026-11-29"), Err(vec![MESSAGE_A_L_ENVERS.to_string()]));
        assert_eq!(Periode::lire("2026-01-01", "2027-01-02"), Err(vec![MESSAGE_TROP_LONGUE.to_string()]), "367 jours");
        assert_eq!(Periode::lire("2025-01-01", "2026-01-02"), Err(vec![MESSAGE_TROP_LONGUE.to_string()]), "367 jours, année ordinaire");
    }

    #[test] // @edge — bornes : un seul jour ; 366 jours d'une année bissextile acceptés, 367 refusés ; à cheval sur deux années ; premier et dernier jour compris
    fn edge_bornes_de_la_periode() {
        assert_eq!(Periode::lire("2026-11-20", "2026-11-20").unwrap().jours(), 1);
        assert_eq!(Periode::lire("2028-01-01", "2028-12-31").unwrap().jours(), 366);
        assert!(Periode::lire("2028-01-01", "2029-01-01").is_err(), "367 jours");
        assert_eq!(Periode::lire("2027-01-01", "2028-01-01").unwrap().jours(), 366, "366 jours à cheval");
        let p = Periode::lire("2026-12-15", "2027-01-15").unwrap();
        assert_eq!(p.jours(), 32);
        for (d, dedans) in [("2026-12-14", false), ("2026-12-15", true), ("2026-12-31", true), ("2027-01-01", true), ("2027-01-15", true), ("2027-01-16", false), ("illisible", false)] {
            assert_eq!(p.contient(d), dedans, "{d}");
        }
    }

    #[test] // @edge — règle des cellules : vide pour une valeur absente, jamais zéro ; 0 pour un montant nul ; retenue : net distinct
    fn edge_cellules_vides_et_zero() {
        let mut d = facture(None, None);
        d.montants.as_mut().unwrap().total_taxe = None;
        let c = LigneExport::de(&d, None, Some("document_non_emis".into())).cellules();
        let v = |k: &str| c.iter().find(|(n, _)| *n == k).unwrap().1.clone();
        assert_eq!((v("total_taxe"), v("total_du"), v("net_a_payer_attendu"), v("etat_paiement"), v("fichier")), (String::new(), String::new(), String::new(), String::new(), String::new()));
        assert_eq!(v("motif_absence_fichier"), "document_non_emis");
        let mut nul = facture(Some(0), None);
        nul.montants.as_mut().unwrap().total_taxe = Some(0);
        let c = LigneExport::de(&nul, None, None).cellules();
        let v = |k: &str| c.iter().find(|(n, _)| *n == k).unwrap().1.clone();
        assert_eq!((v("total_taxe"), v("total_du")), ("0".to_string(), "0".to_string()), "un montant nul s'écrit 0");
        let c = LigneExport::de(&facture(Some(12_000), Some(11_400)), None, None).cellules();
        assert_eq!(c.iter().find(|(n, _)| *n == "net_a_payer_attendu").unwrap().1, "11400");
        // Un document sans montants lisibles : monnaie et décimales vides aussi, rien d'inventé.
        let mut sans = facture(None, None);
        sans.montants = None;
        let c = LigneExport::de(&sans, None, None).cellules();
        assert!(c.iter().filter(|(n, _)| ["monnaie", "decimales", "total_hors_taxe"].contains(n)).all(|(_, x)| x.is_empty()));
        // Une période sans document : la seule ligne des colonnes.
        assert_eq!(texte(&[]), format!("\u{feff}{}\r\n", colonnes().join(";")));
    }

    #[test] // @edge — état de paiement à la date de l'export : non payée, en partie, payée, annulée par ses avoirs, avoir, facture d'acompte
    fn edge_etat_de_paiement_deduit() {
        let mut f = facture(Some(12_000), None);
        assert_eq!(f.etat_paiement(), Some("non_payee"));
        f.recu = 5_000;
        assert_eq!(f.etat_paiement(), Some("payee_en_partie"));
        f.recu = 12_000;
        assert_eq!(f.etat_paiement(), Some("payee"));
        // Un avoir partiel réduit l'attendu : 12 000 moins 4 000, 8 000 reçus : payée.
        let mut partiel = facture(Some(12_000), None);
        (partiel.avoirs, partiel.avoirs_total_du, partiel.avoirs_attendu, partiel.recu) = (1, 4_000, 4_000, 8_000);
        assert_eq!(partiel.etat_paiement(), Some("payee"));
        // Couverte par ses avoirs : annulée, quels que soient ses paiements.
        let mut annulee = facture(Some(12_000), None);
        (annulee.avoirs, annulee.avoirs_total_du, annulee.avoirs_attendu, annulee.recu) = (2, 12_000, 12_000, 3_000);
        assert_eq!(annulee.etat_paiement(), Some("annule"));
        // Retenue : l'attendu est le net à payer, pas le total dû.
        let mut retenue = facture(Some(12_000), Some(11_400));
        retenue.recu = 11_400;
        assert_eq!(retenue.etat_paiement(), Some("payee"));
        // Un avoir ne s'encaisse pas ; un attendu non calculé ne donne aucun état.
        let mut avoir = facture(Some(4_000), None);
        avoir.type_document = "avoir".into();
        assert_eq!(avoir.etat_paiement(), None);
        assert_eq!(facture(None, None).etat_paiement(), None);
        let mut acompte = facture(Some(3_000), None);
        acompte.type_document = "facture_acompte".into();
        let l = LigneExport::de(&acompte, None, None);
        assert_eq!((l.cellules()[0].1.as_str(), l.etat_paiement.as_deref()), ("facture-acompte", Some("non_payee")));
    }

    #[test] // @edge — nom de client avec « ; », guillemet, fin de ligne, accents : une seule cellule, relisible
    fn edge_rfc_4180() {
        let mut d = facture(Some(1), None);
        d.client = Some("Société « Été » ; \"Awa\"\r\nVille".into());
        let t = texte(&[LigneExport::de(&d, None, None)]);
        assert!(t.contains(";\"Société « Été » ; \"\"Awa\"\"\r\nVille\";"), "{t}");
        let mut simple = facture(Some(1), None);
        simple.client = Some("Élodie Noël".into());
        assert!(texte(&[LigneExport::de(&simple, None, None)]).contains(";Élodie Noël;"), "aucun guillemet inutile");
    }

    #[test] // @security — texte saisi qui commence par un signe de formule : apostrophe ; un entier n'en prend jamais ; aucune colonne au nom d'un pays
    fn security_formules_neutralisees() {
        for debut in ["=", "+", "-", "@", "\t", "\r"] {
            assert_eq!(neutraliser(&format!("{debut}SOMME(A1)")), format!("'{debut}SOMME(A1)"));
        }
        assert_eq!(neutraliser("Awa = Essai"), "Awa = Essai", "seul le premier caractère compte");
        assert_eq!(neutraliser(""), "");
        let mut d = facture(Some(-500), None);
        d.client = Some("=HYPERLINK(\"http://x.invalid\";\"clic\")".into());
        d.reference = Some("-F-1".into());
        d.document_origine = Some("@D-1".into());
        d.montants.as_mut().unwrap().total_hors_taxe = Some(-500);
        let c = LigneExport::de(&d, None, None).cellules();
        let v = |k: &str| c.iter().find(|(n, _)| *n == k).unwrap().1.clone();
        assert_eq!(v("client"), "'=HYPERLINK(\"http://x.invalid\";\"clic\")");
        assert_eq!((v("reference"), v("document_origine")), ("'-F-1".to_string(), "'@D-1".to_string()));
        assert_eq!((v("total_hors_taxe"), v("total_du")), ("-500".to_string(), "-500".to_string()), "un entier négatif reste un entier");
        // La cellule neutralisée reste une seule cellule du tableau (guillemets doublés).
        let t = texte(&[LigneExport::de(&d, None, None)]);
        assert!(t.contains(";\"'=HYPERLINK(\"\"http://x.invalid\"\";\"\"clic\"\")\";"), "{t}");
        // Colonnes : lettres minuscules et soulignés seulement, aucune au nom d'une règle d'un pays.
        assert!(colonnes().iter().all(|c| c.chars().all(|x| x.is_ascii_lowercase() || x == '_')));
    }

    #[test] // @security — le texte d'accompagnement ne porte aucune donnée du compte : la période, la date, le nombre
    fn security_lisezmoi_sans_donnee() {
        let p = Periode::lire("2026-11-01", "2026-11-30").unwrap();
        let t = lisezmoi(&p, jour("2026-12-02"), 3);
        assert!(t.contains("du 2026-11-01 au 2026-11-30") && t.contains("Elle vaut au 2026-12-02") && t.contains("3 documents"));
        assert!(t.contains(FORMAT) && t.contains("version 1") && t.contains("ne vaut jamais zéro") && t.contains("point-virgule"));
        assert!(lisezmoi(&p, jour("2026-12-02"), 0).contains("Aucun document émis"));
        assert!(!t.contains('@') && t.chars().all(|c| !c.is_control() || c == '\n'));
    }
}
