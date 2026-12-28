//! Gate on the types of the tests: each test function carries exactly one `#[tag(type)]`
//! (crate `d2r-test-tag`), whose type is one of [`TYPES`].

use std::fs;
use std::path::Path;

use crate::layers::{self, SourceFile, tokens};

/// The types of the tests, in the order they are shown.
pub const TYPES: [&str; 4] = ["unit", "integration", "golden", "measure"];

/// What the sources show of the types of their tests.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Judgement {
    /// Number of tests of each type, in the order of [`TYPES`].
    counts: [usize; TYPES.len()],
    /// The tests without exactly one known type, in the order of the sources.
    errors: Vec<String>,
}

/// Number of tests of each type in the workspace `root` (the `backend/` folder), in the order
/// of [`TYPES`], or the gaps, as `tags: ` messages: the tests without exactly one known type, or
/// the folder that cannot be read.
pub fn check(root: &Path) -> Result<[usize; TYPES.len()], Vec<String>> {
    let judgement = match read_sources(root) {
        Ok(files) => judge(&files),
        Err(error) => return Err(vec![format!("tags: {error}")]),
    };
    if judgement.errors.is_empty() {
        return Ok(judgement.counts);
    }
    let errors = judgement.errors.iter();
    Err(errors.map(|error| format!("tags: {error}")).collect())
}

/// Table of the number of tests of each type.
pub fn table(counts: &[usize; TYPES.len()]) -> String {
    let mut table = "type        | tests".to_string();
    for (test_type, count) in TYPES.iter().zip(counts) {
        table.push_str(&format!("\n{test_type:<11} | {count:>5}"));
    }
    table
}

/// The sources that may hold tests, sorted by path relative to `root`: those of the folders
/// `src` and `tests` of each crate and of `xtask`.
fn read_sources(root: &Path) -> Result<Vec<SourceFile>, String> {
    let entries = fs::read_dir(root.join("crates"))
        .and_then(Iterator::collect::<Result<Vec<_>, _>>)
        .map_err(|error| format!("crates unreadable ({error})"))?;
    let mut packages: Vec<String> = entries
        .iter()
        .map(|entry| format!("crates/{}", entry.file_name().to_string_lossy()))
        .collect();
    packages.push("xtask".to_string());
    let mut sources = Vec::new();
    for package in packages {
        for folder in ["src", "tests"].map(|name| format!("{package}/{name}")) {
            let path = root.join(&folder);
            if path.is_dir() {
                let files = layers::read_sources(&path)
                    .map_err(|error| format!("{folder} unreadable ({error})"))?;
                sources.extend(files.into_iter().map(|file| SourceFile {
                    path: format!("{folder}/{}", file.path),
                    text: file.text,
                }));
            }
        }
    }
    sources.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(sources)
}

/// Judges the tags of the tests of `files`.
fn judge(files: &[SourceFile]) -> Judgement {
    let mut judgement = Judgement::default();
    for file in files {
        for test in tests_of(&tokens(&file.text)) {
            match test.type_index() {
                Ok(index) => judgement.counts[index] += 1,
                Err(error) => {
                    let message = format!("{}: {}: {error}", file.path, test.name);
                    judgement.errors.push(message);
                }
            }
        }
    }
    judgement
}

/// A test function and the arguments of its `tag` attributes.
struct Test {
    name: String,
    tags: Vec<String>,
}

impl Test {
    /// Index in [`TYPES`] of its type, or why it has none.
    fn type_index(&self) -> Result<usize, String> {
        match self.tags.as_slice() {
            [] => Err("no tag".to_string()),
            [tag] => TYPES.iter().position(|known| known == tag).ok_or_else(|| {
                let known = TYPES.join(", ");
                format!("unknown type \"{tag}\" ({known} expected)")
            }),
            tags => Err(format!("{} tags, only one expected", tags.len())),
        }
    }
}

/// The test functions among `tokens`: those with an attribute `test` or `…::test`, with
/// arguments or not.
fn tests_of(tokens: &[String]) -> Vec<Test> {
    let mut tests = Vec::new();
    let mut attributes: Vec<Attribute> = Vec::new();
    let mut rest = tokens;
    while let [token, after @ ..] = rest {
        rest = after;
        match (token.as_str(), after) {
            // an attribute without name, that changes nothing, for the `#` of `#![…]`
            ("#", _) => {
                let attribute = up_to_closing_bracket(after);
                attributes.push(Attribute::parse(attribute));
                rest = &after[attribute.len()..];
            }
            ("fn", [name, ..]) => {
                if attributes.iter().any(|attribute| attribute.name == "test") {
                    tests.push(Test {
                        name: name.clone(),
                        tags: attributes
                            .drain(..)
                            .filter(|attribute| attribute.name == "tag")
                            .map(|attribute| attribute.arguments)
                            .collect(),
                    });
                }
            }
            // the attributes read were those of another item
            (";" | "{" | "}", _) => attributes.clear(),
            _ => {}
        }
    }
    tests
}

/// The tokens from the `[` that starts `tokens` to the one before its closing `]`, none if they
/// do not start with a `[`.
fn up_to_closing_bracket(tokens: &[String]) -> &[String] {
    let mut depth = 0;
    let length = tokens
        .iter()
        .take_while(|token| {
            match token.as_str() {
                "[" => depth += 1,
                "]" => depth -= 1,
                _ => {}
            }
            depth > 0
        })
        .count();
    &tokens[..length]
}

/// An attribute: the last name of its path (`test` for `tokio::test`) and its arguments.
struct Attribute {
    name: String,
    arguments: String,
}

impl Attribute {
    /// Reads the tokens of an attribute, from its `[`, without its closing `]`.
    fn parse(tokens: &[String]) -> Attribute {
        let mut parts = tokens.splitn(2, |token| token == "(");
        let path = parts.next().unwrap_or_default();
        let arguments = parts.next().unwrap_or_default().concat();
        Attribute {
            name: path.last().cloned().unwrap_or_default(),
            arguments: arguments.trim_end_matches(')').to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use d2r_test_tag::tag;
    use tempfile::TempDir;

    use super::*;

    fn judged(text: &str) -> Judgement {
        judge(&[SourceFile {
            path: "crates/a/src/b.rs".to_string(),
            text: text.to_string(),
        }])
    }

    fn compliant(counts: [usize; 4]) -> Judgement {
        Judgement {
            counts,
            errors: Vec::new(),
        }
    }

    #[tag(unit)]
    #[test]
    fn the_tests_of_each_type_are_counted() {
        let text = "#[tag(unit)]\n#[test]\nfn a() {}\n\
                    #[tag(unit)]\n#[test]\nfn b() {}\n\
                    #[tag(integration)]\n#[tokio::test]\nasync fn c() {}\n\
                    #[tag(golden)]\n#[tokio::test(flavor = \"current_thread\")]\nasync fn d() {}\n\
                    #[tag(measure)]\n#[test]\n#[ignore = \"on demand\"]\nfn e() {}\n";
        assert_eq!(judged(text), compliant([2, 1, 1, 1]));
    }

    #[tag(unit)]
    #[test]
    fn a_test_without_tag_is_an_error() {
        let text = "#[tag(unit)]\n#[test]\nfn a() {}\n#[test]\nfn b() {}\n\
                    #[ignore]\n#[tokio::test(start_paused = true)]\npub(crate) async fn c() {}\n";
        assert_eq!(
            judged(text),
            Judgement {
                counts: [1, 0, 0, 0],
                errors: vec![
                    "crates/a/src/b.rs: b: no tag".to_string(),
                    "crates/a/src/b.rs: c: no tag".to_string(),
                ],
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn a_test_with_two_tags_is_an_error() {
        let text = "#[tag(unit)]\n#[tag(golden)]\n#[test]\nfn a() {}\n";
        assert_eq!(
            judged(text).errors,
            ["crates/a/src/b.rs: a: 2 tags, only one expected"]
        );
        assert_eq!(judged(text).counts, [0; 4]);
    }

    #[tag(unit)]
    #[test]
    fn a_tag_that_is_not_one_known_type_is_an_error() {
        let text = "#[tag(component)]\n#[test]\nfn a() {}\n\
                    #[d2r_test_tag::tag(unit, golden)]\n#[test]\nfn b() {}\n\
                    #[tag]\n#[test]\nfn c() {}\n";
        let expected = "(unit, integration, golden, measure expected)";
        assert_eq!(
            judged(text).errors,
            [
                format!("crates/a/src/b.rs: a: unknown type \"component\" {expected}"),
                format!("crates/a/src/b.rs: b: unknown type \"unit,golden\" {expected}"),
                format!("crates/a/src/b.rs: c: unknown type \"\" {expected}"),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_function_that_is_no_test_needs_no_tag() {
        let text = "#![allow(dead_code)]\n#[cfg(test)]\nfn a() {}\n#[tag(unit)]\nfn b() {}\n\
                    #[cfg(test)]\nmod tests { fn c() {} }\n#[test]\nconst F: u8 = 0; fn d() {}\n\
                    #[test]\nstruct S {} fn e() {}\nmod m { #[test] } fn f() {}\n";
        assert_eq!(judged(text), compliant([0; 4]));
    }

    #[tag(unit)]
    #[test]
    fn a_test_written_in_a_comment_or_in_a_literal_is_no_test() {
        let text = "// #[test]\nfn a() {}\n/// #[test]\nfn b() {}\n/* #[test] */ fn c() {}\n\
                    const T: &str = \"#[test] fn d() {}\";\nconst R: &str = r#\"#[test] fn e() {}\"#;\n";
        assert_eq!(judged(text), compliant([0; 4]));
    }

    #[tag(unit)]
    #[test]
    fn a_comment_between_the_attributes_changes_nothing() {
        let text =
            "#[tag(unit)]\n// why\n#[allow(clippy::x, y = [1])]\n/// what\n#[test]\nfn a() {}";
        assert_eq!(judged(text), compliant([1, 0, 0, 0]));
    }

    #[tag(unit)]
    #[test]
    fn an_attribute_left_open_stops_at_the_end_of_the_text() {
        assert_eq!(judged("#[test"), compliant([0; 4]));
    }

    fn write(root: &TempDir, relative: &str, content: &[u8]) {
        let path = root.path().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    #[tag(unit)]
    #[test]
    fn the_sources_are_those_of_every_crate_and_of_xtask_with_their_tests() {
        let root = TempDir::new().unwrap();
        for path in [
            "xtask/tests/usage.rs",
            "xtask/src/lib.rs",
            "crates/b/src/lib.rs",
            "crates/a/tests/t.rs",
            "crates/a/src/x/y.rs",
            "crates/a/src/x.rs",
            "crates/a/src/notes.md",
            "crates/a/build.rs",
            "crates/notes.txt",
            "target/src/lib.rs",
        ] {
            write(&root, path, path.as_bytes());
        }
        let read = read_sources(root.path()).unwrap();
        let paths: Vec<&str> = read.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "crates/a/src/x.rs",
                "crates/a/src/x/y.rs",
                "crates/a/tests/t.rs",
                "crates/b/src/lib.rs",
                "xtask/src/lib.rs",
                "xtask/tests/usage.rs",
            ]
        );
        assert!(read.iter().all(|file| file.text == file.path));
    }

    #[tag(unit)]
    #[test]
    fn a_missing_folder_of_the_crates_is_an_error() {
        let root = TempDir::new().unwrap();
        let error = read_sources(root.path()).unwrap_err();
        assert!(error.starts_with("crates unreadable ("), "{error}");
    }

    #[tag(unit)]
    #[test]
    fn a_source_that_is_no_text_is_an_error_naming_its_folder() {
        let root = TempDir::new().unwrap();
        write(&root, "crates/a/src/lib.rs", &[0xff]);
        let error = read_sources(root.path()).unwrap_err();
        assert!(error.starts_with("crates/a/src unreadable ("), "{error}");
    }

    #[tag(unit)]
    #[test]
    fn the_tests_of_the_workspace_are_counted_unless_one_has_no_tag() {
        let root = TempDir::new().unwrap();
        write(
            &root,
            "crates/a/src/a.rs",
            b"#[tag(unit)] #[test] fn a() {}",
        );
        write(
            &root,
            "xtask/tests/b.rs",
            b"#[tag(golden)] #[test] fn b() {}",
        );
        assert_eq!(check(root.path()), Ok([1, 0, 1, 0]));

        write(&root, "xtask/src/c.rs", b"#[test] fn c() {}");
        let gaps = ["tags: xtask/src/c.rs: c: no tag".to_string()];
        assert_eq!(check(root.path()), Err(gaps.to_vec()));
    }

    #[tag(unit)]
    #[test]
    fn the_table_gives_the_number_of_tests_of_each_type() {
        assert_eq!(
            table(&[2949, 701, 51, 2]),
            "type        | tests\n\
             unit        |  2949\n\
             integration |   701\n\
             golden      |    51\n\
             measure     |     2"
        );
    }
}
