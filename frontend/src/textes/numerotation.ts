// Catalogue des textes de la zone « numérotation » de « Mon entreprise » (story 2.3) : aucun texte
// affiché n'est écrit dans le balisage (contrôle T1 de verify). Aucune règle d'un pays n'est écrite
// ici : ce qui se règle vient du profil, par le service (FIS1).
export const numerotation = {
  titre: 'Numérotation',
  intro: "Le service numérote vos documents lui-même, sans trou ni doublon, dans l'ordre des dates. Personne ne choisit un numéro.",
  sansPays: "Choisissez d'abord votre pays ci-dessus : la forme de vos numéros en dépend.",
  fixe: 'La règle de votre pays ne permet aucun réglage : une suite par type de document, sans remise à zéro.',
  reglable: 'La règle de votre pays vous permet de donner un préfixe à chaque type de document. Un nouveau préfixe ouvre une nouvelle suite, qui commence à 1 ; les documents déjà émis gardent leur numéro.',
  prefixe: 'Préfixe',
  prefixeAide: 'De 1 à 8 caractères : lettres capitales, chiffres, tiret, barre oblique ou point ; pas de chiffre à la fin. Vide : pas de préfixe.',
  exemples: 'Premiers numéros',
  suite: '…',
  enregistrer: 'Enregistrer ma numérotation',
  enregistre: 'Enregistré. La numérotation vaut pour les documents émis ensuite.',
  conflit: "Votre numérotation a été modifiée ailleurs pendant votre saisie : rien n'a été écrasé. Voici la version en ligne ; repartez d'elle pour enregistrer de nouveau.",
  reprendre: 'Repartir de la version en ligne',
  chargement: 'Chargement…',
} as const;

/** Le nom d'affichage d'un type de document (clé du socle). */
export const types: Record<string, string> = {
  devis: 'Devis',
  facture: 'Factures',
  facture_acompte: "Factures d'acompte",
  avoir: 'Avoirs',
};
