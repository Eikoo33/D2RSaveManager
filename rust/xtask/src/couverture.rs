//! Lecture du résumé de couverture de `cargo llvm-cov --branch --json --summary-only`
//! (export JSON de LLVM) : les fichiers dont des lignes ou des branches ne sont pas couvertes.

use serde_json::Value;

/// Fichier incomplètement couvert ; `cle` est la clé du registre de couverture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ecart {
    /// Chemin relatif à la racine de l'espace de travail, séparateurs `/`.
    pub cle: String,
    pub lignes_manquees: u64,
    pub branches_manquees: u64,
}

/// Écarts de couverture du résumé `json`, triés par clé ; `racine` est le dossier `rust/`.
pub fn ecarts(json: &str, racine: &str) -> Result<Vec<Ecart>, String> {
    let resume: Value = serde_json::from_str(json)
        .map_err(|erreur| format!("résumé de couverture : JSON invalide ({erreur})"))?;
    let fichiers = resume
        .pointer("/data/0/files")
        .and_then(Value::as_array)
        .ok_or_else(format_inattendu)?;
    let racine = normaliser(racine);
    let racine = racine.trim_end_matches('/');
    let mut ecarts = Vec::new();
    for fichier in fichiers {
        let nombre = |pointeur: &str| {
            fichier
                .pointer(pointeur)
                .and_then(Value::as_u64)
                .ok_or_else(format_inattendu)
        };
        let lignes_manquees = nombre("/summary/lines/count")? - nombre("/summary/lines/covered")?;
        let branches_manquees =
            nombre("/summary/branches/count")? - nombre("/summary/branches/covered")?;
        if lignes_manquees + branches_manquees > 0 {
            let chemin = fichier
                .get("filename")
                .and_then(Value::as_str)
                .ok_or_else(format_inattendu)?;
            ecarts.push(Ecart {
                cle: cle(chemin, racine),
                lignes_manquees,
                branches_manquees,
            });
        }
    }
    ecarts.sort_by(|a, b| a.cle.cmp(&b.cle));
    Ok(ecarts)
}

fn format_inattendu() -> String {
    "résumé de couverture : format inattendu (data[0].files et leur summary attendus)".to_string()
}

fn normaliser(chemin: &str) -> String {
    chemin.replace('\\', "/")
}

/// Chemin relatif à `racine` (déjà normalisée, sans `/` final), ou chemin complet normalisé.
fn cle(chemin: &str, racine: &str) -> String {
    let chemin = normaliser(chemin);
    match chemin
        .strip_prefix(racine)
        .and_then(|reste| reste.strip_prefix('/'))
    {
        Some(relatif) => relatif.to_string(),
        None => chemin,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RACINE: &str = r"C:\dev\D2RSaveManager\rust";

    /// Résumé réduit au format observé (export LLVM 3.1.0) ; chaque fichier est
    /// `(chemin, lignes, lignes couvertes, branches, branches couvertes)`.
    fn resume(fichiers: &[(&str, u64, u64, u64, u64)]) -> String {
        let fichiers: Vec<String> = fichiers
            .iter()
            .map(
                |(chemin, lignes, lignes_couvertes, branches, branches_couvertes)| {
                    serde_json::json!({
                    "filename": chemin,
                    "summary": {
                        "lines": { "count": lignes, "covered": lignes_couvertes, "percent": 0.0 },
                        "branches": {
                            "count": branches,
                            "covered": branches_couvertes,
                            "notcovered": branches - branches_couvertes,
                            "percent": 0.0
                        }
                    }
                })
                .to_string()
                },
            )
            .collect();
        format!(
            r#"{{"data":[{{"files":[{}],"totals":{{}}}}],"type":"llvm.coverage.json.export","version":"3.1.0"}}"#,
            fichiers.join(",")
        )
    }

    fn ecart(cle: &str, lignes_manquees: u64, branches_manquees: u64) -> Ecart {
        Ecart {
            cle: cle.to_string(),
            lignes_manquees,
            branches_manquees,
        }
    }

    #[test]
    fn un_fichier_complet_est_ignore() {
        let json = resume(&[
            (
                r"C:\dev\D2RSaveManager\rust\xtask\src\registre.rs",
                111,
                111,
                10,
                10,
            ),
            (
                r"C:\dev\D2RSaveManager\rust\crates\d2r-server\src\main.rs",
                1,
                1,
                0,
                0,
            ),
        ]);
        assert_eq!(ecarts(&json, RACINE).unwrap(), vec![]);
    }

    #[test]
    fn des_lignes_manquees_font_un_ecart() {
        let json = resume(&[(r"C:\dev\D2RSaveManager\rust\xtask\src\main.rs", 3, 1, 0, 0)]);
        assert_eq!(
            ecarts(&json, RACINE).unwrap(),
            vec![ecart("xtask/src/main.rs", 2, 0)]
        );
    }

    #[test]
    fn des_branches_manquees_seules_font_un_ecart() {
        let json = resume(&[(r"C:\dev\D2RSaveManager\rust\xtask\src\lib.rs", 5, 5, 4, 1)]);
        assert_eq!(
            ecarts(&json, RACINE).unwrap(),
            vec![ecart("xtask/src/lib.rs", 0, 3)]
        );
    }

    #[test]
    fn un_chemin_windows_est_relativise_et_normalise() {
        let json = resume(&[(
            r"C:\dev\D2RSaveManager\rust\crates\d2r-core\src\parser\huffman.rs",
            2,
            0,
            2,
            0,
        )]);
        assert_eq!(
            ecarts(&json, RACINE).unwrap(),
            vec![ecart("crates/d2r-core/src/parser/huffman.rs", 2, 2)]
        );
    }

    #[test]
    fn la_racine_peut_finir_par_un_separateur() {
        let json = resume(&[(r"C:\dev\D2RSaveManager\rust\xtask\src\main.rs", 1, 0, 0, 0)]);
        let attendu = vec![ecart("xtask/src/main.rs", 1, 0)];
        assert_eq!(
            ecarts(&json, r"C:\dev\D2RSaveManager\rust\").unwrap(),
            attendu
        );
        assert_eq!(
            ecarts(&json, "C:/dev/D2RSaveManager/rust/").unwrap(),
            attendu
        );
        assert_eq!(
            ecarts(&json, "C:/dev/D2RSaveManager/rust").unwrap(),
            attendu
        );
    }

    #[test]
    fn un_fichier_hors_racine_garde_son_chemin_complet_normalise() {
        let json = resume(&[
            (r"C:\autre\src\lib.rs", 1, 0, 0, 0),
            (r"C:\dev\D2RSaveManager\rust-bis\src\lib.rs", 1, 0, 0, 0),
        ]);
        assert_eq!(
            ecarts(&json, RACINE).unwrap(),
            vec![
                ecart("C:/autre/src/lib.rs", 1, 0),
                ecart("C:/dev/D2RSaveManager/rust-bis/src/lib.rs", 1, 0),
            ]
        );
    }

    #[test]
    fn un_json_invalide_est_refuse() {
        let erreur = ecarts("{ pas du json", RACINE).unwrap_err();
        assert!(erreur.contains("JSON"), "message : {erreur}");
    }

    #[test]
    fn une_structure_absente_est_refusee() {
        for json in [
            "{}",
            r#"{"data":[]}"#,
            r#"{"data":[{"totals":{}}]}"#,
            r#"{"data":[{"files":[{"filename":"a.rs"}]}]}"#,
        ] {
            let erreur = ecarts(json, RACINE).unwrap_err();
            assert!(erreur.contains("format"), "{json} : {erreur}");
        }
    }

    #[test]
    fn les_ecarts_sont_tries_par_cle() {
        let json = resume(&[
            (r"C:\dev\D2RSaveManager\rust\xtask\src\main.rs", 1, 0, 0, 0),
            (
                r"C:\dev\D2RSaveManager\rust\crates\d2r-app\src\lib.rs",
                1,
                0,
                0,
                0,
            ),
            (
                r"C:\dev\D2RSaveManager\rust\crates\d2r-core\src\lib.rs",
                1,
                0,
                0,
                0,
            ),
        ]);
        let cles: Vec<String> = ecarts(&json, RACINE)
            .unwrap()
            .into_iter()
            .map(|ecart| ecart.cle)
            .collect();
        assert_eq!(
            cles,
            [
                "crates/d2r-app/src/lib.rs",
                "crates/d2r-core/src/lib.rs",
                "xtask/src/main.rs"
            ]
        );
    }
}
