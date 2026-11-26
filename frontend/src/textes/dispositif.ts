// Catalogue des textes de la page « Le service et votre pays » (story 6.10) : aucun texte affiché
// n'est écrit dans le balisage (contrôle T1 de verify). L'avertissement lui-même n'est **jamais**
// écrit ici : c'est un texte du profil, rendu par le service et montré tel quel (FIS1, R1).
export const dispositif = {
  titre: 'Le service et votre pays',
  intro: "Ce que le service sait du dispositif d'émission des factures de votre pays, et ce qu'il vous dit avant chaque facture.",
  etat: 'État du dispositif',
  avertissement: 'Avant chaque facture, facture d\'acompte ou avoir',
  sansPays: "Choisissez d'abord votre pays dans « Mon entreprise » : l'état du dispositif en dépend.",
  sansAvertissement: "Aucun avertissement n'est montré avant vos factures à ce jour.",
  sansEntreprise: "Décrivez d'abord votre entreprise dans « Mon entreprise ».",
  chargement: 'Chargement…',
  lien: 'Le service et votre pays',
} as const;

/** Le nom d'affichage d'un état du dispositif (clé du socle, ADR-016, point 6). */
export const etats: Record<string, string> = {
  sans_objet: 'Sans objet à ce jour',
  requis_non_raccorde: 'Requis, non raccordé : le service ne transmet rien à l\'administration',
  raccorde: 'Raccordé',
};
