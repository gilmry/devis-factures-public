//! La forme des numéros et le réglage du professionnel (story 2.3, P8 ; garanties G1 et G3).
//!
//! **Ce que le profil permet.** Un profil permet au professionnel de régler sa numérotation quand il
//! dit, expressément, que des **séries distinctes** sont permises (P8 `numero_unique`, champ
//! `series_distinctes_permises = true`). Sans cette mention, rien ne se règle : le socle applique
//! sa forme, « une suite par type de document, sans remise à zéro » (défaut du socle, question R5).
//! Aucun profil ne dit de masque ni de préfixe autorisé : le socle n'en offre pas d'autre que le
//! préfixe ci-dessous, et ses bornes sont un choix du socle (écart S5V2, réversible).
//!
//! **Le réglage** : un préfixe par type de document. Le préfixe **nomme la série** : la série d'un
//! type réglé est « type:préfixe », et son compteur est le sien (table `compteur_numero`, clé
//! `(compte, série)`). Changer de préfixe ouvre donc une nouvelle série, qui commence à 1 : c'est
//! **casser la suite** du type, ce que seul un profil qui permet des séries distinctes admet. La
//! série quittée reste close, sans trou ; un document émis garde son numéro (son instantané ne change
//! plus, G4). Deux types sous le même préfixe donneraient deux fois la même référence : refusé.
//!
//! **Aucun numéro n'est choisi** par le réglage : ni rang, ni départ ; le rang vient du compteur.
use super::{renseignee, RefusEmission, TypeDocument};
use crate::commun::DateCalendaire;
use crate::profil::{Brut, Profil};

/// Longueur la plus grande d'un préfixe (choix du socle : la série « type:préfixe » tient dans les
/// 64 caractères de `compteur_numero.serie`).
pub const PREFIXE_MAX: usize = 8;

/// Le séparateur du type et du préfixe dans le nom d'une série réglée.
const SEPARATEUR: char = ':';

/// Le réglage de la numérotation d'un professionnel : au plus un préfixe par type de document,
/// rangés dans l'ordre des types du socle. Il ne se construit que par [`controler_reglage`] (ou
/// [`ReglageNumerotation::relu`], pour ce qu'un dépôt a déjà contrôlé).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReglageNumerotation {
    prefixes: Vec<(TypeDocument, String)>,
}

impl ReglageNumerotation {
    /// Aucun réglage : la forme du socle.
    pub fn vide() -> Self {
        Self::default()
    }

    /// Ce qu'un dépôt relit (contrôlé à l'écriture) ; une clé de type inconnue est écartée.
    pub fn relu(paires: &[(String, String)]) -> Self {
        let mut prefixes: Vec<(TypeDocument, String)> = paires.iter().filter_map(|(t, p)| TypeDocument::lire(t).map(|t| (t, p.clone()))).collect();
        prefixes.sort_by_key(|(t, _)| TypeDocument::TOUS.iter().position(|x| x == t));
        prefixes.dedup_by_key(|(t, _)| *t);
        Self { prefixes }
    }

    pub fn prefixe(&self, t: TypeDocument) -> Option<&str> {
        self.prefixes.iter().find(|(x, _)| *x == t).map(|(_, p)| p.as_str())
    }

    pub fn prefixes(&self) -> &[(TypeDocument, String)] {
        &self.prefixes
    }

    pub fn est_vide(&self) -> bool {
        self.prefixes.is_empty()
    }
}

/// Refus d'un réglage : rien n'est écrit. Chaque refus nomme sa raison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusReglage {
    /// Le profil ne permet aucun réglage (aucune série distincte permise) : tout réglage casserait
    /// la suite unique du type.
    NonPermis,
    /// Préfixe hors de ce que le socle admet (vide, trop long, caractère hors de la liste).
    Prefixe(String),
    /// Le type n'est pas offert par le profil à cette date (P7), ou n'est pas un type du socle.
    Type(String),
    /// Deux types sous le même préfixe : deux documents porteraient la même référence.
    Doublon(String),
}

/// Le profil permet-il, à `date`, des séries distinctes (donc le réglage) ? Il faut qu'il le dise :
/// une mention absente ou non renseignée vaut « non ».
pub fn reglage_permis(profil: &Profil, date: DateCalendaire) -> bool {
    renseignee(profil, "P8", "numero_unique", None, date)
        .and_then(|v| v.contenu().champ("series_distinctes_permises").and_then(Brut::booleen))
        .unwrap_or(false)
}

/// Un préfixe admis par le socle : 1 à [`PREFIXE_MAX`] caractères, lettres capitales sans accent,
/// chiffres, tiret, barre oblique ou point ; il commence par une lettre ou un chiffre et **ne finit
/// pas par un chiffre** : la référence (préfixe suivi du rang) se lit alors d'une seule façon, et
/// deux préfixes ne donnent jamais la même référence (« 900 » + 12 et « 9001 » + 2).
pub fn prefixe_admis(p: &str) -> bool {
    let n = p.chars().count();
    (1..=PREFIXE_MAX).contains(&n)
        && p.chars().next().is_some_and(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && !p.chars().last().is_some_and(|c| c.is_ascii_digit())
        && p.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, '-' | '/' | '.'))
}

/// Contrôle un réglage demandé (type, préfixe) contre le profil à `date`. Une demande vide (aucun
/// préfixe : la forme du socle) est toujours admise. Sinon il faut que le profil permette des séries
/// distinctes, que chaque type soit offert, chaque préfixe admis, et qu'aucun préfixe ne serve deux
/// fois. Tous les refus sont rendus ensemble.
pub fn controler_reglage(profil: &Profil, date: DateCalendaire, demande: &[(String, String)]) -> Result<ReglageNumerotation, Vec<RefusReglage>> {
    if demande.is_empty() {
        return Ok(ReglageNumerotation::vide());
    }
    if !reglage_permis(profil, date) {
        return Err(vec![RefusReglage::NonPermis]);
    }
    let offerts = super::types_offerts(profil, date);
    let mut refus = Vec::new();
    let mut vus: Vec<(TypeDocument, &str)> = Vec::new();
    for (t, p) in demande {
        match TypeDocument::lire(t).filter(|x| offerts.iter().any(|o| o == x.cle())) {
            None => refus.push(RefusReglage::Type(t.clone())),
            Some(x) if vus.iter().any(|(y, _)| *y == x) => refus.push(RefusReglage::Type(t.clone())),
            Some(x) => {
                if !prefixe_admis(p) {
                    refus.push(RefusReglage::Prefixe(p.clone()));
                } else if vus.iter().any(|(_, q)| *q == p.as_str()) {
                    refus.push(RefusReglage::Doublon(p.clone()));
                }
                vus.push((x, p.as_str()));
            }
        }
    }
    if refus.is_empty() {
        Ok(ReglageNumerotation::relu(demande))
    } else {
        Err(refus)
    }
}

/// La série d'un type à `date`, sous le réglage du professionnel : celle du socle sans préfixe ;
/// « type:préfixe » avec un préfixe, si le profil permet des séries distinctes à cette date et que
/// le préfixe est admis. Un préfixe que le profil ne permet plus est un refus nommé : le socle ne
/// l'ignore pas en silence (le document porterait une autre référence que celle annoncée).
pub fn serie_reglee(profil: &Profil, type_document: TypeDocument, date: DateCalendaire, prefixe: Option<&str>) -> Result<String, RefusEmission> {
    let base = super::serie(profil, type_document, date)?;
    let Some(p) = prefixe else { return Ok(base) };
    if !reglage_permis(profil, date) {
        return Err(RefusEmission::Profil("P8 : le profil ne permet pas de série distincte à la date d'émission ; le préfixe réglé ne s'applique pas".into()));
    }
    if !prefixe_admis(p) {
        return Err(RefusEmission::Profil(format!("P8 : préfixe hors de ce que le socle admet : « {p} »")));
    }
    Ok(format!("{base}{SEPARATEUR}{p}"))
}

/// Le préfixe d'une série réglée (« type:préfixe »), s'il y en a un.
pub fn prefixe_de_serie(serie: &str) -> Option<&str> {
    serie.split_once(SEPARATEUR).map(|(_, p)| p)
}

/// La référence visible d'un numéro : le préfixe de sa série, suivi du rang.
pub fn reference(serie: &str, rang: u64) -> String {
    format!("{}{rang}", prefixe_de_serie(serie).unwrap_or(""))
}

/// Comment seront numérotés les documents d'un type offert : son préfixe éventuel et les trois
/// premières références d'une série neuve (exemple montré à l'écran ; aucun rang réel).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormeSerie {
    pub type_document: TypeDocument,
    pub prefixe: Option<String>,
    pub exemples: Vec<String>,
}

/// La forme des numéros des types offerts par le profil à `date`, sous le réglage donné.
pub fn forme(profil: &Profil, date: DateCalendaire, reglage: &ReglageNumerotation) -> Vec<FormeSerie> {
    let offerts = super::types_offerts(profil, date);
    TypeDocument::TOUS
        .into_iter()
        .filter(|t| offerts.iter().any(|o| o == t.cle()))
        .map(|t| {
            let prefixe = reglage.prefixe(t).map(str::to_string);
            let p = prefixe.as_deref().unwrap_or("");
            FormeSerie { type_document: t, exemples: (1..=3).map(|n| format!("{p}{n}")).collect(), prefixe }
        })
        .collect()
}
