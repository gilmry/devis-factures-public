//! La tâche d'effacement à l'échéance (story 1.7, ADR-017, point 6) : **éteinte par défaut**.
//!
//! Aucune route : c'est une tâche du serveur, comme l'envoi des courriels et le ménage des comptes
//! en attente. Elle passe au démarrage, puis une fois par jour. Rien n'est gardé en mémoire d'un
//! passage à l'autre : arrêtée puis relancée, elle relit tout en base et ne refait rien.
//!
//! **Allumer la tâche sur une instance qui porte de vraies données est un point irréversible** :
//! elle efface pour de bon des documents à valeur fiscale. C'est un arbitrage humain ; ni un agent
//! ni un script de déploiement ne posent ce réglage.
//!
//! Le journal du programme ne reçoit que des nombres : aucun identifiant, aucune adresse.
use adaptateurs::effacement::EffacementsSqlx;
use adaptateurs::temps::maintenant;
use application::effacement::{BilanPassage, EffacerAEcheance};
use domaine::effacement::{Interrupteur, VARIABLE_EFFACEMENT};
use sqlx::PgPool;

/// Un jour entre deux passages.
const PERIODE_S: u64 = 86_400;

/// Lit l'interrupteur dans l'environnement. Réglage absent ou vide : éteinte. Une valeur qui n'est
/// pas exactement celle attendue : refus nommé (le serveur ne démarre pas).
pub fn interrupteur_depuis_env() -> Result<Interrupteur, String> {
    match std::env::var(VARIABLE_EFFACEMENT) {
        Ok(v) => Interrupteur::lire(Some(&v)),
        Err(std::env::VarError::NotPresent) => Interrupteur::lire(None),
        Err(std::env::VarError::NotUnicode(_)) => Err(format!("{VARIABLE_EFFACEMENT} : valeur illisible")),
    }
}

/// La ligne du journal du programme pour un passage : des nombres, rien d'autre.
pub fn ligne_de_journal(bilan: &BilanPassage) -> String {
    format!(
        "effacement à l'échéance : {} compte(s) fermé(s) relu(s), {} document(s) effacé(s), {} échéance(s) allongée(s), {} compte(s) effacé(s), {} compte(s) en échec (repris au prochain passage)",
        bilan.comptes_fermes, bilan.documents_effaces, bilan.echeances_allongees, bilan.comptes_effaces, bilan.comptes_en_echec
    )
}

/// Lance la tâche. Éteinte : rien n'est lancé, rien n'est lu ; une ligne le dit au démarrage.
pub fn lancer(pool: PgPool, interrupteur: Interrupteur) {
    if !interrupteur.est_allumee() {
        eprintln!("effacement à l'échéance : éteint ({VARIABLE_EFFACEMENT} absent) ; les échéances restent écrites à chaque fermeture, rien n'est effacé");
        return;
    }
    eprintln!("effacement à l'échéance : ALLUMÉ ; les documents échus des comptes fermés sont effacés pour de bon");
    tokio::spawn(async move {
        loop {
            let effacements = EffacementsSqlx::new(pool.clone());
            match (EffacerAEcheance { effacements: &effacements, interrupteur }).executer(maintenant()).await {
                Ok(bilan) => eprintln!("{}", ligne_de_journal(&bilan)),
                Err(_) => eprintln!("effacement à l'échéance : passage impossible (base indisponible ?)"),
            }
            tokio::time::sleep(std::time::Duration::from_secs(PERIODE_S)).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @happy — la ligne du journal dit ce qui a été fait, en nombres
    fn happy_ligne_de_journal() {
        let l = ligne_de_journal(&BilanPassage { allumee: true, comptes_fermes: 3, comptes_en_echec: 1, documents_effaces: 7, echeances_allongees: 2, comptes_effaces: 1 });
        assert!(l.contains("3 compte(s) fermé(s)") && l.contains("7 document(s) effacé(s)") && l.contains("2 échéance(s) allongée(s)") && l.contains("1 compte(s) en échec"), "{l}");
    }

    #[test] // @negative — réglage absent de l'environnement des tests : éteinte
    fn negative_absent_eteinte() {
        // Les gates ne posent jamais ce réglage : la tâche s'allume dans les essais par le cas d'usage.
        assert!(std::env::var(VARIABLE_EFFACEMENT).is_err(), "le réglage ne doit jamais être posé dans l'environnement d'un gate");
        assert_eq!(interrupteur_depuis_env(), Ok(Interrupteur::Eteinte));
    }

    #[test] // @edge — un passage éteint ou sans rien à faire : des zéros, pas une ligne vide
    fn edge_passage_vide() {
        let l = ligne_de_journal(&BilanPassage::default());
        assert!(l.contains("0 document(s) effacé(s)") && l.contains("0 compte(s) effacé(s)"), "{l}");
    }

    #[test] // @security — aucune donnée personnelle au journal du programme : ni identifiant, ni adresse
    fn security_journal_sans_donnee_personnelle() {
        let l = ligne_de_journal(&BilanPassage { allumee: true, comptes_fermes: 12, comptes_en_echec: 0, documents_effaces: 40, echeances_allongees: 0, comptes_effaces: 4 });
        assert!(!l.contains('@') && !l.contains('-'), "ni adresse ni identifiant : {l}");
        assert!(l.split(|c: char| !c.is_ascii_digit()).all(|nombre| nombre.len() <= 2), "des compteurs, pas des identifiants : {l}");
    }
}
