//! Identité du cœur homologable à l'exécution (S0.19, S0.17) : sa version (celle de son manifeste)
//! et son empreinte, calculée à la construction par `build.rs` selon la règle de HOM1. L'instantané
//! de chaque document émis les porte.
use coeur::emission::{IdentiteCoeur, VERSION_DU_COEUR};

/// Empreinte du cœur qui a été compilé dans ce programme.
pub const EMPREINTE_DU_COEUR: &str = env!("DF_COEUR_EMPREINTE");

pub fn identite() -> IdentiteCoeur {
    IdentiteCoeur { version: VERSION_DU_COEUR.to_string(), empreinte: EMPREINTE_DU_COEUR.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy — version du manifeste ; empreinte de 64 caractères hexadécimaux
    fn happy_forme() {
        let i = identite();
        assert_eq!(i.version, VERSION_DU_COEUR);
        assert!(i.empreinte.len() == 64 && i.empreinte.bytes().all(|b| b.is_ascii_hexdigit()), "{}", i.empreinte);
    }

    #[test] // @security — la même empreinte que HOM1 (`harness/empreinte-coeur.py --empreinte`), que le
            // gate `unit` calcule sur le poste et passe par `DF_EMPREINTE_COEUR_ATTENDUE`
    fn security_meme_empreinte_que_hom1() {
        let attendue = std::env::var("DF_EMPREINTE_COEUR_ATTENDUE")
            .expect("DF_EMPREINTE_COEUR_ATTENDUE absente : ce test se joue par le gate unit (harness/run-tests.sh)");
        assert_eq!(EMPREINTE_DU_COEUR, attendue.trim(), "l'empreinte compilée diffère de celle de HOM1");
    }
}
