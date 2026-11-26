// Catalogue des textes des identifiants de l'entreprise et des références bancaires (story 2.4) :
// aucun texte affiché n'est écrit dans le balisage (contrôle T1 de verify). Aucun nom d'identifiant
// d'un pays n'est écrit ici : les types et leurs noms viennent du profil, par le service (FIS1).
export const identifiants = {
  titre: 'Mes identifiants',
  intro: 'Les identifiants que la règle de votre pays demande, saisis une fois et repris sur vos documents.',
  aucunType: 'La règle de votre pays ne prévoit aucun identifiant à déclarer.',
  obligatoireSur: 'Obligatoire sur :',
  facultatif: 'Facultatif.',
  chiffres: 'Chiffres seulement.',
  lettresEtChiffres: 'Lettres et chiffres seulement.',
  longueur: (min?: number | null, max?: number | null) =>
    min && max ? `De ${min} à ${max} caractères.` : min ? `Au moins ${min} caractères.` : max ? `Au plus ${max} caractères.` : '',
  references: 'Références bancaires',
  referencesIntro: 'Demandées par la règle de votre pays pour votre régime : banque et numéro de compte.',
  manquants: 'Il manque pour émettre :',
  enregistrer: 'Enregistrer mes identifiants',
  enregistre: 'Enregistré.',
  conflit: "Vos identifiants ont été modifiés ailleurs pendant votre saisie : rien n'a été écrasé. Votre saisie est gardée ci-dessous ; la version en ligne est celle-ci :",
  reprendre: 'Repartir de la version en ligne',
  aucun: 'Aucun',
} as const;

/** Le nom d'un type de document (clé générique du socle). */
export const documents: Record<string, string> = {
  devis: 'le devis',
  facture: 'la facture',
  facture_acompte: "la facture d'acompte",
  avoir: "l'avoir",
};
export const nomDuDocument = (cle: string) => documents[cle] ?? cle;

// Story 3.4 : les identifiants et les qualités d'un client, sur la page de modification de sa fiche.
export const identifiantsClient = {
  titre: 'Identifiants et qualités du client',
  intro: 'Ceux que la règle de votre pays prévoit pour ce client. Un identifiant vide n\'apparaît pas sur les documents.',
  aucunType: 'La règle de votre pays ne prévoit aucun identifiant pour ce client.',
  qualites: 'Qualités',
  qualitesIntro: 'Cochez ce qui vaut pour ce client : la règle de votre pays en dépend. Le service ne le déduit jamais.',
  enregistrer: 'Enregistrer les identifiants et les qualités',
  enregistre: 'Enregistré.',
  conflit: "Ces identifiants ont été modifiés ailleurs pendant votre saisie : rien n'a été écrasé. Votre saisie est gardée ci-dessous ; la version en ligne est celle-ci :",
  reprendre: 'Repartir de la version en ligne',
  aucune: 'Aucune',
} as const;
