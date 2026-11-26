//! Fermer son compte (story 1.6, FR-009 ; ADR-017, points 1 à 3 et 5) : depuis « Mon compte », par
//! le titulaire connecté, **après ressaisie de son mot de passe actuel** (la « confirmation
//! explicite » de FR-009 : une session dure longtemps, un téléphone se prête). La fermeture
//! elle-même est une seule écriture atomique de l'adaptateur.
use domaine::fermeture::{ApercuFermeture, Fermeture, FermeturesDeCompte};
use domaine::identite::{DepotComptes, Hacheur};
use domaine::mot_de_passe::ChangementsDeMotDePasse;

use crate::identite::Contexte;
use crate::mot_de_passe::{MESSAGE_ACTUEL_FAUX, MESSAGE_ACTUEL_OBLIGATOIRE};
use crate::ErreurApplication;

/// Ce que la fermeture ferait : combien de documents émis seront gardés, et combien de temps.
pub struct ApercevoirFermeture<'a, F: FermeturesDeCompte> {
    pub fermetures: &'a F,
}

impl<F: FermeturesDeCompte> ApercevoirFermeture<'_, F> {
    pub async fn executer(&self, ctx: &Contexte) -> Result<ApercuFermeture, ErreurApplication> {
        Ok(self.fermetures.apercu(&ctx.compte_id).await?)
    }
}

/// Fermer le compte du contexte, jamais un autre. Le mot de passe faux compte comme un échec de
/// connexion (verrou au 5e) et répond `Validation` : la session reste ouverte, rien ne change.
/// Compte verrouillé : `TropDEssais`, après une vérification factice. Sans mot de passe : refus.
pub struct FermerCompte<'a, D: DepotComptes, C: ChangementsDeMotDePasse, F: FermeturesDeCompte, H: Hacheur> {
    pub comptes: &'a D,
    pub mots_de_passe: &'a C,
    pub fermetures: &'a F,
    pub hacheur: &'a H,
}

impl<D: DepotComptes, C: ChangementsDeMotDePasse, F: FermeturesDeCompte, H: Hacheur> FermerCompte<'_, D, C, F, H> {
    pub async fn executer(&self, ctx: &Contexte, mot_de_passe: &str, maintenant: i64) -> Result<Fermeture, ErreurApplication> {
        let compte = self.comptes.par_id(&ctx.compte_id).await?.ok_or(ErreurApplication::NonIdentifie)?;
        if compte.est_verrouille(maintenant) {
            self.hacheur.verifier(mot_de_passe, None).await;
            return Err(ErreurApplication::TropDEssais);
        }
        if mot_de_passe.is_empty() {
            return Err(ErreurApplication::Validation(vec![MESSAGE_ACTUEL_OBLIGATOIRE.into()]));
        }
        let empreinte = self.mots_de_passe.empreinte_actuelle(&compte.id).await?;
        if !self.hacheur.verifier(mot_de_passe, empreinte.as_deref()).await {
            self.comptes.noter_echec(&compte.id, maintenant).await?;
            return Err(ErreurApplication::Validation(vec![MESSAGE_ACTUEL_FAUX.into()]));
        }
        self.fermetures.fermer(&compte.id, maintenant).await?.ok_or(ErreurApplication::NonIdentifie)
    }
}

// Tests : application/tests/fermeture.rs (quatre classes, faux adaptateurs en mémoire).
