//! The routes that change the settings or scan again: `PUT /api/settings` and
//! `POST /api/rescan`.

use d2r_app::scan::library::ScanSettings;
use d2r_app::settings::{
    Settings, SettingsError, SettingsUpdate, VersionedSettings, check_version, game_kind_update,
    language_update, log_level_update, overlay_place_update, overlay_shortcut_update,
};
use serde::Deserialize;

use super::body::{RequestBody, json_body};
use super::{Failure, app_error, settings_view, status};
use crate::ports::ApiState;
use crate::views::{SettingsView, Status};

/// Body of `PUT /api/settings`: each field absent or `null` is
/// unchanged. `maxFloatingCards`, set only in the file of the settings, and `savesDirImposed`,
/// known at start-up, are ignored like an unknown field.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SettingsBody {
    saves_dir: Option<String>,
    language: Option<String>,
    item_language: Option<String>,
    scan_interval_minutes: Option<i32>,
    mule_regex: Option<String>,
    live_scan_seconds: Option<i32>,
    show_misc_items: Option<bool>,
    dated_collections: Option<bool>,
    log_level: Option<String>,
    game_kind: Option<String>,
    hardcore: Option<bool>,
    game_mode_locked: Option<bool>,
    overlay_opacity: Option<i32>,
    overlay_start_with_game: Option<bool>,
    overlay_place: Option<String>,
    overlay_shortcut: Option<String>,
    settings_version: Option<u64>,
}

/// `PUT /api/settings`: the settings changed by the fields of the body, then served; a refused
/// value answered in the interface language.
pub(super) fn update_settings(
    state: &ApiState,
    (): (),
    body: &RequestBody,
) -> Result<SettingsView, Failure> {
    let body: SettingsBody = json_body(body)?;
    // settings changed since the version sent: refused before the values (checked again by the
    // change, under the lock of the settings)
    let VersionedSettings {
        settings, version, ..
    } = state.app.versioned_settings();
    check_version(body.settings_version, version).map_err(|error| app_error(&error, &settings))?;
    let update = SettingsUpdate {
        saves_dir: body.saves_dir,
        language: typed(body.language.as_deref(), language_update, &settings)?,
        item_language: typed(body.item_language.as_deref(), language_update, &settings)?,
        scan_interval_minutes: body.scan_interval_minutes,
        mule_regex: body.mule_regex,
        live_scan_seconds: body.live_scan_seconds,
        show_misc_items: body.show_misc_items,
        dated_collections: body.dated_collections,
        log_level: typed(body.log_level.as_deref(), log_level_update, &settings)?,
        game_kind: typed(body.game_kind.as_deref(), game_kind_update, &settings)?,
        hardcore: body.hardcore,
        game_mode_locked: body.game_mode_locked,
        overlay_opacity: body.overlay_opacity,
        overlay_start_with_game: body.overlay_start_with_game,
        overlay_place: typed(
            body.overlay_place.as_deref(),
            overlay_place_update,
            &settings,
        )?,
        overlay_shortcut: typed(
            body.overlay_shortcut.as_deref(),
            overlay_shortcut_update,
            &settings,
        )?,
        settings_version: body.settings_version,
    };
    let settings = state
        .app
        .update_settings(&update)
        .map_err(|error| app_error(&error, &settings))?;
    Ok(settings_view(settings))
}

/// The value of a text field of the body, read by `read`: none (unchanged) if absent or blank; a
/// refused one, which changes nothing, answered in the interface language of `settings`.
fn typed<T>(
    value: Option<&str>,
    read: fn(&str) -> Result<Option<T>, SettingsError>,
    settings: &Settings,
) -> Result<Option<T>, Failure> {
    value
        .map(read)
        .transpose()
        .map(Option::flatten)
        .map_err(|error| app_error(&error, settings))
}

/// `POST /api/rescan`: a manual scan, then the status.
pub(super) fn rescan(state: &ApiState, (): ()) -> Result<Status, Failure> {
    state.app.rescan(&ScanSettings::of(&state.app.settings()));
    status(state, ())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use axum::body::{Body, Bytes, to_bytes};
    use axum::http::header::{ACCEPT, CONTENT_TYPE};
    use axum::http::{HeaderName, Request};
    use d2r_app::scan::library::{ScanSettings, ScanTrigger};
    use d2r_app::scan::{Languages, MiscItems};
    use d2r_app::settings::log_level::LogLevel;
    use d2r_app::settings::overlay_place::OverlayPlace;
    use d2r_app::settings::overlay_shortcut::OverlayShortcut;
    use d2r_app::settings::{SettingsError, SettingsUpdate};
    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language;
    use d2r_test_tag::tag;
    use tower::ServiceExt;

    use serde_json::{Value, json};

    use super::super::router;
    use super::super::tests::contract;
    use crate::fakes::{FakeApp, SettingsCommand, captured_above_debug, error_now};
    use tracing::Level;

    /// An answer: HTTP status, its headers and its body as served.
    struct Answer {
        status: u16,
        content_type: Option<String>,
        accept: Option<String>,
        body: String,
    }

    /// The answer of the router on `app` to `method uri`, with the body `body` of Content-Type
    /// `content_type` (none if absent).
    async fn send(
        app: &Arc<FakeApp>,
        method: &str,
        uri: &str,
        content_type: Option<&str>,
        body: &str,
    ) -> Answer {
        let mut request = Request::builder().method(method).uri(uri);
        if let Some(content_type) = content_type {
            request = request.header(CONTENT_TYPE, content_type);
        }
        let request = request.body(Body::from(body.to_owned())).unwrap();
        let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
        let header = |name: HeaderName| {
            let value = response.headers().get(name);
            value.map(|value| value.to_str().unwrap().to_owned())
        };
        let (content_type, accept) = (header(CONTENT_TYPE), header(ACCEPT));
        Answer {
            status: response.status().as_u16(),
            content_type,
            accept,
            body: String::from_utf8(
                to_bytes(response.into_body(), usize::MAX)
                    .await
                    .unwrap()
                    .to_vec(),
            )
            .unwrap(),
        }
    }

    /// `PUT /api/settings` of the JSON body `body`.
    async fn put_settings(app: &Arc<FakeApp>, body: &str) -> Answer {
        send(app, "PUT", "/api/settings", Some("application/json"), body).await
    }

    #[tag(unit)]
    #[tokio::test]
    async fn the_settings_are_changed_by_the_fields_of_the_body_and_served_after_the_change() {
        let mut app = FakeApp::new();
        // the settings after the change, as answered by the application
        app.settings.language = Language::Fr;
        app.settings.scan_interval_minutes = 15;
        app.settings.mule_regex = "12".to_owned();
        app.settings.show_misc_items = true;
        app.settings.dated_collections = false;
        app.settings.log_level = LogLevel::Debug;
        app.settings.game_mode = GameMode::new(GameKind::Expansion, true);
        app.settings.game_mode_locked = true;
        app.settings.overlay_opacity = 80;
        app.settings.overlay_start_with_game = false;
        app.settings.overlay_place = OverlayPlace::Right;
        app.settings.overlay_shortcut = OverlayShortcut::parse("Ctrl+Alt+F5").unwrap();
        app.settings_version = 8;
        let app = Arc::new(app);
        let answer = put_settings(
            &app,
            r#"{"savesDir":"D:/saves","language":"fr","scanIntervalMinutes":15,"muleRegex":"12","liveScanSeconds":null,"showMiscItems":true,"datedCollections":false,"logLevel":"debug","gameKind":"expansion","hardcore":true,"gameModeLocked":true,"overlayOpacity":80,"overlayStartWithGame":false,"overlayPlace":"right","overlayShortcut":"Ctrl+Alt+F5","settingsVersion":8,"unknown":1}"#,
        )
        .await;
        assert_eq!(answer.status, 200);
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        assert_eq!(
            answer.body,
            r#"{"savesDir":"C:/saves","savesDirImposed":false,"language":"fr","itemLanguage":"en","scanIntervalMinutes":15,"muleRegex":"12","liveScanSeconds":0,"showMiscItems":true,"datedCollections":false,"logLevel":"debug","gameKind":"expansion","hardcore":true,"gameModeLocked":true,"maxFloatingCards":10,"overlayOpacity":80,"overlayStartWithGame":false,"overlayPlace":"right","overlayShortcut":"Ctrl+Alt+F5","settingsVersion":8}"#
        );
        assert_eq!(
            *app.settings_commands.received.lock().unwrap(),
            [SettingsCommand::Update(SettingsUpdate {
                saves_dir: Some("D:/saves".to_owned()),
                language: Some(Language::Fr),
                item_language: None,
                scan_interval_minutes: Some(15),
                mule_regex: Some("12".to_owned()),
                live_scan_seconds: None,
                show_misc_items: Some(true),
                dated_collections: Some(false),
                log_level: Some(LogLevel::Debug),
                game_kind: Some(GameKind::Expansion),
                hardcore: Some(true),
                game_mode_locked: Some(true),
                overlay_opacity: Some(80),
                overlay_start_with_game: Some(false),
                overlay_place: Some(OverlayPlace::Right),
                overlay_shortcut: OverlayShortcut::parse("Ctrl+Alt+F5"),
                settings_version: Some(8),
            })]
        );
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_blank_log_level_is_unchanged_and_an_unknown_one_refused_without_any_change() {
        let app = Arc::new(FakeApp::new());
        let answer = put_settings(&app, r#"{"logLevel":" "}"#).await;
        assert_eq!(answer.status, 200);
        assert_eq!(
            *app.settings_commands.received.lock().unwrap(),
            [SettingsCommand::Update(SettingsUpdate::default())]
        );
        // in the language of the interface; only the exact keys are accepted
        let mut french = FakeApp::new();
        french.settings.language = Language::Fr;
        for (app, value, message) in [
            (
                FakeApp::new(),
                "trace",
                "Unknown log level: trace (accepted values: error, warn, info, debug)",
            ),
            (
                french,
                "INFO",
                "Niveau de journal inconnu : INFO (valeurs acceptées : error, warn, info, debug)",
            ),
        ] {
            let app = Arc::new(app);
            let body = format!(r#"{{"logLevel":"{value}","scanIntervalMinutes":5}}"#);
            let answer = put_settings(&app, &body).await;
            assert_eq!(answer.status, 400, "{body}");
            let expected = error_now("BAD_REQUEST", message).to_string();
            assert_eq!(answer.body, expected);
            assert!(app.settings_commands.received.lock().unwrap().is_empty());
        }
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_blank_place_or_shortcut_of_the_overlay_is_unchanged_and_a_wrong_one_refused_without_any_change()
     {
        let app = Arc::new(FakeApp::new());
        let body = r#"{"overlayPlace":" ","overlayShortcut":""}"#;
        assert_eq!(put_settings(&app, body).await.status, 200);
        assert_eq!(
            *app.settings_commands.received.lock().unwrap(),
            [SettingsCommand::Update(SettingsUpdate::default())]
        );
        for (field, value, message) in [
            (
                "overlayPlace",
                "center",
                "Unknown overlay place: center (accepted values: left, centre, right)",
            ),
            (
                "overlayShortcut",
                "ctrl+space",
                "Invalid overlay shortcut: ctrl+space. Write Ctrl, Alt or both, then Shift \
                 if needed, in this order, then one key: a letter, a digit, F1 to F12, Space or \
                 Tab. Windows keeps Alt+Tab and Alt+F4. Examples: Ctrl+Space, Ctrl+Alt+F5",
            ),
        ] {
            let app = Arc::new(FakeApp::new());
            let body = format!(r#"{{"{field}":"{value}","scanIntervalMinutes":5}}"#);
            let answer = put_settings(&app, &body).await;
            assert_eq!(answer.status, 400, "{body}");
            let expected = error_now("BAD_REQUEST", message).to_string();
            assert_eq!(answer.body, expected);
            assert!(app.settings_commands.received.lock().unwrap().is_empty());
        }
    }

    #[tag(unit)]
    #[tokio::test]
    async fn the_number_of_floating_cards_of_the_body_is_ignored_and_the_one_in_use_served() {
        let mut app = FakeApp::new();
        app.settings.max_floating_cards = 6;
        let app = Arc::new(app);
        for value in ["3", "null", r#""text""#] {
            let body = format!(r#"{{"hardcore":true,"maxFloatingCards":{value}}}"#);
            let answer = put_settings(&app, &body).await;
            assert_eq!(answer.status, 200, "{body}");
            let served: Value = serde_json::from_str(&answer.body).unwrap();
            assert_eq!(served["maxFloatingCards"], 6, "{body}");
            let received = app.settings_commands.received.lock().unwrap().pop();
            let update = SettingsUpdate {
                hardcore: Some(true),
                ..SettingsUpdate::default()
            };
            assert_eq!(received, Some(SettingsCommand::Update(update)), "{body}");
        }
    }

    #[tag(unit)]
    #[tokio::test]
    async fn the_imposed_folder_flag_of_the_body_is_ignored_and_the_one_of_the_start_up_served() {
        for imposed in [true, false] {
            let mut app = FakeApp::new();
            app.saves_dir_imposed = imposed;
            let app = Arc::new(app);
            for value in ["true", "false", "null", r#""text""#] {
                let body = format!(r#"{{"hardcore":true,"savesDirImposed":{value}}}"#);
                let answer = put_settings(&app, &body).await;
                assert_eq!(answer.status, 200, "{body}");
                let served: Value = serde_json::from_str(&answer.body).unwrap();
                assert_eq!(served["savesDirImposed"], imposed, "{body}");
                let received = app.settings_commands.received.lock().unwrap().pop();
                let update = SettingsUpdate {
                    hardcore: Some(true),
                    ..SettingsUpdate::default()
                };
                assert_eq!(received, Some(SettingsCommand::Update(update)), "{body}");
            }
        }
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_blank_game_kind_is_unchanged_and_an_unknown_one_refused_without_any_change() {
        let app = Arc::new(FakeApp::new());
        let answer = put_settings(&app, r#"{"gameKind":" ","hardcore":false}"#).await;
        assert_eq!(answer.status, 200);
        assert_eq!(
            *app.settings_commands.received.lock().unwrap(),
            [SettingsCommand::Update(SettingsUpdate {
                hardcore: Some(false),
                ..SettingsUpdate::default()
            })]
        );
        // in the language of the interface; only the exact keys are accepted
        let mut french = FakeApp::new();
        french.settings.language = Language::Fr;
        for (app, value, message) in [
            (
                FakeApp::new(),
                "lod",
                "Unknown game kind: lod (accepted values: expansion, rotw)",
            ),
            (
                french,
                "Warlock",
                "Type de partie inconnu : Warlock (valeurs acceptées : expansion, rotw)",
            ),
        ] {
            let app = Arc::new(app);
            let body = format!(r#"{{"gameKind":"{value}","hardcore":true}}"#);
            let answer = put_settings(&app, &body).await;
            assert_eq!(answer.status, 400, "{body}");
            let expected = error_now("BAD_REQUEST", message).to_string();
            assert_eq!(answer.body, expected);
            assert!(app.settings_commands.received.lock().unwrap().is_empty());
        }
    }

    #[tag(unit)]
    #[tokio::test]
    async fn the_languages_of_the_body_are_parsed_and_a_blank_one_is_unchanged() {
        let app = Arc::new(FakeApp::new());
        let answer = put_settings(&app, r#"{"language":" ","itemLanguage":"fr"}"#).await;
        assert_eq!(answer.status, 200);
        assert_eq!(
            *app.settings_commands.received.lock().unwrap(),
            [SettingsCommand::Update(SettingsUpdate {
                language: None,
                item_language: Some(Language::Fr),
                ..SettingsUpdate::default()
            })]
        );
    }

    #[tag(unit)]
    #[tokio::test]
    async fn an_unknown_language_is_refused_with_the_accepted_codes_without_any_change() {
        // in the language of the interface; only the exact keys are accepted
        let mut french = FakeApp::new();
        french.settings.language = Language::Fr;
        for (app, body, message) in [
            (
                FakeApp::new(),
                r#"{"language":"de","scanIntervalMinutes":5}"#,
                "Unknown language: de (accepted codes: en, fr)",
            ),
            (
                FakeApp::new(),
                r#"{"language":"en","itemLanguage":"fr-CA"}"#,
                "Unknown language: fr-CA (accepted codes: en, fr)",
            ),
            (
                french,
                r#"{"itemLanguage":"FR"}"#,
                "Langue inconnue : FR (codes acceptés : en, fr)",
            ),
        ] {
            let app = Arc::new(app);
            let answer = put_settings(&app, body).await;
            assert_eq!(answer.status, 400, "{body}");
            assert_eq!(answer.content_type.as_deref(), Some("application/json"));
            let expected = error_now("BAD_REQUEST", message).to_string();
            assert_eq!(answer.body, expected);
            assert!(app.settings_commands.received.lock().unwrap().is_empty());
        }
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_rescan_scans_the_saves_of_the_settings_then_serves_the_status() {
        let mut app = FakeApp::new();
        app.settings.language = Language::Fr;
        app.settings.show_misc_items = true;
        app.last_trigger = Some(ScanTrigger::Manual);
        let app = Arc::new(app);
        let answer = send(&app, "POST", "/api/rescan", None, "").await;
        assert_eq!(answer.status, 200);
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        assert_eq!(
            answer.body,
            concat!(
                r#"{"savesDir":"C:/saves","savesDirExists":true,"language":"fr","itemLanguage":"en","gameRunning":false,"characterCount":0,"archivedCount":0,"itemCount":0,"scannedAt":1767225600000,"revision":"0","gameMode":{"gameKind":"rotw","hardcore":false},"gameModes":[],"lastScanTrigger":"MANUAL","scanIntervalMinutes":0,"nextScanAt":0,"muleRegex":"^(Mule|Toto)","liveScan":false,"version":""#,
                env!("CARGO_PKG_VERSION"),
                r#"","settingsVersion":1,"collectionNovelties":0}"#
            )
        );
        let settings = ScanSettings {
            saves_dir: PathBuf::from("C:/saves"),
            languages: Languages {
                ui: Language::Fr,
                items: Language::En,
            },
            misc_items: MiscItems::Listed,
            game_mode: GameMode::default(),
        };
        assert_eq!(
            *app.settings_commands.received.lock().unwrap(),
            [SettingsCommand::Rescan(settings)]
        );
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_refused_setting_is_answered_in_the_interface_language() {
        // golden `api/fr/error-settings-live-out-of-range.json`
        let mut app = FakeApp::new();
        app.settings.language = Language::Fr;
        app.settings_commands.refusal = Some(SettingsError::LiveScanOutOfRange { max: 3600 });
        let app = Arc::new(app);
        let answer = put_settings(&app, r#"{"liveScanSeconds":5000}"#).await;
        assert_eq!(answer.status, 400);
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        assert_eq!(
            answer.body,
            r#"{"code":"BAD_REQUEST","message":"Le scan en continu doit être compris entre 0 et 3600 secondes","timestamp":"2026-01-01T00:00:00.000Z"}"#
        );
        assert_eq!(
            *app.settings_commands.received.lock().unwrap(),
            [SettingsCommand::Update(SettingsUpdate {
                live_scan_seconds: Some(5000),
                ..SettingsUpdate::default()
            })]
        );
    }

    #[tag(unit)]
    #[tokio::test]
    async fn an_opacity_of_the_overlay_out_of_its_range_reaches_the_application_which_refuses_it() {
        for opacity in [-5, 9, 101] {
            let mut app = FakeApp::new();
            app.settings_commands.refusal =
                Some(SettingsError::OverlayOpacityOutOfRange { min: 10, max: 100 });
            let app = Arc::new(app);
            let answer = put_settings(&app, &format!(r#"{{"overlayOpacity":{opacity}}}"#)).await;
            assert_eq!(answer.status, 400, "{opacity}");
            let message = "Overlay opacity must be between 10 and 100%";
            let expected = error_now("BAD_REQUEST", message).to_string();
            assert_eq!(answer.body, expected, "{opacity}");
            assert_eq!(
                *app.settings_commands.received.lock().unwrap(),
                [SettingsCommand::Update(SettingsUpdate {
                    overlay_opacity: Some(opacity),
                    ..SettingsUpdate::default()
                })]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_change_made_on_another_version_is_refused_before_its_values_and_logged() {
        // golden `api/<language>/error-settings-changed.json`
        let mut app = FakeApp::new();
        app.settings.language = Language::Fr;
        app.settings_version = 5;
        let app = Arc::new(app);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        for body in [
            r#"{"settingsVersion":3,"language":"de"}"#,
            r#"{"settingsVersion":3,"logLevel":"trace"}"#,
            r#"{"settingsVersion":3,"gameKind":"lod"}"#,
            r#"{"settingsVersion":3,"overlayPlace":"top"}"#,
            r#"{"settingsVersion":3,"overlayShortcut":"Space"}"#,
            r#"{"settingsVersion":3,"scanIntervalMinutes":5}"#,
        ] {
            let (answer, logged) =
                captured_above_debug(|| runtime.block_on(put_settings(&app, body)));
            assert_eq!(answer.status, 409, "{body}");
            let message = "Les réglages ont été modifiés ailleurs depuis leur lecture par cette \
                           page : ils ont été relus, vérifiez-les puis enregistrez de nouveau.";
            let expected = error_now("SETTINGS_CHANGED", message).to_string();
            assert_eq!(answer.body, expected, "{body}");
            assert_eq!(
                logged,
                [(
                    Level::INFO,
                    "Settings change refused: the settings changed since they were read \
                     (version 3 sent, version 5 current)"
                        .to_owned()
                )],
                "{body}"
            );
        }
        assert!(app.settings_commands.received.lock().unwrap().is_empty());
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_change_made_on_the_current_version_reaches_the_application() {
        let mut app = FakeApp::new();
        app.settings_version = 5;
        let app = Arc::new(app);
        let answer = put_settings(&app, r#"{"settingsVersion":5,"language":"fr"}"#).await;
        assert_eq!(answer.status, 200);
        assert_eq!(
            *app.settings_commands.received.lock().unwrap(),
            [SettingsCommand::Update(SettingsUpdate {
                language: Some(Language::Fr),
                settings_version: Some(5),
                ..SettingsUpdate::default()
            })]
        );
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_malformed_or_missing_body_is_refused_with_the_reason_without_any_change() {
        // golden `api/en/error-settings-malformed-json.json`
        let app = Arc::new(FakeApp::new());
        for (answer, message) in [
            (
                put_settings(&app, "{").await,
                "Invalid JSON body: EOF while parsing an object at line 1 column 1",
            ),
            (
                put_settings(&app, r#"{"scanIntervalMinutes":"15"}"#).await,
                "Invalid JSON body: invalid type: string \"15\", expected i32 at line 1 column 27",
            ),
            (
                send(&app, "PUT", "/api/settings", None, "").await,
                "Missing JSON body",
            ),
        ] {
            assert_eq!(answer.status, 400);
            assert_eq!(answer.content_type.as_deref(), Some("application/json"));
            assert_eq!(answer.accept, None);
            let expected = error_now("MALFORMED_BODY", message).to_string();
            assert_eq!(answer.body, expected);
        }
        assert!(app.settings_commands.received.lock().unwrap().is_empty());
    }

    #[tag(unit)]
    #[tokio::test]
    async fn the_refusal_of_a_body_is_in_the_language_of_the_interface() {
        // golden `api/fr/error-settings-malformed-json.json`; the text of serde_json stays in
        // English
        let mut french = FakeApp::new();
        french.settings.language = Language::Fr;
        let app = Arc::new(french);
        let malformed = put_settings(&app, "{").await;
        let expected = "Corps JSON invalide : EOF while parsing an object at line 1 column 1";
        assert_eq!(
            malformed.body,
            error_now("MALFORMED_BODY", expected).to_string()
        );
        let missing = put_settings(&app, "").await;
        let expected = error_now("MALFORMED_BODY", "Corps JSON absent").to_string();
        assert_eq!(missing.body, expected);
        let not_json = send(&app, "PUT", "/api/settings", Some("text/plain"), "{}").await;
        let expected =
            "Type de contenu non pris en charge : le corps doit être en JSON (application/json)";
        let expected = error_now("UNSUPPORTED_MEDIA_TYPE", expected).to_string();
        assert_eq!(not_json.body, expected);
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_body_that_is_not_json_is_unsupported_with_the_types_accepted() {
        // `PUT /api/settings` without Content-Type or in `text/plain`
        let app = Arc::new(FakeApp::new());
        for content_type in [None, Some("text/plain")] {
            let answer = send(&app, "PUT", "/api/settings", content_type, "{}").await;
            assert_eq!(answer.status, 415);
            assert_eq!(answer.content_type.as_deref(), Some("application/json"));
            assert_eq!(
                answer.accept.as_deref(),
                Some("application/json, application/*+json")
            );
            let message = "Unsupported content type: the body must be JSON (application/json)";
            let expected = error_now("UNSUPPORTED_MEDIA_TYPE", message).to_string();
            assert_eq!(answer.body, expected);
        }
        assert!(app.settings_commands.received.lock().unwrap().is_empty());
    }

    /// A JSON body of `size` bytes: a mule pattern of `a`.
    fn body_of(size: usize) -> String {
        let frame = r#"{"muleRegex":""}"#;
        format!(r#"{{"muleRegex":"{}"}}"#, "a".repeat(size - frame.len()))
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_body_larger_than_2_mb_is_too_large_without_any_change() {
        // the limit is 2 MiB, 2,097,152 bytes
        let app = Arc::new(FakeApp::new());
        let largest = put_settings(&app, &body_of(2 * 1024 * 1024)).await;
        assert_eq!(largest.status, 200);
        let answer = put_settings(&app, &body_of(2 * 1024 * 1024 + 1)).await;
        assert_eq!(answer.status, 413);
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        let message = "Request body too large (limit: 2 MB)";
        let expected = error_now("PAYLOAD_TOO_LARGE", message).to_string();
        assert_eq!(answer.body, expected);
        // only the body of the largest one reached the application
        assert_eq!(app.settings_commands.received.lock().unwrap().len(), 1);
        // in the interface language, even if the body is not declared JSON
        let mut french = FakeApp::new();
        french.settings.language = Language::Fr;
        let app = Arc::new(french);
        let body = body_of(3 * 1024 * 1024);
        let answer = send(&app, "PUT", "/api/settings", Some("text/plain"), &body).await;
        assert_eq!(answer.status, 413);
        let message = "Corps de requête trop volumineux (limite : 2 Mo)";
        assert_eq!(
            answer.body,
            error_now("PAYLOAD_TOO_LARGE", message).to_string()
        );
    }

    #[tag(unit)]
    #[tokio::test]
    async fn a_body_that_cannot_be_read_is_malformed_with_the_reason() {
        // a connection cut during the body: its stream fails (a stream of axum, each of its
        // chunks answered by an error)
        let cut = tower::service_fn(|_: Result<Bytes, axum::Error>| async {
            Err::<Bytes, _>(std::io::Error::other("connection cut"))
        });
        let chunks = cut.call_all(Body::from("{").into_data_stream());
        let request = Request::builder()
            .method("PUT")
            .uri("/api/settings")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from_stream(chunks))
            .unwrap();
        let app = Arc::new(FakeApp::new());
        let response = router(FakeApp::state(&app)).oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 400);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let message = "Invalid JSON body: Failed to buffer the request body: connection cut";
        let expected = error_now("MALFORMED_BODY", message).to_string();
        assert_eq!(String::from_utf8(body.to_vec()).unwrap(), expected);
        assert!(app.settings_commands.received.lock().unwrap().is_empty());
    }

    #[tag(integration)]
    #[tokio::test]
    async fn the_answers_respect_the_contract() {
        let mut refusing = FakeApp::new();
        refusing.settings_commands.refusal =
            Some(SettingsError::ScanIntervalOutOfRange { max: 1440 });
        let apps = [Arc::new(FakeApp::new()), Arc::new(refusing)];
        let contract = contract();
        let too_large = body_of(2 * 1024 * 1024 + 1);
        for app in &apps {
            // the content type of a body: JSON, or none (415)
            let json = Some("application/json");
            for (method, path, content_type, body) in [
                (
                    "PUT",
                    "/api/settings",
                    json,
                    Some(r#"{"language":"fr","scanIntervalMinutes":5}"#),
                ),
                ("PUT", "/api/settings", json, Some(r#"{"language":"de"}"#)),
                (
                    "PUT",
                    "/api/settings",
                    json,
                    Some(r#"{"logLevel":"debug"}"#),
                ),
                (
                    "PUT",
                    "/api/settings",
                    json,
                    Some(r#"{"logLevel":"trace"}"#),
                ),
                (
                    "PUT",
                    "/api/settings",
                    json,
                    Some(r#"{"maxFloatingCards":3}"#),
                ),
                (
                    "PUT",
                    "/api/settings",
                    json,
                    Some(r#"{"overlayOpacity":80,"overlayStartWithGame":false}"#),
                ),
                (
                    "PUT",
                    "/api/settings",
                    json,
                    Some(r#"{"overlayPlace":"left","overlayShortcut":"Alt+F5"}"#),
                ),
                (
                    "PUT",
                    "/api/settings",
                    json,
                    Some(r#"{"overlayPlace":"top"}"#),
                ),
                (
                    "PUT",
                    "/api/settings",
                    json,
                    Some(r#"{"overlayShortcut":"Space"}"#),
                ),
                (
                    "PUT",
                    "/api/settings",
                    json,
                    Some(r#"{"savesDirImposed":true}"#),
                ),
                ("PUT", "/api/settings", json, Some("{")),
                ("PUT", "/api/settings", None, Some("{}")),
                ("PUT", "/api/settings", json, Some(too_large.as_str())),
                ("POST", "/api/rescan", None, None),
            ] {
                let answer = send(app, method, path, content_type, body.unwrap_or_default()).await;
                let exchange = json!({
                    "request": { "method": method, "path": path, "params": {}, "body": body },
                    "response": {
                        "status": answer.status,
                        "contentType": answer.content_type,
                        "body": serde_json::from_str::<Value>(&answer.body).unwrap(),
                    },
                });
                let errors = contract.check(&exchange).unwrap();
                let start = body.map(|body| body.chars().take(40).collect::<String>());
                assert!(errors.is_empty(), "{method} {path} {start:?}: {errors:?}");
            }
        }
    }
}
