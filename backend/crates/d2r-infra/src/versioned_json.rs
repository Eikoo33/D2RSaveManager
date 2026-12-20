//! JSON files of the data folder that start with their version (`"version": 1`): the
//! histories, the move buffer, the favourite lists and the collections. `json_file` reads and
//! writes them.

use std::io;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::json_file;

/// Version of the format of the files, written first in each.
const VERSION: u64 = 1;

/// The content of `file` without its version, none if the file is absent; why it cannot be
/// read otherwise (not JSON, not an object, another version, other fields).
pub(crate) fn load<T: DeserializeOwned>(file: &Path) -> Result<Option<T>, String> {
    json_file::load(file, parse)
}

/// The content of the file text `text` without its version; why it cannot be read otherwise
/// (not JSON, not an object, another version, other fields).
pub(crate) fn parse<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    let value: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let Value::Object(mut map) = value else {
        return Err("not a JSON object".to_owned());
    };
    match map.remove("version") {
        Some(version) if version == VERSION => {}
        version => {
            let version = version.unwrap_or(Value::Null);
            return Err(format!("unsupported version {version}"));
        }
    }
    serde_json::from_value(Value::Object(map)).map_err(|e| e.to_string())
}

/// Writes `content` with its version first into a temporary file of the folder of `file`,
/// then renames it over `file`; the size of the file written, in bytes.
pub(crate) fn save<T: Serialize>(file: &Path, content: &T) -> io::Result<u64> {
    // the content is a non-empty object: the version goes before its first field
    let json = serde_json::to_string(content)?;
    let written = format!("{{\"version\":{VERSION},{}", &json[1..]);
    json_file::replace(file, written.as_bytes()).map(|()| written.len() as u64)
}
