//! Story 1.5 — récupérer une copie structurée de ses données (FR-005 ; ADR-018). Le cas d'usage :
//! toutes les données du compte, lues dans **une seule transaction de lecture** (port
//! `DonneesCopie`) ; chaque montant complété du nombre de décimales de sa monnaie, lu dans le profil
//! (celui qui a scellé le document pour un paiement, celui du compte pour un brouillon ou une
//! prestation) ; le fichier présentable de chaque document émis, refait par le **même rendu** que
//! 5.1 (`rendu::fabriquer` : vrai PDF, borne de taille). Un document dont le fichier ne peut pas être
//! fabriqué (attente de certification, borne dépassée, rendu en échec) n'empêche pas la copie : il y
//! entre sans fichier, avec son motif. Le rendu se fait **après** la lecture, hors de la transaction.
use coeur::commun::DateCalendaire;
use coeur::profil::{CatalogueProfils, Profil};
use domaine::copie::{
    nom_de_l_archive, nom_unique, BrouillonCopie, DocumentCopie, DonneesCopie, DonneesDuCompte, DroitCopie, LigneCopiee, MontantCopie, PaiementCopie, PrestationCopiee,
    SommeLue, DOSSIER_DOCUMENTS, MOTIF_NON_EMIS, MOTIF_RENDU_EN_ECHEC, MOTIF_TROP_LOURD,
};
use domaine::emission::HorlogeCalendaire;
use domaine::rendu::{DocumentARemettre, RenduDocument};
use domaine::Clock;

use crate::identite::Contexte;
use crate::rendu::{fabriquer, ErreurFichier};
use crate::ErreurApplication;

/// Le fichier présentable d'un document émis, dans la copie : son chemin dans l'archive et ses
/// octets, ou son absence et son motif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FichierDocument {
    pub document_id: String,
    pub chemin: Option<String>,
    pub octets: Option<Vec<u8>>,
    pub motif_absence: Option<String>,
}

/// Le profil du compte (pays choisi en 2.2) : code et révision, que les clés de la copie supposent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfilDuCompte {
    pub code: String,
    pub revision: u32,
}

/// La copie produite : le nom de l'archive, l'instant de production, les données complétées et les
/// fichiers présentables (un par document émis, dans l'ordre des documents).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopieProduite {
    pub nom: String,
    pub produite_le: String,
    pub profil: Option<ProfilDuCompte>,
    pub donnees: DonneesDuCompte,
    pub fichiers: Vec<FichierDocument>,
}

/// Story 1.5 : la copie des données du compte connecté.
pub struct CopierDonnees<'a, D, R, C, H, K> {
    pub donnees: &'a D,
    pub rendu: &'a R,
    pub catalogue: &'a C,
    pub horloge: &'a H,
    pub clock: &'a K,
    /// Borne de taille d'un fichier présentable, en octets (celle de 5.1).
    pub octets_max: usize,
}

/// Le nombre de décimales de `monnaie` : d'abord dans le profil donné à `date`, puis dans tout profil
/// du catalogue qui la porte ; aucun : `None` (la copie le dit, rien n'est inventé).
fn decimales<C: CatalogueProfils>(catalogue: &C, profil: Option<&Profil>, monnaie: &str, date: DateCalendaire) -> Option<u8> {
    let de = |p: &Profil| p.monnaie(date).ok().filter(|m| m.code() == monnaie).map(|m| m.decimales());
    profil.and_then(de).or_else(|| catalogue.codes().into_iter().filter_map(|c| catalogue.profil(c)).find_map(de))
}

fn montant<C: CatalogueProfils>(catalogue: &C, profil: Option<&Profil>, date: DateCalendaire, s: SommeLue) -> MontantCopie {
    let decimales = decimales(catalogue, profil, &s.monnaie, date);
    MontantCopie { unites_mineures: s.unites_mineures, monnaie: s.monnaie, decimales }
}

fn ligne(m: &impl Fn(SommeLue) -> MontantCopie, l: LigneCopiee<SommeLue>) -> LigneCopiee {
    LigneCopiee {
        rang: l.rang,
        designation: l.designation,
        quantite: l.quantite,
        unite: l.unite,
        prix_unitaire: l.prix_unitaire.map(m),
        remise: l.remise.map(m),
        traitement: l.traitement,
        operation: l.operation,
    }
}

fn paiement(m: &impl Fn(SommeLue) -> MontantCopie, p: PaiementCopie<SommeLue>) -> PaiementCopie {
    PaiementCopie {
        id: p.id,
        date: p.date,
        montant: m(p.montant),
        moyen: p.moyen,
        note: p.note,
        contre_passe: p.contre_passe,
        enregistre_le: p.enregistre_le,
        droits: p.droits.into_iter().map(|d| DroitCopie { prelevement: d.prelevement, libelle: d.libelle, montant: m(d.montant), regle_attente: d.regle_attente, valeurs: d.valeurs }).collect(),
    }
}

/// Les sommes lues, complétées de leurs décimales.
fn completer<C: CatalogueProfils>(catalogue: &C, profil: Option<&Profil>, jour: DateCalendaire, d: DonneesDuCompte<SommeLue>) -> DonneesDuCompte {
    let du_compte = |s: SommeLue| montant(catalogue, profil, jour, s);
    DonneesDuCompte {
        entreprise: d.entreprise,
        identifiants_legaux: d.identifiants_legaux,
        clients: d.clients,
        prestations: d
            .prestations
            .into_iter()
            .map(|p| PrestationCopiee {
                id: p.id,
                designation: p.designation,
                unite: p.unite,
                prix_unitaire: p.prix_unitaire.map(du_compte),
                traitement: p.traitement,
                operation: p.operation,
                cree_le: p.cree_le,
                modifie_le: p.modifie_le,
            })
            .collect(),
        brouillons: d
            .brouillons
            .into_iter()
            .map(|b| BrouillonCopie {
                id: b.id,
                type_document: b.type_document,
                client_id: b.client_id,
                validite: b.validite,
                echeance: b.echeance,
                notes: b.notes,
                conditions: b.conditions,
                exclusions: b.exclusions,
                devis_origine: b.devis_origine,
                lignes: b.lignes.into_iter().map(|l| ligne(&du_compte, l)).collect(),
                version: b.version,
                cree_le: b.cree_le,
                modifie_le: b.modifie_le,
            })
            .collect(),
        documents_emis: d
            .documents_emis
            .into_iter()
            .map(|x| {
                // Les sommes d'un document se lisent dans le profil qui l'a scellé, à sa date d'émission.
                let date = DateCalendaire::analyser(&x.emis_le).unwrap_or(jour);
                let p = catalogue.profil(&x.profil_code);
                let du_document = |s: SommeLue| montant(catalogue, p, date, s);
                DocumentCopie {
                    paiements: x.paiements.into_iter().map(|y| paiement(&du_document, y)).collect(),
                    id: x.id,
                    type_document: x.type_document,
                    etat_emission: x.etat_emission,
                    etat_suivi: x.etat_suivi,
                    origine_id: x.origine_id,
                    reference: x.reference,
                    emis_le: x.emis_le,
                    document_origine: x.document_origine,
                    client: x.client,
                    fuseau: x.fuseau,
                    base_des_fuseaux: x.base_des_fuseaux,
                    profil_code: x.profil_code,
                    profil_revision: x.profil_revision,
                    profil_empreinte: x.profil_empreinte,
                    coeur_version: x.coeur_version,
                    coeur_empreinte: x.coeur_empreinte,
                    conservation_mois: x.conservation_mois,
                    instantane: x.instantane,
                    empreinte_contenu: x.empreinte_contenu,
                    remises: x.remises,
                    reponse: x.reponse,
                    logo: x.logo,
                }
            })
            .collect(),
    }
}

/// Le document à rendre, tel que 5.1 le rend : son instantané et son image figée, rien d'autre.
fn a_rendre(d: &DocumentCopie) -> DocumentARemettre {
    DocumentARemettre { id: d.id.clone(), type_document: d.type_document.clone(), etat: d.etat_emission.clone(), reference: d.reference.clone(), instantane: d.instantane.clone(), logo: d.logo.clone() }
}

impl<D: DonneesCopie, R: RenduDocument, C: CatalogueProfils, H: HorlogeCalendaire, K: Clock> CopierDonnees<'_, D, R, C, H, K> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<CopieProduite, ErreurApplication> {
        let lues = self.donnees.lire(&ctx.compte_id).await?;
        let produite_le = self.clock.now();
        let pays = lues.entreprise.as_ref().and_then(|e| e.pays.clone());
        let profil = pays.as_deref().and_then(|c| self.catalogue.profil(c));
        // La date du jour au fuseau du profil du compte (P14) ; un compte sans pays : la date du jour
        // en temps universel (écart S11V2-E5).
        let jour_universel = produite_le.get(..10).and_then(|j| DateCalendaire::analyser(j).ok());
        let jour = match profil.map(|p| self.horloge.date_d_emission(p)) {
            Some(Ok(d)) => d.date,
            Some(Err(e)) => return Err(ErreurApplication::Depot(format!("horloge : {e}"))),
            None => jour_universel.ok_or_else(|| ErreurApplication::Depot(format!("horloge : instant illisible « {produite_le} »")))?,
        };
        let donnees = completer(self.catalogue, profil, jour, lues);
        let mut fichiers = Vec::with_capacity(donnees.documents_emis.len());
        let mut pris: Vec<String> = Vec::new();
        for d in &donnees.documents_emis {
            let doc = a_rendre(d);
            let (octets, motif) = if !doc.est_emis() {
                (None, Some(MOTIF_NON_EMIS))
            } else {
                match fabriquer(self.rendu, &doc, self.octets_max).await {
                    Ok(f) => (Some(f.octets), None),
                    Err(ErreurFichier::TropLourd(_)) => (None, Some(MOTIF_TROP_LOURD)),
                    Err(ErreurFichier::Refusee(_)) => (None, Some(MOTIF_NON_EMIS)),
                    Err(ErreurFichier::Application(_)) => (None, Some(MOTIF_RENDU_EN_ECHEC)),
                }
            };
            let chemin = octets.as_ref().map(|_| {
                let c = nom_unique(&format!("{DOSSIER_DOCUMENTS}{}", doc.nom_du_fichier()), &pris);
                pris.push(c.clone());
                c
            });
            fichiers.push(FichierDocument { document_id: d.id.clone(), chemin, octets, motif_absence: motif.map(str::to_string) });
        }
        Ok(CopieProduite {
            nom: nom_de_l_archive(jour),
            produite_le,
            profil: profil.map(|p| ProfilDuCompte { code: p.code().to_string(), revision: p.revision() }),
            donnees,
            fichiers,
        })
    }
}
