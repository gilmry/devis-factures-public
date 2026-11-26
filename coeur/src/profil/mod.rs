//! Le profil d'un pays (S0.15 ; ADR-016, points 3, 5, 9 à 11). `profil` ne connaît aucun pays :
//! il décrit ce qu'un pays peut régler (paramètres P1 à P14), la forme d'une valeur (point 5), sa
//! résolution à une date, la révision et l'empreinte d'un profil, et le port `CatalogueProfils`.
//! Le fichier est lu par un adaptateur (`coeur-adaptateurs`) qui ne fait que l'embarquer : la
//! lecture du texte et sa validation sont ici, dans le cœur, sans aucune dépendance.
mod brut;
mod lecture;
mod schema;
mod valeur;

pub use brut::Brut;
pub use lecture::{lire as lire_toml, ErreurLecture};
pub use schema::CLES;
pub use valeur::{Confiance, Datation, EtatPrelevement, NatureSource, Origine, Valeur};

use crate::commun::{sha256_hex, DateCalendaire, Monnaie, Taux};
use std::fmt;

/// Refus nommé : le profil, la valeur (son rang, son paramètre, sa clé) et le motif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErreurProfil {
    pub profil: String,
    pub endroit: String,
    pub motif: String,
}

impl fmt::Display for ErreurProfil {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "profil {} : {} : {}", self.profil, self.endroit, self.motif)
    }
}

impl std::error::Error for ErreurProfil {}

/// Ce que donne la résolution d'une valeur à une date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution<'a> {
    /// Une valeur qui se calcule et s'affiche (établie, recoupée, ou `choix` / `defaut_du_socle`
    /// / `produit`, qui n'ont pas de confiance).
    Renseignee(&'a Valeur),
    /// « Non renseignée » (G7) : rien ne s'affiche, rien ne se calcule ; la valeur du profil qui
    /// le dit, s'il y en a une à cette date.
    NonRenseignee(Option<&'a Valeur>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profil {
    code: String,
    nom: String,
    revision: u32,
    empreinte: String,
    valeurs: Vec<Valeur>,
}

/// Port : le catalogue des profils embarqués dans le programme (ADR-016, point 9). Aucun profil
/// n'est saisi par l'utilisateur ni gardé en base.
pub trait CatalogueProfils {
    /// Codes des profils du catalogue, dans l'ordre.
    fn codes(&self) -> Vec<&str>;
    fn profil(&self, code: &str) -> Option<&Profil>;
}

fn texte_de(b: &Brut) -> Option<String> {
    b.texte().map(str::to_string)
}

impl Profil {
    /// Lit et valide le texte d'un fichier de profil. Toute valeur mal formée est un refus nommé ;
    /// le service refuse de démarrer, `verify` échoue (ADR-016, point 9).
    pub fn depuis_texte(texte: &str) -> Result<Self, ErreurProfil> {
        let part = lire_part(texte, "profil", schema::CLES)?;
        let profil = Profil { code: part.code, nom: part.nom, revision: part.revision, empreinte: part.empreinte, valeurs: part.valeurs };
        profil.valider_ensemble()?;
        Ok(profil)
    }

    pub fn code(&self) -> &str {
        &self.code
    }
    pub fn nom(&self) -> &str {
        &self.nom
    }
    /// Un profil publié ne se réécrit pas : toute modification est une nouvelle révision.
    pub fn revision(&self) -> u32 {
        self.revision
    }
    /// Empreinte SHA-256 du fichier tel qu'il est embarqué.
    pub fn empreinte(&self) -> &str {
        &self.empreinte
    }
    pub fn valeurs(&self) -> &[Valeur] {
        &self.valeurs
    }

    /// Les valeurs d'un emplacement (paramètre, clé, identifiant), dans l'ordre du fichier.
    pub fn emplacement(&self, parametre: &str, cle: &str, id: Option<&str>) -> Vec<&Valeur> {
        self.valeurs.iter().filter(|v| v.parametre == parametre && v.cle == cle && v.id.as_deref() == id).collect()
    }

    /// Identifiants distincts d'une clé (par exemple tous les traitements de taxe de P4).
    pub fn ids(&self, parametre: &str, cle: &str) -> Vec<&str> {
        let mut ids: Vec<&str> = Vec::new();
        for v in self.valeurs.iter().filter(|v| v.parametre == parametre && v.cle == cle) {
            if let Some(id) = v.id.as_deref() {
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
        ids
    }

    /// La valeur en vigueur à `date` (ADR-016, point 5) :
    /// - `en_vigueur_du D1` (et `en_vigueur_au D2`) : vaut de D1 à D2 ; avant D1, la valeur
    ///   précédente, ou « non renseigné » ;
    /// - `constatee_au D` : **pas de borne basse** ; vaut avant comme après D, jusqu'au début d'une
    ///   valeur suivante ;
    /// - `texte_du` n'est jamais employée.
    ///
    /// Sans valeur `source` dans l'emplacement, c'est la valeur `choix`, `defaut_du_socle` ou
    /// `produit` qui vaut (elle n'a pas de date). Une valeur `defaut_du_socle` qui accompagne une
    /// valeur `source` non renseignée se lit par [`Profil::defaut_du_socle`].
    pub fn resoudre(&self, parametre: &str, cle: &str, id: Option<&str>, date: DateCalendaire) -> Resolution<'_> {
        resoudre_valeurs(&self.valeurs, parametre, cle, id, date)
    }

    /// La valeur `defaut_du_socle` d'un emplacement, si le profil en nomme une.
    pub fn defaut_du_socle(&self, parametre: &str, cle: &str, id: Option<&str>) -> Option<&Valeur> {
        self.emplacement(parametre, cle, id).into_iter().find(|v| v.origine == Origine::DefautDuSocle)
    }

    /// La monnaie du profil (P1) à `date`. **Seul chemin** de construction d'une `Monnaie` hors
    /// des tests (ADR-016, point 4).
    pub fn monnaie(&self, date: DateCalendaire) -> Result<Monnaie, ErreurProfil> {
        let refus = |motif: &str| ErreurProfil { profil: self.code.clone(), endroit: "P1 monnaie".into(), motif: motif.into() };
        match self.resoudre("P1", "monnaie", None, date) {
            Resolution::Renseignee(v) => monnaie_de(v.contenu()).map_err(|m| refus(&m)),
            Resolution::NonRenseignee(_) => Err(refus("monnaie non renseignée à cette date")),
        }
    }

    /// Le taux d'un traitement de taxe (P4) à `date`, s'il est renseigné et en porte un. **Seul
    /// chemin** de construction d'un `Taux` hors des tests.
    pub fn taux(&self, traitement: &str, date: DateCalendaire) -> Option<Taux> {
        match self.resoudre("P4", "traitement", Some(traitement), date) {
            Resolution::Renseignee(v) => v.contenu().champ("taux").and_then(Brut::texte).and_then(|t| Taux::depuis_profil(t).ok()),
            Resolution::NonRenseignee(_) => None,
        }
    }

    /// Lit un taux écrit dans une valeur du profil (barème d'un prélèvement, P9).
    pub(crate) fn taux_ecrit(texte: &str) -> Option<Taux> {
        Taux::depuis_profil(texte).ok()
    }

    /// Contrôles qui portent sur plusieurs valeurs : deux valeurs `source` d'un même emplacement
    /// ne commencent pas au même jour (la résolution serait ambiguë) ; les contenus que le cœur
    /// calcule (P1 monnaie, P4 taux, P14 fuseau) sont lisibles.
    fn valider_ensemble(&self) -> Result<(), ErreurProfil> {
        let refus = |endroit: String, motif: String| ErreurProfil { profil: self.code.clone(), endroit, motif };
        for (i, v) in self.valeurs.iter().enumerate() {
            let endroit = || format!("valeur n° {} ({} {}{})", i + 1, v.parametre, v.cle, v.id.as_deref().map(|x| format!(" {x}")).unwrap_or_default());
            if v.origine == Origine::Source {
                let meme_debut = self.valeurs[..i].iter().any(|w| {
                    w.origine == Origine::Source && w.parametre == v.parametre && w.cle == v.cle && w.id == v.id && w.debut() == v.debut()
                });
                if meme_debut {
                    return Err(refus(endroit(), "deux valeurs `source` du même emplacement commencent le même jour".into()));
                }
            }
            if v.est_non_renseignee() {
                continue; // une valeur non renseignée ne se calcule pas : sa forme seule est contrôlée
            }
            match (v.parametre.as_str(), v.cle.as_str()) {
                ("P1", "monnaie") => {
                    monnaie_de(&v.contenu).map_err(|m| refus(endroit(), m))?;
                }
                ("P4", "traitement") => {
                    if let Some(t) = v.contenu.champ("taux") {
                        let t = t.texte().ok_or_else(|| refus(endroit(), "taux : un décimal s'écrit en texte".into()))?;
                        Taux::depuis_profil(t).map_err(|e| refus(endroit(), format!("taux : {e}")))?;
                    }
                }
                ("P9", "prelevement") => {
                    for tranche in v.contenu.champ("bareme").and_then(Brut::liste).unwrap_or(&[]) {
                        let t = tranche.champ("taux").and_then(Brut::texte).ok_or_else(|| refus(endroit(), "barème : taux absent".into()))?;
                        Taux::depuis_profil(t).map_err(|e| refus(endroit(), format!("barème : {e}")))?;
                    }
                    if let Some(t) = v.contenu.champ("taux") {
                        let t = t.texte().ok_or_else(|| refus(endroit(), "taux : un décimal s'écrit en texte".into()))?;
                        Taux::depuis_profil(t).map_err(|e| refus(endroit(), format!("taux : {e}")))?;
                    }
                }
                ("P10", "moyens_de_paiement") => {
                    // Story 6.6 : une liste de moyens, chacun une clé (gardée avec le paiement) et
                    // un libellé, sans clé répétée.
                    let liste = v.contenu.champ("liste").and_then(Brut::liste).ok_or_else(|| refus(endroit(), "moyens de paiement : `liste` absente".into()))?;
                    let mut vues: Vec<&str> = Vec::new();
                    for m in liste {
                        let cle = m.champ("cle").and_then(Brut::texte).unwrap_or("");
                        let libelle = m.champ("libelle").and_then(Brut::texte).unwrap_or("");
                        if cle.is_empty() || !cle.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') || libelle.trim().is_empty() {
                            return Err(refus(endroit(), "moyens de paiement : chaque moyen a une clé (minuscules, chiffres, « _ ») et un libellé".into()));
                        }
                        if vues.contains(&cle) {
                            return Err(refus(endroit(), format!("moyens de paiement : clé répétée « {cle} »")));
                        }
                        vues.push(cle);
                    }
                }
                ("P14", "fuseau") => {
                    let nom = v.contenu.champ("nom").and_then(Brut::texte).unwrap_or("");
                    if nom.is_empty() {
                        return Err(refus(endroit(), "fuseau : nom de zone absent".into()));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Le nom du fuseau (P14) à `date`, s'il est renseigné. Le cœur ne fait que le lire : sa
    /// vérification contre la base IANA et la conversion d'une date sont hors du cœur.
    pub fn fuseau(&self, date: DateCalendaire) -> Option<&str> {
        match self.resoudre("P14", "fuseau", None, date) {
            Resolution::Renseignee(v) => v.contenu().champ("nom").and_then(Brut::texte),
            Resolution::NonRenseignee(_) => None,
        }
    }
}

/// Une part de profil lue et validée : son en-tête (code du pays, nom, révision), l'empreinte de son
/// texte, et ses valeurs, chacune dans la forme du point 5 de l'ADR-016.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartLue {
    pub code: String,
    pub nom: String,
    pub revision: u32,
    pub empreinte: String,
    pub valeurs: Vec<Valeur>,
}

/// Le schéma d'une part : ses paramètres et, pour chacun, ses clés permises.
pub type Schema<'a> = &'a [(&'a str, &'a [&'a str])];

/// Lit et valide une part de profil (même lecteur, même forme de valeur) selon `schema`, sous la
/// section d'en-tête `section`. Le profil (P1 à P14) en est une ; la **part d'exploitation** (E1,
/// S0.21) en est une autre, dont le schéma et le fichier vivent **hors du cœur** : le cœur ne la lit
/// pas, il prête sa règle de forme à l'adaptateur qui la lit (ADR-016, point 3, amendement 2).
pub fn lire_part(texte: &str, section: &str, schema: Schema<'_>) -> Result<PartLue, ErreurProfil> {
    let erreur = |profil: &str, endroit: String, motif: String| ErreurProfil { profil: profil.to_string(), endroit, motif };
    let arbre = lecture::lire(texte).map_err(|e| erreur("?", format!("ligne {}", e.ligne), e.motif))?;
    let racine = arbre.table().expect("la lecture rend une table");
    for k in racine.keys() {
        if k != section && k != "valeurs" {
            return Err(erreur("?", "fichier".into(), format!("section inconnue : {k}")));
        }
    }
    let entete = racine.get(section).and_then(Brut::table).ok_or_else(|| erreur("?", "fichier".into(), format!("section [{section}] absente")))?;
    let code = entete.get("code").and_then(texte_de).unwrap_or_default();
    if code.len() != 2 || !code.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(erreur("?", format!("[{section}]"), "code du pays absent ou mal formé (deux lettres capitales)".into()));
    }
    let nom = entete.get("nom").and_then(texte_de).filter(|n| !n.trim().is_empty())
        .ok_or_else(|| erreur(&code, format!("[{section}]"), "nom absent".into()))?;
    let revision = entete.get("revision").and_then(Brut::entier).filter(|r| *r >= 1 && *r <= u32::MAX as i64)
        .ok_or_else(|| erreur(&code, format!("[{section}]"), "révision absente (entier à partir de 1)".into()))? as u32;
    for k in entete.keys() {
        if !["code", "nom", "revision"].contains(&k.as_str()) {
            return Err(erreur(&code, format!("[{section}]"), format!("champ inconnu : {k}")));
        }
    }
    let liste = racine.get("valeurs").and_then(Brut::liste).filter(|l| !l.is_empty())
        .ok_or_else(|| erreur(&code, "fichier".into(), "aucune valeur ([[valeurs]])".into()))?;
    let mut valeurs = Vec::with_capacity(liste.len());
    for (rang, brut) in liste.iter().enumerate() {
        let v = lire_valeur(brut, schema).map_err(|(endroit, motif)| erreur(&code, format!("valeur n° {} ({endroit})", rang + 1), motif))?;
        valeurs.push(v);
    }
    Ok(PartLue { code, nom, revision, empreinte: sha256_hex(texte.as_bytes()), valeurs })
}

/// La résolution d'une valeur à une date (ADR-016, point 5), sur les valeurs d'une part : la même
/// règle pour le profil et pour la part d'exploitation (voir [`Profil::resoudre`]).
pub fn resoudre_valeurs<'a>(valeurs: &'a [Valeur], parametre: &str, cle: &str, id: Option<&str>, date: DateCalendaire) -> Resolution<'a> {
    let emplacement = || valeurs.iter().filter(move |v| v.parametre == parametre && v.cle == cle && v.id.as_deref() == id);
    let sources: Vec<&Valeur> = emplacement().filter(|v| v.origine == Origine::Source).collect();
    if sources.is_empty() {
        return match emplacement().next() {
            Some(v) => Resolution::Renseignee(v),
            None => Resolution::NonRenseignee(None),
        };
    }
    // La dernière valeur commencée à `date` (un début absent vaut « depuis toujours »).
    let choisie = sources
        .iter()
        .filter(|v| v.debut().is_none_or(|d| d <= date))
        .max_by_key(|v| v.debut())
        .copied();
    match choisie {
        Some(v) if v.datation.en_vigueur_au.is_none_or(|fin| date <= fin) => {
            if v.est_non_renseignee() {
                Resolution::NonRenseignee(Some(v))
            } else {
                Resolution::Renseignee(v)
            }
        }
        _ => Resolution::NonRenseignee(None),
    }
}

fn monnaie_de(contenu: &Brut) -> Result<Monnaie, String> {
    let code = contenu.champ("code").and_then(Brut::texte).ok_or("monnaie : code absent")?;
    let decimales = contenu.champ("decimales").and_then(Brut::entier).ok_or("monnaie : nombre de décimales absent")?;
    let decimales = u8::try_from(decimales).map_err(|_| "monnaie : nombre de décimales hors bornes".to_string())?;
    Monnaie::depuis_profil(code, decimales).map_err(|e| format!("monnaie : {e}"))
}

/// Lit une valeur et contrôle sa forme (ADR-016, point 5). Rend (endroit, motif) en cas de refus.
fn lire_valeur(brut: &Brut, schema: Schema<'_>) -> Result<Valeur, (String, String)> {
    let t = brut.table().ok_or_else(|| ("?".to_string(), "une valeur est une table".to_string()))?;
    let txt = |k: &str| t.get(k).and_then(Brut::texte).map(str::to_string);
    let parametre = txt("parametre").unwrap_or_default();
    let cle = txt("cle").unwrap_or_default();
    let id = txt("id");
    let endroit = format!("{parametre} {cle}{}", id.as_deref().map(|x| format!(" {x}")).unwrap_or_default());
    let refus = |motif: String| Err((endroit.clone(), motif));
    for k in t.keys() {
        if !schema::CHAMPS.contains(&k.as_str()) {
            return refus(format!("champ inconnu : {k}"));
        }
    }
    let permises = schema.iter().find(|(p, _)| *p == parametre).map(|(_, c)| c.contains(&cle.as_str()));
    match permises {
        None => return refus(format!("paramètre inconnu : « {parametre} » ({})", schema.iter().map(|(p, _)| *p).collect::<Vec<_>>().join(", "))),
        Some(false) => return refus(format!("clé inconnue pour {parametre} : « {cle} »")),
        Some(true) => {}
    }
    for k in ["id", "source", "reserve", "decide_par", "confiance", "nature_source", "origine", "etat", "propose"] {
        if t.get(k).is_some_and(|v| v.texte().is_none()) {
            return refus(format!("{k} : texte attendu"));
        }
    }
    let Some(contenu) = t.get("valeur").filter(|v| v.table().is_some()).cloned() else {
        return refus("`valeur` absente (une table)".into());
    };
    let Some(origine_txt) = txt("origine") else { return refus("valeur sans `origine`".into()) };
    let Some(origine) = Origine::lire(&origine_txt) else {
        return refus(format!("origine inconnue : « {origine_txt} » (source, choix, defaut_du_socle, produit)"));
    };
    let date = |k: &str| -> Result<Option<DateCalendaire>, (String, String)> {
        match t.get(k) {
            None => Ok(None),
            Some(b) => b.texte().and_then(|s| DateCalendaire::analyser(s).ok()).map(Some)
                .ok_or_else(|| (endroit.clone(), format!("{k} : date impossible (AAAA-MM-JJ)"))),
        }
    };
    let datation = Datation {
        en_vigueur_du: date("en_vigueur_du")?,
        en_vigueur_au: date("en_vigueur_au")?,
        constatee_au: date("constatee_au")?,
        texte_du: date("texte_du")?,
    };
    if let (Some(du), Some(au)) = (datation.en_vigueur_du, datation.en_vigueur_au) {
        if au < du {
            return refus("en_vigueur_au avant en_vigueur_du".into());
        }
    }
    if datation.en_vigueur_du.is_some() && datation.constatee_au.is_some() {
        return refus("en_vigueur_du et constatee_au ensemble : l'un ou l'autre".into());
    }
    let confiance = match txt("confiance") {
        None => None,
        Some(c) => match Confiance::lire(&c) {
            Some(c) => Some(c),
            None => return refus(format!("confiance inconnue : « {c} » (etabli, recoupe, non_renseigne : les trois seules)")),
        },
    };
    let nature_source = match txt("nature_source") {
        None => None,
        Some(n) => match NatureSource::lire(&n) {
            Some(n) => Some(n),
            None => return refus(format!("nature de source inconnue : « {n} »")),
        },
    };
    let source = txt("source").filter(|s| !s.trim().is_empty());
    let decide_par = txt("decide_par").filter(|s| !s.trim().is_empty());
    match origine {
        Origine::Source => {
            if source.is_none() {
                return refus("valeur `source` sans `source`".into());
            }
            if confiance.is_none() {
                return refus("valeur `source` sans `confiance`".into());
            }
            if nature_source.is_none() {
                return refus("valeur `source` sans `nature_source`".into());
            }
            if datation.en_vigueur_du.is_none() && datation.constatee_au.is_none() {
                return refus("valeur `source` sans date (`en_vigueur_du`, ou `constatee_au`)".into());
            }
        }
        _ => {
            if decide_par.is_none() {
                return refus(format!("valeur `{origine_txt}` sans `decide_par`"));
            }
            if confiance.is_some() {
                return refus(format!("une valeur `{origine_txt}` n'a pas de confiance"));
            }
        }
    }
    let etat = match txt("etat").as_deref() {
        None => None,
        Some("actif") => Some(EtatPrelevement::Actif),
        Some("declare_inactif") => Some(EtatPrelevement::DeclareInactif),
        Some(e) => return refus(format!("état de prélèvement inconnu : « {e} » (actif, declare_inactif)")),
    };
    let est_prelevement = parametre == "P9" && cle == "prelevement" && origine == Origine::Source;
    if est_prelevement && etat.is_none() {
        return refus("prélèvement sans `etat` (actif ou declare_inactif)".into());
    }
    if !est_prelevement && etat.is_some() {
        return refus("`etat` ne s'emploie que pour un prélèvement (P9)".into());
    }
    let propose = match txt("propose").as_deref() {
        None => None,
        Some("oui") => Some(true),
        Some("non") => Some(false),
        Some(p) => return refus(format!("`propose` inconnu : « {p} » (oui, non)")),
    };
    if parametre == "P4" && cle == "traitement" && propose.is_none() {
        return refus("traitement sans `propose` (oui ou non)".into());
    }
    let etat_adr = match t.get("etat_adr").and_then(Brut::liste) {
        Some(l) if !l.is_empty() && l.iter().all(|x| x.texte().is_some_and(|s| !s.is_empty())) => {
            l.iter().filter_map(|x| x.texte().map(str::to_string)).collect()
        }
        _ => return refus("`etat_adr` absent : la valeur nomme ses fragments de la correspondance (point 5)".into()),
    };
    Ok(Valeur {
        parametre,
        cle,
        id,
        contenu,
        origine,
        source,
        confiance,
        nature_source,
        reserve: txt("reserve"),
        datation,
        decide_par,
        etat,
        propose,
        etat_adr,
    })
}

#[cfg(test)]
mod tests;
