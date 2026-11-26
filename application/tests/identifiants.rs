//! Identifiants de l'entreprise et références bancaires (story 2.4), joués **sur le profil livré et
//! sur la fixture en essai, sans une ligne changée**, et sur un **profil d'essai écrit ici** (code
//! « ZZ », clés fictives) pour les branches que les profils réels ne portent pas encore sous une
//! forme structurée : identifiant obligatoire sur un document, forme donnée, références bancaires
//! réservées à un régime (écarts S4V1-E5 à E7). Aucun nom d'identifiant d'un pays n'est écrit ici
//! (FIS1). Faux dépôts en mémoire ; la preuve sur la base réelle est dans
//! `adaptateurs/tests/identifiants.rs`.
use std::collections::HashMap;
use std::sync::Mutex;

use application::ecriture::RefusEcriture;
use application::identifiants::{
    qualites_offertes, references_demandees, types_client, types_offerts, DeclarerIdentifiants, DeclarerIdentifiantsClient, LireIdentifiants, LireIdentifiantsClient,
    SaisieIdentifiants, SaisieIdentifiantsClient, MESSAGE_PAYS_D_ABORD, MESSAGE_QUALITE_INCONNUE, MESSAGE_REFERENCES_NON_DEMANDEES, MESSAGE_TYPE_INCONNU,
};
use application::identite::Contexte;
use application::reglage::profil_offert;
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use coeur::profil::CatalogueProfils;
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::ecriture::{Remplacement, Versionnee};
use domaine::clients::TypeDeClient;
use domaine::identifiants::{DepotIdentifiantsClients, DepotIdentifiantsEmetteur, IdentifiantsClient, IdentifiantsClientEnLigne, IdentifiantsEmetteur, IdentifiantsEnLigne};
use domaine::reglage::{DepotReglages, ReglageEnLigne, ReglageFiscal};
use domaine::version::Version;
use domaine::RepoError;

/// Profil d'essai : deux régimes, deux types d'identifiants (le premier obligatoire sur le devis, de
/// forme donnée ; le second sans forme), un type qui n'entre en vigueur qu'en 2099 (révision qui
/// ajoute un identifiant obligatoire), références bancaires demandées au seul premier régime.
const ESSAI: &str = r#"
[profil]
code = "ZZ"
nom = "Pays d'essai"
revision = 1

[[valeurs]]
parametre = "P3"
cle = "regime"
id = "regime_a"
valeur = { nom = "Régime A", facture_taxe = true }
origine = "choix"
decide_par = "essai"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P3"
cle = "regime"
id = "regime_b"
valeur = { nom = "Régime B", facture_taxe = false }
origine = "choix"
decide_par = "essai"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P5"
cle = "identifiant"
id = "type_a"
valeur = { nom = "Identifiant A", obligatoire_sur = ["devis", "facture"] }
origine = "choix"
decide_par = "essai"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P5"
cle = "format_identifiant"
id = "type_a"
valeur = { caracteres = "chiffres", longueur_min = 3, longueur_max = 6 }
origine = "choix"
decide_par = "essai"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P5"
cle = "identifiant"
id = "type_b"
valeur = { nom = "Identifiant B" }
origine = "choix"
decide_par = "essai"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P5"
cle = "identifiant"
id = "type_c"
valeur = { nom = "Identifiant C", obligatoire_sur = ["facture"] }
origine = "source"
source = "essai"
confiance = "etabli"
nature_source = "referentiel"
en_vigueur_du = "2099-01-01"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P6"
cle = "identifiant"
id = "type_p"
valeur = { nom = "Identifiant d'un particulier", pour = ["particulier"] }
origine = "choix"
decide_par = "essai"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P6"
cle = "identifiant"
id = "type_e"
valeur = { nom = "Identifiant d'une entreprise", pour = ["entreprise"] }
origine = "choix"
decide_par = "essai"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P6"
cle = "format_identifiant"
id = "type_e"
valeur = { caracteres = "lettres_et_chiffres", longueur_max = 8 }
origine = "choix"
decide_par = "essai"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P6"
cle = "identifiant"
id = "type_x"
valeur = { nom = "Identifiant commun" }
origine = "choix"
decide_par = "essai"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P6"
cle = "qualite"
id = "qualite_a"
valeur = { libelle = "Qualité A" }
origine = "choix"
decide_par = "essai"
etat_adr = ["essai"]

[[valeurs]]
parametre = "P5"
cle = "references_bancaires"
valeur = { regimes = ["regime_a"] }
origine = "choix"
decide_par = "essai"
etat_adr = ["essai"]
"#;

/// Le catalogue d'essai : les profils livrés, la fixture, et le profil d'essai (jamais livrés).
fn catalogue_d_essai() -> CatalogueEmbarque {
    let mut textes: Vec<(&str, &str)> = PROFILS_LIVRES.to_vec();
    textes.push(("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml")));
    textes.push(("essai/zz.toml", ESSAI));
    CatalogueEmbarque::depuis_textes(&textes).unwrap()
}

fn date() -> DateCalendaire {
    DateCalendaire::analyser("2026-11-19").unwrap()
}

/// Faux dépôt : par compte, le réglage (2.2) et les identifiants (2.4), chacun sous sa version.
#[derive(Default)]
struct Entreprises {
    reglages: Mutex<HashMap<String, ReglageEnLigne>>,
    identifiants: Mutex<HashMap<String, IdentifiantsEnLigne>>,
    /// Story 3.4 : (compte, fiche) → type de la fiche, identifiants et qualités.
    fiches: Mutex<HashMap<(String, String), (TypeDeClient, IdentifiantsClientEnLigne)>>,
}

impl Entreprises {
    fn avec(compte: &str, pays: Option<(&str, &str)>) -> Self {
        let e = Self::default();
        let donnee = pays.map(|(p, r)| ReglageFiscal::relu(p.into(), r.into(), vec![]));
        e.reglages.lock().unwrap().insert(compte.into(), Versionnee { donnee, version: Version::initiale() });
        e.identifiants.lock().unwrap().insert(compte.into(), Versionnee { donnee: IdentifiantsEmetteur::default(), version: Version::initiale() });
        e
    }
}

impl DepotReglages for Entreprises {
    async fn lire(&self, compte: &str) -> Result<Option<ReglageEnLigne>, RepoError> {
        Ok(self.reglages.lock().unwrap().get(compte).cloned())
    }
    async fn remplacer_si_version(&self, compte: &str, depuis: Version, r: &ReglageFiscal) -> Result<Remplacement<Option<ReglageFiscal>>, RepoError> {
        let mut t = self.reglages.lock().unwrap();
        let Some(v) = t.get_mut(compte) else { return Ok(Remplacement::Absente) };
        if v.version != depuis {
            return Ok(Remplacement::Perimee(v.clone()));
        }
        *v = Versionnee { donnee: Some(r.clone()), version: depuis.suivante().unwrap() };
        Ok(Remplacement::Remplacee(v.clone()))
    }
}

impl DepotIdentifiantsEmetteur for Entreprises {
    async fn lire(&self, compte: &str) -> Result<Option<IdentifiantsEnLigne>, RepoError> {
        Ok(self.identifiants.lock().unwrap().get(compte).cloned())
    }
    async fn remplacer_si_version(&self, compte: &str, depuis: Version, i: &IdentifiantsEmetteur) -> Result<Remplacement<IdentifiantsEmetteur>, RepoError> {
        let mut t = self.identifiants.lock().unwrap();
        let Some(v) = t.get_mut(compte) else { return Ok(Remplacement::Absente) };
        if v.version != depuis {
            return Ok(Remplacement::Perimee(v.clone()));
        }
        *v = Versionnee { donnee: i.clone(), version: depuis.suivante().unwrap() };
        Ok(Remplacement::Remplacee(v.clone()))
    }
}

fn ctx(c: &str) -> Contexte {
    Contexte { compte_id: c.into(), session_id: "s".into() }
}
fn bloquer<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(f)
}
fn saisie(ids: &[(&str, &str)], references: &str) -> SaisieIdentifiants {
    SaisieIdentifiants { identifiants: ids.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(), references_bancaires: references.into() }
}
fn validation(r: Result<application::identifiants::VueIdentifiants, RefusEcriture<IdentifiantsEmetteur>>) -> Vec<String> {
    match r {
        Err(RefusEcriture::Autre(ErreurApplication::Validation(v))) => v,
        autre => panic!("refus de validation attendu : {autre:?}"),
    }
}

#[test] // @happy — sur chaque profil (livré, fixture, essai) : ses types sous leurs noms, un identifiant
        // de chaque type déclaré, relu ; références bancaires quand le profil les demande au régime
fn happy_chaque_profil() {
    let cat = catalogue_d_essai();
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let regime = profil_offert(p, date()).regimes[0].id.clone();
        let types = types_offerts(p, "P5", date());
        assert!(!types.is_empty(), "{code} : aucun type d'identifiant");
        for t in &types {
            assert!(!t.nom.is_empty() && t.nom != t.id, "{code} : type {} sans nom", t.id);
        }
        let d = Entreprises::avec("a", Some((code, &regime)));
        let valeurs: Vec<(String, String)> = types.iter().map(|t| (t.id.clone(), "123456".to_string())).collect();
        let references = if references_demandees(p, &regime, date()) { "Banque d'essai, compte 42" } else { "" };
        let cas = DeclarerIdentifiants { depot: &d, reglages: &d, catalogue: &cat, date: date() };
        let v = bloquer(cas.executer(&ctx("a"), Some(1), &SaisieIdentifiants { identifiants: valeurs.clone(), references_bancaires: references.into() })).unwrap();
        assert_eq!(v.en_ligne.version.valeur(), 2);
        assert!(v.manquants.is_empty(), "{code} : tout est déclaré");
        let lu = bloquer(LireIdentifiants { depot: &d, reglages: &d, catalogue: &cat, date: date() }.executer(&ctx("a"))).unwrap();
        assert!(lu.pays_choisi);
        assert_eq!(lu.en_ligne.donnee.identifiants().len(), valeurs.len());
        assert_eq!(lu.en_ligne.donnee.references_bancaires(), references);
    }
}

#[test] // @negative — type inconnu du profil ; forme fausse quand le profil en donne une ; références
        // non demandées au régime ; pays non choisi ; sans version : rien n'est écrit
fn negative_hors_du_profil() {
    let cat = catalogue_d_essai();
    let d = Entreprises::avec("a", Some(("ZZ", "regime_b")));
    let cas = DeclarerIdentifiants { depot: &d, reglages: &d, catalogue: &cat, date: date() };
    assert_eq!(validation(bloquer(cas.executer(&ctx("a"), Some(1), &saisie(&[("type_inconnu", "1")], "")))), vec![MESSAGE_TYPE_INCONNU.to_string()]);
    for faux in ["12", "1234567", "12a456"] {
        let r = validation(bloquer(cas.executer(&ctx("a"), Some(1), &saisie(&[("type_a", faux)], ""))));
        assert!(r.len() == 1 && r[0].starts_with("« Identifiant A »"), "{faux} : {r:?}");
    }
    assert_eq!(validation(bloquer(cas.executer(&ctx("a"), Some(1), &saisie(&[], "Banque")))), vec![MESSAGE_REFERENCES_NON_DEMANDEES.to_string()]);
    assert!(!validation(bloquer(cas.executer(&ctx("a"), None, &saisie(&[], "")))).is_empty());
    let sans_pays = Entreprises::avec("b", None);
    let cas = DeclarerIdentifiants { depot: &sans_pays, reglages: &sans_pays, catalogue: &cat, date: date() };
    assert_eq!(validation(bloquer(cas.executer(&ctx("b"), Some(1), &saisie(&[("type_a", "123")], "")))), vec![MESSAGE_PAYS_D_ABORD.to_string()]);
    assert_eq!(bloquer(DepotIdentifiantsEmetteur::lire(&d, "a")).unwrap().unwrap().version, Version::initiale(), "rien n'est écrit");
}

#[test] // @edge — identifiant obligatoire laissé vide : enregistré, compté parmi ce qui manque sous le
        // nom du profil ; facultatif vide : rien ne manque ; forme avec espaces ; révision qui ajoute
        // un identifiant obligatoire ; régime sans références bancaires (aucune zone)
fn edge_manquants_et_revision() {
    let cat = catalogue_d_essai();
    let d = Entreprises::avec("a", Some(("ZZ", "regime_a")));
    let cas = DeclarerIdentifiants { depot: &d, reglages: &d, catalogue: &cat, date: date() };
    let v = bloquer(cas.executer(&ctx("a"), Some(1), &saisie(&[("type_b", "B-1")], ""))).unwrap();
    let m: Vec<(&str, &str, &str)> = v.manquants.iter().map(|m| (m.document.as_str(), m.type_.as_str(), m.nom.as_str())).collect();
    assert_eq!(m, [("devis", "type_a", "Identifiant A"), ("facture", "type_a", "Identifiant A")]);
    assert!(v.references_demandees);
    let v = bloquer(cas.executer(&ctx("a"), Some(2), &saisie(&[("type_a", " 123 456 ")], ""))).unwrap();
    assert!(v.manquants.is_empty(), "facultatif vide : rien ne manque");
    // La révision : en 2099, le type C entre en vigueur, obligatoire sur la facture.
    let plus_tard = LireIdentifiants { depot: &d, reglages: &d, catalogue: &cat, date: DateCalendaire::analyser("2099-06-01").unwrap() };
    let v = bloquer(plus_tard.executer(&ctx("a"))).unwrap();
    assert_eq!(v.manquants.iter().map(|m| m.type_.as_str()).collect::<Vec<_>>(), ["type_c"]);
    // Régime B : le profil ne lui demande pas de références bancaires.
    assert!(!references_demandees(cat.profil("ZZ").unwrap(), "regime_b", date()));
    // Aucun profil sans `references_bancaires` ne les demande (la fixture n'en porte pas).
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        if p.ids("P5", "references_bancaires").is_empty() && p.emplacement("P5", "references_bancaires", None).is_empty() {
            assert!(!references_demandees(p, "regime_a", date()), "{code}");
        }
    }
    // Aucune entreprise : introuvable.
    let vide = Entreprises::default();
    let lire = LireIdentifiants { depot: &vide, reglages: &vide, catalogue: &cat, date: date() };
    assert_eq!(bloquer(lire.executer(&ctx("x"))).unwrap_err(), ErreurApplication::Introuvable);
}

#[test] // @edge — S4V1-E7 : sur les profils livrés qui demandent des références bancaires, la zone ne
        // paraît qu'aux régimes qui facturent la taxe (P5 `regimes`, révision du profil) ; lu du profil
fn edge_references_bancaires_par_regime_sur_les_profils_livres() {
    let cat = CatalogueEmbarque::depuis_textes(PROFILS_LIVRES).unwrap();
    let mut sans_taxe = 0;
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        if p.ids("P5", "references_bancaires").is_empty() && p.emplacement("P5", "references_bancaires", None).is_empty() {
            continue;
        }
        for r in p.ids("P3", "regime") {
            let facture_taxe = match p.resoudre("P3", "regime", Some(r), date()) {
                coeur::profil::Resolution::Renseignee(v) => v.contenu().champ("facture_taxe").and_then(coeur::profil::Brut::booleen),
                coeur::profil::Resolution::NonRenseignee(_) => None,
            };
            if facture_taxe == Some(false) {
                sans_taxe += 1;
            }
            assert_eq!(references_demandees(p, r, date()), facture_taxe == Some(true), "profil {code}, régime {r}");
        }
    }
    assert!(sans_taxe >= 1, "au moins un régime sans taxe éprouvé sur le catalogue livré");
}

#[test] // @security — les identifiants lus sont ceux du compte, jamais d'un autre ; un texte piégé reste
        // un texte ; un conflit rend la version en ligne du seul compte
fn security_compte() {
    let cat = catalogue_d_essai();
    let d = Entreprises::avec("a", Some(("ZZ", "regime_a")));
    d.reglages.lock().unwrap().insert("b".into(), Versionnee { donnee: Some(ReglageFiscal::relu("ZZ".into(), "regime_a".into(), vec![])), version: Version::initiale() });
    d.identifiants.lock().unwrap().insert("b".into(), Versionnee { donnee: IdentifiantsEmetteur::default(), version: Version::initiale() });
    let cas = DeclarerIdentifiants { depot: &d, reglages: &d, catalogue: &cat, date: date() };
    bloquer(cas.executer(&ctx("b"), Some(1), &saisie(&[("type_b", "<img src=x onerror=1>")], ""))).unwrap();
    let a = bloquer(LireIdentifiants { depot: &d, reglages: &d, catalogue: &cat, date: date() }.executer(&ctx("a"))).unwrap();
    assert!(a.en_ligne.donnee.identifiants().is_empty());
    match bloquer(cas.executer(&ctx("a"), Some(2), &saisie(&[], ""))) {
        Err(RefusEcriture::Conflit(v)) => assert!(v.donnee.identifiants().is_empty() && v.version == Version::initiale()),
        autre => panic!("conflit attendu : {autre:?}"),
    }
    let b = bloquer(LireIdentifiants { depot: &d, reglages: &d, catalogue: &cat, date: date() }.executer(&ctx("b"))).unwrap();
    assert_eq!(b.en_ligne.donnee.identifiants()[0].valeur(), "<img src=x onerror=1>");
}

impl Entreprises {
    fn fiche(self, compte: &str, fiche: &str, t: TypeDeClient) -> Self {
        self.fiches.lock().unwrap().insert((compte.into(), fiche.into()), (t, Versionnee { donnee: IdentifiantsClient::default(), version: Version::initiale() }));
        self
    }
}

impl DepotIdentifiantsClients for Entreprises {
    async fn lire(&self, compte: &str, client: &str) -> Result<Option<(TypeDeClient, IdentifiantsClientEnLigne)>, RepoError> {
        Ok(self.fiches.lock().unwrap().get(&(compte.to_string(), client.to_string())).cloned())
    }
    async fn remplacer_si_version(&self, compte: &str, client: &str, depuis: Version, i: &IdentifiantsClient) -> Result<Remplacement<IdentifiantsClient>, RepoError> {
        let mut t = self.fiches.lock().unwrap();
        let Some((_, v)) = t.get_mut(&(compte.to_string(), client.to_string())) else { return Ok(Remplacement::Absente) };
        if v.version != depuis {
            return Ok(Remplacement::Perimee(v.clone()));
        }
        *v = Versionnee { donnee: i.clone(), version: depuis.suivante().unwrap() };
        Ok(Remplacement::Remplacee(v.clone()))
    }
}

fn saisie_client(ids: &[(&str, &str)], qualites: &[&str]) -> SaisieIdentifiantsClient {
    SaisieIdentifiantsClient { identifiants: ids.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(), qualites: qualites.iter().map(|q| q.to_string()).collect() }
}

#[test] // 3.4 @happy — sur chaque profil : les types d'un client sous leurs noms, un identifiant de chaque
        // type et toutes les qualités déclarés, relus
fn client_happy_chaque_profil() {
    let cat = catalogue_d_essai();
    for code in cat.codes() {
        let p = cat.profil(code).unwrap();
        let regime = profil_offert(p, date()).regimes[0].id.clone();
        let types = types_client(p, TypeDeClient::Entreprise, date());
        assert!(!types.is_empty(), "{code} : aucun type d'identifiant pour un client");
        let d = Entreprises::avec("a", Some((code, &regime))).fiche("a", "f", TypeDeClient::Entreprise);
        let ids: Vec<(String, String)> = types.iter().map(|t| (t.id.clone(), "AB12".to_string())).collect();
        let qualites: Vec<String> = qualites_offertes(p, date()).into_iter().map(|q| q.id).collect();
        let cas = DeclarerIdentifiantsClient { depot: &d, reglages: &d, catalogue: &cat, date: date() };
        let v = bloquer(cas.executer(&ctx("a"), "f", Some(1), &SaisieIdentifiantsClient { identifiants: ids.clone(), qualites: qualites.clone() })).unwrap();
        assert_eq!(v.en_ligne.version.valeur(), 2);
        let lu = bloquer(LireIdentifiantsClient { depot: &d, reglages: &d, catalogue: &cat, date: date() }.executer(&ctx("a"), "f")).unwrap();
        assert_eq!((lu.en_ligne.donnee.identifiants().len(), lu.en_ligne.donnee.qualites()), (ids.len(), qualites.as_slice()));
    }
}

#[test] // 3.4 @negative — type ou qualité hors du profil ; forme fausse ; type réservé à l'autre sorte de client
fn client_negative_hors_du_profil() {
    let cat = catalogue_d_essai();
    let d = Entreprises::avec("a", Some(("ZZ", "regime_a"))).fiche("a", "f", TypeDeClient::Entreprise);
    let cas = DeclarerIdentifiantsClient { depot: &d, reglages: &d, catalogue: &cat, date: date() };
    let refus = |s: SaisieIdentifiantsClient| match bloquer(cas.executer(&ctx("a"), "f", Some(1), &s)) {
        Err(RefusEcriture::Autre(ErreurApplication::Validation(v))) => v,
        autre => panic!("refus attendu : {autre:?}"),
    };
    assert_eq!(refus(saisie_client(&[("type_inconnu", "1")], &[])), vec![MESSAGE_TYPE_INCONNU.to_string()]);
    assert_eq!(refus(saisie_client(&[("type_p", "1")], &[])), vec![MESSAGE_TYPE_INCONNU.to_string()], "type d'un particulier sur une entreprise");
    assert_eq!(refus(saisie_client(&[], &["qualite_inconnue"])), vec![MESSAGE_QUALITE_INCONNUE.to_string()]);
    let f = refus(saisie_client(&[("type_e", "AB-12")], &[]));
    assert!(f.len() == 1 && f[0].starts_with("« Identifiant d'une entreprise »"), "{f:?}");
}

#[test] // 3.4 @edge — particulier sans identifiant ; qualité retirée puis déclarée de nouveau ; particulier et
        // entreprise distingués quand le profil le fait, pas quand il ne le fait pas ; pays non choisi
fn client_edge() {
    let cat = catalogue_d_essai();
    let p = cat.profil("ZZ").unwrap();
    let noms = |t: TypeDeClient| types_client(p, t, date()).into_iter().map(|x| x.id).collect::<Vec<_>>();
    assert_eq!(noms(TypeDeClient::Particulier), ["type_p", "type_x"]);
    assert_eq!(noms(TypeDeClient::Entreprise), ["type_e", "type_x"]);
    for code in cat.codes().into_iter().filter(|c| *c != "ZZ") {
        let q = cat.profil(code).unwrap();
        assert_eq!(types_client(q, TypeDeClient::Particulier, date()), types_client(q, TypeDeClient::Entreprise, date()), "{code} : aucune distinction structurée");
    }
    let d = Entreprises::avec("a", Some(("ZZ", "regime_a"))).fiche("a", "f", TypeDeClient::Particulier);
    let cas = DeclarerIdentifiantsClient { depot: &d, reglages: &d, catalogue: &cat, date: date() };
    assert!(bloquer(cas.executer(&ctx("a"), "f", Some(1), &saisie_client(&[], &["qualite_a"]))).unwrap().en_ligne.donnee.identifiants().is_empty());
    assert!(bloquer(cas.executer(&ctx("a"), "f", Some(2), &saisie_client(&[], &[]))).unwrap().en_ligne.donnee.qualites().is_empty());
    assert_eq!(bloquer(cas.executer(&ctx("a"), "f", Some(3), &saisie_client(&[], &["qualite_a"]))).unwrap().en_ligne.donnee.qualites(), ["qualite_a".to_string()]);
    let sans = Entreprises::avec("b", None).fiche("b", "g", TypeDeClient::Entreprise);
    let cas = DeclarerIdentifiantsClient { depot: &sans, reglages: &sans, catalogue: &cat, date: date() };
    match bloquer(cas.executer(&ctx("b"), "g", Some(1), &saisie_client(&[], &["qualite_a"]))) {
        Err(RefusEcriture::Autre(ErreurApplication::Validation(v))) => assert_eq!(v, vec![MESSAGE_PAYS_D_ABORD.to_string()]),
        autre => panic!("{autre:?}"),
    }
}

#[test] // 3.4 @security — la fiche d'un autre compte répond comme une fiche absente, avant toute validation
fn client_security_autre_compte() {
    let cat = catalogue_d_essai();
    let d = Entreprises::avec("a", Some(("ZZ", "regime_a"))).fiche("b", "f", TypeDeClient::Entreprise);
    let cas = DeclarerIdentifiantsClient { depot: &d, reglages: &d, catalogue: &cat, date: date() };
    assert_eq!(bloquer(cas.executer(&ctx("a"), "f", None, &saisie_client(&[("x y", "1")], &[]))).unwrap_err(), RefusEcriture::Autre(ErreurApplication::Introuvable));
    assert_eq!(bloquer(LireIdentifiantsClient { depot: &d, reglages: &d, catalogue: &cat, date: date() }.executer(&ctx("a"), "f")).unwrap_err(), ErreurApplication::Introuvable);
    assert_eq!(bloquer(cas.executer(&ctx("a"), "absente", Some(1), &saisie_client(&[], &[]))).unwrap_err(), RefusEcriture::Autre(ErreurApplication::Introuvable));
}
