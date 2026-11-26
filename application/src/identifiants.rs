//! Cas d'usage des identifiants de l'entreprise et de ses références bancaires (story 2.4, FR-011 ;
//! ADR-016, P5), et lecture des types d'identifiants d'un profil, commune à l'émetteur (P5) et au
//! client (P6, story 3.4).
//!
//! **Tout vient du profil, lu à la date donnée ; rien n'est déduit d'un texte libre du profil.**
//! Ce que le profil ne donne pas sous une forme structurée n'est ni proposé ni contrôlé :
//! - un type d'identifiant est une valeur renseignée de `P5 identifiant` (`P6` pour un client), sous
//!   son nom (`nom`) ;
//! - il est **obligatoire sur un type de document** quand sa valeur porte la liste `obligatoire_sur`
//!   (clés génériques des documents) ; sinon facultatif partout ;
//! - sa **forme** est contrôlée quand `format_identifiant` du même type est renseigné et porte au
//!   moins un des champs `caracteres` (`chiffres`, `lettres_et_chiffres`), `longueur_min`,
//!   `longueur_max` ; sinon aucun contrôle de forme ;
//! - les **références bancaires** sont demandées quand `P5 references_bancaires` est renseignée et,
//!   si elle porte la liste `regimes`, que le régime du compte y figure.
//!
//! Écarts S4V1-E5 à E7 : aucun profil livré ne porte encore `obligatoire_sur` ni de forme ; le
//! profil livré porte `regimes` sur les références bancaires depuis sa révision 3 (E89).
use coeur::commun::DateCalendaire;
use coeur::profil::{Brut, CatalogueProfils, Profil, Resolution};
use domaine::ecriture::Remplacement;
use domaine::clients::TypeDeClient;
use domaine::identifiants::{DepotIdentifiantsClients, DepotIdentifiantsEmetteur, IdentifiantLegal, IdentifiantsClient, IdentifiantsClientEnLigne, IdentifiantsEmetteur, IdentifiantsEnLigne};
use domaine::reglage::DepotReglages;
use domaine::version::Version;

use crate::ecriture::{RefusEcriture, MESSAGE_SANS_VERSION, MESSAGE_VERSION};
use crate::identite::Contexte;
use crate::ErreurApplication;

pub const MESSAGE_PAYS_D_ABORD: &str = "Choisissez d'abord votre pays et votre régime : les identifiants viennent de la règle de votre pays.";
pub const MESSAGE_TYPE_INCONNU: &str = "Ce type d'identifiant n'est pas prévu par la règle de votre pays.";
pub const MESSAGE_FORME: &str = "n'a pas la forme que demande la règle de votre pays.";
pub const MESSAGE_REFERENCES_NON_DEMANDEES: &str = "La règle de votre pays ne demande pas de références bancaires pour votre régime.";

/// Ce que le profil dit de la forme d'un identifiant ; un champ absent n'est pas contrôlé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forme {
    /// `chiffres` ou `lettres_et_chiffres` ; `None` : aucun contrôle des caractères.
    pub caracteres: Option<String>,
    pub longueur_min: Option<usize>,
    pub longueur_max: Option<usize>,
}

impl Forme {
    /// La valeur respecte-t-elle la forme ? Les espaces sont ignorés (un numéro s'écrit par groupes).
    pub fn respectee(&self, valeur: &str) -> bool {
        let utiles: Vec<char> = valeur.chars().filter(|c| !c.is_whitespace()).collect();
        let caracteres_ok = match self.caracteres.as_deref() {
            Some("chiffres") => utiles.iter().all(|c| c.is_ascii_digit()),
            Some("lettres_et_chiffres") => utiles.iter().all(|c| c.is_ascii_alphanumeric()),
            _ => true,
        };
        caracteres_ok && self.longueur_min.is_none_or(|m| utiles.len() >= m) && self.longueur_max.is_none_or(|m| utiles.len() <= m)
    }
}

/// Un type d'identifiant offert par le profil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeOffert {
    pub id: String,
    pub nom: String,
    /// Types de documents (clés génériques) sur lesquels il est obligatoire ; vide : facultatif.
    pub obligatoire_sur: Vec<String>,
    pub forme: Option<Forme>,
}

fn renseignee<'a>(p: &'a Profil, parametre: &str, cle: &str, id: Option<&str>, date: DateCalendaire) -> Option<&'a coeur::profil::Valeur> {
    match p.resoudre(parametre, cle, id, date) {
        Resolution::Renseignee(v) => Some(v),
        Resolution::NonRenseignee(_) => None,
    }
}

fn textes(b: Option<&Brut>) -> Vec<String> {
    b.and_then(Brut::liste).unwrap_or(&[]).iter().filter_map(|x| x.texte().map(str::to_string)).collect()
}

fn entier(b: Option<&Brut>) -> Option<usize> {
    b.and_then(Brut::entier).and_then(|n| usize::try_from(n).ok())
}

/// La forme d'un type, si le profil la donne sous une forme structurée.
fn forme(p: &Profil, parametre: &str, id: &str, date: DateCalendaire) -> Option<Forme> {
    let v = renseignee(p, parametre, "format_identifiant", Some(id), date)?;
    let c = v.contenu();
    let f = Forme {
        caracteres: c.champ("caracteres").and_then(Brut::texte).map(str::to_string),
        longueur_min: entier(c.champ("longueur_min")),
        longueur_max: entier(c.champ("longueur_max")),
    };
    (f.caracteres.is_some() || f.longueur_min.is_some() || f.longueur_max.is_some()).then_some(f)
}

/// Les types d'identifiants renseignés d'un paramètre (`P5` émetteur, `P6` client), à la date.
pub fn types_offerts(p: &Profil, parametre: &str, date: DateCalendaire) -> Vec<TypeOffert> {
    p.ids(parametre, "identifiant")
        .into_iter()
        .filter_map(|id| {
            let v = renseignee(p, parametre, "identifiant", Some(id), date)?;
            Some(TypeOffert {
                id: id.to_string(),
                nom: v.contenu().champ("nom").and_then(Brut::texte).unwrap_or(id).to_string(),
                obligatoire_sur: textes(v.contenu().champ("obligatoire_sur")),
                forme: forme(p, parametre, id, date),
            })
        })
        .collect()
}

/// Les types d'un profil du catalogue, par son code ; aucun si le code n'est pas au catalogue.
pub fn types_du_profil(catalogue: &impl CatalogueProfils, code: &str, parametre: &str, date: DateCalendaire) -> Vec<TypeOffert> {
    catalogue.profil(code).map(|p| types_offerts(p, parametre, date)).unwrap_or_default()
}

/// Le profil demande-t-il des références bancaires à ce régime ?
pub fn references_demandees(p: &Profil, regime: &str, date: DateCalendaire) -> bool {
    match renseignee(p, "P5", "references_bancaires", None, date) {
        None => false,
        Some(v) => match v.contenu().champ("regimes") {
            None => true,
            Some(r) => textes(Some(r)).iter().any(|x| x == regime),
        },
    }
}

/// Ce qui manque pour émettre un type de document : un identifiant obligatoire laissé vide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manquant {
    pub document: String,
    pub type_: String,
    pub nom: String,
}

pub fn manquants(types: &[TypeOffert], identifiants: &[IdentifiantLegal]) -> Vec<Manquant> {
    let mut m = Vec::new();
    for t in types {
        if identifiants.iter().any(|i| i.type_() == t.id) {
            continue;
        }
        for d in &t.obligatoire_sur {
            m.push(Manquant { document: d.clone(), type_: t.id.clone(), nom: t.nom.clone() });
        }
    }
    m
}

/// Contrôle une liste d'identifiants contre les types offerts : type connu, forme respectée.
pub fn controler(types: &[TypeOffert], identifiants: &[IdentifiantLegal], regles: &mut Vec<String>) {
    for i in identifiants {
        match types.iter().find(|t| t.id == i.type_()) {
            None => {
                if !regles.iter().any(|r| r == MESSAGE_TYPE_INCONNU) {
                    regles.push(MESSAGE_TYPE_INCONNU.into());
                }
            }
            Some(t) => {
                if t.forme.as_ref().is_some_and(|f| !f.respectee(i.valeur())) {
                    regles.push(format!("« {} » {MESSAGE_FORME}", t.nom));
                }
            }
        }
    }
}

/// Ce que l'écran reçoit : les identifiants en ligne et ce que le profil du compte en dit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VueIdentifiants {
    pub en_ligne: IdentifiantsEnLigne,
    pub pays_choisi: bool,
    pub types: Vec<TypeOffert>,
    pub references_demandees: bool,
    pub manquants: Vec<Manquant>,
}

/// Ce que le profil du compte offre : (types, références demandées) ; `None` sans pays choisi.
async fn offre<R: DepotReglages, C: CatalogueProfils>(reglages: &R, catalogue: &C, compte: &str, date: DateCalendaire) -> Result<Option<(Vec<TypeOffert>, bool)>, ErreurApplication> {
    let Some(r) = reglages.lire(compte).await? else { return Err(ErreurApplication::Introuvable) };
    let Some(reglage) = r.donnee else { return Ok(None) };
    let Some(p) = catalogue.profil(reglage.pays()) else { return Ok(None) };
    Ok(Some((types_offerts(p, "P5", date), references_demandees(p, reglage.regime(), date))))
}

fn vue(en_ligne: IdentifiantsEnLigne, offre: Option<(Vec<TypeOffert>, bool)>) -> VueIdentifiants {
    let (types, references_demandees) = offre.clone().unwrap_or_default();
    let manquants = manquants(&types, en_ligne.donnee.identifiants());
    VueIdentifiants { en_ligne, pays_choisi: offre.is_some(), types, references_demandees, manquants }
}

/// Lire ses identifiants ; aucune entreprise décrite : introuvable.
pub struct LireIdentifiants<'a, D: DepotIdentifiantsEmetteur, R: DepotReglages, C: CatalogueProfils> {
    pub depot: &'a D,
    pub reglages: &'a R,
    pub catalogue: &'a C,
    pub date: DateCalendaire,
}

impl<D: DepotIdentifiantsEmetteur, R: DepotReglages, C: CatalogueProfils> LireIdentifiants<'_, D, R, C> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<VueIdentifiants, ErreurApplication> {
        let en_ligne = self.depot.lire(&ctx.compte_id).await?.ok_or(ErreurApplication::Introuvable)?;
        let offre = offre(self.reglages, self.catalogue, &ctx.compte_id, self.date).await?;
        Ok(vue(en_ligne, offre))
    }
}

/// Ce que l'écran envoie : (type, valeur) dans l'ordre, et les références bancaires.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaisieIdentifiants {
    pub identifiants: Vec<(String, String)>,
    pub references_bancaires: String,
}

/// Déclarer ses identifiants et ses références bancaires, depuis leur version.
pub struct DeclarerIdentifiants<'a, D: DepotIdentifiantsEmetteur, R: DepotReglages, C: CatalogueProfils> {
    pub depot: &'a D,
    pub reglages: &'a R,
    pub catalogue: &'a C,
    pub date: DateCalendaire,
}

impl<D: DepotIdentifiantsEmetteur, R: DepotReglages, C: CatalogueProfils> DeclarerIdentifiants<'_, D, R, C> {
    pub async fn executer(&self, ctx: &Contexte, depuis: Option<u64>, s: &SaisieIdentifiants) -> Result<VueIdentifiants, RefusEcriture<IdentifiantsEmetteur>> {
        let mut regles = Vec::new();
        let depuis = match depuis {
            None => {
                regles.push(MESSAGE_SANS_VERSION.to_string());
                None
            }
            Some(v) => Version::depuis(v).map_err(|_| regles.push(MESSAGE_VERSION.into())).ok(),
        };
        let saisie = IdentifiantsEmetteur::new(&s.identifiants, &s.references_bancaires).map_err(|r| regles.extend(r)).ok();
        let offre = offre(self.reglages, self.catalogue, &ctx.compte_id, self.date).await.map_err(RefusEcriture::Autre)?;
        if let Some(i) = &saisie {
            match &offre {
                None if !i.identifiants().is_empty() || !i.references_bancaires().is_empty() => regles.push(MESSAGE_PAYS_D_ABORD.into()),
                None => {}
                Some((types, demandees)) => {
                    controler(types, i.identifiants(), &mut regles);
                    if !demandees && !i.references_bancaires().is_empty() {
                        regles.push(MESSAGE_REFERENCES_NON_DEMANDEES.into());
                    }
                }
            }
        }
        let (Some(depuis), Some(saisie), true) = (depuis, saisie, regles.is_empty()) else {
            return Err(ErreurApplication::Validation(regles).into());
        };
        match self.depot.remplacer_si_version(&ctx.compte_id, depuis, &saisie).await? {
            Remplacement::Remplacee(v) => Ok(vue(v, offre)),
            Remplacement::Perimee(en_ligne) => Err(RefusEcriture::Conflit(en_ligne)),
            Remplacement::Absente => Err(ErreurApplication::Introuvable.into()),
        }
    }
}

// --- Story 3.4 : identifiants et qualités d'un client (P6) -----------------------------------------
//
// Un type d'identifiant d'un client est une valeur renseignée de `P6 identifiant` ; quand elle porte la
// liste structurée `pour` (`particulier`, `entreprise`), il n'est proposé qu'à ce type de client, sinon
// aux deux (aucun profil livré ne la porte encore : écart S4V1-E10). Une qualité est une valeur
// renseignée de `P6 qualite` sous son libellé ; le service ne la déduit jamais.

pub const MESSAGE_QUALITE_INCONNUE: &str = "Cette qualité n'est pas prévue par la règle de votre pays.";

/// Une qualité offerte par le profil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualiteOfferte {
    pub id: String,
    pub libelle: String,
}

/// Les types d'identifiants offerts pour un type de client.
pub fn types_client(p: &Profil, type_client: TypeDeClient, date: DateCalendaire) -> Vec<TypeOffert> {
    types_offerts(p, "P6", date)
        .into_iter()
        .filter(|t| match renseignee(p, "P6", "identifiant", Some(&t.id), date).and_then(|v| v.contenu().champ("pour")) {
            None => true,
            Some(pour) => textes(Some(pour)).iter().any(|x| x == type_client.as_str()),
        })
        .collect()
}

/// Les qualités qu'un client peut avoir, selon le profil.
pub fn qualites_offertes(p: &Profil, date: DateCalendaire) -> Vec<QualiteOfferte> {
    p.ids("P6", "qualite")
        .into_iter()
        .filter_map(|id| {
            let v = renseignee(p, "P6", "qualite", Some(id), date)?;
            Some(QualiteOfferte { id: id.into(), libelle: v.contenu().champ("libelle").and_then(Brut::texte).unwrap_or(id).to_string() })
        })
        .collect()
}

/// Ce que l'écran reçoit pour une fiche : ses identifiants et qualités, et ce que le profil en dit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VueIdentifiantsClient {
    pub type_client: TypeDeClient,
    pub en_ligne: IdentifiantsClientEnLigne,
    pub pays_choisi: bool,
    pub types: Vec<TypeOffert>,
    pub qualites: Vec<QualiteOfferte>,
}

/// Le profil du compte (types pour ce client, qualités) ; `None` sans pays choisi ou sans entreprise.
async fn offre_client<R: DepotReglages, C: CatalogueProfils>(reglages: &R, catalogue: &C, compte: &str, type_client: TypeDeClient, date: DateCalendaire) -> Result<Option<(Vec<TypeOffert>, Vec<QualiteOfferte>)>, ErreurApplication> {
    let Some(Some(reglage)) = reglages.lire(compte).await?.map(|r| r.donnee) else { return Ok(None) };
    let Some(p) = catalogue.profil(reglage.pays()) else { return Ok(None) };
    Ok(Some((types_client(p, type_client, date), qualites_offertes(p, date))))
}

fn vue_client(type_client: TypeDeClient, en_ligne: IdentifiantsClientEnLigne, offre: Option<(Vec<TypeOffert>, Vec<QualiteOfferte>)>) -> VueIdentifiantsClient {
    let pays_choisi = offre.is_some();
    let (types, qualites) = offre.unwrap_or_default();
    VueIdentifiantsClient { type_client, en_ligne, pays_choisi, types, qualites }
}

/// Lire les identifiants et qualités d'une fiche ; une fiche absente ou d'un autre compte : introuvable.
pub struct LireIdentifiantsClient<'a, D: DepotIdentifiantsClients, R: DepotReglages, C: CatalogueProfils> {
    pub depot: &'a D,
    pub reglages: &'a R,
    pub catalogue: &'a C,
    pub date: DateCalendaire,
}

impl<D: DepotIdentifiantsClients, R: DepotReglages, C: CatalogueProfils> LireIdentifiantsClient<'_, D, R, C> {
    pub async fn executer(&self, ctx: &Contexte, client: &str) -> Result<VueIdentifiantsClient, ErreurApplication> {
        let (type_client, en_ligne) = self.depot.lire(&ctx.compte_id, client).await?.ok_or(ErreurApplication::Introuvable)?;
        let offre = offre_client(self.reglages, self.catalogue, &ctx.compte_id, type_client, self.date).await?;
        Ok(vue_client(type_client, en_ligne, offre))
    }
}

/// Ce que l'écran envoie pour une fiche.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SaisieIdentifiantsClient {
    pub identifiants: Vec<(String, String)>,
    pub qualites: Vec<String>,
}

/// Renseigner les identifiants et qualités d'une fiche, depuis leur version. La fiche est cherchée
/// **avant** toute validation : celle d'un autre compte répond comme une fiche absente (1.4).
pub struct DeclarerIdentifiantsClient<'a, D: DepotIdentifiantsClients, R: DepotReglages, C: CatalogueProfils> {
    pub depot: &'a D,
    pub reglages: &'a R,
    pub catalogue: &'a C,
    pub date: DateCalendaire,
}

impl<D: DepotIdentifiantsClients, R: DepotReglages, C: CatalogueProfils> DeclarerIdentifiantsClient<'_, D, R, C> {
    pub async fn executer(&self, ctx: &Contexte, client: &str, depuis: Option<u64>, s: &SaisieIdentifiantsClient) -> Result<VueIdentifiantsClient, RefusEcriture<IdentifiantsClient>> {
        let (type_client, _) = self.depot.lire(&ctx.compte_id, client).await?.ok_or(ErreurApplication::Introuvable)?;
        let mut regles = Vec::new();
        let depuis = match depuis {
            None => {
                regles.push(MESSAGE_SANS_VERSION.to_string());
                None
            }
            Some(v) => Version::depuis(v).map_err(|_| regles.push(MESSAGE_VERSION.into())).ok(),
        };
        let saisie = IdentifiantsClient::new(&s.identifiants, &s.qualites).map_err(|r| regles.extend(r)).ok();
        let offre = offre_client(self.reglages, self.catalogue, &ctx.compte_id, type_client, self.date).await.map_err(RefusEcriture::Autre)?;
        if let Some(i) = &saisie {
            match &offre {
                None if !i.identifiants().is_empty() || !i.qualites().is_empty() => regles.push(MESSAGE_PAYS_D_ABORD.into()),
                None => {}
                Some((types, qualites)) => {
                    controler(types, i.identifiants(), &mut regles);
                    if i.qualites().iter().any(|q| !qualites.iter().any(|x| &x.id == q)) {
                        regles.push(MESSAGE_QUALITE_INCONNUE.into());
                    }
                }
            }
        }
        let (Some(depuis), Some(saisie), true) = (depuis, saisie, regles.is_empty()) else {
            return Err(ErreurApplication::Validation(regles).into());
        };
        match self.depot.remplacer_si_version(&ctx.compte_id, client, depuis, &saisie).await? {
            Remplacement::Remplacee(v) => Ok(vue_client(type_client, v, offre)),
            Remplacement::Perimee(en_ligne) => Err(RefusEcriture::Conflit(en_ligne)),
            Remplacement::Absente => Err(ErreurApplication::Introuvable.into()),
        }
    }
}

// Tests : application/tests/identifiants.rs (profil livré, fixture et profil d'essai écrit dans le
// test ; faux dépôts en mémoire).
