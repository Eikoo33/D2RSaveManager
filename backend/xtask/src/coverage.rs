//! Reading of the coverage summary of `cargo llvm-cov --branch --json --summary-only`
//! (LLVM JSON export): the files some of whose lines or branches are not covered.

use serde_json::Value;

/// Incompletely covered file; `key` is the coverage ledger key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageGap {
    /// Path relative to the workspace root, `/` separators.
    pub key: String,
    pub missed_lines: u64,
    pub missed_branches: u64,
}

/// Coverage gaps of the `json` summary, sorted by key; `root` is the `backend/` folder.
pub fn gaps(json: &str, root: &str) -> Result<Vec<CoverageGap>, String> {
    let summary: Value = serde_json::from_str(json)
        .map_err(|error| format!("coverage summary: invalid JSON ({error})"))?;
    let files = summary
        .pointer("/data/0/files")
        .and_then(Value::as_array)
        .ok_or_else(unexpected_format)?;
    let root = normalize(root);
    let root = root.trim_end_matches('/');
    let mut gaps = Vec::new();
    for file in files {
        let count = |pointer: &str| {
            file.pointer(pointer)
                .and_then(Value::as_u64)
                .ok_or_else(unexpected_format)
        };
        let missed_lines = count("/summary/lines/count")? - count("/summary/lines/covered")?;
        let missed_branches =
            count("/summary/branches/count")? - count("/summary/branches/covered")?;
        if missed_lines + missed_branches > 0 {
            let path = file
                .get("filename")
                .and_then(Value::as_str)
                .ok_or_else(unexpected_format)?;
            gaps.push(CoverageGap {
                key: relative_key(path, root),
                missed_lines,
                missed_branches,
            });
        }
    }
    gaps.sort_by(|a, b| a.key.cmp(&b.key));
    Ok(gaps)
}

fn unexpected_format() -> String {
    "coverage summary: unexpected format (expected data[0].files and their summary)".to_string()
}

fn normalize(path: &str) -> String {
    path.replace('\\', "/")
}

/// Path relative to `root` (already normalized, without a final `/`), or the full
/// normalized path.
fn relative_key(path: &str, root: &str) -> String {
    let path = normalize(path);
    match path
        .strip_prefix(root)
        .and_then(|rest| rest.strip_prefix('/'))
    {
        Some(relative) => relative.to_string(),
        None => path,
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::*;

    const ROOT: &str = r"C:\dev\D2RSaveManager\backend";

    /// Summary reduced to the observed format (LLVM export 3.1.0); each file is
    /// `(path, lines, covered lines, branches, covered branches)`.
    fn summary(files: &[(&str, u64, u64, u64, u64)]) -> String {
        let files: Vec<String> = files
            .iter()
            .map(|(path, lines, covered_lines, branches, covered_branches)| {
                serde_json::json!({
                    "filename": path,
                    "summary": {
                        "lines": { "count": lines, "covered": covered_lines, "percent": 0.0 },
                        "branches": {
                            "count": branches,
                            "covered": covered_branches,
                            "notcovered": branches - covered_branches,
                            "percent": 0.0
                        }
                    }
                })
                .to_string()
            })
            .collect();
        format!(
            r#"{{"data":[{{"files":[{}],"totals":{{}}}}],"type":"llvm.coverage.json.export","version":"3.1.0"}}"#,
            files.join(",")
        )
    }

    fn gap(key: &str, missed_lines: u64, missed_branches: u64) -> CoverageGap {
        CoverageGap {
            key: key.to_string(),
            missed_lines,
            missed_branches,
        }
    }

    #[tag(unit)]
    #[test]
    fn a_fully_covered_file_is_ignored() {
        let json = summary(&[
            (
                r"C:\dev\D2RSaveManager\backend\xtask\src\ledger.rs",
                111,
                111,
                10,
                10,
            ),
            (
                r"C:\dev\D2RSaveManager\backend\crates\d2r-server\src\main.rs",
                1,
                1,
                0,
                0,
            ),
        ]);
        assert_eq!(gaps(&json, ROOT).unwrap(), vec![]);
    }

    #[tag(unit)]
    #[test]
    fn missed_lines_make_a_gap() {
        let json = summary(&[(
            r"C:\dev\D2RSaveManager\backend\xtask\src\main.rs",
            3,
            1,
            0,
            0,
        )]);
        assert_eq!(
            gaps(&json, ROOT).unwrap(),
            vec![gap("xtask/src/main.rs", 2, 0)]
        );
    }

    #[tag(unit)]
    #[test]
    fn missed_branches_alone_make_a_gap() {
        let json = summary(&[(
            r"C:\dev\D2RSaveManager\backend\xtask\src\lib.rs",
            5,
            5,
            4,
            1,
        )]);
        assert_eq!(
            gaps(&json, ROOT).unwrap(),
            vec![gap("xtask/src/lib.rs", 0, 3)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_windows_path_is_made_relative_and_normalized() {
        let json = summary(&[(
            r"C:\dev\D2RSaveManager\backend\crates\d2r-core\src\parser\huffman.rs",
            2,
            0,
            2,
            0,
        )]);
        assert_eq!(
            gaps(&json, ROOT).unwrap(),
            vec![gap("crates/d2r-core/src/parser/huffman.rs", 2, 2)]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_root_may_end_with_a_separator() {
        let json = summary(&[(
            r"C:\dev\D2RSaveManager\backend\xtask\src\main.rs",
            1,
            0,
            0,
            0,
        )]);
        let expected = vec![gap("xtask/src/main.rs", 1, 0)];
        assert_eq!(
            gaps(&json, r"C:\dev\D2RSaveManager\backend\").unwrap(),
            expected
        );
        assert_eq!(
            gaps(&json, "C:/dev/D2RSaveManager/backend/").unwrap(),
            expected
        );
        assert_eq!(
            gaps(&json, "C:/dev/D2RSaveManager/backend").unwrap(),
            expected
        );
    }

    #[tag(unit)]
    #[test]
    fn a_file_outside_the_root_keeps_its_full_normalized_path() {
        let json = summary(&[
            (r"C:\another\src\lib.rs", 1, 0, 0, 0),
            (r"C:\dev\D2RSaveManager\rust-bis\src\lib.rs", 1, 0, 0, 0),
        ]);
        assert_eq!(
            gaps(&json, ROOT).unwrap(),
            vec![
                gap("C:/another/src/lib.rs", 1, 0),
                gap("C:/dev/D2RSaveManager/rust-bis/src/lib.rs", 1, 0),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn invalid_json_is_refused() {
        let error = gaps("{ not json", ROOT).unwrap_err();
        assert!(
            error.starts_with("coverage summary: invalid JSON ("),
            "message: {error}"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_missing_structure_is_refused() {
        for json in [
            "{}",
            r#"{"data":[]}"#,
            r#"{"data":[{"totals":{}}]}"#,
            r#"{"data":[{"files":[{"filename":"a.rs"}]}]}"#,
        ] {
            let error = gaps(json, ROOT).unwrap_err();
            assert_eq!(
                error,
                "coverage summary: unexpected format (expected data[0].files and their summary)",
                "{json}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn gaps_are_sorted_by_key() {
        let json = summary(&[
            (
                r"C:\dev\D2RSaveManager\backend\xtask\src\main.rs",
                1,
                0,
                0,
                0,
            ),
            (
                r"C:\dev\D2RSaveManager\backend\crates\d2r-app\src\lib.rs",
                1,
                0,
                0,
                0,
            ),
            (
                r"C:\dev\D2RSaveManager\backend\crates\d2r-core\src\lib.rs",
                1,
                0,
                0,
                0,
            ),
        ]);
        let keys: Vec<String> = gaps(&json, ROOT)
            .unwrap()
            .into_iter()
            .map(|gap| gap.key)
            .collect();
        assert_eq!(
            keys,
            [
                "crates/d2r-app/src/lib.rs",
                "crates/d2r-core/src/lib.rs",
                "xtask/src/main.rs"
            ]
        );
    }
}
