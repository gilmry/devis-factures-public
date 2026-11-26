// Catalogue des textes de l'identité (stories 1.1 et suivantes) : aucun texte affiché n'est écrit
// dans le balisage (contrôle T1 de verify). Les messages d'erreur de saisie viennent du service
// (enveloppe unique, en français) ; ceux-ci couvrent ce que le service ne peut pas dire.
export const commun = {
  indisponible: 'Le service est momentanément indisponible. Réessayez dans un instant.',
  reseau: "Pas de réseau : rien n'est parti. Réessayez quand le réseau revient.",
} as const;

export const inscription = {
  titre: 'Créer un compte',
  intro: 'Donnez votre adresse électronique : vous y recevrez un lien pour choisir votre mot de passe.',
  adresse: 'Adresse électronique',
  envoyer: 'Recevoir le lien',
  perte: "Cette adresse sera la seule façon de retrouver l'accès à votre compte : choisissez-en une que vous consultez.",
  dejaUnCompte: "J'ai déjà un compte : me connecter",
} as const;

export const envoye = {
  titre: 'Message parti',
  message: 'Si cette adresse peut recevoir un compte, un message vient de partir.',
  suite: "Ouvrez le lien qu'il contient dans les 24 heures pour choisir votre mot de passe. S'il n'arrive pas, regardez dans les indésirables.",
  recommencer: 'Donner une autre adresse',
} as const;

export const confirmation = {
  titre: 'Choisir mon mot de passe',
  intro: 'Au moins 12 caractères. Une phrase facile à retenir convient très bien.',
  motDePasse: 'Mot de passe',
  valider: 'Créer mon compte',
  sansLien: 'Ouvrez le lien reçu par courriel pour choisir votre mot de passe.',
  perime: "Ce lien n'est plus valable : il a déjà servi, ou il a plus de 24 heures.",
  nouveauLien: 'Demander un nouveau lien',
} as const;

export const connexion = {
  titre: 'Se connecter',
  adresse: 'Adresse électronique',
  motDePasse: 'Mot de passe',
  seConnecter: 'Se connecter',
  refus: 'Adresse ou mot de passe incorrect.',
  verrou: "Trop d'essais : par sécurité, la connexion est suspendue quelques minutes. Réessayez plus tard.",
  champsVides: 'Donnez votre adresse et votre mot de passe.',
  finDeSession: 'Votre session a pris fin : reconnectez-vous. Rien n\'a été enregistré à moitié.',
  pasDeCompte: 'Créer un compte',
} as const;

export const monCompte = {
  titre: 'Mon compte',
  adresse: 'Adresse du compte',
  seDeconnecter: 'Se déconnecter',
} as const;

// Story 1.3 : mot de passe oublié, nouveau mot de passe par le lien, changer le sien.
export const motDePasseOublie = {
  titre: 'Mot de passe oublié',
  intro: 'Donnez l\'adresse de votre compte : vous y recevrez un lien pour choisir un nouveau mot de passe.',
  adresse: 'Adresse électronique',
  envoyer: 'Recevoir le lien',
  envoye: 'Si cette adresse a un compte, un message vient de partir.',
  suite: "Ouvrez le lien qu'il contient dans l'heure. S'il n'arrive pas, regardez dans les indésirables.",
  retour: 'Revenir à la connexion',
} as const;

export const nouveauMotDePasse = {
  titre: 'Nouveau mot de passe',
  intro: 'Au moins 12 caractères. Vos autres sessions seront fermées.',
  motDePasse: 'Nouveau mot de passe',
  valider: 'Enregistrer le mot de passe',
  sansLien: 'Ouvrez le lien reçu par courriel pour choisir votre nouveau mot de passe.',
  perime: "Ce lien n'est plus valable : il a déjà servi, ou il a plus d'une heure, ou un lien plus récent a été demandé.",
  nouveauLien: 'Demander un nouveau lien',
  fait: 'Votre mot de passe est changé. Connectez-vous avec le nouveau.',
  seConnecter: 'Se connecter',
} as const;

export const changerMotDePasse = {
  titre: 'Changer de mot de passe',
  actuel: 'Mot de passe actuel',
  nouveau: 'Nouveau mot de passe (12 caractères au moins)',
  valider: 'Changer le mot de passe',
  fait: 'Mot de passe changé. Vos autres sessions sont fermées.',
  champsVides: 'Donnez votre mot de passe actuel et le nouveau.',
  verrou: "Trop d'essais : par sécurité, le compte est suspendu quelques minutes. Réessayez plus tard.",
} as const;

export const connexionOubli = {
  lien: 'Mot de passe oublié ?',
} as const;

// Story 1.5 : récupérer une copie structurée de ses données (FR-005), depuis « Mon compte ».
export const mesDonnees = {
  titre: 'Mes données',
  intro:
    "Récupérez une copie de toutes vos données : votre entreprise, vos clients, vos prestations, vos brouillons et chaque document émis, avec son fichier PDF. Un seul fichier ZIP, lisible par d'autres logiciels.",
  bouton: 'Récupérer une copie de mes données',
  enCours: 'Préparation de la copie… Restez sur cette page.',
  prete: (nom: string) => `Copie prête : le fichier « ${nom} » est enregistré par votre navigateur.`,
  interrompue: "Le téléchargement a été interrompu : la copie n'est pas complète. Recommencez quand le réseau le permet.",
} as const;

// Story 1.6 : fermer son compte (FR-009 ; ADR-017), depuis « Mon compte ».
const dureeEnClair = (mois: number) => (mois % 12 === 0 ? `${mois / 12} an${mois / 12 > 1 ? 's' : ''}` : `${mois} mois`);
export const fermerCompte = {
  titre: 'Fermer mon compte',
  intro: "Vous cessez d'utiliser le service. Le service vous dit d'abord ce qui sera effacé et ce qui sera gardé.",
  ouvrir: 'Fermer mon compte…',
  definitif: 'La fermeture est définitive : un compte fermé ne se rouvre pas. Vous pourrez vous réinscrire ; ce sera un compte neuf, vide.',
  efface:
    'Seront effacés tout de suite : votre entreprise et son logo, vos clients (archivés compris), vos prestations, vos brouillons, les liens transmis à vos clients et vos messages en attente. Toutes vos sessions seront fermées.',
  garde: (n: number) =>
    n === 0 ? "Vous n'avez émis aucun document : rien ne sera gardé." : n === 1 ? 'Votre document émis sera gardé, inchangé.' : `Vos ${n} documents émis seront gardés, inchangés.`,
  duree: (mois: number) => `La durée de conservation fixée par votre pays est de ${dureeEnClair(mois)}, à compter de la dernière opération sur chaque document ; ils sont effacés ensuite.`,
  sansDuree: 'Votre pays ne fixe pas ici de durée de conservation : ils sont gardés sans échéance.',
  adresse: 'Votre adresse électronique est gardée avec eux, pour deux usages seulement : vous prévenir si un incident les touchait, et vous les remettre si vous les demandez.',
  copie: "Avant de fermer, récupérez une copie de vos données : ensuite, ce ne sera plus possible depuis l'application.",
  versCopie: 'Aller à « Mes données »',
  motDePasse: 'Pour confirmer, votre mot de passe actuel',
  confirmer: 'Fermer définitivement mon compte',
  renoncer: 'Garder mon compte',
  motDePasseVide: 'Donnez votre mot de passe actuel pour confirmer.',
  verrou: "Trop d'essais : par sécurité, le compte est suspendu quelques minutes. Réessayez plus tard.",
  ferme: 'Votre compte est fermé. Vos documents émis sont gardés ; tout le reste est effacé.',
} as const;
