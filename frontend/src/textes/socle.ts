// Catalogue des textes du socle (S0.7) : aucun texte affiché n'est écrit dans le balisage, il vient
// d'un catalogue par domaine (architecture, Couche 4, « Textes » ; Q8 sur les langues reste ouverte).
export const produit = 'Devis-Factures';

export const navigation = {
  libelle: 'Navigation principale',
  evitement: 'Aller au contenu',
  // Un lien par écran livré : ce qui attend n'apparaît pas (PRD, H5). Chaque story d'écran ajoute le sien.
  liens: [
    { cle: 'accueil', libelle: 'Accueil', href: '/app/' },
    { cle: 'devis', libelle: 'Devis', href: '/app/devis/' },
    { cle: 'clients', libelle: 'Clients', href: '/app/clients/' },
    { cle: 'compte', libelle: 'Mon compte', href: '/app/compte/' },
  ],
} as const;

export const accueil = {
  titre: 'Accueil',
  intro: 'Préparez vos devis et vos factures depuis votre téléphone.',
} as const;

export const introuvable = {
  titre: 'Page introuvable',
  message: "Cette page n'existe pas, ou plus.",
  retour: "Revenir à l'accueil",
} as const;

// Story S6 : sans réseau (ADR-009, point 1).
export const horsReseau = {
  bandeau: 'Hors réseau',
  donnees: "Il faut du réseau pour voir cette page : ses données sont en ligne, et rien n'en est gardé sur ce téléphone. Elle s'affichera dès que le réseau reviendra.",
  nonGardee: {
    titre: 'Page non gardée',
    message: "Cette page n'est pas gardée sur ce téléphone. Il faut du réseau pour l'ouvrir.",
    retour: "Revenir à l'accueil",
  },
} as const;
