// Catalogue des textes des prestations habituelles (story 4.13) : aucun texte affiché n'est écrit dans
// le balisage (contrôle T1 de verify). Les refus de saisie viennent du service (enveloppe unique, en
// français) ; ceux-ci couvrent ce que le service ne peut pas dire. Aucun montant n'est mis en forme ici
// (NF-15) : un prix est montré tel que le service l'écrit.
export const liste = {
  titre: 'Mes prestations',
  ajouter: 'Enregistrer une prestation',
  vide: "Vous n'avez encore aucune prestation habituelle. Enregistrez celles que vous proposez souvent : vous les ajouterez en un geste à vos devis.",
  chargement: 'Chargement des prestations…',
  sansPrix: 'Prix non renseigné',
  modifier: 'Modifier',
  supprimer: 'Supprimer',
  enLigneSeulement: 'Vos prestations se consultent et se modifient en ligne.',
} as const;

export const recherche = {
  libelle: 'Chercher une prestation',
  aucun: 'Aucune prestation ne porte cette désignation.',
  affinez: 'Plus de 50 prestations correspondent : précisez la désignation.',
} as const;

export const formulaire = {
  nouvelle: 'Nouvelle prestation',
  modification: 'Modifier la prestation',
  designation: 'Désignation',
  unite: 'Unité',
  prix: 'Prix unitaire hors taxe',
  traitement: 'Traitement de taxe',
  operation: "Nature de l'opération",
  facultatif: '(facultatif)',
  nonRenseigne: 'Non renseigné',
  prixSansPays: 'Le prix se saisit une fois le pays de votre entreprise choisi.',
  enregistrer: 'Enregistrer',
  annuler: 'Annuler',
  designationObligatoire: 'La désignation est obligatoire.',
  enregistree: 'Prestation enregistrée.',
  modifiee: 'Prestation modifiée.',
  supprimee: 'Prestation supprimée.',
  conflit: 'Cette prestation a changé ailleurs entre-temps : la liste montre maintenant la version en ligne. Rien n\'a été écrasé.',
  confirmerSuppression: 'Supprimer cette prestation ? Les devis qui l\'ont reprise ne changent pas.',
  confirmer: 'Oui, la supprimer',
  garder: 'Non, la garder',
  traitementImpossible: "Son traitement de taxe n'est plus proposé pour votre régime.",
} as const;

// L'ajout à un brouillon, sur la fiche du devis.
export const ajout = {
  titre: 'Ajouter une prestation',
  ouvrir: 'Ajouter une prestation habituelle',
  quantite: 'Quantité',
  ajouter: 'Ajouter au devis',
  fermer: 'Fermer',
  aucune: "Vous n'avez encore aucune prestation habituelle.",
  creer: 'Enregistrer mes prestations',
  choisir: 'Choisissez une prestation.',
  ajoutee: 'Ligne ajoutée au devis.',
  avertissement: 'À vérifier sur la ligne ajoutée :',
  conflit: 'Ce devis a changé ailleurs entre-temps : rien n\'a été ajouté. Voici sa version en ligne ; ajoutez de nouveau si besoin.',
  disparue: "Cette prestation n'existe plus : la liste est relue.",
  enLigneSeulement: 'Les prestations habituelles s\'ajoutent en ligne.',
} as const;
