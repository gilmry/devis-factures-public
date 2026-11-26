// Catalogue des textes de l'entreprise (story 2.1) : aucun texte affiché n'est écrit dans le
// balisage (contrôle T1 de verify). Les refus de saisie viennent du service (enveloppe unique, en
// français) ; ceux-ci couvrent ce que le service ne dit pas.
export const monEntreprise = {
  titre: 'Mon entreprise',
  intro: 'Saisie une fois, reprise sur vos devis et vos factures.',
  nom: "Nom de l'entreprise",
  forme: 'Forme (entreprise individuelle, société…)',
  activite: 'Activité',
  adresse: 'Adresse',
  ville: 'Ville',
  telephone: 'Téléphone',
  courriel: 'Adresse électronique',
  facultatif: 'Seul le nom est obligatoire.',
  enregistrer: 'Enregistrer',
  enregistre: 'Enregistré.',
  conflit:
    "Votre entreprise a été modifiée sur un autre appareil : rien n'a été écrasé, votre saisie est gardée ici. Choisissez ci-dessous la version à garder.",
  lien: 'Mon entreprise',
} as const;

// Story S4 : le bloc « logo » de « Mon entreprise ». Les refus (type, poids, fichier) viennent du
// service ; ceux-ci couvrent ce que le service ne dit pas.
export const logo = {
  titre: 'Logo',
  aide: 'PNG, JPEG ou WebP, 1 Mio au plus. Il figurera sur vos documents ; chaque document émis garde le logo du jour de son émission.',
  absent: 'Aucun logo pour le moment.',
  alt: "Logo de l'entreprise",
  deposer: 'Choisir une image',
  remplacer: 'Remplacer le logo',
  retirer: 'Retirer le logo',
  enregistre: 'Logo enregistré.',
  retire: 'Logo retiré.',
} as const;
