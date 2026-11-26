// Catalogue des textes de l'attente sur l'appareil (stories 4.3, S2 et 4.10 ; ADR-009) : aucun texte
// affiché n'est écrit dans le balisage (contrôle T1 de verify).
export const attente = {
  titre: 'Pas encore en ligne',
  pasEncore: 'Pas encore en ligne',
  intro: 'Gardé sur ce téléphone : il partira tout seul quand le réseau reviendra, le service ouvert.',
  refuse: 'Refusé par le service',
  retirer: 'Retirer de ce téléphone',
  devis: (resume: string) => (resume ? `Devis « à rattacher » : ${resume}` : 'Devis « à rattacher », sans ligne'),
  client: (nom: string) => `Client : ${nom}`,
  // Motifs dits par l'appareil quand le service ne peut pas les dire.
  sansPays: "Choisissez d'abord votre pays dans « Mon entreprise » : la monnaie des prix en vient. Ce devis reste sur ce téléphone.",
  dejaLaDevis: 'Un autre brouillon porte déjà cet identifiant, avec un autre contenu : ce devis reste sur ce téléphone.',
  dejaLaClient: 'Une autre fiche porte déjà cet identifiant, avec un autre contenu : cette fiche reste sur ce téléphone.',
  clientIntrouvable: "Le client choisi est introuvable : il n'existe pas, ou plus. Ce devis reste sur ce téléphone.",
  impossible: "Ce téléphone n'a pas pu le garder (mémoire pleine, ou stockage refusé) : rien n'est gardé. Gardez votre saisie à l'écran et réessayez avec du réseau.",
  compteInconnu: "Ce téléphone ne sait pas encore pour quel compte garder ce brouillon : ouvrez le service une fois avec du réseau.",
} as const;

// Story 4.3 : le nouveau devis sans réseau.
export const sansReseau = {
  intro: 'Sans réseau : ce devis est préparé sans client, et gardé sur ce téléphone. Vous le rattacherez à un client une fois en ligne.',
  montants: 'Les montants seront calculés par le service une fois en ligne. Le traitement de taxe se choisit en ligne.',
  prix: 'Dans la monnaie de votre pays, posée par le service au retour du réseau.',
  garde: 'Devis gardé sur ce téléphone : pas encore en ligne. Il partira tout seul quand le réseau reviendra.',
  gardeClient: 'Fiche gardée sur ce téléphone : pas encore en ligne. Elle partira toute seule quand le réseau reviendra.',
  autre: 'Préparer un autre devis',
  autreClient: 'Ajouter un autre client',
  designation: (rang: number) => `Ligne ${rang} : la désignation est obligatoire.`,
  quantite: (rang: number) => `Ligne ${rang} : la quantité doit être un nombre plus grand que zéro (par exemple 2 ou 2,5).`,
} as const;

// Story 4.10 : se déconnecter avec un élément pas encore en ligne.
export const deconnexion = {
  question: (n: number) => (n === 1
    ? "Un élément n'est pas encore en ligne. Si vous vous déconnectez maintenant, il sera effacé de ce téléphone."
    : `${n} éléments ne sont pas encore en ligne. Si vous vous déconnectez maintenant, ils seront effacés de ce téléphone.`),
  attendre: "Attendre leur envoi, puis me déconnecter",
  confirmer: 'Me déconnecter et les effacer',
  rester: 'Rester connecté',
  attente: 'Envoi en cours…',
  restent: "Ils n'ont pas pu partir : voyez le motif dans « Pas encore en ligne ».",
} as const;
