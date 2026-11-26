//! Hachage des mots de passe (S0.8) : **Argon2id**, paramètres par défaut de la bibliothèque
//! (version du verrou de Carnet), sel de 16 octets tiré au hasard ; **vérification factice** de même
//! coût quand le compte n'existe pas (aucune énumération des comptes par le temps de réponse).
//!
//! Repris de Carnet (`adaptateurs/src/crypto.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md),
//! **réduit** : seuls le hachage et la vérification sont gardés ; retirés le second facteur (TOTP,
//! base32, HOTP), la clé de service, le chiffrement et la signature (ADR-015, point 3).
//! **Écart à Carnet** (banc de montée en charge, défaut 1 ; écart CH-E1) : chez Carnet, le calcul
//! se fait sur le fil qui sert la requête ; ici, hors de ce fil (`spawn_blocking`), sur quatre fils fixes propres au hachage.

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use domaine::identite::Hacheur;
use domaine::RepoError;

pub struct HacheurArgon2 {
    /// Empreinte d'un mot de passe tiré au hasard, calculée une fois : la vérification factice.
    factice: String,
}

impl Default for HacheurArgon2 {
    fn default() -> Self {
        Self::new()
    }
}

impl HacheurArgon2 {
    pub fn new() -> Self {
        let sel = SaltString::encode_b64(&rand::random::<[u8; 16]>()).expect("sel");
        let factice = Argon2::default()
            .hash_password(crate::jetons::nouveau_secret().as_bytes(), &sel)
            .expect("argon2")
            .to_string();
        Self { factice }
    }
}

/// Fils qui mènent les calculs Argon2, au plus. Le calcul part **hors du fil de travail** d'Actix :
/// sur un serveur à un vCPU, ce fil est unique, et un calcul fait sur lui figeait toutes les autres
/// requêtes (banc de montée en charge, défaut 1). Il ne part pas pour autant sur le pool bloquant
/// commun de tokio : chaque fil qui a fait un calcul y garde la mémoire de ce calcul (environ 19 Mio,
/// Argon2id aux paramètres par défaut, retenus par l'allocateur du fil), et ce pool grossit avec la
/// charge (rendus PDF compris) ; au banc, 823 Mio à 400 utilisateurs et le serveur tué à 480. Ici,
/// **quatre fils fixes**, propres au hachage : environ 76 Mio au plus, quelle que soit la charge.
/// Deux fils ne suffisaient pas : sur un vCPU, la part de processeur des calculs suit leur nombre de
/// fils, et à 320 utilisateurs du banc la file des connexions ne se vidait plus (p95 de la connexion
/// 903 ms, contre 209 avant correction ; écart CH-E10). Les calculs en attente font la queue, sans
/// borne (une demande en attente ne tient que deux chaînes) et sans bloquer le fil de travail.
pub const FILS_DE_CALCUL: usize = 4;

/// L'exécuteur des calculs : un exécuteur tokio privé, jamais piloté, dont seul le pool bloquant
/// sert, borné à `FILS_DE_CALCUL` fils nommés `df-argon2`, gardés une heure sans calcul.
fn executeur() -> &'static tokio::runtime::Runtime {
    static E: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
    E.get_or_init(|| {
        tokio::runtime::Builder::new_current_thread()
            .max_blocking_threads(FILS_DE_CALCUL)
            .thread_name("df-argon2")
            .thread_keep_alive(std::time::Duration::from_secs(3600))
            .build()
            .expect("exécuteur des calculs de mots de passe")
    })
}

/// Mène un calcul Argon2 hors du fil de travail, sur les fils de calcul. Un calcul qui panique
/// rend une erreur (jamais une attente sans fin).
async fn hors_du_fil<T: Send + 'static>(calcul: impl FnOnce() -> T + Send + 'static) -> Result<T, RepoError> {
    executeur().spawn_blocking(calcul).await.map_err(|e| RepoError(format!("calcul du mot de passe interrompu : {e}")))
}

fn hacher_ici(mdp: &str) -> Result<String, RepoError> {
    let sel = SaltString::encode_b64(&rand::random::<[u8; 16]>()).map_err(|e| RepoError(e.to_string()))?;
    Argon2::default().hash_password(mdp.as_bytes(), &sel).map(|h| h.to_string()).map_err(|e| RepoError(e.to_string()))
}

fn verifier_ici(mdp: &str, empreinte: &str) -> bool {
    PasswordHash::new(empreinte).map(|p| Argon2::default().verify_password(mdp.as_bytes(), &p).is_ok()).unwrap_or(false)
}

impl Hacheur for HacheurArgon2 {
    async fn hacher(&self, mdp: &str) -> Result<String, RepoError> {
        let mdp = mdp.to_owned();
        hors_du_fil(move || hacher_ici(&mdp)).await?
    }

    async fn verifier(&self, mdp: &str, empreinte: Option<&str>) -> bool {
        let (h, reel) = match empreinte {
            Some(h) => (h.to_owned(), true),
            None => (self.factice.clone(), false),
        };
        let mdp = mdp.to_owned();
        // Un calcul interrompu (fil perdu) vaut un refus.
        let ok = hors_du_fil(move || verifier_ici(&mdp, &h)).await.unwrap_or(false);
        ok && reel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::Arc;

    const MDP: &str = "un mot de passe assez long";

    #[tokio::test] // @security — Argon2id, sel aléatoire ; vérification factice toujours fausse
    async fn argon2id() {
        let h = HacheurArgon2::new();
        let e = h.hacher(MDP).await.unwrap();
        assert!(e.starts_with("$argon2id$"), "{e}");
        assert_ne!(e, h.hacher(MDP).await.unwrap());
        assert!(h.verifier(MDP, Some(&e)).await);
        assert!(!h.verifier("un autre mot de passe", Some(&e)).await);
        assert!(!h.verifier("n'importe lequel", None).await);
        assert!(!h.verifier("x", Some("pas une empreinte")).await);
    }

    /// Une tâche légère (une « requête » qui ne calcule rien) lancée sur le même fil qu'un calcul
    /// Argon2 : elle compte les tours qu'elle a pu faire pendant ce calcul.
    async fn tours_pendant<F: std::future::Future>(calcul: F) -> (F::Output, u32) {
        let tours = Arc::new(AtomicU32::new(0));
        let fini = Arc::new(AtomicBool::new(false));
        let legere = tokio::spawn({
            let (tours, fini) = (tours.clone(), fini.clone());
            async move {
                while !fini.load(Ordering::SeqCst) {
                    tours.fetch_add(1, Ordering::SeqCst);
                    tokio::task::yield_now().await;
                }
            }
        });
        let sortie = calcul.await;
        let pendant = tours.load(Ordering::SeqCst);
        fini.store(true, Ordering::SeqCst);
        legere.await.unwrap();
        (sortie, pendant)
    }

    // Le fil de travail d'Actix est un exécuteur à un seul fil (`current_thread`) : sur un serveur à
    // un vCPU, il n'y en a qu'un. Ce test le reproduit : si la vérification calcule sur ce fil, la
    // tâche légère ne fait aucun tour avant la fin du calcul ; hors du fil, elle avance pendant.
    #[tokio::test(flavor = "current_thread")] // @edge — une requête légère avance pendant une vérification
    async fn la_verification_ne_bloque_pas_le_fil_de_travail() {
        let h = HacheurArgon2::new();
        let e = h.hacher(MDP).await.unwrap();
        let (ok, tours) = tours_pendant(h.verifier(MDP, Some(&e))).await;
        assert!(ok);
        assert!(tours > 0, "aucune autre tâche n'a avancé pendant la vérification du mot de passe");
        let (faux, tours) = tours_pendant(h.verifier(MDP, None)).await;
        assert!(!faux);
        assert!(tours > 0, "aucune autre tâche n'a avancé pendant la vérification factice");
    }

    // Banc de montée en charge, second passage : chaque fil qui a fait un calcul Argon2 garde la
    // mémoire de ce calcul (environ 19 Mio) ; sur le pool bloquant commun de tokio, le nombre de fils
    // suit la charge (rendus PDF compris), et la mémoire avec lui (823 Mio à 400 utilisateurs, serveur
    // tué à 480). Les calculs doivent rester sur un petit nombre fixe de fils, toujours les mêmes.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)] // @edge — un petit nombre fixe de fils calcule
    async fn les_calculs_restent_sur_un_petit_nombre_de_fils() {
        // Le pool bloquant commun grossit : seize tâches longues en même temps (des rendus, par exemple).
        let occupantes: Vec<_> = (0..16).map(|_| tokio::task::spawn_blocking(|| std::thread::sleep(std::time::Duration::from_millis(300)))).collect();
        let calculs: Vec<_> = (0..16)
            .map(|_| {
                tokio::spawn(hors_du_fil(|| {
                    std::thread::sleep(std::time::Duration::from_millis(30));
                    std::thread::current().id()
                }))
            })
            .collect();
        let mut fils = std::collections::HashSet::new();
        for c in calculs {
            fils.insert(c.await.unwrap().unwrap());
        }
        for o in occupantes {
            o.await.unwrap();
        }
        assert!(fils.len() <= FILS_DE_CALCUL, "{} fils ont calculé, {FILS_DE_CALCUL} au plus sont attendus", fils.len());
    }

    #[tokio::test(flavor = "current_thread")] // @edge — une requête légère avance pendant un hachage
    async fn le_hachage_ne_bloque_pas_le_fil_de_travail() {
        let h = HacheurArgon2::new();
        let (e, tours) = tours_pendant(h.hacher(MDP)).await;
        assert!(e.unwrap().starts_with("$argon2id$"));
        assert!(tours > 0, "aucune autre tâche n'a avancé pendant le hachage du mot de passe");
    }
}
