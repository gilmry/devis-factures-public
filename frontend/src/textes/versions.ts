// Catalogue des textes du choix entre deux versions (story S1) : aucun texte affiché n'est écrit dans
// le balisage (contrôle T1 de verify).
export const versions = {
  intro: "Cette donnée a été modifiée ailleurs pendant votre saisie : rien n'a été écrasé. Voici les deux versions entières ; gardez celle que vous voulez.",
  identiques: 'Les deux versions sont identiques.',
  mienne: 'Ma version',
  enLigne: 'La version en ligne',
  vide: '(vide)',
  garderLaMienne: 'Garder ma version',
  garderEnLigne: 'Garder la version en ligne',
  revenir: 'Revenir à ma saisie',
  gardeeEnLigne: 'La version en ligne est gardée : votre saisie est abandonnée, rien n’a changé en ligne.',
  supprimeAilleurs: "Ce devis a été supprimé ailleurs pendant votre saisie : votre saisie n'a pas été enregistrée. Vous pouvez le recréer tel que vous l'avez saisi, ou abandonner.",
  recreer: 'Le recréer',
  abandonner: 'Abandonner',
} as const;
