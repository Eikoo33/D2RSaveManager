//! Lecture du rapport de `cargo mutants` (`mutants.out/outcomes.json`, version 27.1.0) :
//! les mutants manqués ou en délai dépassé, clés du registre des survivants.

use serde_json::Value;

/// Écarts de mutation de `outcomes_json`, triés, doublons conservés ; chaque clé est
/// `<fichier relatif, séparateurs '/'>: <description affichée par cargo-mutants>`, sans ligne
/// ni colonne. Un scénario de base en échec est une erreur.
pub fn ecarts(outcomes_json: &str) -> Result<Vec<String>, String> {
    let rapport: Value = serde_json::from_str(outcomes_json)
        .map_err(|erreur| format!("rapport de mutations : JSON invalide ({erreur})"))?;
    let issues = rapport
        .get("outcomes")
        .and_then(Value::as_array)
        .ok_or_else(format_inattendu)?;
    let mut ecarts = Vec::new();
    for issue in issues {
        let summary = issue
            .get("summary")
            .and_then(Value::as_str)
            .ok_or_else(format_inattendu)?;
        match issue.get("scenario") {
            Some(Value::String(scenario)) if scenario == "Baseline" => {
                if summary != "Success" {
                    return Err(format!(
                        "rapport de mutations : le scénario de base a échoué ({summary})"
                    ));
                }
            }
            Some(Value::Object(scenario)) if scenario.contains_key("Mutant") => {
                if matches!(summary, "MissedMutant" | "Timeout") {
                    ecarts.push(cle(&scenario["Mutant"]).ok_or_else(format_inattendu)?);
                }
            }
            _ => return Err(format_inattendu()),
        }
    }
    ecarts.sort();
    Ok(ecarts)
}

fn format_inattendu() -> String {
    "rapport de mutations : format inattendu (outcomes[], scenario, summary et Mutant.name / file attendus)"
        .to_string()
}

/// `<fichier>: <description>` à partir de `name` (`<fichier>:<ligne>:<colonne>: <description>`).
fn cle(mutant: &Value) -> Option<String> {
    let fichier = mutant.get("file")?.as_str()?;
    let nom = mutant.get("name")?.as_str()?;
    let position = nom.strip_prefix(fichier)?.strip_prefix(':')?;
    let (_ligne, reste) = position.split_once(':')?;
    let (_colonne, description) = reste.split_once(": ")?;
    Some(format!("{}: {description}", fichier.replace('\\', "/")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scénario de base au format observé, `summary` valant `Success` ou `Failure`.
    fn base(summary: &str) -> serde_json::Value {
        serde_json::json!({
            "scenario": "Baseline",
            "summary": summary,
            "log_path": "log/baseline.log",
            "diff_path": null,
            "phase_results": []
        })
    }

    /// Mutant au format observé ; `fichier` sert au champ `file` et au début de `name`.
    fn mutant(
        fichier: &str,
        ligne: u64,
        colonne: u64,
        description: &str,
        summary: &str,
    ) -> serde_json::Value {
        serde_json::json!({
            "scenario": {
                "Mutant": {
                    "name": format!("{fichier}:{ligne}:{colonne}: {description}"),
                    "package": "xtask",
                    "file": fichier,
                    "function": {
                        "function_name": "comparer",
                        "return_type": "-> Vec<String>",
                        "span": { "start": { "line": 51, "column": 1 }, "end": { "line": 71, "column": 2 } }
                    },
                    "span": {
                        "start": { "line": ligne, "column": colonne },
                        "end": { "line": ligne, "column": colonne + 1 }
                    },
                    "replacement": ">=",
                    "genre": "BinaryOperator"
                }
            },
            "summary": summary,
            "log_path": "log/mutant.log",
            "diff_path": "diff/mutant.diff",
            "phase_results": []
        })
    }

    fn rapport(issues: Vec<serde_json::Value>) -> String {
        serde_json::json!({
            "outcomes": issues,
            "total_mutants": 0,
            "missed": 0,
            "caught": 0,
            "timeout": 0,
            "unviable": 0,
            "success": 0,
            "cargo_mutants_version": "27.1.0"
        })
        .to_string()
    }

    const DESCRIPTION: &str = "replace > with >= in comparer";

    #[test]
    fn un_mutant_pris_est_ignore() {
        let json = rapport(vec![
            base("Success"),
            mutant("xtask/src/registre.rs", 62, 32, DESCRIPTION, "CaughtMutant"),
        ]);
        assert_eq!(ecarts(&json).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn un_mutant_manque_fait_un_ecart_sans_ligne_ni_colonne() {
        let json = rapport(vec![
            base("Success"),
            mutant("xtask/src/registre.rs", 62, 32, DESCRIPTION, "MissedMutant"),
        ]);
        assert_eq!(
            ecarts(&json).unwrap(),
            ["xtask/src/registre.rs: replace > with >= in comparer"]
        );
    }

    #[test]
    fn un_mutant_en_delai_depasse_fait_un_ecart() {
        let json = rapport(vec![
            base("Success"),
            mutant(
                "xtask/src/registre.rs",
                19,
                9,
                "replace Registre::lire -> Result<Registre, String> with Ok(Default::default())",
                "Timeout",
            ),
        ]);
        assert_eq!(
            ecarts(&json).unwrap(),
            [
                "xtask/src/registre.rs: replace Registre::lire -> Result<Registre, String> with Ok(Default::default())"
            ]
        );
    }

    #[test]
    fn un_mutant_non_viable_est_ignore() {
        let json = rapport(vec![
            base("Success"),
            mutant("xtask/src/couverture.rs", 17, 5, DESCRIPTION, "Unviable"),
        ]);
        assert_eq!(ecarts(&json).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn un_scenario_de_base_en_echec_est_une_erreur() {
        let json = rapport(vec![
            base("Failure"),
            mutant("xtask/src/registre.rs", 62, 32, DESCRIPTION, "MissedMutant"),
        ]);
        let erreur = ecarts(&json).unwrap_err();
        assert!(erreur.contains("base"), "message : {erreur}");
    }

    #[test]
    fn les_doublons_sont_conserves() {
        let json = rapport(vec![
            base("Success"),
            mutant("xtask/src/registre.rs", 62, 32, DESCRIPTION, "MissedMutant"),
            mutant("xtask/src/registre.rs", 64, 18, DESCRIPTION, "MissedMutant"),
        ]);
        assert_eq!(
            ecarts(&json).unwrap(),
            [
                "xtask/src/registre.rs: replace > with >= in comparer",
                "xtask/src/registre.rs: replace > with >= in comparer"
            ]
        );
    }

    #[test]
    fn un_chemin_windows_est_normalise() {
        let json = rapport(vec![
            base("Success"),
            mutant(
                r"crates\d2r-core\src\lib.rs",
                3,
                7,
                DESCRIPTION,
                "MissedMutant",
            ),
        ]);
        assert_eq!(
            ecarts(&json).unwrap(),
            ["crates/d2r-core/src/lib.rs: replace > with >= in comparer"]
        );
    }

    #[test]
    fn un_json_invalide_est_refuse() {
        let erreur = ecarts("{ pas du json").unwrap_err();
        assert!(erreur.contains("JSON"), "message : {erreur}");
    }

    #[test]
    fn un_format_inattendu_est_refuse() {
        let sans_nom = {
            let mut m = mutant("a.rs", 1, 1, DESCRIPTION, "MissedMutant");
            m["scenario"]["Mutant"]
                .as_object_mut()
                .unwrap()
                .remove("name");
            m
        };
        let sans_fichier = {
            let mut m = mutant("a.rs", 1, 1, DESCRIPTION, "MissedMutant");
            m["scenario"]["Mutant"]
                .as_object_mut()
                .unwrap()
                .remove("file");
            m
        };
        let nom_sans_position = {
            let mut m = mutant("a.rs", 1, 1, DESCRIPTION, "MissedMutant");
            m["scenario"]["Mutant"]["name"] =
                serde_json::json!("a.rs: replace > with >= in comparer");
            m
        };
        let sans_summary = {
            let mut m = mutant("a.rs", 1, 1, DESCRIPTION, "MissedMutant");
            m.as_object_mut().unwrap().remove("summary");
            m
        };
        let scenario_inconnu = serde_json::json!({ "scenario": 42, "summary": "MissedMutant" });
        let scenario_chaine_inconnu =
            serde_json::json!({ "scenario": "Autre", "summary": "Success" });
        let scenario_objet_sans_mutant =
            serde_json::json!({ "scenario": { "Autre": {} }, "summary": "CaughtMutant" });
        let mut cas = vec!["{}".to_string(), r#"{"outcomes":{}}"#.to_string()];
        for issue in [
            sans_nom,
            sans_fichier,
            nom_sans_position,
            sans_summary,
            scenario_inconnu,
            scenario_chaine_inconnu,
            scenario_objet_sans_mutant,
        ] {
            cas.push(rapport(vec![base("Success"), issue]));
        }
        for json in cas {
            let erreur = ecarts(&json).unwrap_err();
            assert!(erreur.contains("format"), "{json} : {erreur}");
        }
    }

    #[test]
    fn les_ecarts_sont_tries() {
        let json = rapport(vec![
            mutant("xtask/src/registre.rs", 62, 32, DESCRIPTION, "MissedMutant"),
            base("Success"),
            mutant(
                "crates/d2r-core/src/lib.rs",
                9,
                1,
                "replace f -> bool with true",
                "Timeout",
            ),
            mutant(
                "crates/d2r-core/src/lib.rs",
                2,
                1,
                "replace f -> bool with false",
                "MissedMutant",
            ),
        ]);
        assert_eq!(
            ecarts(&json).unwrap(),
            [
                "crates/d2r-core/src/lib.rs: replace f -> bool with false",
                "crates/d2r-core/src/lib.rs: replace f -> bool with true",
                "xtask/src/registre.rs: replace > with >= in comparer"
            ]
        );
    }
}
