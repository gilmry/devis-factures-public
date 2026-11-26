// Catalogue des textes des clients (stories 3.1 à 3.3) : aucun texte affiché n'est écrit dans le
// balisage (contrôle T1 de verify). Les refus de saisie viennent du service (enveloppe unique, en
// français) ; ceux-ci couvrent ce que le service ne peut pas dire.
export const types = {
  particulier: 'Particulier',
  entreprise: 'Entreprise',
} as const;

export const champs = {
  nom: 'Nom',
  type: 'Type de client',
  adresse: 'Adresse',
  ville: 'Ville',
  telephone: 'Téléphone',
  adresseElectronique: 'Adresse électronique',
  notes: 'Notes',
  facultatif: '(facultatif)',
} as const;

export const liste = {
  titre: 'Clients',
  ajouter: 'Ajouter un client',
  vide: "Vous n'avez encore aucun client. Ajoutez le premier : vous n'aurez plus à ressaisir ses coordonnées.",
  sansTelephone: 'Sans téléphone',
  chargement: 'Chargement des clients…',
} as const;

// Story 3.5 : chercher un client par une partie de son nom.
export const recherche = {
  libelle: 'Chercher un client',
  aucun: 'Aucun client ne porte ce nom.',
  creer: 'Créer un client',
  affinez: 'Plus de 50 clients correspondent : précisez le nom.',
} as const;

export const nouveau = {
  titre: 'Nouveau client',
  enregistrer: 'Enregistrer le client',
  nomObligatoire: 'Le nom est obligatoire.',
  annuler: 'Revenir à la liste',
} as const;

export const fiche = {
  titre: 'Fiche client',
  modifier: 'Modifier la fiche',
  retour: 'Tous mes clients',
  introuvable: "Ce client est introuvable : il n'existe pas, ou plus.",
  sansValeur: 'Non renseigné',
  chargement: 'Chargement de la fiche…',
} as const;

export const modification = {
  titre: 'Modifier un client',
  enregistrer: 'Enregistrer les modifications',
  annuler: 'Abandonner',
  conflit: "Cette fiche a été modifiée ailleurs pendant votre saisie : rien n'a été écrasé. Votre saisie est gardée ci-dessous ; la fiche en ligne est celle-ci :",
  reprendre: 'Repartir de la fiche en ligne',
  introuvable: "Ce client est introuvable : il n'existe pas, ou plus. Votre saisie n'a pas été enregistrée.",
} as const;

// Story 3.7 : retirer un client (le service choisit : archivé s'il figure sur un document, supprimé
// sinon), le rétablir ; la liste des clients archivés.
export const retrait = {
  retirer: 'Retirer ce client',
  question: (nom: string) => `Retirer « ${nom} » de vos clients ?`,
  explication: "S'il figure sur un devis ou un document, il sera archivé : ses documents ne changent pas et vous pourrez le rétablir. Sinon, sa fiche sera supprimée.",
  confirmer: 'Confirmer le retrait',
  garder: 'Garder ce client',
  supprime: 'Ce client a été supprimé : aucun document ne le citait.',
  archive: 'Ce client figure sur un document : il a été archivé. Ses documents ne changent pas.',
  conflit: "Cette fiche a été modifiée ailleurs entre-temps : rien n'a été fait. Voici la fiche en ligne.",
  enLectureSeule: (le: string) => `Client archivé le ${le} : sa fiche est en lecture seule et il n'est plus proposé pour un nouveau devis.`,
  retablir: 'Rétablir ce client',
  retabli: 'Ce client est de nouveau parmi vos clients.',
} as const;

export const archives = {
  titre: 'Clients archivés',
  lien: 'Clients archivés',
  vide: "Aucun client archivé.",
  archiveLe: (le: string) => `Archivé le ${le}`,
  retour: 'Tous mes clients',
} as const;

/** La date d'un archivage, en jour lisible (l'heure n'apporte rien au professionnel). */
export function jourArchive(instant: string): string {
  const [a, m, j] = instant.slice(0, 10).split('-');
  return `${j}/${m}/${a}`;
}
