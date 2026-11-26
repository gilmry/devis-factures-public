// Catalogue des textes des factures (stories 6.2, 6.1, 6.3) : aucun texte affiché n'est écrit dans
// le balisage (contrôle T1 de verify). Le brouillon de facture reprend les écrans du brouillon de
// devis (`textes/devis`) ; seuls les textes qui nomment la facture ou l'échéance sont ici.
import { champs as champsDevis, fiche as ficheDevis, modification as modificationDevis, nouveau as nouveauDevis } from './devis';

export const champs = {
  ...champsDevis,
  validite: 'À payer au plus tard le',
} as const;

export const nouvelle = {
  ...nouveauDevis,
  titre: 'Nouvelle facture',
  aucuneLigne: 'Aucune ligne pour le moment : ajoutez ce que vous facturez, ou enregistrez et complétez plus tard.',
  aucunClient: "Vous n'avez encore aucun client. Ajoutez-en un, ou continuez sans client : la facture sera « à rattacher » et ne pourra pas être émise ainsi.",
  validitePassee: "Cette date d'échéance est déjà passée. Le brouillon peut être enregistré ainsi.",
  dejaEnregistre: 'Ce brouillon de facture a déjà été enregistré avec un autre contenu : ouvrez-le pour le compléter.',
} as const;

export const modification = {
  ...modificationDevis,
  titre: 'Modifier une facture',
  conflit: "Cette facture a été modifiée ailleurs pendant votre saisie : rien n'a été écrasé. Votre saisie est gardée ci-dessous ; la version en ligne est celle-ci :",
  introuvable: "Cette facture est introuvable : elle a été supprimée, ou n'existe pas. Votre saisie n'a pas été enregistrée.",
  retour: 'Toutes mes factures',
} as const;

export const liste = {
  titre: 'Factures',
  nouvelle: 'Nouvelle facture',
  vide: "Vous n'avez encore aucune facture. Préparez la première : elle restera un brouillon tant que vous ne l'émettez pas.",
  chargement: 'Chargement des factures…',
  creeLe: 'Créée le',
  echeance: 'à payer le',
  devis: 'Mes devis',
} as const;

export const etatsDeLaFacture: Record<string, string> = {
  brouillon: 'Brouillon',
  emise: 'Émise',
  envoyee: 'Envoyée',
};

export const fiche = {
  ...ficheDevis,
  titre: 'Facture',
  sansValidite: "Aucune date d'échéance",
  introuvable: "Cette facture est introuvable : elle n'existe pas, ou plus.",
  chargement: 'Chargement de la facture…',
  retour: 'Toutes mes factures',
  nouveau: 'Préparer une autre facture',
  modifier: 'Modifier la facture',
  echeancePassee: "L'échéance de cette facture est déjà passée.",
  indicatif: 'Indicatifs : calculés par le service selon la règle de votre pays, ils sont recalculés à l’émission de la facture.',
} as const;

export const suppression = {
  supprimer: 'Supprimer ce brouillon',
  question: 'Supprimer ce brouillon de facture ? Il ne pourra plus être ouvert.',
  confirmer: 'Oui, supprimer',
  garder: 'Non, le garder',
  conflit: "Cette facture a été modifiée ailleurs entre-temps : rien n'a été supprimé. Relisez-la avant de décider.",
  relire: 'Relire la facture',
} as const;

/** Story 6.1 — transformer un devis accepté, depuis sa fiche. */
export const transformation = {
  explication: 'Le devis est accepté : transformez-le en facture. Elle reprend le client et les lignes ; les montants seront recalculés à l’émission.',
  bouton: 'Transformer en facture',
  enCours: 'Transformation…',
  refus: 'Ce devis ne peut pas être transformé : relisez-le.',
  converti: 'Ce devis a été transformé en facture.',
  versFactures: 'Voir les factures',
};

/** Story 6.9 — la facture d'acompte : la demander (depuis un devis accepté, ou sans devis), la
 *  reconnaître, et prévenir sur la facture finale. Aucun texte de pays : ce qui se déduit ou non
 *  est dit par le service. */
export const acompte = {
  type: 'Type',
  nom: "Facture d'acompte",
  surDevis: 'Vous pouvez aussi demander une part du prix avant la fin du travail : une facture d’acompte. Vous y écrivez vous-même ce que vous demandez ; le devis reste à transformer en facture.',
  sansDevis: 'Ce formulaire prépare une facture. Pour demander une part du prix avant la fin du travail, préparez plutôt une facture d’acompte.',
  bouton: 'Demander un acompte',
  boutonSansDevis: "Préparer une facture d'acompte",
  enCours: 'Un instant…',
  refus: 'Cette facture d’acompte ne peut pas être préparée.',
  devis: 'Demandée sur le devis',
  voirDevis: 'Voir le devis',
  duMemeDevis: 'Factures du même devis',
  finale: 'Facture du devis',
  ouvrir: (etat: string, reference?: string | null) => (reference ? `${reference} · ${etat}` : etat),
};


/** Story 6.3 — émettre une facture, la marquer envoyée. Aucun texte d'avertissement ici : il vient du profil. */
export const emission = {
  explication: 'L’émission rend la facture officielle : référence attribuée, contenu figé ; seul un avoir pourra la corriger.',
  emettre: 'Émettre la facture',
  confirmer: 'Je confirme l’émission',
  renoncer: 'Pas maintenant',
  enCours: 'Un instant…',
  refusee: 'Cette facture ne peut pas encore être émise :',
  conflit: 'Cette facture a changé entre-temps : rien n’a été émis. Relisez-la.',
  reference: 'Référence',
  emiseLe: 'Émise le',
  figee: 'Facture émise : son contenu ne se modifie plus.',
  marquer: 'Marquer envoyée',
  envoyee: 'Facture remise au client (envoyée).',
};

/** Story 6.6 — les paiements reçus d'une facture émise. Aucun moyen ici : la liste vient du profil. */
export const paiements = {
  titre: 'Paiements reçus',
  aucun: 'Aucun paiement noté pour cette facture.',
  recu: 'Reçu',
  attendu: 'Net à payer attendu',
  attenduNonCalcule: 'Non calculé',
  noter: 'Noter un paiement reçu',
  contrePasse: 'Contre-passé',
  contrePassation: (date: string) => `Contre-passation du ${date}`,
  contrePasser: 'Contre-passer',
  question: 'Contre-passer ce paiement ? Rien n’est effacé : un paiement de somme opposée, daté d’aujourd’hui, l’annule.',
  confirmer: 'Oui, contre-passer',
  garder: 'Non, le garder',
  enCours: 'Un instant…',
  // Story 6.7 : l'état de paiement, déduit par le service.
  etat: 'État du paiement',
  reste: 'Reste dû',
  etats: { non_payee: 'Non payée', payee_en_partie: 'Payée en partie', payee: 'Payée' } as Record<string, string>,
  // Story 6.13 : le droit sur l'encaissement né d'un paiement, hors de tout total de la facture.
  droit: (libelle: string, montant: string) => `${libelle} : ${montant} (à part, hors du total de la facture)`,
  droitAnnule: 'annulé avec le paiement',
  regleAttente: (regle: string) => `règle appliquée : ${regle}`,
} as const;

/** Story 6.6 — la page « paiement — nouveau ». */
export const nouveauPaiement = {
  titre: 'Nouveau paiement',
  facture: 'Facture',
  date: 'Reçu le',
  somme: 'Somme reçue',
  sommeAide: 'Écrite comme un prix, dans la monnaie de la facture.',
  moyen: 'Moyen de paiement',
  choisir: 'Choisissez…',
  note: 'Note (facultative)',
  enregistrer: 'Noter le paiement',
  enCours: 'Enregistrement…',
  aucunMoyen: 'La règle de votre pays ne nomme encore aucun moyen de paiement : aucun paiement ne peut être noté.',
  brouillon: 'Cette facture n’est pas encore émise : émettez-la avant de noter un paiement.',
  introuvable: "Cette facture est introuvable : elle n'existe pas, ou plus.",
  chargement: 'Chargement…',
  retour: 'Revenir à la facture',
  rappel: 'Rien n’est effacé : un paiement erroné se contre-passe depuis la facture.',
} as const;

/** Story 6.5 — les avoirs d'une facture émise, sur sa fiche. */
export const avoirs = {
  titre: 'Avoirs',
  aucun: 'Aucun avoir émis sur cette facture.',
  corriger: 'Corriger par un avoir',
  rappel: 'Une facture émise ne se modifie plus : elle se corrige par un avoir, qui la cite.',
  avoir: (reference: string) => `Avoir ${reference}`,
  solde: 'avoir du reste',
  totalDu: 'Total dû de la facture',
  resteDu: 'Reste après les avoirs',
  fichier: 'Obtenir le fichier',
  annulee: 'Cette facture est annulée : ses avoirs couvrent tout son montant.',
  // Story 6.4 : annuler, c'est émettre l'avoir de tout le reste.
  annuler: 'Annuler la facture',
  question: 'Annuler cette facture ? Un avoir de tout ce qui reste est émis ; la facture ne change pas, ses paiements restent tels quels.',
  avecPaiements: 'Cette facture a reçu des paiements : ils restent tels quels, l’annulation ne les rembourse pas.',
  motif: 'Motif de l’annulation',
  motifObligatoire: 'Motif de l’annulation (exigé par la règle de votre pays)',
  avertissementTitre: 'Avant d’émettre l’avoir d’annulation',
  confirmer: 'Oui, annuler la facture',
  garder: 'Non, la garder',
  enCours: 'Un instant…',
} as const;

/** Story 6.5 — la page « avoir — nouveau ». */
export const nouvelAvoir = {
  titre: 'Nouvel avoir',
  explication: 'Choisissez les lignes de la facture à créditer et la quantité de chacune. Les prix, le client et les taxes sont ceux de la facture.',
  ligne: 'Ligne',
  facture: 'Facturé',
  reste: 'Reste à créditer',
  crediter: 'Quantité à créditer',
  toutCredite: 'entièrement créditée',
  remisee: 'Ligne remisée : elle se crédite en entier.',
  motif: 'Motif de l’avoir',
  motifObligatoire: 'Motif de l’avoir (exigé par la règle de votre pays)',
  emettre: 'Émettre l’avoir',
  avertissementTitre: 'Avant d’émettre cet avoir',
  confirmer: 'J’ai lu, émettre l’avoir',
  enCours: 'Émission…',
  aucuneLigne: 'Indiquez au moins une quantité à créditer.',
  brouillon: 'Cette facture n’est pas encore émise : un brouillon se modifie, il ne se corrige pas par un avoir.',
  annulee: 'Cette facture est déjà annulée : ses avoirs couvrent tout son montant.',
  introuvable: "Cette facture est introuvable : elle n'existe pas, ou plus.",
  chargement: 'Chargement…',
  retour: 'Revenir à la facture',
} as const;

/** Story 6.8 — la page « registre des avoirs ». */
export const registreAvoirs = {
  titre: 'Registre des avoirs',
  lien: 'Registre des avoirs',
  explication: 'Une ligne par avoir émis, avec les colonnes qu’exige la règle de votre pays, tirées des documents tels qu’ils ont été émis.',
  du: 'Du',
  au: 'Au',
  afficher: 'Afficher',
  aucun: 'Aucun avoir émis sur cette période.',
  csv: 'Exporter (tableur)',
  pdf: 'Exporter (imprimable)',
  nonExige: 'La règle de votre pays n’exige pas de registre des avoirs.',
  chargement: 'Chargement…',
  retour: 'Toutes mes factures',
} as const;

/** Story 7.5 — la page « Export pour le comptable ». */
export const exportComptable = {
  titre: 'Export pour le comptable',
  lien: 'Export pour le comptable',
  explication:
    'Obtenez en une fois les factures et les avoirs émis sur une période : un tableau à ouvrir dans un tableur, et le fichier PDF de chaque document, dans un seul fichier ZIP à remettre à votre comptable.',
  regle: 'Les deux jours sont compris ; la période ne dépasse pas 366 jours. Les montants sont ceux des documents tels qu’ils ont été émis ; seul l’état de paiement est celui du jour de l’export.',
  du: 'Du',
  au: 'Au',
  bouton: 'Exporter la période',
  enCours: 'Préparation de l’export… Restez sur cette page.',
  pret: (nom: string) => `Export prêt : le fichier « ${nom} » est enregistré par votre navigateur.`,
  interrompu: 'Le téléchargement a été interrompu : l’export n’est pas complet. Recommencez quand le réseau le permet.',
  retour: 'Toutes mes factures',
} as const;
