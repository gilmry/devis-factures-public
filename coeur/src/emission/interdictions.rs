//! Ce qu'un profil interdit ne s'émet pas (S0.20 ; garantie G8 ; ADR-016, points 2 et 4).
//!
//! Le profil porte, par régime (P3 `interdiction`, identifiée par le régime), ou pour tous (sans
//! identifiant, champ `liste`), des **codes d'interdiction**. Le socle sait en contrôler quatre, sur
//! **tout ce que le service écrirait** sur le document, **avant de sceller** :
//!
//! - `ligne_de_taxe` : aucune ligne de taxe ;
//! - `taux_de_taxe` : aucun taux de taxe ;
//! - `montant_de_taxe` : aucun montant de taxe ;
//! - `mention_de_la_taxe` : aucun texte écrit qui vienne de la taxe (P4) ou qui en reprenne le
//!   libellé d'un traitement qui la facture (lu du profil, à la date).
//!
//! Le contrôle **échoue fermé** : une interdiction que le socle ne sait pas contrôler, ou une liste
//! « non renseignée », est un refus (on ne laisserait pas passer ce qu'on ne sait pas voir).
//! **Limite nommée** (ADR-016, point 4) : le texte libre saisi par le professionnel (désignations)
//! n'est pas lu ; l'écran le prévient (4.5).
use super::{DemandeEmission, RefusEmission, TexteEcrit};
use crate::calcul::Calcul;
use crate::commun::DateCalendaire;
use crate::profil::{Brut, Profil, Resolution};

/// Les codes d'interdiction que le socle sait contrôler.
pub const INTERDICTIONS_CONNUES: &[&str] = &["ligne_de_taxe", "taux_de_taxe", "montant_de_taxe", "mention_de_la_taxe"];

/// Une ligne de taxe telle qu'elle serait écrite sur le document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneDeTaxe {
    pub traitement: String,
    pub taux: Option<String>,
    pub montant: Option<i64>,
}

/// Tout ce que le service écrirait sur le document : lignes de taxe et textes (mentions, libellés
/// du gabarit).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Contenu {
    pub taxes: Vec<LigneDeTaxe>,
    pub textes: Vec<TexteEcrit>,
}

impl Contenu {
    pub fn depuis(calcul: &Calcul, demande: &DemandeEmission) -> Self {
        Contenu {
            taxes: calcul
                .taxes()
                .iter()
                .map(|t| LigneDeTaxe { traitement: t.traitement.clone(), taux: t.taux.map(|x| x.to_string()), montant: t.taxe.as_ref().map(|m| m.unites_mineures()) })
                .collect(),
            textes: demande.textes.clone(),
        }
    }
}

fn codes(v: &crate::profil::Valeur, champ: &str) -> Vec<String> {
    v.contenu().champ(champ).and_then(Brut::liste).unwrap_or(&[]).iter().filter_map(|x| x.texte().map(str::to_string)).collect()
}

/// Les codes interdits au régime à `date` : ceux de la valeur du régime, puis ceux qui valent pour
/// tous. Refus si une liste est « non renseignée » ou porte un code que le socle ne contrôle pas.
pub fn interdictions_du_regime(profil: &Profil, regime: &str, date: DateCalendaire) -> Result<Vec<String>, RefusEmission> {
    let mut tous = Vec::new();
    for (id, champ) in [(Some(regime), "interdit"), (None, "liste")] {
        match profil.resoudre("P3", "interdiction", id, date) {
            Resolution::Renseignee(v) => {
                if let Some(r) = v.contenu().champ("regime").and_then(Brut::texte) {
                    if r != regime {
                        return Err(RefusEmission::Profil(format!("P3 : interdiction rangée sous « {regime} » mais écrite pour « {r} »")));
                    }
                }
                tous.extend(codes(v, champ));
            }
            Resolution::NonRenseignee(Some(_)) => {
                return Err(RefusEmission::Profil(format!("P3 : interdictions du régime « {regime} » non renseignées à cette date : rien ne s'émet sans savoir ce qui est interdit")));
            }
            Resolution::NonRenseignee(None) => {}
        }
    }
    if let Some(inconnu) = tous.iter().find(|c| !INTERDICTIONS_CONNUES.contains(&c.as_str())) {
        return Err(RefusEmission::Profil(format!("P3 : interdiction inconnue du socle, qu'il ne sait pas contrôler : « {inconnu} »")));
    }
    let mut sans_doublon: Vec<String> = Vec::new();
    for c in tous {
        if !sans_doublon.contains(&c) {
            sans_doublon.push(c);
        }
    }
    Ok(sans_doublon)
}

/// Les libellés des traitements qui facturent la taxe (P4), à `date` : un texte écrit qui en
/// reprend un mentionne la taxe.
fn libelles_de_la_taxe(profil: &Profil, date: DateCalendaire) -> Vec<String> {
    profil
        .ids("P4", "traitement")
        .into_iter()
        .filter_map(|t| match profil.resoudre("P4", "traitement", Some(t), date) {
            Resolution::Renseignee(v) if v.contenu().champ("facture_taxe").and_then(Brut::booleen) == Some(true) => {
                v.contenu().champ("libelle").and_then(Brut::texte).map(str::to_lowercase)
            }
            _ => None,
        })
        .filter(|l| !l.trim().is_empty())
        .collect()
}

/// Ce que le contenu touche, interdiction par interdiction (avec ce qui la touche).
fn touche(profil: &Profil, code: &str, date: DateCalendaire, c: &Contenu) -> Option<String> {
    match code {
        "ligne_de_taxe" => c.taxes.first().map(|t| format!("ligne de taxe du traitement « {} »", t.traitement)),
        "taux_de_taxe" => c.taxes.iter().find(|t| t.taux.is_some()).map(|t| format!("taux du traitement « {} »", t.traitement)),
        "montant_de_taxe" => c.taxes.iter().find(|t| t.montant.is_some()).map(|t| format!("montant de taxe du traitement « {} »", t.traitement)),
        "mention_de_la_taxe" => {
            let libelles = libelles_de_la_taxe(profil, date);
            c.textes
                .iter()
                .find(|t| t.provenance.as_deref().is_some_and(|p| p.starts_with("P4")) || libelles.iter().any(|l| t.texte.to_lowercase().contains(l.as_str())))
                .map(|t| format!("texte « {} »", t.texte))
        }
        _ => None,
    }
}

/// Toutes les interdictions du régime que le contenu touche, dans l'ordre du profil.
pub fn interdictions_touchees(profil: &Profil, regime: &str, date: DateCalendaire, contenu: &Contenu) -> Result<Vec<String>, RefusEmission> {
    Ok(interdictions_du_regime(profil, regime, date)?.into_iter().filter(|code| touche(profil, code, date, contenu).is_some()).collect())
}

/// Contrôle du contenu avant de sceller : une mention du profil écrite hors de ses régimes
/// (`mention_hors_regime`), puis la première interdiction touchée, sont un refus qui la nomme (et
/// dit ce qui la touche) ; rien n'est émis.
pub fn controler(profil: &Profil, regime: &str, date: DateCalendaire, contenu: &Contenu) -> Result<(), RefusEmission> {
    // S3V2-E19 : une mention du profil réservée à d'autres régimes (P7 `regimes`) ne s'écrit pas.
    if let Some(t) = super::mentions::hors_du_regime(profil, regime, date, &contenu.textes) {
        return Err(RefusEmission::Interdiction {
            code: "mention_hors_regime".into(),
            regime: regime.to_string(),
            detail: format!("texte « {} », mention que le profil réserve à d'autres régimes", t.texte),
        });
    }
    for code in interdictions_du_regime(profil, regime, date)? {
        if let Some(detail) = touche(profil, &code, date, contenu) {
            return Err(RefusEmission::Interdiction { code, regime: regime.to_string(), detail });
        }
    }
    Ok(())
}
