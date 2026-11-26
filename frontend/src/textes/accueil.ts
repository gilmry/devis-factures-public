// Catalogue des textes de l'accueil (story 7.1) : aucun texte affiché n'est écrit dans le balisage
// (contrôle T1 de verify).
export const accueil = {
  nouveauDevis: 'Nouveau devis',
  nouveauClient: 'Nouveau client',
  guideTitre: 'Pour bien démarrer',
  guideIntro: 'Quelques gestes, une fois pour toutes : vos devis porteront ce que vous aurez décrit.',
  decrireEntreprise: 'Décrire mon entreprise',
  choisirPays: 'Choisir mon pays et mon régime',
  ajouterClient: 'Ajouter un client',
  devisTitre: 'Mes derniers devis',
  devisVide: 'Aucun devis pour le moment.',
  tousLesDevis: 'Tous mes devis',
  clientsTitre: 'Mes derniers clients',
  clientsVide: 'Aucun client pour le moment.',
  tousLesClients: 'Tous mes clients',
  chargement: 'Chargement…',
  // Story 7.4 : ce qui attend une action, et les documents émis récents.
  attenteTitre: 'Devis qui attendent une réponse',
  attenteAutres: (n: number) => (n === 1 ? 'Un autre attend aussi : tout voir' : `${n} autres attendent aussi : tout voir`),
  valableJusquau: (date: string) => `valable jusqu'au ${date}`,
  sansValidite: 'sans date de validité',
  documentsTitre: 'Mes derniers documents émis',
  tousLesDocuments: 'Tous mes documents émis',
  // Story 6.7 : les factures à encaisser.
  encaisserTitre: 'Factures à encaisser',
  encaisserAutres: (n: number) => (n === 1 ? 'Une autre est à encaisser : tout voir' : `${n} autres sont à encaisser : tout voir`),
  resteDu: (montant: string) => `reste dû ${montant}`,
} as const;
