//! Ce qu'un profil peut régler : les paramètres P1 à P14 (ADR-016, point 3) et, pour chacun, les
//! clés permises. C'est la structure du socle, **aucune valeur de pays** : un pays qui demande une
//! clé de plus révèle un paramètre manquant au socle (ADR-016, point 9), qui s'ajoute ici.
//! `verify` lit cette table telle quelle (harness/verify-profils.py) : une seule source.

pub const CLES: &[(&str, &[&str])] = &[
    ("P1", &["monnaie", "affichage", "monnaie_de_facturation", "autre_monnaie", "plus_petite_piece"]),
    ("P2", &["niveau", "unite", "base_taxe", "mode", "arrondi_especes"]),
    ("P3", &["regime", "interdiction", "traitement_impose", "astreinte_factures", "mention_sans_taxe"]),
    ("P4", &["traitement", "code_dispositif", "liste_exonerations", "exigibilite", "mention_exigibilite", "facture_muette", "mention_ht_ou_ttc"]),
    ("P5", &["identifiant", "fondement_identifiant", "format_identifiant", "references_bancaires", "cumul_references_bancaires", "declaration"]),
    ("P6", &["identifiant", "format_identifiant", "client_particulier", "qualite"]),
    ("P7", &["types_offerts", "codes_dispositif_types", "hors_certification", "mentions", "cumul_mentions", "elements_securite", "net_a_payer_imprime", "liste_legale_devis", "emplacement_mentions", "conditions_paiement"]),
    ("P8", &["numero_unique", "portee", "attribue_par", "series"]),
    ("P9", &["prelevement", "exclusions", "dispense", "qui_retient", "assiette", "rattachement", "plusieurs_paiements", "monnaie_electronique", "mention_acquitte"]),
    ("P10", &["delais_et_penalites", "interet_legal", "moyens_de_paiement"]),
    ("P11", &["conservation", "obligations_annexes", "portee_du_lieu"]),
    ("P12", &["mode", "interface_e_mcf", "regimes_concernes", "types_concernes", "hors_connexion", "rendu", "obligations_editeur", "homologation", "cout_homologation", "obligation", "etat_raccordement", "avertissement_emission", "mention_non_certification"]),
    ("P13", &["avoir", "pieces", "registre_avoirs", "prealable", "sens_des_montants"]),
    ("P14", &["fuseau"]),
];

/// Les champs d'une valeur (ADR-016, point 5). Tout autre champ est refusé.
pub const CHAMPS: &[&str] = &[
    "parametre", "cle", "id", "valeur", "origine", "source", "confiance", "nature_source", "reserve",
    "en_vigueur_du", "en_vigueur_au", "constatee_au", "texte_du", "decide_par", "etat", "propose", "etat_adr",
];
