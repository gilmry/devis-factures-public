//! Story 1.5 — récupérer une copie structurée de ses données, côté application : tout le compte lu
//! d'une seule lecture, chaque montant complété des décimales de sa monnaie (profil du document, ou
//! du compte), un fichier présentable par document émis (même rendu que 5.1), ou son absence et son
//! motif ; jamais rien d'un autre compte. Quatre classes de tests sur le profil livré et la fixture ;
//! aucune monnaie ni aucun pays écrits ici (tout est lu du catalogue). La preuve sur la base réelle :
//! `adaptateurs/tests/copie.rs` ; l'archive et son manifeste : `adaptateurs::archive`.
use std::sync::Mutex;

use application::copie::CopierDonnees;
use application::identite::Contexte;
use application::ErreurApplication;
use coeur::commun::DateCalendaire;
use coeur::emission::DateEmission;
use coeur::profil::{CatalogueProfils, Profil};
use coeur_adaptateurs::catalogue::{CatalogueEmbarque, PROFILS_LIVRES};
use domaine::copie::*;
use domaine::emission::HorlogeCalendaire;
use domaine::rendu::{DocumentARemettre, ErreurRendu, RenduDocument};
use domaine::{Clock, RepoError};

const FIXTURE: (&str, &str) = ("profils/fixtures/fr.toml", include_str!("../../profils/fixtures/fr.toml"));

fn catalogue() -> CatalogueEmbarque {
    let mut t = PROFILS_LIVRES.to_vec();
    t.push(FIXTURE);
    CatalogueEmbarque::depuis_textes(&t).unwrap()
}

const JOUR: &str = "2026-11-21";

fn jour() -> DateCalendaire {
    DateCalendaire::analyser(JOUR).unwrap()
}

struct Horloge;
impl HorlogeCalendaire for Horloge {
    fn date_d_emission(&self, p: &Profil) -> Result<DateEmission, String> {
        Ok(DateEmission { date: jour(), fuseau: p.fuseau(jour()).ok_or("P14")?.into(), base_des_fuseaux: "base d'essai".into() })
    }
}

/// L'instant de production, tard le soir en temps universel : un compte sans pays prend ce jour-là.
struct Instant;
impl Clock for Instant {
    fn now(&self) -> String {
        "2026-11-20T23:30:00Z".into()
    }
}

/// Un rendu d'essai : un PDF minimal par document, la référence dedans ; « LOURD » dans
/// l'instantané : un fichier énorme ; « PANNE » : un échec du moteur.
struct Rendu {
    appels: Mutex<u32>,
}
impl RenduDocument for Rendu {
    async fn rendre(&self, d: &DocumentARemettre) -> Result<Vec<u8>, ErreurRendu> {
        *self.appels.lock().unwrap() += 1;
        if d.instantane.contains("PANNE") {
            return Err(ErreurRendu("moteur".into()));
        }
        let taille = if d.instantane.contains("LOURD") { 10_000 } else { 0 };
        Ok(format!("%PDF-1.7 {} {}", d.reference.clone().unwrap_or_default(), "x".repeat(taille)).into_bytes())
    }
}
fn rendu() -> Rendu {
    Rendu { appels: Mutex::new(0) }
}

/// Les données d'un compte, en mémoire ; un autre compte n'en lit rien (même réponse qu'un compte vide).
struct Memoire {
    compte: String,
    donnees: DonneesDuCompte<SommeLue>,
    lectures: Mutex<u32>,
}
impl DonneesCopie for Memoire {
    async fn lire(&self, compte: &str) -> Result<DonneesDuCompte<SommeLue>, RepoError> {
        *self.lectures.lock().unwrap() += 1;
        Ok(if compte == self.compte { self.donnees.clone() } else { DonneesDuCompte::default() })
    }
}

fn ctx(compte: &str) -> Contexte {
    Contexte { compte_id: compte.into(), session_id: "s".into() }
}

fn code_livre() -> String {
    PROFILS_LIVRES.iter().map(|(_, t)| Profil::depuis_texte(t).unwrap().code().to_string()).next().unwrap()
}
fn code_fixture() -> String {
    Profil::depuis_texte(FIXTURE.1).unwrap().code().to_string()
}
fn monnaie_de(code: &str) -> (String, u8) {
    let c = catalogue();
    let m = c.profil(code).unwrap().monnaie(jour()).unwrap();
    (m.code().to_string(), m.decimales())
}

fn somme(u: i64, monnaie: &str) -> SommeLue {
    SommeLue { unites_mineures: u, monnaie: monnaie.into() }
}

fn document(id: &str, profil: &str, etat: &str, reference: Option<&str>, instantane: &str) -> DocumentCopie<SommeLue> {
    DocumentCopie {
        id: id.into(),
        type_document: "facture".into(),
        etat_emission: etat.into(),
        etat_suivi: Some("emise".into()),
        origine_id: Some(format!("b-{id}")),
        reference: reference.map(Into::into),
        emis_le: JOUR.into(),
        document_origine: None,
        client: Some("c1".into()),
        fuseau: "f".into(),
        base_des_fuseaux: "b".into(),
        profil_code: profil.into(),
        profil_revision: 1,
        profil_empreinte: "0".repeat(64),
        coeur_version: "0.5.0".into(),
        coeur_empreinte: "1".repeat(64),
        conservation_mois: None,
        instantane: instantane.into(),
        empreinte_contenu: "2".repeat(64),
        paiements: Vec::new(),
        remises: Vec::new(),
        reponse: None,
        logo: None,
    }
}

/// Un compte fourni, au profil `profil` : entreprise, un identifiant, deux clients (l'un archivé),
/// une prestation à prix, un brouillon à rattacher, une facture émise payée en partie.
fn fourni(profil: &str) -> DonneesDuCompte<SommeLue> {
    let (m, _) = monnaie_de(profil);
    let mut f = document("d1", profil, "emis", Some("F-1"), "{\"contenu\":\"facture\"}");
    f.paiements.push(PaiementCopie {
        id: "p1".into(),
        date: JOUR.into(),
        montant: somme(1500, &m),
        moyen: "especes".into(),
        note: None,
        contre_passe: None,
        enregistre_le: "2026-11-21T09:00:00Z".into(),
        droits: vec![DroitCopie { prelevement: "droit".into(), libelle: "Droit".into(), montant: somme(100, &m), regle_attente: None, valeurs: "{}".into() }],
    });
    DonneesDuCompte {
        entreprise: Some(EntrepriseCopiee { nom: "Atelier".into(), pays: Some(profil.into()), regime: Some("r".into()), ..Default::default() }),
        identifiants_legaux: vec![IdentifiantCopie { type_identifiant: "t".into(), valeur: "v".into() }],
        clients: vec![
            ClientCopie { id: "c1".into(), nom: "Awa".into(), ..Default::default() },
            ClientCopie { id: "c2".into(), nom: "Ancien".into(), archive_le: Some("2026-11-01T00:00:00Z".into()), ..Default::default() },
        ],
        prestations: vec![PrestationCopiee { id: "pr1".into(), designation: "Pose".into(), prix_unitaire: Some(somme(2500, &m)), ..Default::default() }],
        brouillons: vec![BrouillonCopie {
            id: "b1".into(),
            type_document: "devis".into(),
            lignes: vec![LigneCopiee { rang: 0, designation: "Pose".into(), quantite: "2.5".into(), prix_unitaire: Some(somme(2500, &m)), ..Default::default() }],
            ..Default::default()
        }],
        documents_emis: vec![f],
    }
}

fn cas<'a>(m: &'a Memoire, r: &'a Rendu, c: &'a CatalogueEmbarque, max: usize) -> CopierDonnees<'a, Memoire, Rendu, CatalogueEmbarque, Horloge, Instant> {
    CopierDonnees { donnees: m, rendu: r, catalogue: c, horloge: &Horloge, clock: &Instant, octets_max: max }
}

fn memoire(compte: &str, d: DonneesDuCompte<SommeLue>) -> Memoire {
    Memoire { compte: compte.into(), donnees: d, lectures: Mutex::new(0) }
}

#[tokio::test] // @happy — compte fourni, sur le profil livré et sur la fixture (décimales différentes) :
               // tout est là, une seule lecture, chaque somme avec la monnaie et les décimales du profil,
               // un fichier par document émis, nommé d'après sa référence
async fn happy_compte_fourni_sur_deux_profils() {
    let c = catalogue();
    for profil in [code_livre(), code_fixture()] {
        let (m, decimales) = monnaie_de(&profil);
        let mem = memoire("a", fourni(&profil));
        let r = rendu();
        let copie = cas(&mem, &r, &c, 1 << 20).executer(&ctx("a")).await.unwrap();
        assert_eq!(*mem.lectures.lock().unwrap(), 1, "une seule lecture");
        assert_eq!(copie.nom, format!("copie-donnees-{JOUR}.zip"));
        assert_eq!(copie.produite_le, "2026-11-20T23:30:00Z");
        assert_eq!(copie.profil.as_ref().map(|p| p.code.as_str()), Some(profil.as_str()));
        let d = &copie.donnees;
        assert_eq!((d.clients.len(), d.prestations.len(), d.brouillons.len(), d.documents_emis.len(), d.identifiants_legaux.len()), (2, 1, 1, 1, 1));
        let attendu = |u| MontantCopie { unites_mineures: u, monnaie: m.clone(), decimales: Some(decimales) };
        assert_eq!(d.prestations[0].prix_unitaire, Some(attendu(2500)));
        assert_eq!(d.brouillons[0].lignes[0].prix_unitaire, Some(attendu(2500)));
        assert_eq!(d.brouillons[0].lignes[0].quantite, "2.5", "quantité en texte exact");
        assert_eq!(d.documents_emis[0].paiements[0].montant, attendu(1500));
        assert_eq!(d.documents_emis[0].paiements[0].droits[0].montant, attendu(100));
        assert_eq!(d.documents_emis[0].instantane, "{\"contenu\":\"facture\"}", "instantané recopié tel quel");
        assert_eq!(copie.fichiers.len(), 1);
        let f = &copie.fichiers[0];
        assert_eq!((f.document_id.as_str(), f.chemin.as_deref(), f.motif_absence.as_deref()), ("d1", Some("documents/facture-F-1.pdf"), None));
        assert!(f.octets.as_ref().unwrap().starts_with(b"%PDF-"));
    }
}

#[tokio::test] // @negative — un autre compte ne lit rien du premier ; rien de partiel : une lecture en
               // échec fait échouer la copie entière
async fn negative_autre_compte_et_lecture_en_echec() {
    let c = catalogue();
    let mem = memoire("a", fourni(&code_livre()));
    let r = rendu();
    let copie = cas(&mem, &r, &c, 1 << 20).executer(&ctx("b")).await.unwrap();
    assert_eq!(copie.donnees, DonneesDuCompte::default());
    assert!(copie.fichiers.is_empty() && copie.profil.is_none());
    assert_eq!(*r.appels.lock().unwrap(), 0, "aucun document de A n'est rendu pour B");
    struct Panne;
    impl DonneesCopie for Panne {
        async fn lire(&self, _: &str) -> Result<DonneesDuCompte<SommeLue>, RepoError> {
            Err(RepoError("lecture".into()))
        }
    }
    let e = CopierDonnees { donnees: &Panne, rendu: &r, catalogue: &c, horloge: &Horloge, clock: &Instant, octets_max: 1 }.executer(&ctx("a")).await.unwrap_err();
    assert!(matches!(e, ErreurApplication::Depot(_)), "{e:?}");
}

#[tokio::test] // @edge — compte vide ; compte sans pays (jour universel) ; document en attente de
               // certification (aucun rendu, motif), trop lourd, rendu en échec : la copie est rendue,
               // sans ces fichiers ; deux documents sans référence : deux noms distincts ; une monnaie
               // qu'aucun profil ne porte : décimales absentes, rien d'inventé
async fn edge_vide_sans_pays_et_fichiers_absents() {
    let c = catalogue();
    let r = rendu();
    let vide = memoire("a", DonneesDuCompte::default());
    let copie = cas(&vide, &r, &c, 1 << 20).executer(&ctx("a")).await.unwrap();
    assert_eq!(copie.nom, "copie-donnees-2026-11-20.zip", "sans pays : le jour en temps universel");
    assert!(copie.fichiers.is_empty());

    let profil = code_livre();
    let mut d = fourni(&profil);
    d.documents_emis = vec![
        document("d1", &profil, "en_attente_de_certification", Some("F-1"), "{}"),
        document("d2", &profil, "emis", Some("F-2"), "LOURD"),
        document("d3", &profil, "emis", Some("F-3"), "PANNE"),
        document("d4", &profil, "emis", None, "{}"),
        document("d5", &profil, "emis", None, "{}"),
    ];
    d.prestations[0].prix_unitaire = Some(somme(1, "QQQ"));
    let mem = memoire("a", d);
    let copie = cas(&mem, &r, &c, 5_000).executer(&ctx("a")).await.unwrap();
    let vu: Vec<(Option<&str>, Option<&str>)> = copie.fichiers.iter().map(|f| (f.chemin.as_deref(), f.motif_absence.as_deref())).collect();
    assert_eq!(
        vu,
        [
            (None, Some(MOTIF_NON_EMIS)),
            (None, Some(MOTIF_TROP_LOURD)),
            (None, Some(MOTIF_RENDU_EN_ECHEC)),
            (Some("documents/facture.pdf"), None),
            (Some("documents/facture-2.pdf"), None),
        ]
    );
    assert!(copie.fichiers.iter().all(|f| f.chemin.is_some() == f.octets.is_some()));
    assert_eq!(copie.donnees.prestations[0].prix_unitaire.as_ref().unwrap().decimales, None);
    assert_eq!(copie.donnees.documents_emis[0].conservation_mois, None, "durée non renseignée : absente");
}

#[tokio::test] // @security — la copie ne lit que le compte de la session ; les noms de fichiers sont
               // sûrs (ASCII, aucun chemin qui sorte de l'archive), même d'une référence hostile ;
               // aucun montant n'est un nombre à virgule (entiers d'unités mineures)
async fn security_compte_de_la_session_et_noms_surs() {
    let c = catalogue();
    let r = rendu();
    let profil = code_livre();
    let mut d = fourni(&profil);
    d.documents_emis = vec![document("d1", &profil, "emis", Some("../../etc/passwd"), "{}"), document("d2", &profil, "emis", Some("F\"; x=1\r\n"), "{}")];
    let mem = memoire("a", d);
    let copie = cas(&mem, &r, &c, 1 << 20).executer(&ctx("a")).await.unwrap();
    for f in &copie.fichiers {
        let n = f.chemin.as_deref().unwrap();
        assert!(nom_sur(n) && n.starts_with(DOSSIER_DOCUMENTS), "{n}");
    }
    let autre = cas(&mem, &r, &c, 1 << 20).executer(&ctx("x")).await.unwrap();
    assert!(autre.donnees.documents_emis.is_empty() && autre.donnees.entreprise.is_none());
    // Les sommes sont des entiers (le type l'impose) : `MontantCopie::unites_mineures` est un i64.
    let _: i64 = copie.donnees.prestations[0].prix_unitaire.as_ref().unwrap().unites_mineures;
}
