//! Envoyer un devis (story 4.7) : le brouillon lu à sa version, la règle « brouillon complet » du
//! domaine (chaque manque nommé), puis **une** écriture : brouillon verrouillé et vérifié, compteur,
//! scellement par le cœur (S0.19), contrôle des interdictions (S0.20), document émis, transition.
//!
//! Ce que le devis envoyé porte, lu **au moment de l'envoi** et figé dans son instantané : le régime
//! et les déclarations de l'entreprise, son identité et ses identifiants présents (aucun vide : S4V1-
//! E30), la fiche de son client avec ses qualités et ses identifiants présents, les lignes avec leurs
//! montants dans la monnaie du profil, les mentions du profil pour un devis à ce régime (lecteur
//! `mentions_du_document`, P7 : « exonéré » n'y vient que sous les régimes que le profil nomme), les
//! exclusions déclarées par le professionnel (E89, S4V1-E22), et ce qu'il a écrit lui-même (unités,
//! validité, notes, conditions, motifs : `Complements`, cœur 0.3.0). Un devis est hors certification
//! (P7, P12) : il ne passe par aucun dispositif et ne porte aucun avertissement.
use coeur::calcul::{ExclusionDeclaree, LigneSaisie, Parties, SorteExclusion};
use coeur::commun::{Identifiant, Montant};
use coeur::emission::mentions_du_document;
use coeur::emission::numerotation::{prefixe_de_serie, serie_reglee};
use coeur::emission::{sceller_complete, ClientEmis, Complements, DemandeEmission, DocumentEmis, IdentiteCoeur, LigneEmise, RefusEmission, Scellement, TypeDocument};
use coeur::profil::CatalogueProfils;
use domaine::clients::LecturesClients;
use domaine::devis::{BrouillonEnLigne, LecturesDevis};
use domaine::emission::HorlogeCalendaire;
use domaine::entreprise::DepotEntreprises;
use domaine::envoi::{manques_a_l_envoi, EnvoiDevis, EtatDuDevis, IssueEnvoi};
use domaine::identifiants::{DepotIdentifiantsClients, DepotIdentifiantsEmetteur};
use domaine::logo::DepotLogos;
use domaine::numerotation::DepotNumerotation;
use domaine::reglage::DepotReglages;
use domaine::version::Version;

use crate::chiffrage::regle_pour;
use crate::ecriture::{MESSAGE_SANS_VERSION, MESSAGE_VERSION};
use crate::identifiants::{types_client, types_offerts};
use crate::identite::Contexte;
use crate::ErreurApplication;

pub const MANQUE_ENTREPRISE: &str = "L'identité de votre entreprise n'est pas décrite (« Mon entreprise ») : son nom manque.";
pub const MESSAGE_DEJA_ENVOYE: &str = "Ce devis n'est plus un brouillon : il ne se modifie plus et ne s'envoie pas deux fois. Voici le devis en ligne.";
pub const MESSAGE_PERIME: &str = "Ce brouillon a changé entre-temps : rien n'est envoyé. Relisez-le avant de l'envoyer.";

/// Issue refusée d'un envoi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurEnvoi {
    /// Le brouillon n'est pas complet : chaque manque, nommé (rien n'est émis).
    Incomplet(Vec<String>),
    /// Le scellement refuse (interdiction du profil, profil illisible…) : rien n'est émis.
    Refusee(RefusEmission),
    /// Le devis n'est plus le brouillon à la version annoncée (modifié, déjà envoyé) : rien n'est émis.
    Perime(String),
    Application(ErreurApplication),
}

impl From<ErreurApplication> for ErreurEnvoi {
    fn from(e: ErreurApplication) -> Self {
        Self::Application(e)
    }
}

impl From<domaine::RepoError> for ErreurEnvoi {
    fn from(e: domaine::RepoError) -> Self {
        Self::Application(e.into())
    }
}

pub struct EnvoyerDevis<'a, D, V, H, C, L, R, N, E, I, K> {
    /// Les brouillons.
    pub devis: &'a D,
    /// L'envoi lui-même : l'état des devis et la transaction de l'envoi.
    pub envoi: &'a V,
    pub horloge: &'a H,
    pub catalogue: &'a C,
    pub coeur: &'a IdentiteCoeur,
    pub logos: &'a L,
    pub reglages: &'a R,
    pub numerotations: &'a N,
    pub entreprises: &'a E,
    /// Identifiants de l'entreprise et des clients.
    pub identifiants: &'a I,
    pub clients: &'a K,
}

/// Une valeur présente seulement : un champ vide n'est pas écrit (S4V1-E30).
fn present(champs: &mut Vec<(String, String)>, cle: &str, valeur: Option<&str>) {
    if let Some(v) = valeur.map(str::trim).filter(|v| !v.is_empty()) {
        champs.push((cle.to_string(), v.to_string()));
    }
}

impl<D, V, H, C, L, R, N, E, I, K> EnvoyerDevis<'_, D, V, H, C, L, R, N, E, I, K>
where
    D: LecturesDevis,
    V: EnvoiDevis,
    H: HorlogeCalendaire,
    C: CatalogueProfils,
    L: DepotLogos,
    R: DepotReglages,
    N: DepotNumerotation,
    E: DepotEntreprises,
    I: DepotIdentifiantsEmetteur + DepotIdentifiantsClients,
    K: LecturesClients,
{
    /// Envoie le brouillon `id` du compte, depuis la version `depuis` (celle que l'écran a montrée),
    /// sous l'identifiant de document `document`, tiré par le service.
    pub async fn executer(&self, ctx: &Contexte, id: &str, depuis: Option<u64>, document: &str) -> Result<DocumentEmis, ErreurEnvoi> {
        let compte = ctx.compte_id.as_str();
        let document = Identifiant::analyser(document).map_err(|_| ErreurApplication::Depot("identifiant de document illisible".into()))?;
        let depuis = match depuis {
            None => return Err(ErreurApplication::Validation(vec![MESSAGE_SANS_VERSION.into()]).into()),
            Some(v) => Version::depuis(v).map_err(|_| ErreurApplication::Validation(vec![MESSAGE_VERSION.into()]))?,
        };
        // Un identifiant illisible désigne un devis qui n'existe pas (même réponse qu'un absent).
        let Ok(id) = Identifiant::analyser(id) else { return Err(ErreurApplication::Introuvable.into()) };
        let id = id.as_str().to_string();
        let b = self.devis.lire(compte, &id).await?.ok_or(ErreurApplication::Introuvable)?;
        match self.envoi.etat(compte, &id).await?.map(|e| e.etat) {
            None => return Err(ErreurApplication::Introuvable.into()),
            Some(EtatDuDevis::Brouillon) => {}
            Some(_) => return Err(ErreurEnvoi::Perime(MESSAGE_DEJA_ENVOYE.into())),
        }
        if b.brouillon.version != depuis {
            return Err(ErreurEnvoi::Perime(MESSAGE_PERIME.into()));
        }
        let (demande, complements, pays) = self.demande_de(compte, &b, TypeDocument::Devis).await?;
        let profil = self.catalogue.profil(&pays).ok_or_else(|| ErreurApplication::Depot("profil du compte absent du catalogue".into()))?;
        // Comme `EmettreDocument` : la série à la date du jour, relue sous le verrou par le dépôt ;
        // le logo du jour figé ; la date d'émission lue sous le verrou.
        let maintenant = self.horloge.date_d_emission(profil).map_err(|e| ErreurApplication::Depot(format!("horloge : {e}")))?;
        let prefixe = self.numerotations.lire(compte).await?.donnee.prefixe(TypeDocument::Devis).map(str::to_string);
        let serie = serie_reglee(profil, TypeDocument::Devis, maintenant.date, prefixe.as_deref()).map_err(ErreurEnvoi::Refusee)?;
        let prefixe = prefixe_de_serie(&serie).map(str::to_string);
        let logo = self.logos.lire(compte).await?;
        let mut demande = demande;
        demande.logo = logo.as_ref().map(|l| l.empreinte.clone());
        let mut horloge_en_faute = None;
        let issue = self
            .envoi
            .envoyer(compte, &id, depuis, &serie, logo.as_ref(), |rang_suivant| {
                let date = match self.horloge.date_d_emission(profil) {
                    Ok(d) => d,
                    Err(e) => {
                        horloge_en_faute = Some(e.clone());
                        return Err(RefusEmission::Profil(format!("horloge : {e}")));
                    }
                };
                sceller_complete(profil, &demande, &complements, &Scellement { id: document.clone(), date, rang_suivant, coeur: self.coeur.clone(), prefixe: prefixe.clone() })
            })
            .await?;
        if let Some(e) = horloge_en_faute {
            return Err(ErreurApplication::Depot(format!("horloge : {e}")).into());
        }
        match issue {
            IssueEnvoi::Envoye(doc) => Ok(doc),
            IssueEnvoi::Refuse(r) => Err(ErreurEnvoi::Refusee(r)),
            IssueEnvoi::Perime => Err(ErreurEnvoi::Perime(MESSAGE_PERIME.into())),
            IssueEnvoi::Absent => Err(ErreurApplication::Introuvable.into()),
        }
    }

    /// La demande d'émission du brouillon, lue au moment de l'envoi, ou la liste de ce qui manque.
    /// Story 6.3 : la même lecture pour une facture (`type_document`) : identifiants exigés, mentions
    /// et type du document sont ceux de ce type ; l'échéance d'une facture n'est pas une validité.
    pub(crate) async fn demande_de(&self, compte: &str, b: &BrouillonEnLigne, type_document: TypeDocument) -> Result<(DemandeEmission, Complements, String), ErreurEnvoi> {
        let brouillon = &b.brouillon.donnee;
        let fiscal = self.reglages.lire(compte).await?.and_then(|r| r.donnee);
        let profil = fiscal.as_ref().and_then(|f| self.catalogue.profil(f.pays()));
        let (Some(fiscal), Some(profil)) = (fiscal, profil) else {
            return Err(ErreurEnvoi::Incomplet(manques_a_l_envoi(brouillon, None, &[])));
        };
        let date = self.horloge.date_d_emission(profil).map_err(|e| ErreurApplication::Depot(format!("horloge : {e}")))?.date;
        let regle = regle_pour(profil, fiscal.regime(), date);
        let cle_du_type = type_document.cle();
        let exige = |t: &crate::identifiants::TypeOffert| t.obligatoire_sur.iter().any(|d| d == cle_du_type);
        // L'entreprise : son identité et ses identifiants présents.
        let entreprise = self.entreprises.lire(compte).await?.map(|e| e.donnee);
        let emetteur_ids = DepotIdentifiantsEmetteur::lire(self.identifiants, compte).await?.map(|i| i.donnee);
        let ids_emetteur = emetteur_ids.as_ref().map(|i| i.identifiants().to_vec()).unwrap_or_default();
        let mut noms_manquants: Vec<String> = types_offerts(profil, "P5", date)
            .iter()
            .filter(|t| exige(t) && !ids_emetteur.iter().any(|i| i.type_() == t.id))
            .map(|t| t.nom.clone())
            .collect();
        // Le client : sa fiche, ses qualités et ses identifiants présents.
        let mut client = None;
        let (mut qualites, mut ids_client) = (Vec::new(), Vec::new());
        if let Some(cid) = brouillon.client() {
            let fiche = self.clients.lire(compte, cid).await?.ok_or(ErreurApplication::Introuvable)?;
            if let Some((type_client, i)) = DepotIdentifiantsClients::lire(self.identifiants, compte, cid).await? {
                qualites = i.donnee.qualites().to_vec();
                ids_client = i.donnee.identifiants().to_vec();
                noms_manquants.extend(types_client(profil, type_client, date).iter().filter(|t| exige(t) && !ids_client.iter().any(|x| x.type_() == t.id)).map(|t| t.nom.clone()));
            }
            client = Some(fiche);
        }
        let mut manques = manques_a_l_envoi(brouillon, regle.as_ref().map(|r| r.saisie()).as_ref(), &noms_manquants);
        if entreprise.as_ref().map_or(true, |e| e.nom().trim().is_empty()) {
            manques.insert(0, MANQUE_ENTREPRISE.into());
        }
        let (Some(regle), Some(entreprise), true) = (regle, entreprise, manques.is_empty()) else {
            return Err(ErreurEnvoi::Incomplet(manques));
        };
        let monnaie = profil.monnaie(date).map_err(|e| ErreurApplication::Depot(format!("monnaie : {e}")))?;
        let montant = |u: i64| Montant::nouveau(u, monnaie.clone()).map_err(|e| ErreurEnvoi::Refusee(RefusEmission::Calcul(e.to_string())));
        let mut lignes = Vec::new();
        for l in brouillon.lignes() {
            let prix = l.prix().ok_or_else(|| ErreurEnvoi::Incomplet(vec!["prix".into()]))?;
            let traitement = regle.impose.as_ref().map(|t| t.id.clone()).or_else(|| l.traitement().map(str::to_string)).unwrap_or_default();
            lignes.push(LigneEmise {
                designation: l.designation().to_string(),
                saisie: LigneSaisie {
                    prix_unitaire: montant(prix.unites())?,
                    quantite: l.quantite(),
                    remise: l.remise().map(|r| montant(r.unites())).transpose()?,
                    traitement,
                    operation: l.operation().map(str::to_string),
                },
            });
        }
        let mut emetteur = Vec::new();
        present(&mut emetteur, "nom", Some(entreprise.nom()));
        present(&mut emetteur, "forme", Some(entreprise.forme()));
        present(&mut emetteur, "activite", Some(entreprise.activite()));
        present(&mut emetteur, "adresse", Some(entreprise.adresse()));
        present(&mut emetteur, "ville", Some(entreprise.ville()));
        present(&mut emetteur, "telephone", Some(entreprise.telephone()));
        present(&mut emetteur, "courriel", Some(entreprise.courriel()));
        for i in &ids_emetteur {
            present(&mut emetteur, i.type_(), Some(i.valeur()));
        }
        if let Some(i) = &emetteur_ids {
            present(&mut emetteur, "references_bancaires", Some(i.references_bancaires()));
        }
        let client = match (brouillon.client(), client) {
            (Some(cid), Some(f)) => {
                let mut champs = Vec::new();
                present(&mut champs, "nom", Some(f.fiche.donnee.nom()));
                present(&mut champs, "type", Some(f.fiche.donnee.type_client().as_str()));
                present(&mut champs, "adresse", f.fiche.donnee.adresse());
                present(&mut champs, "ville", f.fiche.donnee.ville());
                present(&mut champs, "telephone", f.fiche.donnee.telephone());
                present(&mut champs, "adresse_electronique", f.fiche.donnee.adresse_electronique());
                for i in &ids_client {
                    present(&mut champs, i.type_(), Some(i.valeur()));
                }
                let id = Identifiant::analyser(cid).map_err(|_| ErreurApplication::Introuvable)?;
                Some(ClientEmis { id, champs })
            }
            _ => None,
        };
        let mut exclusions = Vec::new();
        let mut motifs = Vec::new();
        for e in brouillon.exclusions() {
            // La règle a déjà refusé une sorte inconnue (manque nommé) : aucune n'est passée sous silence.
            let sorte = SorteExclusion::depuis_cle(&e.sorte).ok_or_else(|| ErreurEnvoi::Incomplet(vec![format!("sorte d'exclusion inconnue : « {} »", e.sorte)]))?;
            exclusions.push(ExclusionDeclaree { prelevement: e.prelevement.clone(), sorte });
            motifs.push(e.motif.clone());
        }
        let demande = DemandeEmission {
            type_document,
            parties: Parties {
                regime: fiscal.regime().to_string(),
                declarations_emetteur: fiscal.declarations().to_vec(),
                qualites_client: qualites,
                identifiants_client: ids_client.iter().map(|i| i.type_().to_string()).collect(),
                exclusions,
            },
            emetteur,
            client,
            lignes,
            textes: mentions_du_document(profil, type_document, fiscal.regime(), date),
            document_origine: None,
            logo: None,
        };
        let complements = Complements {
            unites: brouillon.lignes().iter().map(|l| l.unite().map(str::to_string)).collect(),
            validite: if type_document == TypeDocument::Devis { brouillon.validite() } else { None },
            notes: brouillon.notes().map(str::to_string),
            conditions: brouillon.conditions().map(str::to_string),
            motifs,
            // Un devis ne porte aucun avertissement (6.10) ; celui d'une facture est posé par
            // l'émission, relu de sa trace (`crate::factures::emission`).
            avertissement_vu: None,
        };
        Ok((demande, complements, fiscal.pays().to_string()))
    }
}
