//! Gate on the layers of the top-level modules of `d2r-app`: a module may only cite a module
//! of a strictly lower layer.

use std::collections::{BTreeMap, BTreeSet};

use crate::ledger::{self, Ledger, SEPARATOR};

/// Layer of each top-level module, read from the layers file: one `module | layer` line per
/// module, blank lines and `#…` lines ignored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layers {
    by_module: BTreeMap<String, u32>,
}

impl Layers {
    /// Parses a layers file; an error names the line at fault.
    pub fn parse(text: &str) -> Result<Layers, String> {
        let mut by_module = BTreeMap::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let content = line.trim();
            if content.is_empty() || content.starts_with('#') {
                continue;
            }
            let Some((module, layer)) = content.split_once(SEPARATOR) else {
                return Err(format!("line {number}: expected format \"module | layer\""));
            };
            let layer = layer.trim();
            let Ok(layer) = layer.parse::<u32>() else {
                return Err(format!("line {number}: layer \"{layer}\" is not a number"));
            };
            let module = module.trim();
            if by_module.insert(module.to_string(), layer).is_some() {
                return Err(format!("line {number}: module \"{module}\" listed twice"));
            }
        }
        Ok(Layers { by_module })
    }

    /// Layer of `module`, if the file lists it.
    pub fn layer(&self, module: &str) -> Option<u32> {
        self.by_module.get(module).copied()
    }
}

/// A source file of the crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Path relative to the `src` folder of the crate (`scan/library.rs`), `/` or `\`
    /// separators.
    pub path: String,
    pub text: String,
}

/// Link between two top-level modules that does not go to a strictly lower layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkGap {
    /// Ledger key: `citing -> cited`.
    pub key: String,
    pub citing_layer: u32,
    pub cited_layer: u32,
    /// Files of the citing module that cite the other one, sorted, `/` separators.
    pub files: Vec<String>,
}

impl LinkGap {
    /// Detail appended to the message of the gap: ` (layers 3 -> 7, cited by a.rs, b.rs)`.
    pub fn detail(&self) -> String {
        format!(
            " (layers {} -> {}, cited by {})",
            self.citing_layer,
            self.cited_layer,
            self.files.join(", ")
        )
    }
}

/// Verdict of the gate on the sources of the crate.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Judgement {
    /// Links that do not go to a strictly lower layer, sorted by key.
    pub gaps: Vec<LinkGap>,
    /// Errors that do not depend on the ledger, sorted.
    pub errors: Vec<String>,
}

impl Judgement {
    /// The errors, then the messages of [`ledger::compare`] between the gaps and `ledger`, an
    /// unlisted gap followed by its [`LinkGap::detail`].
    pub fn compare(&self, ledger: &Ledger) -> Vec<String> {
        let keys: Vec<String> = self.gaps.iter().map(|gap| gap.key.clone()).collect();
        let mut messages = self.errors.clone();
        for message in ledger::compare(&keys, ledger) {
            let detail = message
                .strip_prefix(ledger::UNLISTED_GAP)
                .and_then(|key| self.gaps.iter().find(|gap| gap.key == key))
                .map(LinkGap::detail)
                .unwrap_or_default();
            messages.push(format!("{message}{detail}"));
        }
        messages
    }
}

/// Judges the links between the top-level modules of the crate whose `files` are given: the
/// layers file must list exactly the top-level modules of the sources; `lib.rs` and the
/// test-only files are not scanned.
pub fn judge(layers: &Layers, files: &[SourceFile]) -> Judgement {
    let scanned: Vec<(String, FileScan)> = files
        .iter()
        .map(|file| (file.path.replace('\\', "/"), &file.text))
        .filter(|(path, _)| path != "lib.rs")
        .map(|(path, text)| {
            let depth = path.split('/').count();
            (path, scan_file(depth, text))
        })
        .collect();
    let test_roots: Vec<String> = scanned
        .iter()
        .flat_map(|(path, scan)| {
            let stem = path.trim_end_matches(".rs");
            scan.test_modules
                .iter()
                .map(move |name| format!("{stem}/{name}"))
        })
        .collect();
    let kept: Vec<(&str, &FileScan)> = scanned
        .iter()
        .filter(|(path, _)| !test_roots.iter().any(|root| is_in_module(path, root)))
        .map(|(path, scan)| (path.as_str(), scan))
        .collect();
    let modules: BTreeSet<&str> = kept.iter().map(|(path, _)| top_module(path)).collect();

    let mut errors = Vec::new();
    for module in &modules {
        if layers.layer(module).is_none() {
            errors.push(format!(
                "module \"{module}\" is missing from the layers file"
            ));
        }
    }
    for module in layers.by_module.keys() {
        if !modules.contains(module.as_str()) {
            errors.push(format!(
                "module \"{module}\" of the layers file has no source file"
            ));
        }
    }
    let mut links: BTreeMap<(&str, &str), BTreeSet<&str>> = BTreeMap::new();
    for (path, scan) in &kept {
        let citing = top_module(path);
        if scan.super_to_root {
            errors.push(format!(
                "{path}: a super:: path reaches the crate root (write crate:: instead)"
            ));
        }
        for cited in &scan.cited {
            if !modules.contains(cited.as_str()) {
                errors.push(format!(
                    "{path}: crate::{cited} is not a module of the crate"
                ));
            } else if cited != citing {
                links.entry((citing, cited)).or_default().insert(path);
            }
        }
    }
    errors.sort();

    let mut gaps = Vec::new();
    for ((citing, cited), files) in links {
        if let (Some(citing_layer), Some(cited_layer)) = (layers.layer(citing), layers.layer(cited))
            && cited_layer >= citing_layer
        {
            gaps.push(LinkGap {
                key: format!("{citing} -> {cited}"),
                citing_layer,
                cited_layer,
                files: files.into_iter().map(str::to_string).collect(),
            });
        }
    }
    Judgement { gaps, errors }
}

/// Top-level module of the file at `path` (`scan.rs` and `scan/library.rs`: `scan`).
fn top_module(path: &str) -> &str {
    path.split_once('/')
        .map_or(path, |(first, _)| first)
        .trim_end_matches(".rs")
}

/// Whether the file at `path` belongs to the module whose path is `module` (`scan/tests`:
/// `scan/tests.rs` and the files under `scan/tests/`).
fn is_in_module(path: &str, module: &str) -> bool {
    path.strip_prefix(module)
        .is_some_and(|rest| rest == ".rs" || rest.starts_with('/'))
}

/// What a source file of the crate shows of its links, test code left out.
#[derive(Debug, Default, PartialEq, Eq)]
struct FileScan {
    /// First segments of its `crate::` paths.
    cited: BTreeSet<String>,
    /// Names of the test-only child modules it declares (`#[cfg(test)] mod name;`).
    test_modules: Vec<String>,
    /// Whether one of its `super::` paths climbs to the crate root.
    super_to_root: bool,
}

/// Scans the text of a file whose module path has `depth` segments (`scan.rs`: 1,
/// `scan/library.rs`: 2).
fn scan_file(depth: usize, text: &str) -> FileScan {
    let tokens = tokens(text);
    let mut scan = FileScan::default();
    let mut iter = tokens.iter();
    while let Some(token) = iter.next() {
        let rest = iter.as_slice();
        match token.as_str() {
            "#" if starts_with(rest, &CFG_TEST) => {
                skip_test_item(&mut iter, &mut scan.test_modules);
            }
            "crate" if starts_with(rest, &[PATH_SEPARATOR]) => {
                cite_after_crate(&rest[1..], &mut scan.cited);
            }
            "super" if starts_with(rest, &[PATH_SEPARATOR]) => {
                // The longest chain is met first; the shorter ones inside it change nothing.
                let supers = 1 + rest[1..]
                    .chunks(2)
                    .take_while(|pair| starts_with(pair, &["super", PATH_SEPARATOR]))
                    .count();
                scan.super_to_root |= supers >= depth;
            }
            _ => {}
        }
    }
    scan
}

/// Tokens of the attribute that marks test code, after its `#`.
const CFG_TEST: [&str; 6] = ["[", "cfg", "(", "test", ")", "]"];

/// Path separator token.
const PATH_SEPARATOR: &str = "::";

/// Whether `tokens` start with the tokens of `pattern`.
fn starts_with(tokens: &[String], pattern: &[&str]) -> bool {
    tokens
        .iter()
        .map(String::as_str)
        .take(pattern.len())
        .eq(pattern.iter().copied())
}

/// Adds the module named by the tokens that follow `crate::`: a name, or the first name of
/// each element of a `{…}` group.
fn cite_after_crate(rest: &[String], cited: &mut BTreeSet<String>) {
    match rest.first().map(String::as_str) {
        Some("{") => {
            let mut depth = 0;
            let mut element_start = true;
            for token in rest {
                match token.as_str() {
                    "{" => depth += 1,
                    "}" => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    "," => element_start = true,
                    name if depth == 1 && element_start => {
                        cited.insert(name.to_string());
                        element_start = false;
                    }
                    _ => {}
                }
            }
        }
        Some(name) if is_word(name) => {
            cited.insert(name.to_string());
        }
        _ => {}
    }
}

/// Consumes the attribute `[cfg(test)]` and the item that follows it: the item ends with a `;`
/// outside any bracket or with the `}` that closes its first brace. Records the name of a
/// `mod name;`.
fn skip_test_item(iter: &mut std::slice::Iter<'_, String>, test_modules: &mut Vec<String>) {
    let mut depth = 0;
    let mut last_two = ["", ""];
    for token in iter.by_ref() {
        match token.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" => depth -= 1,
            "}" => {
                depth -= 1;
                if depth == 0 {
                    return;
                }
            }
            ";" if depth == 0 => {
                if let ["mod", name] = last_two {
                    test_modules.push(name.to_string());
                }
                return;
            }
            _ => {}
        }
        last_two = [last_two[1], token];
    }
}

/// Whether `token` is a word (identifier, keyword or number).
fn is_word(token: &str) -> bool {
    token.starts_with(is_word_char)
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Tokens of a Rust text, comments, literals and lifetime names left out: words, `::` and
/// single punctuation characters.
fn tokens(text: &str) -> Vec<String> {
    let mut lexer = Lexer::default();
    for c in text.chars() {
        lexer.push(c);
    }
    lexer.tokens
}

/// Lexer reading a text one character at a time (no lookahead, so no backtracking).
#[derive(Default)]
struct Lexer {
    tokens: Vec<String>,
    state: State,
}

/// What the lexer is in the middle of.
#[derive(Default)]
enum State {
    #[default]
    Code,
    /// A word being read.
    Word(String),
    /// After a `:`.
    Colon,
    /// After a `/`.
    Slash,
    LineComment,
    /// Inside `depth` nested block comments, after the character `previous`.
    BlockComment {
        depth: u32,
        previous: char,
    },
    /// Inside a string literal, just after a `\` if `escaped`.
    Str {
        escaped: bool,
    },
    /// After the `'` of a char literal or of a lifetime.
    Quote,
    /// After `'` and one character: a char literal if a `'` follows, else a lifetime.
    QuoteChar,
    /// After the `\` of a char literal.
    CharEscape,
    /// After the escaped character of a char literal, until its closing `'`.
    CharEscapeTail,
    /// After the prefix `word` of a raw string (`r`, `br`, `cr`) and `hashes` `#`.
    RawStart {
        word: String,
        hashes: usize,
    },
    /// Inside a raw string opened with `hashes` `#`, `closing` the `#` read after a `"`.
    RawStr {
        hashes: usize,
        closing: Option<usize>,
    },
}

impl Lexer {
    fn push(&mut self, c: char) {
        match std::mem::take(&mut self.state) {
            State::Code => self.code(c),
            State::Word(mut word) => {
                if is_word_char(c) {
                    word.push(c);
                    self.state = State::Word(word);
                } else if matches!(c, '"' | '#') && matches!(word.as_str(), "r" | "br" | "cr") {
                    self.state = State::RawStart { word, hashes: 0 };
                    self.push(c);
                } else {
                    self.tokens.push(word);
                    self.code(c);
                }
            }
            State::Colon => {
                if c == ':' {
                    self.tokens.push(PATH_SEPARATOR.to_string());
                } else {
                    self.tokens.push(":".to_string());
                    self.code(c);
                }
            }
            State::Slash => match c {
                '/' => self.state = State::LineComment,
                '*' => {
                    self.state = State::BlockComment {
                        depth: 1,
                        previous: ' ',
                    }
                }
                _ => {
                    self.tokens.push("/".to_string());
                    self.code(c);
                }
            },
            State::LineComment => {
                if c != '\n' {
                    self.state = State::LineComment;
                }
            }
            State::BlockComment { depth, previous } => {
                self.state = match (previous, c) {
                    ('/', '*') => State::BlockComment {
                        depth: depth + 1,
                        previous: ' ',
                    },
                    ('*', '/') if depth == 1 => State::Code,
                    ('*', '/') => State::BlockComment {
                        depth: depth - 1,
                        previous: ' ',
                    },
                    _ => State::BlockComment { depth, previous: c },
                }
            }
            State::Str { escaped } => {
                if escaped || c != '"' {
                    self.state = State::Str {
                        escaped: !escaped && c == '\\',
                    };
                }
            }
            State::Quote => {
                self.state = if c == '\\' {
                    State::CharEscape
                } else {
                    State::QuoteChar
                }
            }
            State::QuoteChar => {
                if c != '\'' {
                    self.code(c);
                }
            }
            State::CharEscape => self.state = State::CharEscapeTail,
            State::CharEscapeTail => {
                if c != '\'' {
                    self.state = State::CharEscapeTail;
                }
            }
            State::RawStart { word, hashes } => match c {
                '#' => {
                    self.state = State::RawStart {
                        word,
                        hashes: hashes + 1,
                    }
                }
                '"' => {
                    self.state = State::RawStr {
                        hashes,
                        closing: None,
                    }
                }
                _ => {
                    // A raw identifier (`r#type`): its tokens are kept as they come.
                    self.tokens.push(word);
                    self.tokens
                        .extend(std::iter::repeat_n("#".to_string(), hashes));
                    self.code(c);
                }
            },
            State::RawStr { hashes, closing } => {
                let closing = match (c, closing) {
                    ('"', _) => Some(0),
                    ('#', Some(read)) => Some(read + 1),
                    _ => None,
                };
                if closing != Some(hashes) {
                    self.state = State::RawStr { hashes, closing };
                }
            }
        }
    }

    /// Reads `c` outside any word, comment or literal.
    fn code(&mut self, c: char) {
        self.state = match c {
            '/' => State::Slash,
            ':' => State::Colon,
            '"' => State::Str { escaped: false },
            '\'' => State::Quote,
            c if is_word_char(c) => State::Word(c.to_string()),
            c => {
                if !c.is_whitespace() {
                    self.tokens.push(c.to_string());
                }
                State::Code
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cited(text: &str) -> Vec<String> {
        scan_file(2, text).cited.into_iter().collect()
    }

    #[test]
    fn crate_paths_in_imports_expressions_and_types_are_links() {
        let text = "use crate::a::b;\nfn f(x: crate::c::T) -> u8 { crate::b::g(x) }\n";
        assert_eq!(cited(text), ["a", "b", "c"]);
    }

    #[test]
    fn public_imports_are_links_and_pub_crate_is_not() {
        let text = "pub use crate::d::E;\npub(crate) use crate::e::F;\npub(crate) fn g() {}\n";
        assert_eq!(cited(text), ["d", "e"]);
    }

    #[test]
    fn each_element_of_a_group_after_crate_is_a_link() {
        let text = "use crate::{\n    a::X,\n    b::{Y, c::Z},\n    d,\n};\n";
        assert_eq!(cited(text), ["a", "b", "d"]);
    }

    #[test]
    fn a_crate_path_without_name_is_no_link() {
        assert!(cited("use crate::*;\nlet x = a::crate;").is_empty());
    }

    #[test]
    fn comments_are_no_links() {
        let text = "// crate::a\ncrate::b::X;\n/// [`crate::c`]\n//! crate::d\n\
                    /* crate::e /* nested crate::f */ crate::g */ crate::h::Y; let x = 4 / 2;\n";
        assert_eq!(cited(text), ["b", "h"]);
    }

    #[test]
    fn string_and_char_literals_are_no_links() {
        let text = r##"let a = "crate::a \" crate::b"; crate::c::f();
let d = r"crate::d\"; crate::e::f();
let f = r#"crate::f "crate::g" "#; crate::h::f();
let i = br"crate::i"; let j = cr#"crate::j"#; crate::k::f();
let l = b"crate::l \" crate::m"; let n = c"crate::n"; crate::o::f();
let p = ('"',"crate::p"); let q = ('\'',"crate::q");
let r = ('\u{22}',"crate::r"); let s = (b'"',"crate::s"); crate::t::f();
"##;
        assert_eq!(cited(text), ["c", "e", "h", "k", "o", "t"]);
    }

    #[test]
    fn lifetimes_and_raw_identifiers_do_not_hide_the_links_that_follow() {
        let text = "fn f<'a>(x: &'a str, r#type: u8) -> crate::a::T<'static> { crate::b::g() }";
        assert_eq!(cited(text), ["a", "b"]);
    }

    #[test]
    fn literals_and_items_left_open_stop_at_the_end_of_the_text() {
        for text in [
            "crate::a::X; \"crate::b",
            "crate::a::X; r#\"crate::b\"",
            "crate::a::X; /* crate::b",
            "crate::a::X; // crate::b",
            "crate::a::X; '\\",
            "crate::a::X; #[cfg(test)] mod tests { crate::b::Y",
        ] {
            assert_eq!(cited(text), ["a"], "{text}");
        }
    }

    #[test]
    fn the_item_after_cfg_test_is_left_out() {
        let text = "#[cfg(test)]\nmod tests {\n    fn f() { crate::a::g(); }\n    use crate::b::X;\n}\n\
                    #[cfg(test)]\nfn quote() { let c = '\\u{22}'; crate::g::f(c); }\n\
                    #[cfg(test)]\nuse crate::c::Y;\n\
                    #[cfg(test)]\npub(crate) fn number_of(x: [u8; 4]) -> usize { crate::d::f(x) }\n\
                    #[cfg(test)]\n#[allow(dead_code)]\nconst N: usize = crate::e::N;\n\
                    use crate::f::Z;\n";
        assert_eq!(cited(text), ["f"]);
    }

    #[test]
    fn items_under_another_cfg_are_scanned() {
        let text = "#[cfg(feature = \"testing\")]\npub const ALL: &[crate::a::Code] = &[];\n";
        assert_eq!(cited(text), ["a"]);
    }

    #[test]
    fn test_only_child_modules_are_named() {
        let text = "#[cfg(test)]\nmod tests;\n#[cfg(test)]\nmod inline {}\n\
                    #[cfg(test)]\nuse crate::a::mod_name;\n#[cfg(test)]\nmod dated_tests;\nmod real;\n";
        assert_eq!(scan_file(2, text).test_modules, ["tests", "dated_tests"]);
    }

    #[test]
    fn a_super_path_inside_the_top_level_module_is_no_link() {
        let scan = scan_file(2, "use super::X;\npub(super) fn f() {}\n");
        assert_eq!(scan, FileScan::default());
    }

    #[test]
    fn a_super_path_up_to_the_crate_root_is_flagged() {
        assert!(scan_file(1, "use super::settings::X;").super_to_root);
        assert!(scan_file(2, "use super::super::settings::X;").super_to_root);
        assert!(!scan_file(3, "use super::super::settings::X;").super_to_root);
        assert!(!scan_file(1, "pub(super) fn f() {}").super_to_root);
    }

    #[test]
    fn each_line_gives_the_layer_of_a_module() {
        let layers = Layers::parse("# header\n\n  time | 0  \nscan |  3\n").unwrap();
        assert_eq!(layers.layer("time"), Some(0));
        assert_eq!(layers.layer("scan"), Some(3));
        assert_eq!(layers.layer("models"), None);
    }

    #[test]
    fn a_line_without_separator_is_refused_with_its_number() {
        let error = Layers::parse("time | 0\nscan 3\n").unwrap_err();
        assert_eq!(error, "line 2: expected format \"module | layer\"");
    }

    #[test]
    fn a_layer_that_is_not_a_number_is_refused_with_its_number() {
        let error = Layers::parse("\nscan | three\n").unwrap_err();
        assert_eq!(error, "line 2: layer \"three\" is not a number");
    }

    #[test]
    fn a_module_listed_twice_is_refused_with_its_number() {
        let error = Layers::parse("scan | 3\ntime | 0\nscan | 4\n").unwrap_err();
        assert_eq!(error, "line 3: module \"scan\" listed twice");
    }

    fn layers(text: &str) -> Layers {
        Layers::parse(text).unwrap()
    }

    fn files(files: &[(&str, &str)]) -> Vec<SourceFile> {
        files
            .iter()
            .map(|(path, text)| SourceFile {
                path: path.to_string(),
                text: text.to_string(),
            })
            .collect()
    }

    fn gap(key: &str, citing_layer: u32, cited_layer: u32, files: &[&str]) -> LinkGap {
        LinkGap {
            key: key.to_string(),
            citing_layer,
            cited_layer,
            files: files.iter().map(|file| file.to_string()).collect(),
        }
    }

    const THREE_LAYERS: &str = "time | 0\nscan | 1\nitem_move | 2\n";

    #[test]
    fn links_to_lower_layers_are_compliant() {
        let sources = files(&[
            ("time.rs", ""),
            ("scan.rs", "use crate::time::Clock;"),
            (
                "item_move.rs",
                "use crate::scan::Snapshot; use crate::time::Clock;",
            ),
        ]);
        assert_eq!(judge(&layers(THREE_LAYERS), &sources), Judgement::default());
    }

    #[test]
    fn a_link_inside_one_layer_is_a_gap() {
        let sources = files(&[
            ("time.rs", ""),
            ("scan.rs", "use crate::item_move::Buffer;"),
            ("item_move.rs", ""),
        ]);
        let layers = layers("time | 0\nscan | 1\nitem_move | 1\n");
        assert_eq!(
            judge(&layers, &sources).gaps,
            [gap("scan -> item_move", 1, 1, &["scan.rs"])]
        );
    }

    #[test]
    fn links_to_higher_layers_are_gaps_sorted_with_their_citing_files() {
        let sources = files(&[
            (
                "time.rs",
                "use crate::scan::Snapshot; use crate::item_move::Buffer;",
            ),
            ("scan.rs", ""),
            ("scan\\snapshot.rs", "use crate::item_move::Buffer;"),
            (
                "scan/item_keys.rs",
                "crate::item_move::f(); crate::item_move::g();",
            ),
            ("item_move.rs", ""),
        ]);
        assert_eq!(
            judge(&layers(THREE_LAYERS), &sources).gaps,
            [
                gap(
                    "scan -> item_move",
                    1,
                    2,
                    &["scan/item_keys.rs", "scan/snapshot.rs"]
                ),
                gap("time -> item_move", 0, 2, &["time.rs"]),
                gap("time -> scan", 0, 1, &["time.rs"]),
            ]
        );
    }

    #[test]
    fn a_link_of_a_module_to_itself_is_no_gap() {
        let sources = files(&[
            ("time.rs", "use crate::time::clock::Clock;"),
            ("time/clock.rs", ""),
        ]);
        assert_eq!(judge(&layers("time | 0\n"), &sources), Judgement::default());
    }

    #[test]
    fn lib_rs_is_not_scanned() {
        let sources = files(&[
            ("lib.rs", "pub mod time;\nuse crate::scan::X; use super::y;"),
            ("time.rs", ""),
        ]);
        assert_eq!(judge(&layers("time | 0\n"), &sources), Judgement::default());
    }

    #[test]
    fn test_only_files_are_not_scanned() {
        let sources = files(&[
            ("time.rs", ""),
            ("scan.rs", "#[cfg(test)]\nmod tests;\n"),
            ("scan/tests.rs", "use crate::item_move::X;\nmod jobs;\n"),
            (
                "scan/tests/jobs.rs",
                "use super::super::super::item_move::X;",
            ),
            ("scan/library.rs", "#[cfg(test)]\nmod dated_tests;\n"),
            ("scan/library/dated_tests.rs", "use crate::unknown::X;"),
            ("scan/tests_support.rs", "use crate::item_move::X;"),
            ("item_move.rs", ""),
        ]);
        assert_eq!(
            judge(&layers(THREE_LAYERS), &sources),
            Judgement {
                gaps: vec![gap("scan -> item_move", 1, 2, &["scan/tests_support.rs"])],
                errors: vec![],
            }
        );
    }

    #[test]
    fn the_layers_file_must_list_exactly_the_modules_of_the_sources() {
        let sources = files(&[
            ("time.rs", "use crate::models::X;"),
            ("models.rs", "use crate::scan::Y;"),
            ("scan.rs", ""),
        ]);
        let layers = layers("time | 0\nscan | 1\nitem_move | 2\n");
        assert_eq!(
            judge(&layers, &sources),
            Judgement {
                gaps: vec![],
                errors: vec![
                    "module \"item_move\" of the layers file has no source file".to_string(),
                    "module \"models\" is missing from the layers file".to_string(),
                ],
            }
        );
    }

    #[test]
    fn a_cited_name_that_is_no_module_is_an_error() {
        let sources = files(&[("time.rs", "use crate::listed_codes;"), ("scan.rs", "")]);
        assert_eq!(
            judge(&layers("time | 0\nscan | 1\n"), &sources).errors,
            ["time.rs: crate::listed_codes is not a module of the crate"]
        );
    }

    #[test]
    fn a_super_path_up_to_the_crate_root_is_an_error() {
        let sources = files(&[
            ("time.rs", "use super::scan::X;"),
            ("scan.rs", ""),
            ("scan/library.rs", "use super::super::time::Y;"),
        ]);
        assert_eq!(
            judge(&layers("time | 0\nscan | 1\n"), &sources).errors,
            [
                "scan/library.rs: a super:: path reaches the crate root (write crate:: instead)",
                "time.rs: a super:: path reaches the crate root (write crate:: instead)",
            ]
        );
    }

    #[test]
    fn the_detail_of_a_gap_gives_its_layers_and_files() {
        let detail = gap("scan -> item_move", 1, 2, &["scan/a.rs", "scan/b.rs"]).detail();
        assert_eq!(detail, " (layers 1 -> 2, cited by scan/a.rs, scan/b.rs)");
    }

    #[test]
    fn the_comparison_gives_the_errors_then_the_ledger_messages() {
        let judgement = Judgement {
            gaps: vec![
                gap("scan -> item_move", 1, 2, &["scan/a.rs"]),
                gap("time -> scan", 0, 1, &["time.rs"]),
            ],
            errors: vec!["module \"x\" is missing from the layers file".to_string()],
        };
        let ledger = Ledger::parse("time -> scan | known\nscan -> data | gone\n").unwrap();
        assert_eq!(
            judgement.compare(&ledger),
            [
                "module \"x\" is missing from the layers file",
                "gap missing from the ledger: scan -> item_move (layers 1 -> 2, cited by scan/a.rs)",
                "stale ledger line (to remove): scan -> data",
            ]
        );
    }
}
