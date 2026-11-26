//! Story 6.6 — quatre classes de tests de la règle du paiement. Les moyens sont des clés d'essai :
//! aucun moyen d'un pays n'est écrit ici.
use super::*;

fn d(t: &str) -> DateCalendaire {
    DateCalendaire::analyser(t).unwrap()
}

fn regle(decimales: u8) -> RegleDuPaiement {
    RegleDuPaiement { decimales, moyens: vec!["moyen_a".into(), "moyen_b".into()], aujourd_hui: d("2026-11-20") }
}

fn saisie(date: &str, somme: &str, moyen: &str) -> SaisiePaiement {
    SaisiePaiement { date: date.into(), somme: somme.into(), moyen: moyen.into(), note: None }
}

fn paye(id: &str, montant: i64, contre_passe: Option<&str>) -> Paiement {
    Paiement { id: id.into(), date: "2026-11-01".into(), montant, moyen: "moyen_a".into(), note: None, contre_passe: contre_passe.map(str::to_string), enregistre_le: "2026-11-01T08:00:00Z".into(), droits: Vec::new() }
}

#[test] // @happy — un paiement, chaque moyen de la liste, la note gardée
fn happy_un_paiement_par_moyen() {
    for m in ["moyen_a", "moyen_b"] {
        let mut s = saisie("2026-11-20", "12,50", m);
        s.note = Some("  acompte du chantier ".into());
        let p = valider(&s, &regle(2)).unwrap();
        assert_eq!((p.montant, p.moyen.as_str(), p.note.as_deref(), p.date), (1250, m, Some("acompte du chantier"), d("2026-11-20")));
    }
    assert_eq!(valider(&saisie("2026-01-02", "41 564", "moyen_a"), &regle(0)).unwrap().montant, 41564);
}

#[test] // @happy — plusieurs paiements : la somme reçue
fn happy_plusieurs_paiements() {
    let p = [paye("a", 1000, None), paye("b", 2500, None)];
    assert_eq!(total_recu(&p), 3500);
    assert!(!trop_percu(&p, Some(3500)));
}

#[test] // @negative — date mal formée, somme nulle ou négative, moyen hors du profil, somme trop fine
fn negative_chaque_regle_nommee() {
    let r = regle(0);
    assert_eq!(valider(&saisie("20/11/2026", "10", "moyen_a"), &r).unwrap_err(), [MESSAGE_DATE]);
    assert_eq!(valider(&saisie("2026-02-30", "10", "moyen_a"), &r).unwrap_err(), [MESSAGE_DATE]);
    assert_eq!(valider(&saisie("2026-11-20", "0", "moyen_a"), &r).unwrap_err(), [MESSAGE_SOMME_POSITIVE]);
    assert_eq!(valider(&saisie("2026-11-20", "-5", "moyen_a"), &r).unwrap_err(), [MESSAGE_SOMME_POSITIVE]);
    assert_eq!(valider(&saisie("2026-11-20", "dix", "moyen_a"), &r).unwrap_err(), [MESSAGE_SOMME]);
    assert_eq!(valider(&saisie("2026-11-20", "10", "autre"), &r).unwrap_err(), [MESSAGE_MOYEN]);
    assert_eq!(valider(&saisie("2026-11-20", "10,5", "moyen_a"), &r).unwrap_err(), [MESSAGE_SOMME_FINE]);
    assert_eq!(valider(&saisie("2026-11-20", "10,505", "moyen_a"), &regle(2)).unwrap_err(), [MESSAGE_SOMME_FINE]);
    let tout = valider(&saisie("x", "0", "autre"), &r).unwrap_err();
    assert_eq!(tout, [MESSAGE_DATE, MESSAGE_SOMME_POSITIVE, MESSAGE_MOYEN], "toutes les règles listées");
    let mut longue = saisie("2026-11-20", "10", "moyen_a");
    longue.note = Some("é".repeat(NOTE_MAX + 1));
    assert_eq!(valider(&longue, &r).unwrap_err(), [MESSAGE_NOTE]);
}

#[test] // @negative — un profil sans moyen : aucun paiement (G7)
fn negative_profil_sans_moyen() {
    let r = RegleDuPaiement { moyens: Vec::new(), ..regle(0) };
    assert_eq!(valider(&saisie("2026-11-20", "10", "moyen_a"), &r).unwrap_err(), [MESSAGE_SANS_MOYEN]);
}

#[test] // @edge — date future refusée ; le jour même accepté
fn edge_date_future() {
    assert_eq!(valider(&saisie("2026-11-21", "10", "moyen_a"), &regle(0)).unwrap_err(), [MESSAGE_DATE_FUTURE]);
    assert!(valider(&saisie("2026-11-20", "10", "moyen_a"), &regle(0)).is_ok());
}

#[test] // @edge — trop-perçu : vu, jamais refusé ; attendu inconnu : jamais trop-perçu
fn edge_trop_percu() {
    let p = [paye("a", 5000, None), paye("b", 1, None)];
    assert!(trop_percu(&p, Some(5000)));
    assert!(!trop_percu(&p, None));
}

#[test] // @edge — contre-passation : somme opposée, même moyen, datée du jour ; la somme reçue redescend
fn edge_contre_passation() {
    let p = vec![paye("a", 3000, None), paye("b", 2000, None)];
    let c = contre_passation(&p, "a", "c", d("2026-11-20")).unwrap();
    assert_eq!((c.montant, c.moyen.as_str(), c.date.as_str(), c.contre_passe.as_deref()), (-3000, "moyen_a", "2026-11-20", Some("a")));
    let mut apres = p.clone();
    apres.push(Paiement { id: c.id, date: c.date, montant: c.montant, moyen: c.moyen, note: None, contre_passe: c.contre_passe, enregistre_le: String::new(), droits: c.droits });
    assert_eq!(total_recu(&apres), 2000);
    assert_eq!(contre_passation(&apres, "a", "x", d("2026-11-20")), Err(RefusContrePassation::Refusee(MESSAGE_DEJA_CONTRE_PASSE)));
    assert_eq!(contre_passation(&apres, "c", "x", d("2026-11-20")), Err(RefusContrePassation::Refusee(MESSAGE_CONTRE_PASSATION)));
}

#[test] // @security — un paiement d'une autre facture (ou absent) ne se contre-passe pas ici
fn security_contre_passation_d_un_absent() {
    assert_eq!(contre_passation(&[paye("a", 10, None)], "autre", "x", d("2026-11-20")), Err(RefusContrePassation::Absent));
}

// --- Story 6.7 : l'état de paiement, déduit ------------------------------------------------------

#[test] // @happy (6.7) — rien reçu : non payée ; une part : en partie, avec le reste dû ; tout : payée
fn etat_de_paiement_deduit() {
    assert_eq!(EtatDePaiement::de(Some(5000), 0), Some(EtatDePaiement::NonPayee));
    assert_eq!(EtatDePaiement::de(Some(5000), 2000), Some(EtatDePaiement::EnPartie { reste: 3000 }));
    assert_eq!(EtatDePaiement::de(Some(5000), 5000), Some(EtatDePaiement::Payee { trop_percu: 0 }));
    assert_eq!(EtatDePaiement::de(Some(5000), 2000).unwrap().reste(5000), 3000);
    assert!(EtatDePaiement::de(Some(5000), 2000).unwrap().attend());
    assert!(!EtatDePaiement::de(Some(5000), 5000).unwrap().attend());
}

#[test] // @negative (6.7) — attendu non calculé (G7) : aucun état, jamais « payée » par défaut
fn etat_de_paiement_sans_attendu() {
    assert_eq!(EtatDePaiement::de(None, 5000), None);
}

#[test] // @edge (6.7) — trop-perçu : payée, l'excédent dit ; contre-passé jusqu'à zéro : non payée de nouveau
fn etat_de_paiement_bords() {
    assert_eq!(EtatDePaiement::de(Some(5000), 5001), Some(EtatDePaiement::Payee { trop_percu: 1 }));
    let p = [paye("a", 5000, None), paye("b", -5000, Some("a"))];
    assert_eq!(EtatDePaiement::de(Some(5000), total_recu(&p)), Some(EtatDePaiement::NonPayee));
    assert_eq!(EtatDePaiement::de(Some(0), 0), Some(EtatDePaiement::Payee { trop_percu: 0 }), "rien à payer : payée");
}

#[test] // @security (6.7) — les clés d'état sont stables (le contrat et l'écran les lisent)
fn etat_de_paiement_cles() {
    assert_eq!(
        [EtatDePaiement::NonPayee.cle(), EtatDePaiement::EnPartie { reste: 1 }.cle(), EtatDePaiement::Payee { trop_percu: 0 }.cle()],
        ["non_payee", "payee_en_partie", "payee"]
    );
}

fn droit(id: &str) -> DroitNe {
    DroitNe { id: id.into(), libelle: "Droit".into(), montant: 5, regle_attente: None, valeurs: "[]".into() }
}

#[test] // @edge 6.13 — les droits d'un paiement contre-passé ne comptent plus parmi les droits nés
fn droits_deja_nes_hors_contre_passes() {
    let mut a = paye("a", 1000, None);
    a.droits = vec![droit("x")];
    let mut b = paye("b", 1000, None);
    b.droits = vec![droit("y")];
    let c = paye("c", -1000, Some("a"));
    let t = vec![a, b, c];
    assert!(est_contre_passe(&t, "a") && !est_contre_passe(&t, "b"));
    assert_eq!(droits_deja_nes(&t), ["y"]);
    assert!(droits_deja_nes(&[]).is_empty());
}
