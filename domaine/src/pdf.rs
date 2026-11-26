//! Un fichier PDF fabriqué par le service : un **vrai PDF** (signature), sans contenu actif
//! (JavaScript, lancement d'application, fichier joint, multimédia, formulaire XFA). Contrôle par
//! motifs sur les octets : un objet compressé peut y échapper — c'est un garde-fou, pas un antivirus.
//!
//! Repris de Carnet (`domaine/src/pdf.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md), **adapté** :
//! l'erreur est une phrase (le domaine du projet n'a pas l'`ErreurDomaine` de Carnet) ; le contrôle
//! sert ici au fichier que le service fabrique lui-même (story 5.1), avant de le remettre.

pub fn verifier_pdf(octets: &[u8], quoi: &str) -> Result<(), String> {
    if !octets.starts_with(b"%PDF-") {
        return Err(format!("{quoi} doit être un fichier PDF (type vérifié sur le contenu)."));
    }
    for marque in [&b"/JavaScript"[..], b"/JS", b"/Launch", b"/EmbeddedFile", b"/RichMedia", b"/XFA"] {
        if contient_nom(octets, marque) {
            return Err(format!("{quoi} contient du contenu actif (script, lancement ou fichier joint)."));
        }
    }
    Ok(())
}

/// Le nom PDF `marque` (`/JS`…) présent **en entier** : l'octet suivant est un délimiteur ou un
/// blanc. Sans cela, `/JSIGRJ+LibertinusSerif` (préfixe de sous-ensemble de police que typst
/// tire du jeu de glyphes) passait pour du JavaScript.
fn contient_nom(octets: &[u8], marque: &[u8]) -> bool {
    let regulier = |c: u8| !c.is_ascii_whitespace() && c != 0 && !b"()<>[]{}/%".contains(&c);
    octets
        .windows(marque.len())
        .enumerate()
        .any(|(i, w)| w == marque && !octets.get(i + marque.len()).copied().is_some_and(regulier))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // @security — contenu actif refusé, nom en fin de fichier compris
    fn contenu_actif_refuse() {
        for brut in [
            &b"%PDF-1.7 <</S/JavaScript/JS(app.alert(1))>>"[..],
            b"%PDF-1.7 <</JS 12 0 R>>",
            b"%PDF-1.7 <</A<</S/Launch/F(x)>>>>",
            b"%PDF-1.7 <</Type/EmbeddedFile>>",
            b"%PDF-1.7 /XFA",
        ] {
            assert!(verifier_pdf(brut, "x").is_err(), "{}", String::from_utf8_lossy(brut));
        }
        assert!(verifier_pdf(b"<html>", "x").is_err());
    }

    #[test] // @edge — un nom qui commence seulement par une marque n'est pas du contenu actif
    fn prefixe_de_police_accepte() {
        assert!(verifier_pdf(b"%PDF-1.7 <</BaseFont/JSIGRJ+LibertinusSerif-Regular>>", "x").is_ok());
        assert!(verifier_pdf(b"%PDF-1.7 <</Name/XFAX/LaunchPad>>", "x").is_ok());
    }
}
