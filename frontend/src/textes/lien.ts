// Textes du lien d'un devis remis au client (story 5.5). Aucun terme de pays (FIS1) : montants,
// référence et entreprise viennent du service, tels que le devis les a figés à l'envoi.

/** Côté professionnel : obtenir le lien d'un devis envoyé. */
export const obtenir = {
  titre: 'Lien pour le client',
  explication: 'Votre client ouvre le devis par ce lien, sans compte, jusqu’à sa date de validité.',
  obtenir: 'Obtenir le lien du devis',
  enCours: 'Préparation du lien…',
  libelle: 'Lien à transmettre au client',
  copier: 'Copier le lien',
  copie: 'Lien copié.',
  remplace: 'Ce lien remplace le précédent : l’ancien ne s’ouvre plus.',
  sansAdresse: 'Ce client n’a pas d’adresse électronique sur le devis : il ne pourra pas répondre par le lien. Notez vous-même sa réponse ici.',
} as const;

/** Côté client : la page du lien, ouverte sans compte. */
export const page = {
  titre: 'Votre devis',
  chargement: 'Ouverture du devis…',
  sansLien: 'Ce lien est incomplet. Ouvrez l’adresse reçue en entier, ou demandez un nouveau lien à votre interlocuteur.',
  introuvable: 'Ce lien ne mène à aucun devis : il est incomplet, ou un nouveau lien l’a remplacé. Demandez le dernier lien à votre interlocuteur.',
  de: (entreprise: string) => `Devis de ${entreprise}`,
  reference: 'Référence',
  emisLe: 'Envoyé le',
  pour: 'Pour',
  validite: 'Valable jusqu’au',
  sansValidite: 'Sans date de validité',
  lignes: 'Ce qui est proposé',
  prix: 'Prix unitaire',
  remise: 'Remise',
  net: 'Montant',
  notes: 'Notes',
  conditions: 'Conditions',
  montants: 'Montants',
  etats: {
    accepte: 'Ce devis est accepté : il n’attend plus de réponse.',
    refuse: 'Ce devis est refusé : il n’attend plus de réponse.',
    annule: 'Ce devis est annulé par l’entreprise : il n’attend plus de réponse.',
    expire: 'Ce devis est expiré : sa date de validité est passée, il n’attend plus de réponse.',
  } as Record<string, string>,
} as const;

/** Côté client : répondre au devis par le lien, avec le code reçu par courriel (story 5.6). */
export const reponse = {
  titre: 'Votre réponse',
  explication: 'Pour accepter ou refuser ce devis, demandez un code : il part à votre adresse électronique, celle que porte le devis.',
  demander: 'Recevoir un code par courriel',
  redemander: 'Recevoir un nouveau code',
  enCours: 'Envoi du code…',
  envoye: (minutes: number) => `Un code vient de partir à votre adresse électronique. Il vaut ${minutes} minutes.`,
  code: 'Code reçu par courriel (6 chiffres)',
  accepter: 'Accepter le devis',
  refuser: 'Refuser le devis',
  reponseEnCours: 'Envoi de votre réponse…',
  merci: {
    accepte: 'Merci : votre acceptation est enregistrée. L’entreprise la voit dès maintenant.',
    refuse: 'Votre refus est enregistré. L’entreprise le voit dès maintenant.',
  } as Record<string, string>,
} as const;

/** Côté professionnel : le lien de consultation d'une facture émise ou d'un avoir (story 5.7). */
export const consultation = {
  titre: 'Lien de consultation pour le client',
  explication: 'Votre client ouvre le document par ce lien, sans compte, et en télécharge le fichier. Le lien vaut jusqu’au jour indiqué ; vous pouvez le retirer à tout moment.',
  laFacture: 'La facture',
  lAvoir: (reference: string) => (reference ? `L’avoir ${reference}` : 'L’avoir'),
  aucun: 'Aucun lien en cours.',
  enCoursJusquAu: (le: string) => `Un lien est en cours, valable jusqu’au ${le}.`,
  perime: (le: string) => `Le lien n’est plus valable depuis le ${le} : il ne s’ouvre plus.`,
  obtenir: 'Obtenir le lien',
  redemander: 'Obtenir un nouveau lien',
  enCours: 'Préparation du lien…',
  retirer: 'Retirer le lien',
  retire: 'Le lien est retiré : il ne s’ouvre plus.',
  libelle: 'Lien à transmettre au client',
  copier: 'Copier le lien',
  copie: 'Lien copié.',
  remplace: (le: string) => `Ce lien vaut jusqu’au ${le}. Il remplace le précédent : l’ancien ne s’ouvre plus. Il n’est montré qu’ici : copiez-le maintenant.`,
} as const;

/** Côté client : la page du lien de consultation, ouverte sans compte (story 5.7). */
export const documentParLien = {
  titre: 'Votre document',
  chargement: 'Ouverture du document…',
  sansLien: 'Ce lien est incomplet. Ouvrez l’adresse reçue en entier, ou demandez un nouveau lien à votre interlocuteur.',
  introuvable: 'Ce lien ne mène à aucun document : il est incomplet, il a été retiré ou remplacé, ou sa durée est passée. Demandez un nouveau lien à votre interlocuteur.',
  de: (entreprise: string) => `Document de ${entreprise}`,
  reference: 'Référence',
  emisLe: 'Date',
  pour: 'Pour',
  corrige: 'Facture corrigée',
  corrigeDu: (reference: string, le: string) => (le ? `${reference} du ${le}` : reference),
  motif: 'Motif',
  lignes: 'Détail',
  prix: 'Prix unitaire',
  remise: 'Remise',
  net: 'Montant',
  montants: 'Montants',
  mentions: 'Mentions',
  notes: 'Notes',
  conditions: 'Conditions',
  avoirs: (n: number) =>
    n === 1 ? 'Un avoir a été émis sur cette facture depuis : il la corrige en tout ou en partie. Demandez-le à votre interlocuteur.' : `${n} avoirs ont été émis sur cette facture depuis : ils la corrigent en tout ou en partie. Demandez-les à votre interlocuteur.`,
  valableJusquAu: (le: string) => `Ce lien vaut jusqu’au ${le}.`,
  telecharger: 'Télécharger le document (PDF)',
  enCours: 'Préparation du fichier…',
  pret: (nom: string) => `Le fichier « ${nom} » est prêt : votre navigateur l’enregistre.`,
  trop: 'Ce document a été téléchargé trop souvent par ce lien aujourd’hui. Réessayez demain, ou demandez un nouveau lien à votre interlocuteur.',
  tropLourd: 'Le fichier de ce document dépasse la taille permise : demandez-le à votre interlocuteur.',
} as const;
