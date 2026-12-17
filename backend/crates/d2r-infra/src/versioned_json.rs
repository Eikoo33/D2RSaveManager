//! JSON files of the data folder that start with their version (`"version": 1`): the
//! histories and the move buffer. A file is read whole and written through a temporary file
//! of its folder, then renamed (`write_through_temporary`, also used by the favourite lists).

use std::fs;
use std::io;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Version of the format of the files, written first in each.
const VERSION: u64 = 1;

/// The content of `file` without its version, none if the file is absent; why it cannot be
/// read otherwise (not JSON, not an object, another version, other fields).
pub(crate) fn load<T: DeserializeOwned>(file: &Path) -> Result<Option<T>, String> {
    if !file.is_file() {
        return Ok(None);
    }
    let unreadable = |reason: String| format!("{}: {reason}", file.display());
    let text = fs::read_to_string(file).map_err(|e| unreadable(e.to_string()))?;
    let value: Value = serde_json::from_str(&text).map_err(|e| unreadable(e.to_string()))?;
    let Value::Object(mut map) = value else {
        return Err(unreadable("not a JSON object".to_owned()));
    };
    match map.remove("version") {
        Some(version) if version == VERSION => {}
        version => {
            let version = version.unwrap_or(Value::Null);
            return Err(unreadable(format!("unsupported version {version}")));
        }
    }
    serde_json::from_value(Value::Object(map))
        .map(Some)
        .map_err(|e| unreadable(e.to_string()))
}

/// Writes `content` with its version first into a temporary file of the folder of `file`,
/// then renames it over `file`.
pub(crate) fn save<T: Serialize>(file: &Path, content: &T) -> io::Result<()> {
    // a file of the data folder always has a parent folder
    fs::create_dir_all(file.parent().unwrap_or(Path::new("")))?;
    // the content is a non-empty object: the version goes before its first field
    let json = serde_json::to_string(content)?;
    write_through_temporary(file, &format!("{{\"version\":{VERSION},{}", &json[1..]))
}

/// Writes `text` into a temporary file next to `file` (its name followed by `.tmp`), then
/// renames it over `file`; the temporary file is removed if the rename fails.
pub(crate) fn write_through_temporary(file: &Path, text: &str) -> io::Result<()> {
    let mut temporary = file.as_os_str().to_owned();
    temporary.push(".tmp");
    fs::write(&temporary, text)?;
    fs::rename(&temporary, file).inspect_err(|_| {
        let _ = fs::remove_file(&temporary);
    })
}
