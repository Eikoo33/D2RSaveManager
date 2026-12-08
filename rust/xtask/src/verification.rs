//! Enchaînement des barrières de qualité de `cargo xtask verify` : format, lints, tests,
//! couverture comparée à son registre, mutations comparées à leur registre, licences.

use std::fs;
use std::path::Path;

use crate::registre::{self, Registre};
use crate::{couverture, mutations};

const FICHIER_CHAINE: &str = "rust-toolchain-coverage.toml";
const REGISTRE_COUVERTURE: &str = "quality/coverage-ledger.txt";
const REGISTRE_MUTATIONS: &str = "quality/mutants-survivors.txt";
const RAPPORT_MUTATIONS: &str = "target/mutants.out/outcomes.json";

/// Sortie d'un programme lancé par un [`Executeur`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sortie {
    pub succes: bool,
    pub stdout: String,
}

/// Port d'exécution des outils ; le dossier de travail est la racine de l'espace de travail.
pub trait Executeur {
    fn lancer(&mut self, programme: &str, args: &[String]) -> Result<Sortie, String>;
}

/// Lance les barrières dans l'ordre et rend les écarts constatés (vide si tout est conforme).
/// Un outil en échec arrête la vérification ; les écarts de couverture et de mutations non.
pub fn verifier(racine: &Path, executeur: &mut dyn Executeur) -> Vec<String> {
    let mut ecarts = Vec::new();
    if let Err(erreur) = barrieres(racine, executeur, &mut ecarts) {
        ecarts.push(erreur);
    }
    ecarts
}

/// Enchaîne les barrières en ajoutant leurs écarts à `ecarts` ; `Err` arrête la suite.
fn barrieres(
    racine: &Path,
    executeur: &mut dyn Executeur,
    ecarts: &mut Vec<String>,
) -> Result<(), String> {
    outil(executeur, "fmt", &["--all", "--check"])?;
    outil(
        executeur,
        "clippy",
        &["--workspace", "--all-targets", "--", "-D", "warnings"],
    )?;
    outil(executeur, "test", &["--workspace"])?;

    let chaine = chaine_couverture(racine)?;
    let resume = lancer(
        executeur,
        &[
            &format!("+{chaine}"),
            "llvm-cov",
            "--branch",
            "--workspace",
            "--json",
            "--summary-only",
        ],
    )?;
    if !resume.succes {
        return Err(echec("llvm-cov"));
    }
    let couverture = couverture::ecarts(&resume.stdout, &racine.to_string_lossy())?;
    let cles: Vec<String> = couverture.iter().map(|ecart| ecart.cle.clone()).collect();
    for message in comparer_au_registre(racine, REGISTRE_COUVERTURE, &cles) {
        let detail = message
            .strip_prefix(registre::ECART_ABSENT)
            .and_then(|cle| couverture.iter().find(|ecart| ecart.cle == cle))
            .map(|ecart| {
                format!(
                    " (lignes manquées : {}, branches manquées : {})",
                    ecart.lignes_manquees, ecart.branches_manquees
                )
            })
            .unwrap_or_default();
        ecarts.push(format!("couverture : {message}{detail}"));
    }

    // Le code de sortie de cargo-mutants n'est pas un échec : 2 signale des mutants manqués.
    let cible = racine.join("target").to_string_lossy().to_string();
    lancer(executeur, &["mutants", "--workspace", "--output", &cible])?;
    let rapport = fs::read_to_string(racine.join(RAPPORT_MUTATIONS))
        .map_err(|erreur| format!("{RAPPORT_MUTATIONS} illisible ({erreur})"))?;
    let survivants = mutations::ecarts(&rapport)?;
    for message in comparer_au_registre(racine, REGISTRE_MUTATIONS, &survivants) {
        ecarts.push(format!("mutations : {message}"));
    }

    outil(executeur, "deny", &["check"])
}

/// Lance `cargo <args…>`.
fn lancer(executeur: &mut dyn Executeur, args: &[&str]) -> Result<Sortie, String> {
    let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    executeur.lancer("cargo", &args)
}

/// Lance `cargo <sous_commande> <args…>` ; un échec arrête la vérification.
fn outil(executeur: &mut dyn Executeur, sous_commande: &str, args: &[&str]) -> Result<(), String> {
    let mut tous = vec![sous_commande];
    tous.extend_from_slice(args);
    if lancer(executeur, &tous)?.succes {
        Ok(())
    } else {
        Err(echec(sous_commande))
    }
}

fn echec(sous_commande: &str) -> String {
    format!("cargo {sous_commande} a échoué")
}

/// Valeur de la ligne `channel = "…"` du fichier de la chaîne de couverture.
fn chaine_couverture(racine: &Path) -> Result<String, String> {
    let texte = fs::read_to_string(racine.join(FICHIER_CHAINE))
        .map_err(|erreur| format!("{FICHIER_CHAINE} illisible ({erreur})"))?;
    texte
        .lines()
        .find_map(|ligne| {
            ligne
                .trim()
                .strip_prefix("channel")?
                .trim_start()
                .strip_prefix('=')?
                .trim()
                .strip_prefix('"')?
                .strip_suffix('"')
        })
        .map(str::to_string)
        .ok_or_else(|| format!("{FICHIER_CHAINE} : ligne channel = \"…\" absente"))
}

/// Messages de `registre::comparer` pour le registre `relatif`, ou l'erreur de sa lecture
/// (fichier absent ou illisible), qui est un écart sans arrêter la vérification.
fn comparer_au_registre(racine: &Path, relatif: &str, constates: &[String]) -> Vec<String> {
    fs::read_to_string(racine.join(relatif))
        .map_err(|erreur| erreur.to_string())
        .and_then(|texte| Registre::lire(&texte))
        .map(|registre| registre::comparer(constates, &registre))
        .unwrap_or_else(|erreur| vec![format!("{relatif} : {erreur}")])
}

#[cfg(test)]
mod tests {
    use crate::faux::{CHAINE, Espace, rapport_mutations};

    fn chaines(valeurs: &[&str]) -> Vec<String> {
        valeurs.iter().map(|v| v.to_string()).collect()
    }

    const TOUTES: [&str; 6] = ["fmt", "clippy", "test", "llvm-cov", "mutants", "deny"];

    #[test]
    fn quand_tout_passe_les_commandes_sont_lancees_dans_l_ordre_sans_ecart() {
        let mut espace = Espace::new();
        let cible = espace.racine().join("target").to_string_lossy().to_string();
        assert_eq!(espace.verifier(), Vec::<String>::new());
        assert_eq!(
            espace.executeur.appels,
            chaines(&[
                "cargo fmt --all --check",
                "cargo clippy --workspace --all-targets -- -D warnings",
                "cargo test --workspace",
                &format!("cargo +{CHAINE} llvm-cov --branch --workspace --json --summary-only"),
                &format!("cargo mutants --workspace --output {cible}"),
                "cargo deny check",
            ])
        );
    }

    #[test]
    fn une_erreur_de_lancement_arrete_la_verification_avec_son_message() {
        let mut espace = Espace::new();
        espace
            .executeur
            .programmer_erreur("clippy", "cargo : lancement impossible");
        assert_eq!(espace.verifier(), ["cargo : lancement impossible"]);
        assert_eq!(espace.executeur.sous_commandes(), ["fmt", "clippy"]);
    }

    #[test]
    fn un_echec_de_fmt_arrete_la_verification() {
        let mut espace = Espace::new();
        espace.executeur.programmer("fmt", false, "");
        assert_eq!(espace.verifier(), ["cargo fmt a échoué"]);
        assert_eq!(espace.executeur.sous_commandes(), ["fmt"]);
    }

    #[test]
    fn un_echec_de_clippy_arrete_la_verification() {
        let mut espace = Espace::new();
        espace.executeur.programmer("clippy", false, "");
        assert_eq!(espace.verifier(), ["cargo clippy a échoué"]);
        assert_eq!(espace.executeur.sous_commandes(), ["fmt", "clippy"]);
    }

    #[test]
    fn un_echec_des_tests_arrete_la_verification() {
        let mut espace = Espace::new();
        espace.executeur.programmer("test", false, "");
        assert_eq!(espace.verifier(), ["cargo test a échoué"]);
        assert_eq!(espace.executeur.sous_commandes(), ["fmt", "clippy", "test"]);
    }

    #[test]
    fn la_chaine_de_couverture_est_lue_dans_son_fichier() {
        let mut espace = Espace::new();
        espace.ecrire(
            "rust-toolchain-coverage.toml",
            "[toolchain]\ncomponents = [\"llvm-tools-preview\"]\n  channel   =   \"nightly-2099-01-31\"  \n",
        );
        assert_eq!(espace.verifier(), Vec::<String>::new());
        assert_eq!(
            espace.executeur.appels[3],
            "cargo +nightly-2099-01-31 llvm-cov --branch --workspace --json --summary-only"
        );
    }

    #[test]
    fn un_fichier_de_chaine_absent_est_une_erreur() {
        let mut espace = Espace::new();
        espace.supprimer("rust-toolchain-coverage.toml");
        let ecarts = espace.verifier();
        assert!(
            ecarts
                .iter()
                .any(|e| e.contains("rust-toolchain-coverage.toml")),
            "écarts : {ecarts:?}"
        );
        assert!(
            !espace
                .executeur
                .sous_commandes()
                .contains(&"llvm-cov".to_string())
        );
    }

    #[test]
    fn un_fichier_de_chaine_sans_channel_est_une_erreur() {
        let mut espace = Espace::new();
        espace.ecrire(
            "rust-toolchain-coverage.toml",
            "[toolchain]\nprofile = \"minimal\"\n",
        );
        let ecarts = espace.verifier();
        assert!(
            ecarts.iter().any(|e| e.contains("channel")),
            "écarts : {ecarts:?}"
        );
        assert!(
            !espace
                .executeur
                .sous_commandes()
                .contains(&"llvm-cov".to_string())
        );
    }

    #[test]
    fn un_echec_de_llvm_cov_arrete_la_verification() {
        let mut espace = Espace::new();
        espace.executeur.programmer("llvm-cov", false, "");
        assert_eq!(espace.verifier(), ["cargo llvm-cov a échoué"]);
        assert_eq!(
            espace.executeur.sous_commandes(),
            ["fmt", "clippy", "test", "llvm-cov"]
        );
    }

    #[test]
    fn un_resume_de_couverture_invalide_est_une_erreur() {
        let mut espace = Espace::new();
        espace
            .executeur
            .programmer("llvm-cov", true, "{ pas du json");
        let ecarts = espace.verifier();
        assert!(
            ecarts.iter().any(|e| e.contains("JSON")),
            "écarts : {ecarts:?}"
        );
    }

    #[test]
    fn un_ecart_de_couverture_est_signale_avec_ses_nombres_sans_arreter() {
        let mut espace = Espace::new();
        espace.programmer_couverture(&[
            ("xtask/src/main.rs", 5, 3, 4, 3),
            ("xtask/src/lib.rs", 2, 2, 0, 0),
        ]);
        assert_eq!(
            espace.verifier(),
            [
                "couverture : écart absent du registre : xtask/src/main.rs (lignes manquées : 2, branches manquées : 1)"
            ]
        );
        assert_eq!(espace.executeur.sous_commandes(), TOUTES);
    }

    #[test]
    fn une_ligne_perimee_du_registre_de_couverture_est_signalee() {
        let mut espace = Espace::new();
        espace.ecrire(
            "quality/coverage-ledger.txt",
            "xtask/src/main.rs | point d'entrée lancé par cargo\n",
        );
        assert_eq!(
            espace.verifier(),
            ["couverture : ligne périmée du registre (à retirer) : xtask/src/main.rs"]
        );
        assert_eq!(espace.executeur.sous_commandes(), TOUTES);
    }

    #[test]
    fn un_ecart_inscrit_au_registre_de_couverture_est_conforme() {
        let mut espace = Espace::new();
        espace.programmer_couverture(&[("xtask/src/main.rs", 1, 0, 0, 0)]);
        espace.ecrire(
            "quality/coverage-ledger.txt",
            "xtask/src/main.rs | point d'entrée lancé par cargo\n",
        );
        assert_eq!(espace.verifier(), Vec::<String>::new());
    }

    /// Une erreur de registre est signalée (message contenant chaque `fragments`) sans
    /// arrêter la vérification : toutes les commandes sont lancées.
    fn verifier_erreur_de_registre_sans_arret(espace: &mut Espace, fragments: &[&str]) {
        let ecarts = espace.verifier();
        assert!(
            ecarts
                .iter()
                .any(|e| fragments.iter().all(|fragment| e.contains(fragment))),
            "écarts : {ecarts:?}"
        );
        assert_eq!(espace.executeur.sous_commandes(), TOUTES);
    }

    #[test]
    fn un_registre_de_couverture_absent_est_une_erreur() {
        let mut espace = Espace::new();
        espace.supprimer("quality/coverage-ledger.txt");
        verifier_erreur_de_registre_sans_arret(&mut espace, &["coverage-ledger.txt"]);
    }

    #[test]
    fn un_registre_de_couverture_illisible_est_une_erreur() {
        let mut espace = Espace::new();
        espace.ecrire("quality/coverage-ledger.txt", "xtask/src/main.rs | DETTE\n");
        verifier_erreur_de_registre_sans_arret(&mut espace, &["coverage-ledger.txt", "DETTE"]);
    }

    #[test]
    fn un_registre_de_mutants_absent_est_une_erreur() {
        let mut espace = Espace::new();
        espace.supprimer("quality/mutants-survivors.txt");
        verifier_erreur_de_registre_sans_arret(&mut espace, &["mutants-survivors.txt"]);
    }

    #[test]
    fn un_mutant_manque_est_signale_sans_arreter() {
        let mut espace = Espace::new();
        espace.ecrire(
            "target/mutants.out/outcomes.json",
            &rapport_mutations(&[
                ("xtask/src/a.rs", "replace > with >= in f", "MissedMutant"),
                (
                    "xtask/src/a.rs",
                    "replace f -> bool with true",
                    "CaughtMutant",
                ),
            ]),
        );
        assert_eq!(
            espace.verifier(),
            ["mutations : écart absent du registre : xtask/src/a.rs: replace > with >= in f"]
        );
        assert_eq!(espace.executeur.sous_commandes(), TOUTES);
    }

    #[test]
    fn un_registre_de_mutants_conforme_ne_signale_rien() {
        let mut espace = Espace::new();
        espace.ecrire(
            "target/mutants.out/outcomes.json",
            &rapport_mutations(&[("xtask/src/a.rs", "replace > with >= in f", "MissedMutant")]),
        );
        espace.ecrire(
            "quality/mutants-survivors.txt",
            "xtask/src/a.rs: replace > with >= in f | équivalent : justification\n",
        );
        assert_eq!(espace.verifier(), Vec::<String>::new());
    }

    #[test]
    fn le_code_de_sortie_de_mutants_n_est_pas_un_echec() {
        let mut espace = Espace::new();
        espace.executeur.programmer("mutants", false, "");
        assert_eq!(espace.verifier(), Vec::<String>::new());
        assert_eq!(espace.executeur.sous_commandes(), TOUTES);
    }

    #[test]
    fn un_rapport_de_mutations_absent_arrete_la_verification() {
        let mut espace = Espace::new();
        espace.supprimer("target/mutants.out/outcomes.json");
        let ecarts = espace.verifier();
        assert!(
            ecarts.iter().any(|e| e.contains("outcomes.json")),
            "écarts : {ecarts:?}"
        );
        assert!(
            !espace
                .executeur
                .sous_commandes()
                .contains(&"deny".to_string())
        );
    }

    #[test]
    fn un_scenario_de_base_des_mutations_en_echec_est_une_erreur() {
        let mut espace = Espace::new();
        espace.ecrire(
            "target/mutants.out/outcomes.json",
            r#"{"outcomes":[{"scenario":"Baseline","summary":"Failure"}]}"#,
        );
        let ecarts = espace.verifier();
        assert!(
            ecarts.iter().any(|e| e.contains("base")),
            "écarts : {ecarts:?}"
        );
    }

    #[test]
    fn un_echec_de_deny_est_signale() {
        let mut espace = Espace::new();
        espace.executeur.programmer("deny", false, "");
        assert_eq!(espace.verifier(), ["cargo deny a échoué"]);
        assert_eq!(espace.executeur.sous_commandes(), TOUTES);
    }
}
