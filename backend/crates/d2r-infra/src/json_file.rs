//! JSON files of the data folder, whatever their format: `settings.json` and the files that
//! start with their version (`versioned_json`). A file is read whole and handed to the parser
//! of its format. It is written through a temporary file of its folder, then renamed.

use std::fs;
use std::io;
use std::path::Path;

/// The content of `file` read by `parse`, none if the file is absent. Otherwise the reason why
/// it cannot be read, after the path of the file.
pub(crate) fn load<T>(
    file: &Path,
    parse: impl FnOnce(&str) -> Result<T, String>,
) -> Result<Option<T>, String> {
    if !file.is_file() {
        return Ok(None);
    }
    let unreadable = |reason: String| format!("{}: {reason}", file.display());
    let text = fs::read_to_string(file).map_err(|e| unreadable(e.to_string()))?;
    parse(&text).map(Some).map_err(unreadable)
}

/// Writes `bytes` into a temporary file of the folder of `file`, its folders created, then
/// renames it over `file`. The temporary file is removed when the rename fails.
pub(crate) fn replace(file: &Path, bytes: &[u8]) -> io::Result<()> {
    // a root has no folder: its write fails
    fs::create_dir_all(file.parent().unwrap_or(Path::new("")))?;
    let mut temporary = file.as_os_str().to_owned();
    temporary.push(".tmp");
    fs::write(&temporary, bytes)?;
    fs::rename(&temporary, file).inspect_err(|_| {
        let _ = fs::remove_file(&temporary);
    })
}
