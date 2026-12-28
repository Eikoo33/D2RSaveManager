//! Real writes of `cargo xtask compare --writes`, outside the golden files: an archive folder created, renamed and deleted, a character archived into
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

/// The writes to send to `reference` and to `candidate`, in order, and those skipped, with why. The
/// characters of both servers are read first.
pub(super) fn real_writes(reference: &Side, candidate: &Side) -> (Vec<Step>, Vec<String>) {
    let character = common_character(
        &reference.get_json("/api/characters"),
        &candidate.get_json("/api/characters"),
    );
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
    match settings_steps(reference, candidate) {
        Some(settings) => steps.extend(settings),
        None => skipped.push(format!(
            "PUT {SETTINGS} skipped: muleRegex missing from the settings"
        )),
    }
    if reference.backup_dir.is_some() && candidate.backup_dir.is_some() {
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

/// The first active character of `reference` (the answer of `GET /api/characters`) also active in
/// `candidate`, if any.
fn common_character(reference: &Value, candidate: &Value) -> Option<String> {
    let candidate_names = active_names(candidate);
    active_names(reference)
        .into_iter()
        .find(|name| candidate_names.contains(name))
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
fn settings_steps(reference: &Side, candidate: &Side) -> Option<[Step; 2]> {
    let (reference_mules, candidate_mules) = (mules(reference)?, mules(candidate)?);
    let with = |side: &Side, mules: &str| {
        let mut settings = side.settings.clone();
        settings["muleRegex"] = Value::from(mules);
        Some(settings.to_string())
    };
    let settings = |reference_mules: &str, candidate_mules: &str| Step {
        method: "PUT".to_owned(),
        target: SETTINGS.to_owned(),
        bodies: (
            with(reference, reference_mules),
            with(candidate, candidate_mules),
        ),
    };
    Some([
        settings(
            &format!("{reference_mules}{OTHER_MULES}"),
            &format!("{candidate_mules}{OTHER_MULES}"),
        ),
        settings(&reference_mules, &candidate_mules),
    ])
}

/// The mule pattern of the settings of `side`, if any.
fn mules(side: &Side) -> Option<String> {
    side.settings["muleRegex"].as_str().map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;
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

    /// The real writes sent to `reference` and to `candidate`, without golden file: what they
    /// found.
    fn real_writes(
        reference: &FakeServer,
        candidate: &FakeServer,
    ) -> (usize, Vec<String>, Vec<String>) {
        let empty = TempDir::new().unwrap();
        let found = compare(
            empty.path(),
            &[],
            &of(reference),
            &of(candidate),
            Mode::Writes,
            None,
        );
        (found.count, found.gaps, found.skipped)
    }

    #[tag(unit)]
    #[test]
    fn a_folder_a_character_the_settings_and_a_backup_are_written_then_put_back() {
        let reference = configured(
            r"C:\reference",
            json!([
                { "name": "Lydia", "folder": "Archive" },
                { "name": "Mule", "folder": "" },
                { "name": "Eikar", "folder": "" }
            ]),
            r"D:\reference-copies",
        );
        let candidate = configured(
            r"C:\candidate",
            json!([{ "name": "Eikar", "folder": "" }, { "name": "Mule", "folder": "Archive" }]),
            r"D:\candidate-copies",
        );
        assert_eq!(
            real_writes(&reference, &candidate),
            (8, Vec::new(), Vec::new())
        );
        for (fake, saves_dir) in [(reference, r"C:\\reference"), (candidate, r"C:\\candidate")] {
            let settings = |mules: &str| {
                format!(
                    r#"PUT /api/settings {{"savesDir":"{saves_dir}","muleRegex":"{mules}","liveScanSeconds":0}}"#
                )
            };
            assert_eq!(
                sent(&fake),
                [
                    "GET /api/backup".to_owned(),
                    "GET /api/characters".to_owned(),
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

    #[tag(unit)]
    #[test]
    fn the_writes_a_server_cannot_take_are_skipped_and_said() {
        let reference = configured(
            r"C:\reference",
            json!([{ "name": "Eikar", "folder": "" }]),
            r"D:\c",
        );
        let candidate = server(r"C:\candidate", echo);
        assert_eq!(
            real_writes(&reference, &candidate),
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
            sent(&candidate),
            [
                "GET /api/backup",
                "GET /api/characters",
                r#"POST /api/folders {"name":"xtask-compare"}"#,
                r#"PATCH /api/folders/xtask-compare {"newName":"xtask-compare-renamed"}"#,
                "DELETE /api/folders/xtask-compare-renamed",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_settings_and_the_backup_are_skipped_when_the_reference_cannot_take_them() {
        let reference = server(r"C:\reference", echo);
        let candidate = configured(r"C:\candidate", json!([]), r"D:\c");
        let (count, gaps, skipped) = real_writes(&reference, &candidate);
        assert_eq!((count, gaps.len(), skipped.len()), (3, 0, 3), "{gaps:?}");
    }
}
