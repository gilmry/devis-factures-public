// Textes de l'envoi d'un devis et de son suivi (stories 4.7 à 4.9). Aucun terme de pays (FIS1) :
// ce que le devis porte (mentions, montants, référence) vient du service, selon le profil.

/** Le nom de chaque état d'un devis, tel que le service le rend. */
export const etatsDuDevis: Record<string, string> = {
  brouillon: 'Brouillon',
  envoye: 'Envoyé',
  accepte: 'Accepté',
  refuse: 'Refusé',
  annule: 'Annulé',
  converti: 'Transformé en facture',
};

export const envoi = {
  envoyer: 'Envoyer le devis',
  envoiEnCours: 'Envoi…',
  // Montré sur un brouillon : sans mot de référence ni de numéro (un brouillon n'en a aucun, parcours brouillon-devis).
  explication: 'L’envoi rend le devis officiel : son contenu est figé, il ne se modifie plus.',
  manquent: 'Ce devis ne peut pas encore être envoyé. Il manque :',
  completer: 'Compléter le devis',
  conflit: 'Ce devis a changé entre-temps (ou il est déjà envoyé) : rien n’a été envoyé. Relisez-le.',
  relire: 'Relire le devis',
  reference: 'Référence',
  emisLe: 'Envoyé le',
  expire: 'Expiré : sa date de validité est passée.',
  expireCourt: 'Expiré',
  fige: 'Ce devis est envoyé : son contenu est figé, il ne se modifie plus et ne se supprime plus.',
  montantsScelles: 'Calculés par le service à l’envoi, selon la règle de votre pays à cette date.',
} as const;

/** Story 4.8 et 4.9 : la réponse du client, l'annulation d'un devis envoyé. */
export const suivi = {
  reponseNotee: (sens: string, le: string) => `Réponse du client : ${sens}, notée le ${le}.`,
  /** Story 5.6 : la réponse a été donnée par le client lui-même, sur la page du lien, avec son code. */
  parLeLien: 'Donnée par le client sur la page du lien, avec le code reçu à son adresse électronique.',
  sens: { accepte: 'Accepté', refuse: 'Refusé' } as Record<string, string>,
  accepte: 'Le client accepte',
  refuse: 'Le client refuse',
  question: 'Le client a répondu ?',
  annuler: 'Annuler ce devis',
  annulerExplication: 'Annuler un devis envoyé par erreur : il reste consultable, il garde sa référence, il ne reçoit plus de réponse.',
  confirmer: 'Oui, annuler ce devis',
  renoncer: 'Non, le garder',
  enCours: 'Enregistrement…',
  annule: 'Ce devis est annulé : il reste consultable, sa référence est gardée.',
  expireSansReponse: 'Ce devis est expiré : sa réponse ne se note plus. Il peut encore être annulé.',
} as const;
