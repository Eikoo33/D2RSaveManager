//! Point d'entrée de `cargo xtask` : lecture des arguments, lancement de la vérification et
//! compte rendu.

use std::io::Write;
use std::path::Path;

use crate::verification::{Executeur, verifier};

const USAGE: &str = "usage : cargo xtask verify (lance toutes les barrières de qualité)";

/// Exécute `cargo xtask <args>` et rend le code de sortie : 0 si les barrières passent,
/// 1 s'il reste des écarts, 2 pour un usage incorrect.
pub fn principal(
    args: &[String],
    racine: &Path,
    executeur: &mut dyn Executeur,
    sortie: &mut dyn Write,
) -> u8 {
    if args != ["verify"] {
        let _ = writeln!(sortie, "{USAGE}");
        return 2;
    }
    let ecarts = verifier(racine, executeur);
    for ecart in &ecarts {
        let _ = writeln!(sortie, "{ecart}");
    }
    if ecarts.is_empty() {
        let _ = writeln!(sortie, "BARRIÈRES OK");
        0
    } else {
        let _ = writeln!(sortie, "{} écart(s)", ecarts.len());
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faux::Espace;

    fn lancer(espace: &mut Espace, args: &[&str]) -> (u8, String) {
        let args: Vec<String> = args.iter().map(|v| v.to_string()).collect();
        let racine = espace.racine().to_path_buf();
        let mut texte = Vec::new();
        let code = principal(&args, &racine, &mut espace.executeur, &mut texte);
        (code, String::from_utf8(texte).unwrap())
    }

    #[test]
    fn verify_sans_ecart_affiche_barrieres_ok() {
        let mut espace = Espace::new();
        assert_eq!(
            lancer(&mut espace, &["verify"]),
            (0, "BARRIÈRES OK\n".to_string())
        );
        assert_eq!(espace.executeur.appels.len(), 6);
    }

    #[test]
    fn verify_affiche_chaque_ecart_puis_leur_nombre() {
        let mut espace = Espace::new();
        espace.supprimer("quality/coverage-ledger.txt");
        espace.executeur.programmer("deny", false, "");
        let (code, texte) = lancer(&mut espace, &["verify"]);
        assert_eq!(code, 1);
        let lignes: Vec<&str> = texte.lines().collect();
        assert_eq!(lignes.len(), 3, "texte : {texte}");
        assert!(lignes[0].starts_with("couverture : quality/coverage-ledger.txt : "));
        assert_eq!(lignes[1..], ["cargo deny a échoué", "2 écart(s)"]);
    }

    #[test]
    fn sans_argument_l_usage_est_affiche() {
        let mut espace = Espace::new();
        let (code, texte) = lancer(&mut espace, &[]);
        assert_eq!(code, 2);
        assert!(texte.contains("usage"), "texte : {texte}");
        assert!(texte.contains("verify"), "texte : {texte}");
        assert!(espace.executeur.appels.is_empty());
    }

    #[test]
    fn un_autre_argument_affiche_l_usage() {
        for args in [&["autre"][..], &["verify", "en-trop"][..]] {
            let mut espace = Espace::new();
            let (code, texte) = lancer(&mut espace, args);
            assert_eq!(code, 2, "{args:?}");
            assert!(texte.contains("usage"), "{args:?} : {texte}");
            assert!(espace.executeur.appels.is_empty(), "{args:?}");
        }
    }
}
