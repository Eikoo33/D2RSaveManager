//! Real writes of `cargo xtask compare --writes`, outside the golden files (step 7.2 of the
//! migration plan): an archive folder created, renamed and deleted, a character archived into
//! it then restored, the settings written with another mule pattern then as they were, and a
//! backup run if both servers have a backup folder. They leave the copies as they were found,
//! but for the backup.

use serde_json::{Value, json};

use crate::compare::{SETTINGS, Side, Step};

/// Archive folder created by the writes, then renamed [`RENAMED`] and deleted.
const FOLDER: &str = "xtask-compare";

/// Name of [`FOLDER`] once renamed.
const RENAMED: &str = "xtask-compare-renamed";

/// Added to the mule pattern of the settings, then removed: matches no real character.
const OTHER_MULES: &str = "|^XtaskCompare$";

/// The writes to send to `java` and to `rust`, in order, and those skipped, with why. The
/// characters and the backup settings of both servers are read first.
pub(super) fn real_writes(java: &Side, rust: &Side) -> (Vec<Step>, Vec<String>) {
    let character = common_character(
        &java.get_json("/api/characters"),
        &rust.get_json("/api/characters"),
    );
    let backups = (has_backup(java), has_backup(rust));
    let mut skipped = Vec::new();
    let mut steps = vec![
        same("POST", "/api/folders", Some(json!({ "name": FOLDER }))),
        same(
            "PATCH",
            &format!("/api/folders/{FOLDER}"),
            Some(json!({ "newName": RENAMED })),
        ),
    ];
    match character {
        Some(name) => steps.extend([moved(&name, "", RENAMED), moved(&name, RENAMED, "")]),
        None => skipped.push(format!(
            "POST {MOVE_ROUTE} skipped: no active character in both copies"
        )),
    }
    steps.push(same("DELETE", &format!("/api/folders/{RENAMED}"), None));
    match settings_steps(java, rust) {
        Some(settings) => steps.extend(settings),
        None => skipped.push(format!(
            "PUT {SETTINGS} skipped: muleRegex missing from the settings"
        )),
    }
    if backups.0 && backups.1 {
        steps.push(same("POST", "/api/backup/run", None));
    } else {
        skipped.push(
            "POST /api/backup/run skipped: the backup folder is not set on both servers".to_owned(),
        );
    }
    (steps, skipped)
}

/// Route of the archiving.
const MOVE_ROUTE: &str = "/api/characters/move";

/// The same request, with the same body, to both servers.
fn same(method: &str, target: &str, body: Option<Value>) -> Step {
    let body = body.map(|body| body.to_string());
    Step {
        method: method.to_owned(),
        target: target.to_owned(),
        bodies: (body.clone(), body),
    }
}

/// The move of the character `name` from the folder `from` to the folder `to`.
fn moved(name: &str, from: &str, to: &str) -> Step {
    let body = json!({ "characters": [{ "folder": from, "name": name }], "target": to });
    same("POST", MOVE_ROUTE, Some(body))
}

/// The first active character of `java` (the answer of `GET /api/characters`) also active in
/// `rust`, if any.
fn common_character(java: &Value, rust: &Value) -> Option<String> {
    let rust_names = active_names(rust);
    active_names(java)
        .into_iter()
        .find(|name| rust_names.contains(name))
}

/// The names of the active characters of `characters`, in order.
fn active_names(characters: &Value) -> Vec<String> {
    characters
        .as_array()
        .into_iter()
        .flatten()
        .filter(|character| character["folder"] == "")
        .filter_map(|character| character["name"].as_str().map(str::to_owned))
        .collect()
}

/// The settings of each server written with [`OTHER_MULES`] added to their mule pattern, then
/// as they were, or `None` if a server has no mule pattern.
fn settings_steps(java: &Side, rust: &Side) -> Option<[Step; 2]> {
    let (java_mules, rust_mules) = (mules(java)?, mules(rust)?);
    let with = |side: &Side, mules: &str| {
        let mut settings = side.settings.clone();
        settings["muleRegex"] = Value::from(mules);
        Some(settings.to_string())
    };
    let settings = |java_mules: &str, rust_mules: &str| Step {
        method: "PUT".to_owned(),
        target: SETTINGS.to_owned(),
        bodies: (with(java, java_mules), with(rust, rust_mules)),
    };
    Some([
        settings(
            &format!("{java_mules}{OTHER_MULES}"),
            &format!("{rust_mules}{OTHER_MULES}"),
        ),
        settings(&java_mules, &rust_mules),
    ])
}

/// The mule pattern of the settings of `side`, if any.
fn mules(side: &Side) -> Option<String> {
    side.settings["muleRegex"].as_str().map(str::to_owned)
}

/// Whether `side` has a backup folder.
fn has_backup(side: &Side) -> bool {
    !side.get_json("/api/backup")["dir"]
        .as_str()
        .unwrap_or_default()
        .is_empty()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use tempfile::TempDir;

    use crate::compare::fake_server::{FakeServer, echo, json_response, of, sent, server};
    use crate::compare::{Mode, compare};

    /// A server whose saves folder is `saves_dir`, with the mule pattern of the settings, the
    /// `characters` and the backup folder `backup_dir`; it answers the other requests with
    /// [`echo`].
    fn configured(
        saves_dir: &'static str,
        characters: Value,
        backup_dir: &'static str,
    ) -> FakeServer {
        FakeServer::start(move |target| match target {
            "/api/settings" => json_response(
                200,
                &json!({ "savesDir": saves_dir, "muleRegex": "^(Mule|Toto)", "liveScanSeconds": 0 }),
            ),
            "/api/characters" => json_response(200, &characters),
            "/api/backup" => json_response(200, &json!({ "enabled": false, "dir": backup_dir })),
            _ => echo(target),
        })
    }

    /// The real writes sent to `java` and to `rust`, without golden file: what they found.
    fn real_writes(java: &FakeServer, rust: &FakeServer) -> (usize, Vec<String>, Vec<String>) {
        let empty = TempDir::new().unwrap();
        let found = compare(empty.path(), &[], &of(java), &of(rust), Mode::Writes);
        (found.count, found.gaps, found.skipped)
    }

    #[test]
    fn a_folder_a_character_the_settings_and_a_backup_are_written_then_put_back() {
        let java = configured(
            r"C:\java",
            json!([
                { "name": "Lydia", "folder": "Archive" },
                { "name": "Mule", "folder": "" },
                { "name": "Eikar", "folder": "" }
            ]),
            r"D:\java-copies",
        );
        let rust = configured(
            r"C:\rust",
            json!([{ "name": "Eikar", "folder": "" }, { "name": "Mule", "folder": "Archive" }]),
            r"D:\rust-copies",
        );
        assert_eq!(real_writes(&java, &rust), (8, Vec::new(), Vec::new()));
        for (fake, saves_dir) in [(java, r"C:\\java"), (rust, r"C:\\rust")] {
            let settings = |mules: &str| {
                format!(
                    r#"PUT /api/settings {{"savesDir":"{saves_dir}","muleRegex":"{mules}","liveScanSeconds":0}}"#
                )
            };
            assert_eq!(
                sent(&fake),
                [
                    "GET /api/characters".to_owned(),
                    "GET /api/backup".to_owned(),
                    r#"POST /api/folders {"name":"xtask-compare"}"#.to_owned(),
                    r#"PATCH /api/folders/xtask-compare {"newName":"xtask-compare-renamed"}"#
                        .to_owned(),
                    r#"POST /api/characters/move {"characters":[{"folder":"","name":"Eikar"}],"target":"xtask-compare-renamed"}"#
                        .to_owned(),
                    r#"POST /api/characters/move {"characters":[{"folder":"xtask-compare-renamed","name":"Eikar"}],"target":""}"#
                        .to_owned(),
                    "DELETE /api/folders/xtask-compare-renamed".to_owned(),
                    settings("^(Mule|Toto)|^XtaskCompare$"),
                    settings("^(Mule|Toto)"),
                    "POST /api/backup/run".to_owned(),
                ]
            );
        }
    }

    #[test]
    fn the_writes_a_server_cannot_take_are_skipped_and_said() {
        let java = configured(
            r"C:\java",
            json!([{ "name": "Eikar", "folder": "" }]),
            r"D:\c",
        );
        let rust = server(r"C:\rust", echo);
        assert_eq!(
            real_writes(&java, &rust),
            (
                3,
                Vec::new(),
                vec![
                    "POST /api/characters/move skipped: no active character in both copies"
                        .to_owned(),
                    "PUT /api/settings skipped: muleRegex missing from the settings".to_owned(),
                    "POST /api/backup/run skipped: the backup folder is not set on both servers"
                        .to_owned(),
                ]
            )
        );
        assert_eq!(
            sent(&rust),
            [
                "GET /api/characters",
                "GET /api/backup",
                r#"POST /api/folders {"name":"xtask-compare"}"#,
                r#"PATCH /api/folders/xtask-compare {"newName":"xtask-compare-renamed"}"#,
                "DELETE /api/folders/xtask-compare-renamed",
            ]
        );
    }

    #[test]
    fn the_settings_and_the_backup_are_skipped_when_the_java_cannot_take_them() {
        let java = server(r"C:\java", echo);
        let rust = configured(r"C:\rust", json!([]), r"D:\c");
        let (count, gaps, skipped) = real_writes(&java, &rust);
        assert_eq!((count, gaps.len(), skipped.len()), (3, 0, 3), "{gaps:?}");
    }
}
