//! Les mentions d'un document, lues du profil (P7), par type et par régime (S3V2-E19, S4V1-E7 ;
//! garantie G8 ; ADR-016, point 3, P7 : « par type et par régime : liste ordonnée de mentions »).
//!
//! Une valeur `P7 mentions` **renseignée** à la date vise les types de documents de sa liste
//! `types`, et porte ses mentions dans `liste`, dans l'ordre : chacune est un texte, ou une table
//! `{ texte, regimes }`. Le champ `regimes`, sur la valeur ou sur une mention, est la liste des
//! régimes où elle s'applique ; **absent : tous**. Un `regimes` qui n'est pas une liste de textes ne
//! vaut pour aucun régime (on échoue fermé : une mention mal écrite ne s'imprime pas).
//!
//! **Limite nommée** : une valeur sans `liste` (un texte qui décrit des mentions sans les énumérer)
//! n'en donne aucune ; elle reste au profil, à énumérer par une révision.
//!
//! Chaque mention rendue porte sa provenance, « P7 mentions <id> » : le contrôle d'avant le
//! scellement ([`hors_du_regime`]) refuse une mention du profil écrite hors de ses régimes.
use super::{TexteEcrit, TypeDocument};
use crate::commun::DateCalendaire;
use crate::profil::{Brut, Profil, Resolution};

const PROVENANCE: &str = "P7 mentions ";

/// `regimes` absent : tous ; présent, la liste doit nommer le régime.
fn s_applique(b: &Brut, regime: &str) -> bool {
    match b.champ("regimes") {
        None => true,
        Some(r) => r.liste().is_some_and(|l| l.iter().any(|x| x.texte() == Some(regime))),
    }
}

fn texte_de(m: &Brut) -> Option<&str> {
    m.texte().or_else(|| m.champ("texte").and_then(Brut::texte)).filter(|t| !t.trim().is_empty())
}

fn vise(contenu: &Brut, type_document: TypeDocument) -> bool {
    contenu.champ("types").and_then(Brut::liste).is_some_and(|l| l.iter().any(|x| x.texte() == Some(type_document.cle())))
}

/// Les mentions que le profil fait porter à ce type de document, pour ce régime, à `date` : dans
/// l'ordre des valeurs du profil, puis de leur liste.
pub fn mentions_du_document(profil: &Profil, type_document: TypeDocument, regime: &str, date: DateCalendaire) -> Vec<TexteEcrit> {
    let mut v = Vec::new();
    for id in profil.ids("P7", "mentions") {
        let Resolution::Renseignee(valeur) = profil.resoudre("P7", "mentions", Some(id), date) else { continue };
        let c = valeur.contenu();
        if !vise(c, type_document) || !s_applique(c, regime) {
            continue;
        }
        for m in c.champ("liste").and_then(Brut::liste).unwrap_or(&[]) {
            if let Some(t) = texte_de(m).filter(|_| s_applique(m, regime)) {
                v.push(TexteEcrit { texte: t.to_string(), provenance: Some(format!("{PROVENANCE}{id}")) });
            }
        }
    }
    v
}

/// Le premier texte écrit qui se dit venu d'une mention du profil (« P7 mentions <id> ») et que ce
/// profil réserve, à `date`, à d'autres régimes que `regime` (sur la valeur ou sur la mention).
pub(crate) fn hors_du_regime<'a>(profil: &Profil, regime: &str, date: DateCalendaire, textes: &'a [TexteEcrit]) -> Option<&'a TexteEcrit> {
    textes.iter().find(|t| {
        let Some(id) = t.provenance.as_deref().and_then(|p| p.strip_prefix(PROVENANCE)) else { return false };
        let Resolution::Renseignee(valeur) = profil.resoudre("P7", "mentions", Some(id), date) else { return false };
        let c = valeur.contenu();
        let mentions = c.champ("liste").and_then(Brut::liste).unwrap_or(&[]);
        !s_applique(c, regime) || mentions.iter().any(|m| texte_de(m) == Some(t.texte.as_str()) && !s_applique(m, regime))
    })
}
