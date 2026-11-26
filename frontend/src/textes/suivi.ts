// Catalogue des textes du suivi des documents émis (story 7.2) : aucun texte affiché n'est écrit dans
// le balisage (contrôle T1 de verify).
export const suivi = {
  titre: 'Mes documents émis',
  lien: 'Suivre mes documents émis',
  chargement: 'Chargement des documents…',
  vide: "Aucun document émis pour le moment : un devis envoyé apparaîtra ici, avec son état.",
  aucunFiltre: 'Aucun document ne correspond à ce filtre.',
  filtreType: 'Type de document',
  filtreEtat: 'État',
  tous: 'Tous',
  leverFiltre: 'Voir tous les documents',
  sansClient: 'Sans client',
  emisLe: 'émis le',
  validite: "valable jusqu'au",
  resteDu: 'reste dû',
} as const;

export const typesDeDocument: Record<string, string> = {
  devis: 'Devis',
  facture: 'Facture',
  facture_acompte: "Facture d'acompte",
  avoir: 'Avoir',
};

export const etatsDuSuivi: Record<string, string> = {
  emis: 'Émis',
  envoye: 'Envoyé',
  accepte: 'Accepté',
  refuse: 'Refusé',
  expire: 'Expiré',
  annule: 'Annulé',
  converti: 'Converti en facture',
  // Story 6.7 : l'état de paiement d'une facture, déduit par le service.
  non_payee: 'Non payée',
  payee_en_partie: 'Payée en partie',
  payee: 'Payée',
};

// Story 7.3 : les sommes en jeu. Aucun montant ni aucune monnaie ici : tout vient du service.
export const sommes = {
  titre: 'Les sommes en jeu',
  lien: 'Voir les sommes en jeu',
  chargement: 'Calcul des sommes…',
  resteAEncaisser: 'Reste à encaisser',
  devisSansReponse: 'Devis envoyés sans réponse (à part)',
  factures: (n: number) => (n === 0 ? 'aucune facture' : n === 1 ? 'une facture' : `${n} factures`),
  devis: (n: number) => (n === 0 ? 'aucun devis' : n === 1 ? 'un devis' : `${n} devis`),
  rien: 'Rien n’est en jeu pour le moment : aucune facture à encaisser, aucun devis en attente de réponse.',
  laissesDeCote: (n: number) =>
    n === 1
      ? 'Un document est laissé de côté : sa somme dépend d’une valeur que la règle de votre pays ne renseigne pas encore, ou elle est dans une autre monnaie.'
      : `${n} documents sont laissés de côté : leur somme dépend d’une valeur que la règle de votre pays ne renseigne pas encore, ou elle est dans une autre monnaie.`,
  sansMonnaie: 'Choisissez votre pays pour voir les sommes.',
  versSuivi: 'Suivre mes documents émis',
} as const;
