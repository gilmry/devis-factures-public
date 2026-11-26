//! Story 8.1 — dire quels comptes une violation touche, et prévenir chacun (NF-16, mesures a et b).
//! Deux temps, comme la story les écrit : **lister** (les comptes touchés et le délai E1 qui
//! gouverne ; rien n'est écrit), puis, **quand l'exploitant confirme**, **prévenir** (un
//! avertissement par compte dans la file des courriels, une seule fois par signalement) et mesurer
//! le temps de la détection au dernier dépôt, comparé au délai. **Aucun délai n'est écrit ici** : il
//! se lit dans la part d'exploitation du profil de chaque compte (E1, S0.21).
use coeur::commun::DateCalendaire;
use domaine::exploitation::PartExploitation;
use domaine::violation::{constater, duree_s, tenue, Avertissement, CompteTouche, Constat, Perimetre, Tenue, Violations};

use crate::ErreurApplication;

/// La liste rendue à l'exploitant avant toute écriture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListeViolation {
    pub signalement: String,
    pub detecte_le: i64,
    pub comptes: Vec<CompteTouche>,
    pub constat: Constat,
    pub identifiants_introuvables: u32,
}

/// L'exercice : la liste, les avertissements, le temps mesuré.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExerciceViolation {
    pub liste: ListeViolation,
    /// Un par compte prévenu, dans l'ordre de la liste : déposé par ce passage, ou déjà là.
    pub avertissements: Vec<Avertissement>,
    /// Les comptes touchés qu'on n'a pas pu prévenir (compte disparu depuis la liste, aucune adresse).
    pub non_prevenus: Vec<String>,
    /// L'instant du dernier avertissement déposé, tous passages confondus ; rien sans avertissement.
    pub dernier_depot_le: Option<i64>,
    /// De la détection au dernier dépôt.
    pub duree_s: Option<u64>,
    pub tenue: Tenue,
}

pub struct ListerComptesTouches<'a, V, P> {
    pub violations: &'a V,
    pub part: &'a P,
}

impl<V: Violations, P: PartExploitation> ListerComptesTouches<'_, V, P> {
    /// `jour` : la date à laquelle E1 se lit (celle du jour).
    pub async fn executer(&self, perimetre: &Perimetre, jour: DateCalendaire) -> Result<ListeViolation, ErreurApplication> {
        let releve = self.violations.relever(perimetre).await?;
        let constat = constater(&releve.comptes, |profil| self.part.delai_avertissement(profil, jour));
        Ok(ListeViolation { signalement: perimetre.signalement.clone(), detecte_le: perimetre.detecte_le, comptes: releve.comptes, constat, identifiants_introuvables: releve.identifiants_introuvables })
    }
}

pub struct PrevenirComptes<'a, V, P> {
    pub violations: &'a V,
    pub part: &'a P,
}

impl<V: Violations, P: PartExploitation> PrevenirComptes<'_, V, P> {
    /// Sans confirmation, rien n'est déposé : refus nommé. `maintenant` est lu à chaque dépôt.
    pub async fn executer(&self, perimetre: &Perimetre, jour: DateCalendaire, confirme: bool, maintenant: impl Fn() -> i64) -> Result<ExerciceViolation, ErreurApplication> {
        if !confirme {
            return Err(ErreurApplication::Refusee { code: "confirmation_requise", message: "Rien n'a été déposé : relire la liste, puis confirmer.".into() });
        }
        let liste = ListerComptesTouches { violations: self.violations, part: self.part }.executer(perimetre, jour).await?;
        let mut avertissements = Vec::with_capacity(liste.comptes.len());
        let mut non_prevenus = Vec::new();
        for c in &liste.comptes {
            match self.violations.prevenir(&c.id, &perimetre.signalement, maintenant()).await? {
                Some(a) => avertissements.push(a),
                None => non_prevenus.push(c.id.clone()),
            }
        }
        let dernier_depot_le = avertissements.iter().map(|a| a.depose_le).max();
        let duree = dernier_depot_le.map(|d| duree_s(perimetre.detecte_le, d));
        let tenue = match duree {
            Some(d) => tenue(d, liste.constat.gouverne.as_ref()),
            None => tenue(0, None),
        };
        Ok(ExerciceViolation { liste, avertissements, non_prevenus, dernier_depot_le, duree_s: duree, tenue })
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use domaine::exploitation::DelaiAvertissement;
    use domaine::violation::{table, Element, EtatAvertissement, EtatCompte, Portee, Releve};
    use domaine::RepoError;

    use super::*;

    const T0: i64 = 2_000_000_000;

    /// Une part d'exploitation d'essai : AA (long), BB (court), CC (non renseigné).
    struct Part;
    impl PartExploitation for Part {
        fn delai_avertissement(&self, profil: &str, _: DateCalendaire) -> Result<DelaiAvertissement, String> {
            let h = |heures| DelaiAvertissement::Heures { heures, source: "essai".into(), reserve: None, texte_du: None, constatee_au: None };
            match profil {
                "AA" => Ok(h(100)),
                "BB" => Ok(h(48)),
                "CC" => Ok(DelaiAvertissement::NonRenseigne { reserve: None }),
                autre => Err(format!("profil {autre} : aucune part d'exploitation")),
            }
        }
    }

    /// Exécuteur minimal (bibliothèque standard seule, contrôle H1) : le faux monde ne suspend jamais.
    fn bloquer<F: std::future::Future>(f: F) -> F::Output {
        use std::task::{Context, Poll, Waker};
        let mut cx = Context::from_waker(Waker::noop());
        let mut f = std::pin::pin!(f);
        loop {
            if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
                return v;
            }
        }
    }

    /// Un faux monde : des comptes touchés, et la file (compte, signalement, instant du dépôt).
    #[derive(Default)]
    struct Monde {
        comptes: Vec<CompteTouche>,
        sans_adresse: Vec<String>,
        file: RefCell<Vec<(String, String, i64)>>,
        releves: Cell<u32>,
    }
    impl Violations for Monde {
        async fn relever(&self, _: &Perimetre) -> Result<Releve, RepoError> {
            self.releves.set(self.releves.get() + 1);
            Ok(Releve { comptes: self.comptes.clone(), identifiants_introuvables: 2 })
        }
        async fn prevenir(&self, compte_id: &str, signalement: &str, maintenant: i64) -> Result<Option<Avertissement>, RepoError> {
            if self.sans_adresse.iter().any(|c| c == compte_id) {
                return Ok(None);
            }
            let mut file = self.file.borrow_mut();
            let deja = file.iter().find(|(c, s, _)| c == compte_id && s == signalement).map(|(_, _, t)| *t);
            if deja.is_none() {
                file.push((compte_id.into(), signalement.into(), maintenant));
            }
            Ok(Some(Avertissement { compte: compte_id.into(), nouveau: deja.is_none(), etat: EtatAvertissement::EnAttente, depose_le: deja.unwrap_or(maintenant) }))
        }
    }

    fn compte(id: &str, etat: EtatCompte, profils: &[&str]) -> CompteTouche {
        CompteTouche { id: id.into(), etat, adresse: Some(format!("{id}@exemple.invalid")), profils: profils.iter().map(|s| s.to_string()).collect() }
    }
    fn perimetre(signalement: &str) -> Perimetre {
        Perimetre { signalement: signalement.into(), detecte_le: T0, elements: vec![Element { table: table("compte").unwrap(), portee: Portee::Tout }] }
    }
    fn jour() -> DateCalendaire {
        DateCalendaire::analyser("2026-11-23").unwrap()
    }
    /// Une horloge d'essai : dix secondes de plus à chaque lecture.
    fn horloge(depart: i64) -> impl Fn() -> i64 {
        let t = Cell::new(depart);
        move || {
            t.set(t.get() + 10);
            t.get()
        }
    }

    #[test] // @happy — trois comptes d'un même profil : liste juste, délai rapporté, trois avertissements, temps mesuré
    fn happy_trois_comptes() {
        bloquer(corps_happy_trois_comptes())
    }
    async fn corps_happy_trois_comptes() {
        let monde = Monde { comptes: vec![compte("a", EtatCompte::Actif, &["AA"]), compte("b", EtatCompte::Actif, &["AA"]), compte("c", EtatCompte::Actif, &["AA"])], ..Default::default() };
        let liste = ListerComptesTouches { violations: &monde, part: &Part }.executer(&perimetre("V-1"), jour()).await.unwrap();
        assert_eq!(liste.comptes.len(), 3);
        assert_eq!(liste.constat.gouverne.as_ref().map(|g| (g.heures, g.profil.as_str())), Some((100, "AA")));
        assert_eq!(liste.identifiants_introuvables, 2);
        assert!(monde.file.borrow().is_empty(), "lister n'écrit rien");

        let e = PrevenirComptes { violations: &monde, part: &Part }.executer(&perimetre("V-1"), jour(), true, horloge(T0 + 600)).await.unwrap();
        assert_eq!(e.avertissements.iter().map(|a| (a.compte.as_str(), a.nouveau)).collect::<Vec<_>>(), vec![("a", true), ("b", true), ("c", true)]);
        assert_eq!((e.dernier_depot_le, e.duree_s, e.tenue), (Some(T0 + 630), Some(630), Tenue::DansLeDelai));
        assert_eq!(monde.file.borrow().len(), 3);
    }

    #[test] // @negative — sans confirmation : refus nommé, rien de lu ni de déposé ; aucun compte touché : rien à prévenir
    fn negative_sans_confirmation() {
        bloquer(corps_negative_sans_confirmation())
    }
    async fn corps_negative_sans_confirmation() {
        let monde = Monde { comptes: vec![compte("a", EtatCompte::Actif, &["AA"])], ..Default::default() };
        let refus = PrevenirComptes { violations: &monde, part: &Part }.executer(&perimetre("V-1"), jour(), false, horloge(T0)).await.unwrap_err();
        assert!(matches!(refus, ErreurApplication::Refusee { code: "confirmation_requise", .. }));
        assert_eq!((monde.releves.get(), monde.file.borrow().len()), (0, 0));

        let vide = Monde::default();
        let e = PrevenirComptes { violations: &vide, part: &Part }.executer(&perimetre("V-1"), jour(), true, horloge(T0)).await.unwrap();
        assert_eq!((e.avertissements.len(), e.dernier_depot_le, e.duree_s, e.tenue), (0, None, None, Tenue::AucunDelai));
    }

    #[test] // @edge — relance (aucun second) ; compte fermé ; deux profils ; E1 non renseigné nommé ; compte sans adresse
    fn edge_relance_et_profils() {
        bloquer(corps_edge_relance_et_profils())
    }
    async fn corps_edge_relance_et_profils() {
        let monde = Monde {
            comptes: vec![compte("a", EtatCompte::Actif, &["AA"]), compte("b", EtatCompte::Ferme, &["BB"]), compte("c", EtatCompte::Actif, &["CC"]), compte("d", EtatCompte::EnAttente, &[])],
            sans_adresse: vec!["d".into()],
            ..Default::default()
        };
        let cas = PrevenirComptes { violations: &monde, part: &Part };
        let premier = cas.executer(&perimetre("V-1"), jour(), true, horloge(T0)).await.unwrap();
        assert_eq!(premier.liste.constat.gouverne.as_ref().map(|g| (g.heures, g.profil.as_str())), Some((48, "BB")), "le plus court gouverne");
        assert_eq!(premier.liste.constat.sans_delai, vec![("c".to_string(), "CC".to_string())]);
        assert_eq!(premier.liste.constat.sans_profil, vec!["d".to_string()]);
        assert_eq!(premier.non_prevenus, vec!["d".to_string()]);
        assert_eq!(premier.avertissements.len(), 3, "le compte fermé et le compte sans délai sont prévenus comme les autres");

        // Relancée bien plus tard : aucun second avertissement, et le temps mesuré ne bouge pas.
        let second = cas.executer(&perimetre("V-1"), jour(), true, horloge(T0 + 500_000)).await.unwrap();
        assert!(second.avertissements.iter().all(|a| !a.nouveau));
        assert_eq!(monde.file.borrow().len(), 3);
        assert_eq!((second.dernier_depot_le, second.duree_s, second.tenue), (premier.dernier_depot_le, premier.duree_s, Tenue::DansLeDelai));
        // Un autre signalement est une autre affaire : chacun est prévenu de nouveau, hors délai cette fois.
        let autre = cas.executer(&perimetre("V-2"), jour(), true, horloge(T0 + 500_000)).await.unwrap();
        assert!(autre.avertissements.iter().all(|a| a.nouveau));
        assert_eq!(autre.tenue, Tenue::HorsDelai);
    }

    #[test] // @security — panne de la base : erreur, jamais une liste vide ; que des comptes sans délai : rien n'est inventé
    fn security_pas_de_silence() {
        bloquer(corps_security_pas_de_silence())
    }
    async fn corps_security_pas_de_silence() {
        struct EnPanne;
        impl Violations for EnPanne {
            async fn relever(&self, _: &Perimetre) -> Result<Releve, RepoError> {
                Err(RepoError::indisponible())
            }
            async fn prevenir(&self, _: &str, _: &str, _: i64) -> Result<Option<Avertissement>, RepoError> {
                Err(RepoError::indisponible())
            }
        }
        assert_eq!(ListerComptesTouches { violations: &EnPanne, part: &Part }.executer(&perimetre("V-1"), jour()).await.unwrap_err(), ErreurApplication::Indisponible);
        assert_eq!(PrevenirComptes { violations: &EnPanne, part: &Part }.executer(&perimetre("V-1"), jour(), true, horloge(T0)).await.unwrap_err(), ErreurApplication::Indisponible);

        let monde = Monde { comptes: vec![compte("c", EtatCompte::Actif, &["CC"])], ..Default::default() };
        let e = PrevenirComptes { violations: &monde, part: &Part }.executer(&perimetre("V-1"), jour(), true, horloge(T0)).await.unwrap();
        assert_eq!((e.liste.constat.gouverne.clone(), e.tenue, e.avertissements.len()), (None, Tenue::AucunDelai, 1));
    }
}
