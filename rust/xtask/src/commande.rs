//! Exécuteur réel : lance les outils comme processus du système, dans la racine de l'espace
//! de travail.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::verification::{Executeur, Sortie};

/// Lance un programme dans `racine`, capture sa sortie standard et laisse passer sa sortie
/// d'erreur (progression des outils).
#[derive(Debug, Clone)]
pub struct CommandeSysteme {
    racine: PathBuf,
}

impl CommandeSysteme {
    pub fn new(racine: &Path) -> CommandeSysteme {
        CommandeSysteme {
            racine: racine.to_path_buf(),
        }
    }
}

impl Executeur for CommandeSysteme {
    fn lancer(&mut self, programme: &str, args: &[String]) -> Result<Sortie, String> {
        let sortie = Command::new(programme)
            .args(args)
            .current_dir(&self.racine)
            .stderr(Stdio::inherit())
            .output()
            .map_err(|erreur| format!("{programme} : lancement impossible ({erreur})"))?;
        Ok(Sortie {
            succes: sortie.status.success(),
            stdout: String::from_utf8_lossy(&sortie.stdout).into_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn arguments(valeurs: &[&str]) -> Vec<String> {
        valeurs.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn cargo_version_reussit_et_sa_sortie_est_capturee() {
        let dossier = TempDir::new().unwrap();
        let sortie = CommandeSysteme::new(dossier.path())
            .lancer("cargo", &arguments(&["--version"]))
            .unwrap();
        assert!(sortie.succes);
        assert!(
            sortie.stdout.contains("cargo"),
            "stdout : {}",
            sortie.stdout
        );
    }

    #[test]
    fn le_programme_est_lance_dans_la_racine() {
        let dossier = TempDir::new().unwrap();
        fs::write(
            dossier.path().join("Cargo.toml"),
            "[package]\nname = \"essai\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        let nom = dossier
            .path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        let sortie = CommandeSysteme::new(dossier.path())
            .lancer(
                "cargo",
                &arguments(&["locate-project", "--message-format", "plain"]),
            )
            .unwrap();
        assert!(sortie.succes);
        assert!(sortie.stdout.contains(&nom), "stdout : {}", sortie.stdout);
    }

    #[test]
    fn un_programme_inexistant_est_une_erreur_qui_le_nomme() {
        let dossier = TempDir::new().unwrap();
        let erreur = CommandeSysteme::new(dossier.path())
            .lancer("programme-inexistant-d2r", &[])
            .unwrap_err();
        assert!(
            erreur.contains("programme-inexistant-d2r"),
            "message : {erreur}"
        );
    }

    #[test]
    fn un_programme_qui_sort_en_erreur_rend_un_echec() {
        let dossier = TempDir::new().unwrap();
        let sortie = CommandeSysteme::new(dossier.path())
            .lancer("cargo", &arguments(&["sous-commande-inconnue-d2r"]))
            .unwrap();
        assert!(!sortie.succes);
    }
}
