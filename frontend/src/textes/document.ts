// Textes du document présentable d'un devis envoyé (stories 5.1 à 5.4). Aucun terme de pays (FIS1) :
// le fichier est fabriqué par le service depuis le contenu figé à l'envoi.

export const document = {
  titre: 'Document à remettre',
  explication: 'Le service fabrique le document depuis le contenu figé à l’envoi : identité de l’entreprise et du client, lignes, montants, mentions, logo de l’envoi.',
  obtenir: 'Obtenir le document (PDF)',
  enCours: 'Préparation du document…',
  obtenu: (nom: string) => `Document prêt : ${nom}`,
  trop: 'Ce document dépasse la taille permise : il n’est pas fabriqué. Raccourcissez-le, ou signalez-le.',
  brouillon: 'Un brouillon n’a pas de document à remettre : envoyez d’abord le devis.',
  // Story 5.2 : imprimer le document, ouvert seul, sans les menus du service.
  imprimer: 'Imprimer',
  imprimerAide: 'Le document s’ouvre seul, dans un nouvel onglet : imprimez-le depuis cet onglet.',
  ouvertureBloquee: 'Le navigateur a bloqué l’ouverture du document : autorisez les fenêtres de ce service, ou obtenez le document puis imprimez le fichier.',
  // Story 5.3 : un fichier à envoyer soi-même, partagé depuis le téléphone ou enregistré.
  partager: 'Partager le fichier',
  partage: 'Fichier transmis.',
  enregistre: (nom: string) => `Ce navigateur ne sait pas partager un fichier : il a été enregistré (${nom}). Joignez-le à votre message.`,
} as const;

/** Story 5.4 : envoyer le devis par courriel depuis le service, le fichier en pièce jointe. */
export const remise = {
  titre: 'Envoi par courriel',
  explication: 'Le service envoie au client, à l’adresse de sa fiche, un message qui porte le document en pièce jointe, sans lien. Ses réponses arrivent à l’adresse de votre compte. Le prestataire d’envoi voit le contenu du document.',
  envoyer: 'Envoyer au client par courriel',
  enCours: 'Envoi en cours…',
  demande: 'Envoi demandé : le message part dans l’instant.',
  tropDEnvois: 'Ce devis a déjà été envoyé plusieurs fois dans l’heure : réessayez plus tard.',
  aucune: 'Aucun envoi par courriel pour l’instant.',
  relire: 'Voir où en sont les envois',
  ficheClient: 'Renseigner l’adresse sur la fiche du client',
  etats: { en_attente: 'en attente', faite: 'envoyé', echouee: 'abandonné' } as Record<string, string>,
  ligne: (destinataire: string, etat: string) => `${destinataire} : ${etat}`,
  le: (moment: string) => `le ${moment}`,
  raisons: { 'fichier-trop-lourd': 'le document dépasse la taille permise', 'document-non-emis': 'le document n’est pas émis' } as Record<string, string>,
} as const;

/** Story 6.11 : les mêmes voies pour une facture émise ; seuls ces textes diffèrent. */
export const documentFacture = {
  explication: 'Le service fabrique la facture depuis le contenu figé à l’émission : identité de l’entreprise et du client, lignes, montants, mentions de votre pays, logo de l’émission.',
  brouillon: 'Un brouillon de facture n’a pas de document à remettre : émettez d’abord la facture.',
} as const;

export const remiseFacture = {
  tropDEnvois: 'Cette facture a déjà été envoyée plusieurs fois dans l’heure : réessayez plus tard.',
} as const;
