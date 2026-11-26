// Catalogue des textes du pays, du régime et des déclarations (story 2.2) : aucun texte affiché
// n'est écrit dans le balisage (contrôle T1 de verify). Aucun nom de pays, de régime ou de
// déclaration n'est écrit ici : ils viennent du profil, par le service (FIS1).
export const reglage = {
  titre: 'Mon pays et mon régime',
  intro: 'Vos documents porteront ce que la règle de votre pays demande. Le service ne déduit jamais votre régime : vous le choisissez.',
  sansEntreprise: "Enregistrez d'abord l'identité de votre entreprise ci-dessus (son nom suffit), puis choisissez votre pays et votre régime.",
  choisirMaintenant: 'Choisir mon pays et mon régime',
  pays: 'Pays',
  choisir: 'Choisir…',
  regime: 'Régime',
  declarations: 'Déclarations',
  declarationsIntro: 'Cochez ce qui vous concerne : la règle de votre pays en dépend.',
  enregistrer: 'Enregistrer mon pays et mon régime',
  enregistre: 'Enregistré. Le régime choisi vaut pour les documents émis ensuite.',
  conflit: "Votre pays ou votre régime a été modifié ailleurs pendant votre saisie : rien n'a été écrasé. Votre choix est gardé ci-dessous ; la version en ligne est celle-ci :",
  reprendre: 'Repartir de la version en ligne',
  aucun: 'Aucun',
  chargement: 'Chargement…',
} as const;

/** Le nom d'affichage d'un régime, avec ses autres noms s'il en a. */
export function nomDuRegime(r: { nom: string; synonymes: string[] }): string {
  return r.synonymes.length ? `${r.nom} (${r.synonymes.join(', ')})` : r.nom;
}
