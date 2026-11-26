// Catalogue des textes des devis (stories 4.1 et 4.2) : aucun texte affiché n'est écrit dans le
// balisage (contrôle T1 de verify). Les refus de saisie viennent du service (enveloppe unique, en
// français, la ligne nommée par son rang) ; ceux-ci couvrent ce que le service ne peut pas dire.
export const champs = {
  client: 'Client',
  sansClient: 'Aucun pour le moment (à rattacher)',
  lignes: 'Ce que je propose',
  designation: 'Désignation',
  quantite: 'Quantité',
  unite: 'Unité',
  validite: 'Valable jusqu’au',
  notes: 'Notes',
  conditions: 'Conditions',
  facultatif: '(facultatif)',
  // Story 4.4 : prix unitaire hors taxe et remise en montant, dans la monnaie de mon pays.
  prix: 'Prix unitaire hors taxe',
  remise: 'Remise (en montant)',
  nonRenseigne: 'Prix non renseigné',
  enMonnaie: (code: string) => `En ${code}.`,
  // Story 4.5 : traitement de taxe et nature de l'opération, parmi ceux que la règle de mon pays offre.
  traitement: 'Traitement de taxe',
  nature: "Nature de l'opération",
  nonRenseigneChoix: 'Non renseigné',
  traitementImpossible: "Le traitement de cette ligne n'est plus offert à votre régime : choisissez-le de nouveau.",
  texteLibre: "Ce texte n'est pas contrôlé par le service : il ne doit rien contenir de ce que votre régime interdit.",
} as const;

/** Une nature d'opération du profil n'a pas de libellé : sa clé, écrite en mots. */
export const nomDeNature = (cle: string) => cle.replaceAll('_', ' ');

export const etats = {
  brouillon: 'Brouillon',
  aRattacher: 'À rattacher',
} as const;

export const nouveau = {
  titre: 'Nouveau devis',
  ajouterLigne: 'Ajouter une ligne',
  retirer: 'Retirer',
  monter: 'Monter',
  descendre: 'Descendre',
  ligne: 'Ligne',
  aucuneLigne: 'Aucune ligne pour le moment : ajoutez ce que vous proposez, ou enregistrez et complétez plus tard.',
  enregistrer: 'Enregistrer le brouillon',
  annuler: 'Abandonner',
  aucunClient: "Vous n'avez encore aucun client. Ajoutez-en un, ou continuez sans client : le devis sera « à rattacher ».",
  ajouterClient: 'Ajouter un client',
  validitePassee: 'Cette date de validité est déjà passée. Le brouillon peut être enregistré ainsi.',
  clientIntrouvable: "Le client choisi est introuvable : il n'existe pas, ou plus. Choisissez-en un autre, ou continuez sans client.",
  dejaEnregistre: 'Ce brouillon a déjà été enregistré avec un autre contenu : ouvrez-le pour le compléter.',
  ouvrir: 'Ouvrir le brouillon',
  chargementClients: 'Chargement des clients…',
} as const;

// Story 3.6 : créer un client sans quitter le brouillon.
export const panneau = {
  ouvrir: 'Nouveau client',
  titre: 'Nouveau client',
  intro: 'Votre devis reste tel que vous l’avez saisi : le client créé lui sera rattaché.',
  enregistrer: 'Enregistrer le client et le rattacher',
  abandonner: 'Revenir au devis',
} as const;

export const modification = {
  titre: 'Modifier un devis',
  enregistrer: 'Enregistrer les modifications',
  conflit: "Ce devis a été modifié ailleurs pendant votre saisie : rien n'a été écrasé. Votre saisie est gardée ci-dessous ; la version en ligne est celle-ci :",
  reprendre: 'Repartir de la version en ligne',
  sansLigne: 'Aucune ligne',
  introuvable: "Ce devis est introuvable : il a été supprimé, ou n'existe pas. Votre saisie n'a pas été enregistrée.",
  retour: 'Tous mes devis',
} as const;

export const liste = {
  titre: 'Devis',
  nouveau: 'Nouveau devis',
  vide: "Vous n'avez encore aucun devis. Préparez le premier : il restera un brouillon tant que vous ne l'envoyez pas.",
  chargement: 'Chargement des devis…',
  creeLe: 'Créé le',
  lignes: (n: number) => (n === 0 ? 'aucune ligne' : n === 1 ? '1 ligne' : `${n} lignes`),
} as const;

export const suppression = {
  supprimer: 'Supprimer ce brouillon',
  question: 'Supprimer ce brouillon ? Il ne pourra plus être ouvert.',
  confirmer: 'Oui, supprimer',
  garder: 'Non, le garder',
  conflit: "Ce devis a été modifié ailleurs entre-temps : rien n'a été supprimé. Relisez-le avant de décider.",
  relire: 'Relire le devis',
} as const;

export const fiche = {
  titre: 'Devis',
  etat: 'État',
  client: 'Client',
  aRattacher: 'À rattacher : aucun client choisi',
  sansValidite: 'Aucune date de validité',
  sansValeur: 'Non renseigné',
  aucuneLigne: 'Aucune ligne pour le moment.',
  introuvable: "Ce devis est introuvable : il n'existe pas, ou plus.",
  chargement: 'Chargement du devis…',
  retour: 'Tous mes devis',
  nouveau: 'Préparer un autre devis',
  modifier: 'Modifier le devis',
} as const;

const MOIS = ['janvier', 'février', 'mars', 'avril', 'mai', 'juin', 'juillet', 'août', 'septembre', 'octobre', 'novembre', 'décembre'];

/** Une date AAAA-MM-JJ, à la française (« 31 décembre 2026 ») : c'est un jour, sans fuseau. Les
 *  noms des mois sont au catalogue (la langue est une affaire de textes, Q8), pas pris au navigateur. */
export function dateLongue(jour: string): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(jour);
  if (!m || Number(m[2]) < 1 || Number(m[2]) > 12) return jour;
  const j = Number(m[3]);
  return `${j === 1 ? '1er' : j} ${MOIS[Number(m[2]) - 1]} ${m[1]}`;
}

/** Un horodatage du service, réduit à son jour (temps universel), à la française. */
export function jourDe(horodatage: string): string {
  return dateLongue(horodatage.slice(0, 10));
}

// Stories 4.6 et 4.11 : les montants d'un devis, calculés par le service seul, dits « indicatifs ».
export const montants = {
  titre: 'Montants',
  indicatif: 'Indicatifs : calculés par le service selon la règle de votre pays, ils sont recalculés à l’envoi du devis.',
  ligne: (n: number) => `Ligne ${n}`,
  totalHorsTaxe: 'Total hors taxe',
  taxeAuTaux: (libelle: string, taux: string) => `${libelle} (${taux.replace('.', ',')} %)`,
  totalToutesTaxes: 'Total toutes taxes',
  totalDu: 'Total dû',
  netAPayer: 'Net à payer attendu',
  nonCalcule: 'Non calculé',
  manquent: 'Les montants ne sont pas encore calculés. Il manque :',
  // Story 4.11 : exclusions et dispenses déclarées pour ce document.
  exclusions: 'Exclusions et dispenses',
  exclusionsIntro: 'Ce que la règle de votre pays vous permet de déclarer pour ce document. Le service le garde tel quel et ne le vérifie pas.',
  sorte: (sorte: string, libelle: string) => (sorte === 'dispense' ? `Dispense : ${libelle}` : `Exclusion : ${libelle}`),
  motif: 'Ce qui la motive',
} as const;

/** Story 4.12 : refaire un devis à partir de celui-ci ; ce qui n'a pas été repris. */
export const refaire = {
  titre: 'Refaire un devis à partir de celui-ci',
  explication: 'Un nouveau brouillon reprend ses lignes, ses notes et ses conditions, sans client ni date de validité ; ses montants sont calculés avec les règles d’aujourd’hui. Ce devis ne change pas.',
  bouton: 'Refaire un devis',
  enCours: 'Préparation du nouveau brouillon…',
  enLigneSeulement: 'Refaire un devis se fait en ligne : le devis d’origine se lit sur le service.',
  introuvable: 'Ce devis n’existe plus : il ne peut pas servir de modèle.',
  avertissement: 'Ce brouillon vient d’être refait. Certaines valeurs du devis d’origine n’ont pas été reprises :',
} as const;

/** Clé de session où l'écran garde, le temps d'ouvrir le nouveau brouillon, ce qui n'a pas été repris. */
export const CLE_AVERTISSEMENTS = 'df-refait-';
