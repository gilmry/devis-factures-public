//! Cas d'usage — orchestration, **Rust pur** (dépend uniquement du domaine). Génériques sur les
//! ports du domaine (dispatch statique) → aucune fuite d'infra.
#![allow(async_fn_in_trait)]

/// Erreurs d'application, une seule liste (S0.5).
pub mod erreurs;
/// État de santé du service (S0.5, repris de Carnet).
pub mod etat_service;
/// Cas d'usage de l'identité (S0.8, repris de Carnet, réduits).
pub mod identite;
/// Inscription libre, adresse confirmée avant d'entrer (story 1.1).
pub mod inscription;
/// Écritures sûres : créations rejouables, modifications depuis une version (S0.12).
pub mod ecriture;
/// Identité de l'entreprise : la lire, l'enregistrer depuis sa version (story 2.1).
pub mod entreprise;
/// Cas d'usage de la fermeture du compte (story 1.6).
pub mod fermeture;
/// Effacer à l'échéance : la tâche du serveur, éteinte par défaut, un compte par transaction (story 1.7).
pub mod effacement;
/// Violation de données : lister les comptes touchés, prévenir chacun, mesurer (story 8.1).
pub mod violation;
/// Extraire, avec trace, les documents conservés d'un compte fermé (story 8.2).
pub mod extraction;
/// Mot de passe oublié, nouveau mot de passe par le lien, changer le sien (story 1.3).
pub mod mot_de_passe;
/// Clients : créer (rejouable), lister, lire, modifier (stories 3.1 à 3.3).
pub mod clients;
/// Brouillons de devis : créer (rejouable, avec ou sans client), lire (stories 4.1 et 4.2).
pub mod devis;
/// Suivi d'activité : lire l'accueil (story 7.1).
pub mod suivi;
/// Pays, régime et déclarations : profils offerts, lire, choisir (story 2.2).
pub mod reglage;
/// Émission générique : sceller sous le compteur verrouillé, date reçue de l'horloge (S0.19).
pub mod emission;
/// Logo de l'entreprise : déposer, retirer, relire (story S4).
pub mod logo;
/// Part d'exploitation du profil : lire E1 (S0.21).
pub mod exploitation;
/// Identifiants de l'entreprise et références bancaires, lus du profil (story 2.4).
pub mod identifiants;
/// Ce que le profil du compte dit des lignes : monnaie, affichage, traitements ; calcul indicatif (4.4 à 4.11).
pub mod chiffrage;
/// Numérotation : voir et régler la forme de ses numéros (story 2.3).
pub mod numerotation;
/// Envoyer un devis (story 4.7).
pub mod envoi;
/// Suivi d'un devis envoyé : réponse notée, annulation (stories 4.8 et 4.9).
pub mod reponse;
/// Prestations habituelles : créer, chercher, modifier, supprimer ; ajouter à un brouillon (story 4.13).
pub mod prestations;
/// Le lien d'un devis remis au client : le demander, l'ouvrir sans compte (story 5.5).
pub mod lien;
/// Le lien de consultation d'un document émis : l'obtenir, le retirer, l'ouvrir et télécharger sans compte (story 5.7).
pub mod consultation;
pub mod refaire;
/// La version présentable d'un document émis : une seule source de rendu (stories 5.1 à 5.4).
pub mod rendu;
/// Envoyer un document émis par courriel, le fichier en pièce jointe (story 5.4).
pub mod remise;
/// Avertissement de non-certification : montré, tracé, exigé à l'émission (story 6.10).
pub mod avertissement;
/// Brouillons de facture : les cas d'usage du brouillon de devis, dits pour une facture (stories 6.2, 6.1, 6.3).
pub mod factures;
/// Paiements reçus : noter, contre-passer, lire (story 6.6).
pub mod paiements;
/// Copie structurée des données du compte : tout lire d'une transaction, compléter, refaire les fichiers (story 1.5).
pub mod copie;
/// Export des factures d'une période pour son comptable : période, lignes, état de paiement déduit, fichiers (story 7.5).
pub mod export_comptable;
/// La facture d'acompte : la demander, lire ses liens, prévenir sans déduire (story 6.9).
pub mod acompte;
/// Avoirs : corriger une facture émise, l'annuler (stories 6.5, 6.4, 6.12).
pub mod avoirs;
/// Story 6.8 : le registre des avoirs.
pub mod registre_avoirs;

pub use erreurs::ErreurApplication;
