//! Domaine — **Rust pur** (std uniquement). Aucune dépendance à actix, sqlx, serde… (gate H1).
//! Les invariants sont garantis par les constructeurs des entités.
#![allow(async_fn_in_trait)]

/// Version d'une donnée modifiable (S0.11).
pub mod version;
/// Écritures sûres : données versionnées, créations rejouables (S0.12, ADR-009).
pub mod ecriture;
/// Identité : compte, sessions, liens à usage unique, verrou (S0.8).
pub mod identite;
/// File des courriels du service : port, sortes, gabarits fixes (S0.10).
pub mod courriel;
/// Inscription libre, adresse confirmée avant d'entrer, garde-fou d'envoi (story 1.1).
pub mod inscription;
/// Durées et plafonds de l'identité, réglages de l'environnement installés au démarrage (E68).
pub mod reglages;
/// Identité de l'entreprise, une par compte (story 2.1).
pub mod entreprise;
/// Fermer son compte : échéances de conservation, port de la fermeture (story 1.6).
pub mod fermeture;
/// Effacer à l'échéance : interrupteur, décision, ordre, port de la tâche (story 1.7).
pub mod effacement;
/// Violation de données : registre des tables, périmètre touché, délai E1 qui gouverne (story 8.1).
pub mod violation;
/// Extraire, avec trace, les documents conservés d'un compte fermé (story 8.2).
pub mod extraction;
/// Mot de passe oublié, changer son mot de passe (story 1.3).
pub mod mot_de_passe;
/// Clients : fiche, type, bornes des textes (stories 3.1 à 3.3).
pub mod clients;
/// Devis à l'état de brouillon : lignes, client facultatif, validité (stories 4.1 et 4.2).
pub mod devis;
/// Suivi d'activité : l'accueil, lecture seule (story 7.1).
pub mod suivi;
/// Pays, régime et déclarations de l'entreprise : clés d'un profil (story 2.2).
pub mod reglage;
/// Émission : ports de l'horloge calendaire et des documents émis (S0.19).
pub mod emission;
/// Logo de l'entreprise : types, bornes, ports du traitement et du dépôt (story S4).
pub mod logo;
/// Part d'exploitation du profil, hors du cœur : délai d'avertissement d'une violation, E1 (S0.21).
pub mod exploitation;
/// Identifiants légaux de l'entreprise et des clients : clés d'un profil (stories 2.4, 3.4).
pub mod identifiants;
/// Numérotation : le réglage de la forme des numéros (story 2.3).
pub mod numerotation;
/// Envoyer un devis : brouillon complet, états, ports de l'envoi (story 4.7).
pub mod envoi;
/// Suivre un devis envoyé : réponse notée, annulation (stories 4.8 et 4.9).
pub mod reponse;
/// Prestations habituelles : désignation, prix à monnaie posée, ligne copiée dans un brouillon (story 4.13).
pub mod prestations;
pub mod lien;
/// Calcul sur les dates calendaires : ajouter des jours, des mois (stories 5.7, 1.6).
pub mod calendrier;
/// Le lien de consultation d'un document émis : pour quoi, jusqu'à quand, combien de fichiers (story 5.7).
pub mod consultation;
/// Refaire un devis à partir d'un ancien : ce qui est repris, ce qui ne l'est pas (story 4.12).
pub mod refaire;
/// Un fichier PDF fabriqué par le service : vrai PDF, sans contenu actif (repris de Carnet, 5.1).
pub mod pdf;
/// Le document présentable : la seule source de rendu, ses ports et ses bornes (stories 5.1 à 5.4).
pub mod rendu;
/// Remettre un document émis par courriel, son fichier en pièce jointe (story 5.4).
pub mod remise;
/// Avertissement de non-certification : la trace « montré » (story 6.10).
pub mod avertissement;
/// Brouillons de facture : la règle du brouillon de devis, l'échéance au lieu de la validité (stories 6.2, 6.1).
pub mod factures;
/// La facture d'acompte : son type, sa demande depuis un devis accepté, ses liens (story 6.9).
pub mod acompte;
/// Avoirs : corriger une facture émise, l'annuler, ce qui se déduit des avoirs (stories 6.5, 6.4, 6.12, 6.8).
pub mod avoirs;
/// Story 6.8 : le registre des avoirs.
pub mod registre_avoirs;
pub mod paiements;
/// Copie structurée des données d'un compte : forme, port de lecture, noms dans l'archive (story 1.5).
pub mod copie;
/// Export des factures d'une période pour son comptable : période, ligne, règle des cellules, tableau (story 7.5).
pub mod export_comptable;


/// Erreur de persistance (remontée par les adaptateurs, opaque au domaine).
#[derive(Debug)]
pub struct RepoError(pub String);

/// Message réservé d'une base injoignable (S0.5) : l'application en fait un 503, pas un 500.
const BASE_INDISPONIBLE: &str = "base indisponible";

impl RepoError {
    /// La base ne répond pas (connexion refusée, délai dépassé) : rien n'a été lu ni écrit.
    pub fn indisponible() -> Self {
        RepoError(BASE_INDISPONIBLE.to_string())
    }

    pub fn est_indisponible(&self) -> bool {
        self.0 == BASE_INDISPONIBLE
    }
}

// --- Ports (interfaces) communs — implémentés par les adaptateurs ---

/// Port d'horloge — renvoie un horodatage ISO-8601 (testable).
pub trait Clock {
    fn now(&self) -> String;
}
