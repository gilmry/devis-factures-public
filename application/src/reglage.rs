//! Cas d'usage du pays, du régime et des déclarations (story 2.2, FR-011 ; ADR-016, point 9).
//!
//! - `profils_offerts` : ce que l'écran propose, **tiré du catalogue des profils livrés** (jamais une
//!   fixture : elle n'est pas dans le catalogue du programme) : pour chaque profil, son code et son
//!   nom, ses régimes sous leurs noms d'affichage (P3) et ses déclarations (P5), **renseignés** à la
//!   date donnée ; une valeur « non renseignée » n'est proposée nulle part (G7).
//! - `LireReglage` : le réglage en ligne, sous la version du réglage ; aucune entreprise :
//!   introuvable.
//! - `ChoisirPaysEtRegime` : depuis la version du réglage ; le pays doit être un profil du
//!   catalogue, le régime un régime offert par ce profil, chaque déclaration une déclaration offerte ;
//!   sinon refus nommé, rien n'est écrit. Le service ne déduit jamais le régime d'autre chose.
use coeur::commun::DateCalendaire;
use coeur::profil::{CatalogueProfils, Profil, Resolution};
use domaine::ecriture::Remplacement;
use domaine::envoi::DocumentsDuCompte;
use domaine::reglage::{DepotReglages, ReglageEnLigne, ReglageFiscal};
use domaine::version::Version;

use crate::ecriture::{RefusEcriture, MESSAGE_SANS_VERSION, MESSAGE_VERSION};
use crate::identite::Contexte;
use crate::ErreurApplication;

pub const MESSAGE_PAYS_INCONNU: &str = "Ce pays n'est pas proposé par le service.";
pub const MESSAGE_REGIME_INCONNU: &str = "Ce régime n'est pas un régime du pays choisi.";
/// Story 4.7 (R6, ADR-016, point 9) : le pays ne se change plus après le premier document émis.
pub const MESSAGE_PAYS_FIGE: &str = "Le pays ne se change plus : un premier document a été émis sous celui-ci. Le régime et les déclarations se changent encore.";
pub const MESSAGE_DECLARATION_INCONNUE: &str = "Cette déclaration n'est pas prévue par le pays choisi.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegimeOffert {
    pub id: String,
    pub nom: String,
    pub synonymes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationOfferte {
    pub id: String,
    pub libelle: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfilOffert {
    pub code: String,
    pub nom: String,
    pub regimes: Vec<RegimeOffert>,
    pub declarations: Vec<DeclarationOfferte>,
}

/// Les valeurs renseignées d'une clé (P3 `regime`, P5 `declaration`), à la date donnée.
fn renseignees<'a>(p: &'a Profil, parametre: &str, cle: &str, date: DateCalendaire) -> Vec<(&'a str, &'a coeur::profil::Valeur)> {
    p.ids(parametre, cle)
        .into_iter()
        .filter_map(|id| match p.resoudre(parametre, cle, Some(id), date) {
            Resolution::Renseignee(v) => Some((id, v)),
            Resolution::NonRenseignee(_) => None,
        })
        .collect()
}

fn texte(v: &coeur::profil::Valeur, champ: &str) -> Option<String> {
    v.contenu().champ(champ).and_then(|b| b.texte()).map(str::to_string)
}

/// Ce qu'un profil offre au choix, à la date donnée.
pub fn profil_offert(p: &Profil, date: DateCalendaire) -> ProfilOffert {
    ProfilOffert {
        code: p.code().into(),
        nom: p.nom().into(),
        regimes: renseignees(p, "P3", "regime", date)
            .into_iter()
            .map(|(id, v)| RegimeOffert {
                id: id.into(),
                nom: texte(v, "nom").unwrap_or_else(|| id.into()),
                synonymes: v.contenu().champ("synonymes").and_then(|b| b.liste()).unwrap_or(&[]).iter().filter_map(|s| s.texte().map(str::to_string)).collect(),
            })
            .collect(),
        declarations: renseignees(p, "P5", "declaration", date)
            .into_iter()
            .map(|(id, v)| DeclarationOfferte { id: id.into(), libelle: texte(v, "libelle").unwrap_or_else(|| id.into()) })
            .collect(),
    }
}

/// Les profils du catalogue, dans son ordre.
pub fn profils_offerts(catalogue: &impl CatalogueProfils, date: DateCalendaire) -> Vec<ProfilOffert> {
    catalogue.codes().into_iter().filter_map(|c| catalogue.profil(c)).map(|p| profil_offert(p, date)).collect()
}

/// Le réglage en ligne ; aucune entreprise décrite : introuvable.
pub struct LireReglage<'a, D: DepotReglages> {
    pub depot: &'a D,
}

impl<D: DepotReglages> LireReglage<'_, D> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<ReglageEnLigne, ErreurApplication> {
        self.depot.lire(&ctx.compte_id).await?.ok_or(ErreurApplication::Introuvable)
    }
}

/// Ce que l'écran envoie.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaisieReglage {
    pub pays: String,
    pub regime: String,
    pub declarations: Vec<String>,
}

/// Choisir son pays et son régime, faire ses déclarations, depuis la version du réglage.
/// Story 4.7 (R6) : après un premier document émis, le pays ne se change plus (refus nommé).
pub struct ChoisirPaysEtRegime<'a, D: DepotReglages, C: CatalogueProfils, E: DocumentsDuCompte> {
    pub depot: &'a D,
    pub catalogue: &'a C,
    pub date: DateCalendaire,
    pub documents: &'a E,
}

impl<D: DepotReglages, C: CatalogueProfils, E: DocumentsDuCompte> ChoisirPaysEtRegime<'_, D, C, E> {
    pub async fn executer(&self, ctx: &Contexte, depuis: Option<u64>, s: &SaisieReglage) -> Result<ReglageEnLigne, RefusEcriture<Option<ReglageFiscal>>> {
        let mut regles = Vec::new();
        let depuis = match depuis {
            None => {
                regles.push(MESSAGE_SANS_VERSION.to_string());
                None
            }
            Some(v) => Version::depuis(v).map_err(|_| regles.push(MESSAGE_VERSION.into())).ok(),
        };
        let reglage = ReglageFiscal::new(&s.pays, &s.regime, &s.declarations).map_err(|r| regles.extend(r)).ok();
        if let Some(r) = &reglage {
            match self.catalogue.profil(r.pays()) {
                None => regles.push(MESSAGE_PAYS_INCONNU.into()),
                Some(p) => {
                    let offert = profil_offert(p, self.date);
                    if !offert.regimes.iter().any(|x| x.id == r.regime()) {
                        regles.push(MESSAGE_REGIME_INCONNU.into());
                    }
                    if r.declarations().iter().any(|d| !offert.declarations.iter().any(|x| &x.id == d)) {
                        regles.push(MESSAGE_DECLARATION_INCONNUE.into());
                    }
                }
            }
        }
        let (Some(depuis), Some(reglage), true) = (depuis, reglage, regles.is_empty()) else {
            return Err(ErreurApplication::Validation(regles).into());
        };
        // R6 : un changement de pays (un pays déjà réglé, un autre demandé) après un premier
        // document émis est refusé. Limite nommée : vérifié avant l'écriture, hors du verrou d'une
        // émission concurrente (écart S6VA-E5).
        let en_ligne = self.depot.lire(&ctx.compte_id).await?.and_then(|r| r.donnee);
        if en_ligne.is_some_and(|r| r.pays() != reglage.pays()) && self.documents.a_emis(&ctx.compte_id).await? {
            return Err(ErreurApplication::Validation(vec![MESSAGE_PAYS_FIGE.into()]).into());
        }
        match self.depot.remplacer_si_version(&ctx.compte_id, depuis, &reglage).await? {
            Remplacement::Remplacee(v) => Ok(v),
            Remplacement::Perimee(en_ligne) => Err(RefusEcriture::Conflit(en_ligne)),
            Remplacement::Absente => Err(ErreurApplication::Introuvable.into()),
        }
    }
}

// Tests : application/tests/reglage.rs (profil livré et fixture en essai, faux dépôt en mémoire).
