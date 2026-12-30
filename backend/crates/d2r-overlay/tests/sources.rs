//! Rules on the sources of the overlay that no other test can see: where `unsafe` code may be,
//! and the calls that would send a key to Windows.

use std::fs;
use std::path::Path;

use d2r_test_tag::tag;

/// The sources of the overlay, tests included: their name and their lines of code, without the
/// comments.
fn sources() -> Vec<(String, Vec<String>)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let code = fs::read_to_string(entry.path())
                .unwrap()
                .lines()
                .map(str::trim)
                .filter(|line| !line.starts_with("//"))
                .map(str::to_owned)
                .collect();
            (entry.file_name().into_string().unwrap(), code)
        })
        .collect()
}

/// The names of the files with a line of code that contains one of `words`.
fn files_with(words: &[&str]) -> Vec<String> {
    let mut files: Vec<String> = sources()
        .into_iter()
        .filter(|(_, code)| {
            code.iter()
                .any(|line| words.iter().any(|word| line.contains(word)))
        })
        .map(|(name, _)| name)
        .collect();
    files.sort();
    files
}

#[tag(integration)]
#[test]
fn only_the_module_of_the_win32_calls_holds_unsafe_code() {
    assert_eq!(files_with(&["unsafe"]), ["win32.rs"]);
}

/// `set_focus` of `tao` sends a left Alt when Windows refuses the foreground.
#[tag(integration)]
#[test]
fn no_source_sends_a_key_to_windows() {
    let calls = ["set_focus", "SendInput", "keybd_event"];
    assert_eq!(files_with(&calls), Vec::<String>::new());
}

/// The keyboard is taken in one place: when the panel opens.
#[tag(integration)]
#[test]
fn only_the_desktop_takes_the_foreground() {
    let calls = ["SetForegroundWindow", "take_foreground", ".focus("];
    assert_eq!(files_with(&calls), ["desktop.rs", "win32.rs"]);
}
