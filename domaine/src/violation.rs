//! Story 8.1 — dire quels comptes une violation de données touche, et prévenir chacun (NF-16,
//! mesures a et b ; ADR-017, point 3). Ce que le domaine en sait, **sans base ni horloge** :
//!
//! - le **registre des tables** : pour chacune, la colonne qui nomme son compte, celle qui identifie
//!   une ligne, et celles qui datent une écriture. Une table qui n'y est pas est une table inconnue ;
//!   le gate `integration` compare ce registre au schéma réel (une table neuve oubliée est un rouge) ;
//! - la **forme du périmètre touché** : des éléments, chacun une table et **soit** des identifiants
//!   de lignes, **soit** une période d'écriture, **soit** « toute la table ». Une forme mal écrite
//!   est un refus nommé : rien n'est lu, rien n'est déposé ;
//! - le **délai qui gouverne** : le plus court des délais E1 des profils des comptes touchés, lus
//!   dans la part d'exploitation (S0.21). **Aucun délai n'est écrit ici** ; « non renseigné » reste
//!   « non renseigné », et les comptes concernés sont nommés.
//!
//! Dans le doute, le périmètre inclut trop plutôt que pas assez : une table dont les lignes n'ont
//! pas d'identifiant, ou qui ne date pas ses écritures, se désigne par « toute la table ».
#![allow(async_fn_in_trait)]

use crate::exploitation::DelaiAvertissement;
use crate::RepoError;

/// Comment une table nomme le compte de ses lignes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appartenance {
    /// Par cette colonne (une table du propriétaire : `compte_id` ; la table `compte` : `id`).
    Colonne(&'static str),
    /// Aucun compte : la table ne porte aucune donnée d'un compte (suivi des migrations, journal
    /// des effacements). Elle se nomme dans un périmètre, et ne touche personne.
    Aucune,
}

/// Comment une table date ses écritures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ecriture {
    /// Par des instants (création, modification…) : une ligne est dans la période si l'un d'eux y est.
    Instants(&'static [&'static str]),
    /// Par des dates calendaires : les bornes de la période sont ramenées à leur jour, en temps
    /// universel, bornes comprises.
    Jours(&'static [&'static str]),
    /// La table ne date pas ses écritures : une période y est refusée.
    NonDatee,
}

/// Une table que la commande sait traduire en comptes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableConnue {
    pub nom: &'static str,
    pub compte: Appartenance,
    /// La colonne qui identifie une ligne (un UUID) ; sans elle, des identifiants sont refusés.
    pub ligne: Option<&'static str>,
    pub ecriture: Ecriture,
}

const fn du_compte(nom: &'static str, ligne: Option<&'static str>, ecriture: Ecriture) -> TableConnue {
    TableConnue { nom, compte: Appartenance::Colonne("compte_id"), ligne, ecriture }
}

/// Le registre : **toutes** les tables du schéma.
pub const TABLES: &[TableConnue] = &[
    TableConnue { nom: "compte", compte: Appartenance::Colonne("id"), ligne: Some("id"), ecriture: Ecriture::Instants(&["cree_le", "ferme_le"]) },
    du_compte("session", Some("id"), Ecriture::Instants(&["cree_le", "revoquee_le"])),
    du_compte("jeton_lien", Some("id"), Ecriture::Instants(&["cree_le", "utilise_le"])),
    du_compte("lien_document", Some("id"), Ecriture::Instants(&["cree_le"])),
    du_compte("courriel_sortant", Some("id"), Ecriture::Instants(&["depose_le", "envoye_le"])),
    du_compte("entreprise", None, Ecriture::Instants(&["cree_le", "modifie_le"])),
    du_compte("identifiant_legal", None, Ecriture::NonDatee),
    du_compte("logo_entreprise", None, Ecriture::Instants(&["depose_le"])),
    du_compte("numerotation", None, Ecriture::Instants(&["modifie_le"])),
    du_compte("compteur_numero", None, Ecriture::NonDatee),
    du_compte("avertissement_presente", None, Ecriture::Instants(&["presente_le"])),
    du_compte("client", Some("id"), Ecriture::Instants(&["cree_le", "modifie_le", "archive_le"])),
    du_compte("prestation", Some("id"), Ecriture::Instants(&["cree_le", "modifie_le"])),
    du_compte("devis", Some("id"), Ecriture::Instants(&["cree_le", "modifie_le"])),
    du_compte("ligne_devis", None, Ecriture::NonDatee),
    du_compte("brouillon_facture", Some("id"), Ecriture::Instants(&["cree_le", "modifie_le"])),
    du_compte("ligne_brouillon_facture", None, Ecriture::NonDatee),
    du_compte("document_emis", Some("id"), Ecriture::Jours(&["emis_le"])),
    du_compte("certification", Some("id"), Ecriture::Instants(&["moment"])),
    du_compte("paiement", Some("id"), Ecriture::Instants(&["enregistre_le"])),
    du_compte("droit_encaissement", None, Ecriture::NonDatee),
    du_compte("trace_remise", Some("id"), Ecriture::Instants(&["remise_le"])),
    du_compte("reponse_devis", None, Ecriture::Instants(&["notee_le"])),
    du_compte("image_emise", None, Ecriture::NonDatee),
    du_compte("image_document", None, Ecriture::NonDatee),
    du_compte("echeance_conservation", Some("id"), Ecriture::Jours(&["calculee_le"])),
    TableConnue { nom: "journal_effacement", compte: Appartenance::Aucune, ligne: None, ecriture: Ecriture::NonDatee },
    // Story 8.2 : la trace des extractions survit au compte ; tant que le compte existe, elle le nomme.
    TableConnue { nom: "trace_extraction", compte: Appartenance::Colonne("compte"), ligne: Some("id"), ecriture: Ecriture::Instants(&["extrait_le"]) },
    TableConnue { nom: "_sqlx_migrations", compte: Appartenance::Aucune, ligne: None, ecriture: Ecriture::NonDatee },
];

/// La table de ce nom, si le registre la connaît.
pub fn table(nom: &str) -> Option<&'static TableConnue> {
    TABLES.iter().find(|t| t.nom == nom)
}

/// Bornes de forme d'un périmètre.
pub const SIGNALEMENT_MAX: usize = 64;
pub const ELEMENTS_MAX: usize = 200;
pub const LIGNES_MAX: usize = 10_000;

/// Un élément tel que le fichier l'écrit, avant tout contrôle.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ElementBrut {
    pub table: String,
    pub lignes: Option<Vec<String>>,
    /// Début et fin, horodatages ISO 8601.
    pub periode: Option<(String, String)>,
    pub toute_la_table: bool,
}

/// Le fichier du périmètre, avant tout contrôle.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PerimetreBrut {
    /// La référence du signalement (registre des violations, hors du service) : elle fait qu'un
    /// compte n'est prévenu qu'une fois pour un même signalement.
    pub signalement: String,
    /// L'instant de la détection (ISO 8601) : départ du délai E1 et du temps mesuré.
    pub detecte_le: String,
    pub elements: Vec<ElementBrut>,
}

/// Ce qu'un élément désigne dans sa table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Portee {
    Lignes(Vec<String>),
    /// Secondes Unix, bornes comprises.
    Periode { debut: i64, fin: i64 },
    Tout,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub table: &'static TableConnue,
    pub portee: Portee,
}

/// Un périmètre contrôlé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Perimetre {
    pub signalement: String,
    pub detecte_le: i64,
    pub elements: Vec<Element>,
}

fn uuid_bien_forme(s: &str) -> bool {
    s.len() == 36 && s.bytes().enumerate().all(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() })
}

/// Contrôle la forme d'un périmètre. `instant` lit un horodatage ISO 8601 en secondes Unix (le
/// domaine n'a pas d'horloge ni de calendrier des fuseaux : l'adaptateur le lui prête). Tout refus
/// nomme l'élément (son rang, à partir de 1) et la raison.
pub fn valider(brut: &PerimetreBrut, instant: impl Fn(&str) -> Option<i64>) -> Result<Perimetre, String> {
    let s = brut.signalement.as_str();
    if s.is_empty() || s.len() > SIGNALEMENT_MAX || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err(format!("signalement : une référence de 1 à {SIGNALEMENT_MAX} caractères est attendue (lettres sans accent, chiffres, tirets)"));
    }
    let detecte_le = instant(&brut.detecte_le).ok_or("detecte_le : un horodatage ISO 8601 est attendu (exemple : 2026-11-23T08:30:00Z)")?;
    if brut.elements.is_empty() {
        return Err("périmètre vide : aucun élément".into());
    }
    if brut.elements.len() > ELEMENTS_MAX {
        return Err(format!("périmètre : plus de {ELEMENTS_MAX} éléments"));
    }
    let mut elements = Vec::with_capacity(brut.elements.len());
    for (i, e) in brut.elements.iter().enumerate() {
        let rang = i + 1;
        let t = table(&e.table).ok_or_else(|| format!("élément {rang} : table inconnue « {} »", e.table.chars().take(64).collect::<String>()))?;
        let formes = usize::from(e.lignes.is_some()) + usize::from(e.periode.is_some()) + usize::from(e.toute_la_table);
        if formes == 0 {
            return Err(format!("élément {rang} ({}) : ni identifiants, ni période, ni « toute la table »", t.nom));
        }
        if formes > 1 {
            return Err(format!("élément {rang} ({}) : une seule forme à la fois (identifiants, période ou « toute la table »)", t.nom));
        }
        let portee = if let Some(lignes) = &e.lignes {
            if t.ligne.is_none() {
                return Err(format!("élément {rang} ({}) : les lignes de cette table n'ont pas d'identifiant ; désigner une période ou « toute la table »", t.nom));
            }
            if lignes.is_empty() {
                return Err(format!("élément {rang} ({}) : liste d'identifiants vide", t.nom));
            }
            if lignes.len() > LIGNES_MAX {
                return Err(format!("élément {rang} ({}) : plus de {LIGNES_MAX} identifiants ; désigner une période ou « toute la table »", t.nom));
            }
            let mut uniques: Vec<String> = Vec::with_capacity(lignes.len());
            for l in lignes {
                let l = l.to_ascii_lowercase();
                if !uuid_bien_forme(&l) {
                    return Err(format!("élément {rang} ({}) : identifiant mal formé (un UUID est attendu)", t.nom));
                }
                if !uniques.contains(&l) {
                    uniques.push(l);
                }
            }
            Portee::Lignes(uniques)
        } else if let Some((debut, fin)) = &e.periode {
            if t.ecriture == Ecriture::NonDatee {
                return Err(format!("élément {rang} ({}) : cette table ne date pas ses écritures ; désigner des identifiants ou « toute la table »", t.nom));
            }
            let (Some(debut), Some(fin)) = (instant(debut), instant(fin)) else {
                return Err(format!("élément {rang} ({}) : période illisible (début et fin, horodatages ISO 8601)", t.nom));
            };
            if debut > fin {
                return Err(format!("élément {rang} ({}) : la période finit avant de commencer", t.nom));
            }
            Portee::Periode { debut, fin }
        } else {
            Portee::Tout
        };
        elements.push(Element { table: t, portee });
    }
    Ok(Perimetre { signalement: s.to_string(), detecte_le, elements })
}

/// L'état d'un compte touché.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatCompte {
    EnAttente,
    Actif,
    Ferme,
}

impl EtatCompte {
    pub fn as_str(&self) -> &'static str {
        match self {
            EtatCompte::EnAttente => "en_attente",
            EtatCompte::Actif => "actif",
            EtatCompte::Ferme => "ferme",
        }
    }
}

/// Un compte touché : son identifiant, son état, l'adresse où le prévenir (celle du compte ; pour un
/// compte fermé, son adresse de contact, ADR-017, point 3) et les codes des profils qui le
/// gouvernent (le pays de l'entreprise ; à défaut, ceux qui ont scellé ses documents).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompteTouche {
    pub id: String,
    pub etat: EtatCompte,
    pub adresse: Option<String>,
    pub profils: Vec<String>,
}

/// Ce que la base rend pour un périmètre.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Releve {
    /// Les comptes touchés, dans l'ordre de leurs identifiants, chacun une fois.
    pub comptes: Vec<CompteTouche>,
    /// Les identifiants de lignes désignés et trouvés chez aucun compte (ligne effacée, identifiant
    /// faux) : ils sont comptés, jamais passés sous silence.
    pub identifiants_introuvables: u32,
}

/// Le délai qui gouverne : le plus court des délais E1 renseignés, et le profil qui le porte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DelaiQuiGouverne {
    pub heures: u32,
    pub profil: String,
}

/// Ce que la part d'exploitation dit des comptes touchés.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Constat {
    pub gouverne: Option<DelaiQuiGouverne>,
    /// Les comptes dont un profil a E1 « non renseigné » : (compte, profil). Aucun délai n'est
    /// inventé pour eux.
    pub sans_delai: Vec<(String, String)>,
    /// Les comptes sans profil connu (pays pas encore choisi et aucun document émis, ou profil qui
    /// n'est plus au catalogue).
    pub sans_profil: Vec<String>,
}

/// Lit E1 pour chaque compte touché. `delai` rend le délai du profil nommé à la date du jour ; un
/// profil qu'il ne connaît pas range le compte parmi les « sans profil ».
pub fn constater(comptes: &[CompteTouche], delai: impl Fn(&str) -> Result<DelaiAvertissement, String>) -> Constat {
    let mut constat = Constat::default();
    for c in comptes {
        let mut connu = false;
        for p in &c.profils {
            match delai(p) {
                Ok(DelaiAvertissement::Heures { heures, .. }) => {
                    connu = true;
                    if constat.gouverne.as_ref().is_none_or(|g| heures < g.heures) {
                        constat.gouverne = Some(DelaiQuiGouverne { heures, profil: p.clone() });
                    }
                }
                Ok(DelaiAvertissement::NonRenseigne { .. }) => {
                    connu = true;
                    constat.sans_delai.push((c.id.clone(), p.clone()));
                }
                Err(_) => {}
            }
        }
        if !connu {
            constat.sans_profil.push(c.id.clone());
        }
    }
    constat
}

/// Le temps mesuré, comparé au délai qui gouverne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tenue {
    DansLeDelai,
    HorsDelai,
    /// Aucun délai renseigné parmi les comptes touchés : rien à comparer, et c'est dit.
    AucunDelai,
}

impl Tenue {
    pub fn as_str(&self) -> &'static str {
        match self {
            Tenue::DansLeDelai => "dans_le_delai",
            Tenue::HorsDelai => "hors_delai",
            Tenue::AucunDelai => "aucun_delai_renseigne",
        }
    }
}

/// Secondes écoulées de la détection au dernier dépôt (jamais négatives).
pub fn duree_s(detecte_le: i64, dernier_depot_le: i64) -> u64 {
    u64::try_from(dernier_depot_le.saturating_sub(detecte_le)).unwrap_or(0)
}

/// Compare le temps mesuré au délai qui gouverne (la borne est comprise).
pub fn tenue(duree_s: u64, gouverne: Option<&DelaiQuiGouverne>) -> Tenue {
    match gouverne {
        None => Tenue::AucunDelai,
        Some(g) if duree_s <= u64::from(g.heures) * 3600 => Tenue::DansLeDelai,
        Some(_) => Tenue::HorsDelai,
    }
}

/// Où en est un avertissement dans la file des courriels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatAvertissement {
    EnAttente,
    Envoye,
    Echoue,
    /// Déposé, jamais parti, et trop ancien pour que la tâche d'envoi le reprenne : à traiter à la
    /// main, la relance ne le redéposera pas.
    Perime,
}

impl EtatAvertissement {
    pub fn as_str(&self) -> &'static str {
        match self {
            EtatAvertissement::EnAttente => "en_attente",
            EtatAvertissement::Envoye => "envoye",
            EtatAvertissement::Echoue => "echoue",
            EtatAvertissement::Perime => "perime",
        }
    }
}

/// L'avertissement d'un compte pour un signalement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Avertissement {
    pub compte: String,
    /// Vrai : déposé par ce passage ; faux : il l'était déjà (aucun second avertissement).
    pub nouveau: bool,
    pub etat: EtatAvertissement,
    pub depose_le: i64,
}

/// Port : la base, pour la commande d'exploitation. **Accès hors propriétaire énuméré** (S0.9).
pub trait Violations {
    /// Les comptes que le périmètre touche.
    async fn relever(&self, perimetre: &Perimetre) -> Result<Releve, RepoError>;
    /// Dépose l'avertissement du compte pour ce signalement, **une seule fois** ; rend où il en est.
    /// `None` : le compte n'existe plus, ou n'a aucune adresse où le prévenir.
    async fn prevenir(&self, compte_id: &str, signalement: &str, maintenant: i64) -> Result<Option<Avertissement>, RepoError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    const U1: &str = "11111111-1111-4111-8111-111111111111";
    const U2: &str = "22222222-2222-4222-8222-222222222222";

    /// Un lecteur d'instants d'essai : « T<secondes> ».
    fn instant(s: &str) -> Option<i64> {
        s.strip_prefix('T').and_then(|n| n.parse().ok())
    }
    fn brut(elements: Vec<ElementBrut>) -> PerimetreBrut {
        PerimetreBrut { signalement: "V-2026-001".into(), detecte_le: "T1000".into(), elements }
    }
    fn lignes(table: &str, ids: &[&str]) -> ElementBrut {
        ElementBrut { table: table.into(), lignes: Some(ids.iter().map(|s| s.to_string()).collect()), ..Default::default() }
    }
    fn periode(table: &str, debut: &str, fin: &str) -> ElementBrut {
        ElementBrut { table: table.into(), periode: Some((debut.into(), fin.into())), ..Default::default() }
    }
    fn tout(table: &str) -> ElementBrut {
        ElementBrut { table: table.into(), toute_la_table: true, ..Default::default() }
    }
    fn compte(id: &str, profils: &[&str]) -> CompteTouche {
        CompteTouche { id: id.into(), etat: EtatCompte::Actif, adresse: None, profils: profils.iter().map(|s| s.to_string()).collect() }
    }
    fn heures(n: u32) -> DelaiAvertissement {
        DelaiAvertissement::Heures { heures: n, source: "essai".into(), reserve: None, texte_du: None, constatee_au: None }
    }
    /// Une part d'exploitation d'essai : AA (long), BB (court), CC (non renseigné).
    fn part(profil: &str) -> Result<DelaiAvertissement, String> {
        match profil {
            "AA" => Ok(heures(100)),
            "BB" => Ok(heures(48)),
            "CC" => Ok(DelaiAvertissement::NonRenseigne { reserve: Some("non instruit".into()) }),
            autre => Err(format!("profil {autre} : aucune part d'exploitation")),
        }
    }

    #[test] // @happy — les trois formes d'un élément ; le plus court des E1 gouverne ; le temps mesuré se compare
    fn happy_perimetre_et_e1() {
        let p = valider(&brut(vec![lignes("client", &[U1, U2, U1]), periode("devis", "T10", "T20"), tout("compte")]), instant).unwrap();
        assert_eq!((p.signalement.as_str(), p.detecte_le, p.elements.len()), ("V-2026-001", 1000, 3));
        assert_eq!(p.elements[0].portee, Portee::Lignes(vec![U1.into(), U2.into()]), "un identifiant répété ne compte qu'une fois");
        assert_eq!(p.elements[1].portee, Portee::Periode { debut: 10, fin: 20 });
        assert_eq!((p.elements[2].table.nom, &p.elements[2].portee), ("compte", &Portee::Tout));

        let c = constater(&[compte("a", &["AA"]), compte("b", &["AA"]), compte("c", &["AA"])], part);
        assert_eq!(c.gouverne, Some(DelaiQuiGouverne { heures: 100, profil: "AA".into() }));
        assert!(c.sans_delai.is_empty() && c.sans_profil.is_empty());
        assert_eq!(tenue(duree_s(1000, 1000 + 3600), c.gouverne.as_ref()), Tenue::DansLeDelai);
    }

    #[test] // @negative — périmètre vide, table inconnue, élément sans forme : refus nommés
    fn negative_refus_nommes() {
        let refus = |b: PerimetreBrut| valider(&b, instant).unwrap_err();
        assert!(refus(brut(vec![])).contains("périmètre vide"));
        assert!(refus(brut(vec![tout("facture_secrete")])).contains("table inconnue « facture_secrete »"));
        let sans_forme = ElementBrut { table: "client".into(), ..Default::default() };
        assert!(refus(brut(vec![tout("compte"), sans_forme])).contains("élément 2 (client) : ni identifiants, ni période, ni « toute la table »"));
        let deux_formes = ElementBrut { toute_la_table: true, ..lignes("client", &[U1]) };
        assert!(refus(brut(vec![deux_formes])).contains("une seule forme"));
        assert!(refus(brut(vec![lignes("client", &[])])).contains("liste d'identifiants vide"));
        assert!(refus(brut(vec![lignes("client", &["pas-un-uuid"])])).contains("identifiant mal formé"));
        assert!(refus(brut(vec![periode("client", "T20", "T10")])).contains("finit avant de commencer"));
        assert!(refus(brut(vec![periode("client", "hier", "T10")])).contains("période illisible"));
        assert!(refus(PerimetreBrut { signalement: String::new(), ..brut(vec![tout("compte")]) }).contains("signalement"));
        assert!(refus(PerimetreBrut { signalement: "a b".into(), ..brut(vec![tout("compte")]) }).contains("signalement"));
        assert!(refus(PerimetreBrut { detecte_le: "tantôt".into(), ..brut(vec![tout("compte")]) }).contains("detecte_le"));
    }

    #[test] // @edge — deux profils (le plus court gouverne) ; E1 non renseigné nommé, jamais zéro ; table globale ; table qui ne touche personne
    fn edge_profils_et_tables_globales() {
        let c = constater(&[compte("a", &["AA"]), compte("b", &["BB"]), compte("c", &["CC"]), compte("d", &[]), compte("e", &["ZZ"]), compte("f", &["CC", "AA"])], part);
        assert_eq!(c.gouverne, Some(DelaiQuiGouverne { heures: 48, profil: "BB".into() }));
        assert_eq!(c.sans_delai, vec![("c".to_string(), "CC".to_string()), ("f".to_string(), "CC".to_string())]);
        assert_eq!(c.sans_profil, vec!["d".to_string(), "e".to_string()]);
        // Que des comptes sans délai : rien ne gouverne, rien n'est inventé.
        let rien = constater(&[compte("c", &["CC"])], part);
        assert_eq!(rien.gouverne, None);
        assert_eq!(tenue(0, rien.gouverne.as_ref()), Tenue::AucunDelai);
        // La borne est comprise ; une seconde de plus est hors délai ; un dépôt « avant » la détection compte zéro.
        let g = DelaiQuiGouverne { heures: 2, profil: "X".into() };
        assert_eq!((tenue(7200, Some(&g)), tenue(7201, Some(&g))), (Tenue::DansLeDelai, Tenue::HorsDelai));
        assert_eq!(duree_s(1000, 900), 0);
        // Tables globales : par leurs propres lignes.
        for t in ["compte", "session", "jeton_lien"] {
            assert!(matches!(table(t).unwrap().compte, Appartenance::Colonne(_)), "{t}");
            assert!(valider(&brut(vec![tout(t)]), instant).is_ok(), "{t}");
        }
        assert_eq!(table("compte").unwrap().compte, Appartenance::Colonne("id"));
        // Le journal des effacements ne porte aucune donnée personnelle : nommé, il ne touche personne.
        assert_eq!(table("journal_effacement").unwrap().compte, Appartenance::Aucune);
        assert!(valider(&brut(vec![tout("journal_effacement")]), instant).is_ok());
    }

    #[test] // @security — jamais de silence : identifiants ou période refusés là où la table ne les porte pas ; noms sûrs ; bornes
    fn security_registre_sur() {
        let refus = |e: ElementBrut| valider(&brut(vec![e]), instant).unwrap_err();
        assert!(refus(lignes("entreprise", &[U1])).contains("n'ont pas d'identifiant"));
        assert!(refus(periode("ligne_devis", "T1", "T2")).contains("ne date pas ses écritures"));
        assert!(refus(periode("journal_effacement", "T1", "T2")).contains("ne date pas ses écritures"));
        // Un nom de table n'entre dans une requête que s'il vient du registre : des minuscules et des tirets bas.
        let nom_sur = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
        for t in TABLES {
            assert!(nom_sur(t.nom), "{}", t.nom);
            assert_eq!(TABLES.iter().filter(|x| x.nom == t.nom).count(), 1, "{} en double", t.nom);
            if let Appartenance::Colonne(c) = t.compte {
                assert!(nom_sur(c));
            }
            assert!(t.ligne.is_none_or(nom_sur));
            match t.ecriture {
                Ecriture::Instants(c) | Ecriture::Jours(c) => assert!(!c.is_empty() && c.iter().all(|x| nom_sur(x)), "{}", t.nom),
                Ecriture::NonDatee => {}
            }
        }
        assert!(refus(tout("client; DROP TABLE compte")).contains("table inconnue"));
        let trop: Vec<String> = (0..=LIGNES_MAX).map(|i| format!("{i:08x}-1111-4111-8111-111111111111")).collect();
        let trop: Vec<&str> = trop.iter().map(String::as_str).collect();
        assert!(refus(lignes("client", &trop)).contains("identifiants"));
        assert!(valider(&brut((0..=ELEMENTS_MAX).map(|_| tout("compte")).collect()), instant).is_err());
        // Le refus ne recopie pas sans borne ce que le fichier a écrit.
        assert!(refus(tout(&"x".repeat(5000))).len() < 200);
    }
}
