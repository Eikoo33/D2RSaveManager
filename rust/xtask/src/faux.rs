//! Faux écrits à la main pour les tests de xtask : exécuteur programmable et espace de
//! travail temporaire conforme aux barrières.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::verification::{Executeur, Sortie};

pub const CHAINE: &str = "nightly-2026-12-01";

/// Faux exécuteur : enregistre chaque appel (`programme args…`) et rend la sortie
/// programmée pour sa sous-commande (premier argument qui ne commence pas par `+`),
/// sinon un succès à la sortie vide.
#[derive(Default)]
pub struct FauxExecuteur {
    pub appels: Vec<String>,
    sorties: HashMap<&'static str, Sortie>,
    erreurs: HashMap<&'static str, String>,
}

impl FauxExecuteur {
    pub fn programmer(&mut self, sous_commande: &'static str, succes: bool, stdout: &str) {
        self.sorties.insert(
            sous_commande,
            Sortie {
                succes,
                stdout: stdout.to_string(),
            },
        );
    }

    /// Fait rendre `Err(message)` au lancement de `sous_commande`.
    pub fn programmer_erreur(&mut self, sous_commande: &'static str, message: &str) {
        self.erreurs.insert(sous_commande, message.to_string());
    }

    pub fn sous_commandes(&self) -> Vec<String> {
        self.appels
            .iter()
            .map(|appel| {
                appel
                    .split(' ')
                    .skip(1)
                    .find(|arg| !arg.starts_with('+'))
                    .unwrap_or_default()
                    .to_string()
            })
            .collect()
    }
}

impl Executeur for FauxExecuteur {
    fn lancer(&mut self, programme: &str, args: &[String]) -> Result<Sortie, String> {
        self.appels.push(
            format!("{programme} {}", args.join(" "))
                .trim_end()
                .to_string(),
        );
        let sous_commande = args
            .iter()
            .find(|arg| !arg.starts_with('+'))
            .map(String::as_str)
            .unwrap_or_default();
        if let Some(message) = self.erreurs.get(sous_commande) {
            return Err(message.clone());
        }
        Ok(self.sorties.get(sous_commande).cloned().unwrap_or(Sortie {
            succes: true,
            stdout: String::new(),
        }))
    }
}

/// Espace de travail temporaire conforme : chaîne de couverture, registres vides, rapport
/// de mutations sans écart ; le faux exécuteur rend un résumé de couverture sans fichier.
pub struct Espace {
    dossier: TempDir,
    pub executeur: FauxExecuteur,
}

impl Espace {
    pub fn new() -> Espace {
        let mut espace = Espace {
            dossier: TempDir::new().unwrap(),
            executeur: FauxExecuteur::default(),
        };
        espace.ecrire(
            "rust-toolchain-coverage.toml",
            &format!("# commentaire\n[toolchain]\nchannel = \"{CHAINE}\"\nprofile = \"minimal\"\n"),
        );
        espace.ecrire("quality/coverage-ledger.txt", "# registre de couverture\n");
        espace.ecrire("quality/mutants-survivors.txt", "# survivants\n");
        espace.ecrire("target/mutants.out/outcomes.json", &rapport_mutations(&[]));
        espace.programmer_couverture(&[]);
        espace
    }

    pub fn racine(&self) -> &Path {
        self.dossier.path()
    }

    pub fn ecrire(&self, relatif: &str, contenu: &str) {
        let chemin = self.racine().join(relatif);
        fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        fs::write(chemin, contenu).unwrap();
    }

    pub fn supprimer(&self, relatif: &str) {
        fs::remove_file(self.racine().join(relatif)).unwrap();
    }

    /// Résumé de couverture : `(chemin relatif, lignes, couvertes, branches, couvertes)`.
    pub fn programmer_couverture(&mut self, fichiers: &[(&str, u64, u64, u64, u64)]) {
        let fichiers: Vec<serde_json::Value> = fichiers
            .iter()
            .map(
                |(relatif, lignes, lignes_couvertes, branches, branches_couvertes)| {
                    serde_json::json!({
                        "filename": self.racine().join(relatif).to_string_lossy(),
                        "summary": {
                            "lines": { "count": lignes, "covered": lignes_couvertes },
                            "branches": { "count": branches, "covered": branches_couvertes }
                        }
                    })
                },
            )
            .collect();
        let json = serde_json::json!({ "data": [{ "files": fichiers }] }).to_string();
        self.executeur.programmer("llvm-cov", true, &json);
    }

    pub fn verifier(&mut self) -> Vec<String> {
        let racine = self.dossier.path().to_path_buf();
        crate::verification::verifier(&racine, &mut self.executeur)
    }
}

/// Rapport de cargo-mutants : base réussie puis `(fichier, description, summary)`.
pub fn rapport_mutations(mutants: &[(&str, &str, &str)]) -> String {
    let mut issues = vec![serde_json::json!({ "scenario": "Baseline", "summary": "Success" })];
    for (fichier, description, summary) in mutants {
        issues.push(serde_json::json!({
            "scenario": { "Mutant": {
                "name": format!("{fichier}:10:5: {description}"),
                "file": fichier
            } },
            "summary": summary
        }));
    }
    serde_json::json!({ "outcomes": issues }).to_string()
}
