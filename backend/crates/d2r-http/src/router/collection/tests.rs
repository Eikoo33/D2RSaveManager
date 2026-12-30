//! The routes of the collection, answered by the router on a fake application ([`FakeApp`]):
//! what they command, and what they answer.

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::CONTENT_TYPE;
use d2r_app::collection::backup_copies::CollectionCopyError;
use d2r_app::collection::catalogue_dto::{CatalogueKind, CatalogueMatch};
use d2r_app::collection::collection_dto::{CollectionBackup, EntryPicture, EntryState};
use d2r_app::collection::collection_service::CollectionError;
use d2r_app::collection::dated_collections_dto::{
    DatedCollectionState, DatedCollectionSummary, DatedCollections, TrophyEntry,
};
use d2r_app::collection::dated_restore::DatedChoice;
use d2r_app::collection::dated_service::{DatedAction, DatedBlocked, DatedCollectionError};
use d2r_app::exclusive_work::ExclusiveWork;
use d2r_app::save_store::SaveStoreError;
use d2r_app::scan::Languages;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::collection_catalogue::Catalogue;
use d2r_core::game_mode::GameMode;
use d2r_game_data::codec_tables::Category;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tower::ServiceExt;

use super::super::router;
use crate::fakes::{CollectionCommand, FakeApp, captured_above_debug, error_now};

/// The answer of the router on `app` to `method path`, with the JSON body `body` if any: its
/// status and body.
async fn send(app: &Arc<FakeApp>, method: &str, path: &str, body: Option<&str>) -> (u16, Value) {
    let request = Request::builder().method(method).uri(path);
    let request = match body {
        Some(body) => request
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned())),
        None => request.body(Body::empty()),
    }
    .unwrap();
    let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A fake application in `language` whose clearing clears 4 novelties, refusing the next
/// command with `refusal`, if any.
fn app_with(refusal: Option<CollectionError>, language: Language) -> Arc<FakeApp> {
    let mut app = FakeApp::new();
    app.settings.language = language;
    app.collections.seen = 4;
    *app.collections.refusal.lock().unwrap() = refusal;
    Arc::new(app)
}

/// The commands received by the collections of `app`.
fn received(app: &FakeApp) -> Vec<CollectionCommand> {
    std::mem::take(&mut *app.collections.received.lock().unwrap())
}

#[tag(unit)]
#[tokio::test]
async fn the_collection_of_the_mode_shown_is_read() {
    let app = app_with(None, Language::En);
    assert_eq!(
        send(&app, "GET", "/api/collection", None).await,
        (
            200,
            json!({"gameMode": {"gameKind": "rotw", "hardcore": false}, "state": "notStarted",
                "startedAt": null, "found": 0, "total": 0, "novelties": 0,
                "originLabels": {"chronicle": "Chronicle", "scan": "Scan",
                    "foundBefore": "Found before"},
                "categories": [], "lastFinds": [], "progress": []})
        )
    );
    assert_eq!(received(&app), [CollectionCommand::View]);
}

#[tag(unit)]
#[tokio::test]
async fn the_catalogue_is_searched_by_name() {
    let mut app = FakeApp::new();
    app.collections.catalogue = || {
        vec![CatalogueMatch {
            key: "unique:248".to_owned(),
            kind: CatalogueKind::Unique,
            name: "Harlequin Crest".to_owned(),
            base_name: Some("Shako".to_owned()),
            picture: EntryPicture {
                code: Some("uap".to_owned()),
                category: Some(Category::Helm),
                unique_id: Some(248),
                set_item_id: None,
                runes: Vec::new(),
            },
            state: Some(EntryState::Owned),
            copy_count: 3,
            socketed_count: 1,
        }]
    };
    let app = Arc::new(app);
    assert_eq!(
        send(&app, "GET", "/api/catalogue?q=harlequin%20cr", None).await,
        (
            200,
            json!([{"key": "unique:248", "kind": "unique", "name": "Harlequin Crest",
                "baseName": "Shako", "code": "uap", "category": "helm", "uniqueId": 248,
                "setItemId": null, "runes": [], "state": "owned", "copyCount": 3,
                "socketedCount": 1}])
        )
    );
    assert_eq!(
        received(&app),
        [CollectionCommand::SearchCatalogue(
            "harlequin cr".to_owned()
        )]
    );
}

#[tag(integration)]
#[tokio::test]
async fn an_entry_without_a_state_respects_the_contract() {
    let mut app = FakeApp::new();
    app.collections.catalogue = || {
        vec![CatalogueMatch {
            key: "runeword:spirit".to_owned(),
            kind: CatalogueKind::Runeword,
            name: "Spirit".to_owned(),
            base_name: None,
            picture: EntryPicture {
                code: None,
                category: None,
                unique_id: None,
                set_item_id: None,
                runes: vec!["r07".to_owned(), "r10".to_owned()],
            },
            state: None,
            copy_count: 2,
            socketed_count: 0,
        }]
    };
    let (status, body) = send(&Arc::new(app), "GET", "/api/catalogue?q=spirit", None).await;
    assert_eq!((status, &body[0]["state"]), (200, &Value::Null));
    let exchange = json!({
        "request": {"method": "GET", "path": "/api/catalogue", "params": {"q": "spirit"},
            "body": null},
        "response": {"status": status, "contentType": "application/json", "body": body},
    });
    let errors = super::super::tests::contract().check(&exchange).unwrap();
    assert!(errors.is_empty(), "{errors:?}");
}

#[tag(unit)]
#[tokio::test]
async fn the_name_searched_in_the_catalogue_is_required_but_may_be_blank() {
    let app = app_with(None, Language::Fr);
    assert_eq!(
        send(&app, "GET", "/api/catalogue", None).await,
        (
            400,
            error_now("MISSING_PARAMETER", "Paramètre manquant : q")
        )
    );
    assert_eq!(received(&app), []);
    assert_eq!(
        send(&app, "GET", "/api/catalogue?q=", None).await,
        (200, json!([]))
    );
    assert_eq!(
        received(&app),
        [CollectionCommand::SearchCatalogue(String::new())]
    );
}

/// A fake application whose interface is in English and whose items are in French.
fn app_with_french_items() -> Arc<FakeApp> {
    let mut app = FakeApp::new();
    app.settings.language = Language::En;
    let mut snapshot = crate::fakes::empty_snapshot("C:/saves".into());
    snapshot.languages = Languages {
        ui: Language::En,
        items: Language::Fr,
    };
    app.snapshot = Arc::new(snapshot);
    Arc::new(app)
}

#[tag(unit)]
#[tokio::test]
async fn a_unique_or_set_item_is_described_from_the_tables_in_the_language_of_the_items() {
    let app = app_with_french_items();
    // Gheed's Fortune
    assert_eq!(
        send(&app, "GET", "/api/reference?key=unique%3A359", None).await,
        (
            200,
            json!({"key": "unique:359", "name": "Fortune de Gheed", "baseName": "Charme majeur",
                "code": "cm3", "category": "char", "categoryLabel": "Charmes",
                "quality": "unique", "qualityLabel": "Unique", "tier": null, "uniqueId": 359,
                "setItemId": null, "setKey": null, "invWidth": 1, "invHeight": 3,
                "requiredClass": null, "levelReq": 62, "strengthReq": null,
                "dexterityReq": null, "defense": null, "oneHandDamage": null,
                "twoHandDamage": null, "throwDamage": null, "maxDurability": null,
                "sockets": null, "ethereal": false,
                "properties": [
                    {"text": "(80-160)% d’or suppl. sur les monstres", "min": 80, "max": 160},
                    {"text": "(20-40)% de chances suppl. d’obtenir des objets magiques",
                        "min": 20, "max": 40},
                    {"text": "Réduit les prix des marchands de (10-15)%", "min": 10, "max": 15}],
                "setBonuses": [], "undescribed": 0})
        )
    );
}

#[tag(integration)]
#[tokio::test]
async fn every_unique_and_set_item_described_from_the_tables_respects_the_contract() {
    let contract = super::super::tests::contract();
    for kind in [GameKind::Warlock, GameKind::Expansion] {
        let mut app = FakeApp::new();
        let mut snapshot = crate::fakes::empty_snapshot("C:/saves".into());
        snapshot.game_mode = GameMode::new(kind, false);
        app.snapshot = Arc::new(snapshot);
        let app = Arc::new(app);
        let keys = Catalogue::game(kind)
            .entries()
            .iter()
            .map(|entry| &entry.key);
        for key in keys.filter(|key| key.starts_with("unique:") || key.starts_with("set:")) {
            let (status, body) =
                send(&app, "GET", &format!("/api/reference?key={key}"), None).await;
            let exchange = json!({
                "request": {"method": "GET", "path": "/api/reference", "params": {"key": key},
                    "body": null},
                "response": {"status": status, "contentType": "application/json", "body": body},
            });
            assert_eq!(status, 200, "{key}");
            let errors = contract.check(&exchange).unwrap();
            assert!(errors.is_empty(), "{key}: {errors:?}");
        }
    }
}

#[tag(unit)]
#[tokio::test]
async fn an_item_that_the_tables_do_not_describe_is_not_found_in_the_interface_language() {
    let app = app_with_french_items();
    for (asked, key) in [
        ("unique%3A9999", "unique:9999"),
        ("rune%3Ar15", "rune:r15"),
        ("Lightsabre", "Lightsabre"),
        ("", ""),
    ] {
        let message = format!("Unique or set item not found: {key}");
        assert_eq!(
            send(&app, "GET", &format!("/api/reference?key={asked}"), None).await,
            (404, error_now("NOT_FOUND", &message))
        );
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_key_of_the_item_described_from_the_tables_is_required() {
    let app = app_with(None, Language::Fr);
    assert_eq!(
        send(&app, "GET", "/api/reference", None).await,
        (
            400,
            error_now("MISSING_PARAMETER", "Paramètre manquant : key")
        )
    );
}

#[tag(unit)]
#[tokio::test]
async fn the_novelties_seen_are_cleared_and_counted() {
    let app = app_with(None, Language::En);
    assert_eq!(
        send(&app, "POST", "/api/collection/seen", None).await,
        (200, json!({"seen": 4}))
    );
    assert_eq!(received(&app), [CollectionCommand::MarkSeen]);
}

#[tag(unit)]
#[test]
fn a_refused_clearing_is_answered_with_the_status_and_the_code_of_its_refusal() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let app = app_with(
        Some(CollectionError::Unwritable("disk full".to_owned())),
        Language::Fr,
    );
    let (answer, logged) =
        captured_above_debug(|| runtime.block_on(send(&app, "POST", "/api/collection/seen", None)));
    assert_eq!(
        answer,
        (
            500,
            error_now("IO_ERROR", "La collection n'a pas pu être écrite.")
        )
    );
    // the use case logged the failure: the route logs nothing more
    assert_eq!(logged, []);
    assert_eq!(received(&app), [CollectionCommand::MarkSeen]);
}

#[tag(unit)]
#[tokio::test]
async fn the_status_counts_the_novelties_of_the_collection_of_the_mode_shown() {
    let mut app = FakeApp::new();
    let expansion = GameMode::new(GameKind::Expansion, true);
    app.collections.novelties = vec![(GameMode::default(), 2), (expansion, 7)];
    let mut snapshot = crate::fakes::empty_snapshot("C:/saves".into());
    snapshot.game_mode = expansion;
    app.snapshot = Arc::new(snapshot);
    let app = Arc::new(app);
    let (status, answer) = send(&app, "GET", "/api/status", None).await;
    assert_eq!((status, &answer["collectionNovelties"]), (200, &json!(7)));
    assert_eq!(received(&app), [CollectionCommand::Novelties(expansion)]);
}

#[tag(unit)]
#[tokio::test]
async fn the_copies_of_the_collection_are_listed() {
    let mut app = FakeApp::new();
    app.collections.copies = vec![
        CollectionBackup {
            day: "20261216-ROTW".to_owned(),
            date: "2026-12-16".to_owned(),
            readable: true,
            started_at: Some(Timestamp::from_millis(5)),
            found: Some(12),
            dated_started_at: Some(Timestamp::from_millis(6)),
            dated_unreadable: false,
            trophies: Some(1),
            current_won_as_trophy: true,
        },
        CollectionBackup {
            day: "20261215-ROTW".to_owned(),
            date: "2026-12-15".to_owned(),
            readable: false,
            started_at: None,
            found: None,
            dated_started_at: None,
            dated_unreadable: true,
            trophies: None,
            current_won_as_trophy: false,
        },
    ];
    let app = Arc::new(app);
    assert_eq!(
        send(&app, "GET", "/api/collection/copies", None).await,
        (
            200,
            json!([
                {"day": "20261216-ROTW", "date": "2026-12-16", "readable": true,
                    "startedAt": 5, "found": 12, "datedStartedAt": 6,
                    "datedUnreadable": false, "trophies": 1, "currentWonAsTrophy": true},
                {"day": "20261215-ROTW", "date": "2026-12-15", "readable": false,
                    "startedAt": null, "found": null, "datedStartedAt": null,
                    "datedUnreadable": true, "trophies": null, "currentWonAsTrophy": false}
            ])
        )
    );
    assert_eq!(received(&app), [CollectionCommand::Copies]);
}

#[tag(unit)]
#[test]
fn copies_that_cannot_be_listed_are_a_disk_error_logged_by_the_route() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let app = app_with(None, Language::En);
    *app.collections.copy_refusal.lock().unwrap() =
        Some(CollectionCopyError::Store(SaveStoreError::Unlistable {
            folder: r"C:\copies".into(),
            reason: "access denied".to_owned(),
        }));
    let (answer, logged) = captured_above_debug(|| {
        runtime.block_on(send(&app, "GET", "/api/collection/copies", None))
    });
    assert_eq!(
        answer,
        (500, error_now("IO_ERROR", r"C:\copies: access denied"))
    );
    assert_eq!(logged.len(), 1, "{logged:?}");
}

#[tag(unit)]
#[tokio::test]
async fn a_copy_is_restored_by_its_day() {
    let app = app_with(None, Language::En);
    assert_eq!(
        send(
            &app,
            "POST",
            "/api/collection/restore",
            Some(r#"{"day":"20261216-ROTW"}"#)
        )
        .await,
        (
            200,
            json!({"day": "20261216-ROTW", "startedAt": 5, "found": 12,
                "setAside": r"C:\data\set-aside\20261216\collection-ROTW-143012.json",
                "dated": "none", "datedSetAside": null, "datedWonAsTrophy": false,
                "trophiesAdded": 0})
        )
    );
    let (status, _) = send(
        &app,
        "POST",
        "/api/collection/restore",
        Some(r#"{"day":"20261215-ROTW","dated":"replace"}"#),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        received(&app),
        [
            CollectionCommand::Restore("20261216-ROTW".to_owned(), None),
            CollectionCommand::Restore("20261215-ROTW".to_owned(), Some(DatedChoice::Replace))
        ]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_restore_without_a_day_is_refused_before_any_command() {
    let app = app_with(None, Language::En);
    for body in ["{}", r#"{"day":null}"#] {
        assert_eq!(
            send(&app, "POST", "/api/collection/restore", Some(body)).await,
            (
                400,
                error_now("MISSING_PARAMETER", "Missing parameter: day")
            ),
            "{body}"
        );
    }
    for body in [
        Some(r#"{"day":1}"#),
        Some(r#"{"day":"20261216-ROTW","dated":"maybe"}"#),
        None,
    ] {
        let (status, answer) = send(&app, "POST", "/api/collection/restore", body).await;
        assert_eq!(
            (status, &answer["code"]),
            (400, &json!("MALFORMED_BODY")),
            "{body:?}"
        );
    }
    assert_eq!(received(&app), []);
}

/// A refusal of the copies, made anew for each request.
type MakeCopyRefusal = fn() -> CollectionCopyError;

#[tag(unit)]
#[test]
fn a_refused_restore_is_answered_with_the_status_and_the_code_of_its_refusal() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let day = || "20261216-ROTW".to_owned();
    let cases: [(MakeCopyRefusal, u16, &str, &str); 9] = [
        (
            || CollectionCopyError::NotFound {
                day: "20261216-ROTW".to_owned(),
            },
            404,
            "COLLECTION_COPY_NOT_FOUND",
            "Le backup 20261216-ROTW ne contient pas la collection.",
        ),
        (
            || CollectionCopyError::Unreadable {
                day: "20261216-ROTW".to_owned(),
                reason: "bad json".to_owned(),
            },
            409,
            "COLLECTION_COPY_UNREADABLE",
            "La collection gardée dans le backup 20261216-ROTW est illisible : elle n'est pas \
             restaurée.",
        ),
        (
            || CollectionCopyError::BackupRunning,
            409,
            "BACKUP_RUNNING",
            "Un backup est en cours : attendez sa fin avant de restaurer la collection.",
        ),
        (
            || CollectionCopyError::BackupDeletionRunning,
            409,
            "BACKUP_DELETION_RUNNING",
            "Une suppression de backup est en cours : attendez sa fin avant de restaurer la \
             collection.",
        ),
        (
            || CollectionCopyError::DataImportRunning,
            409,
            "DATA_IMPORT_RUNNING",
            "Un import des données est en cours : attendez sa fin avant de restaurer la \
             collection.",
        ),
        (
            || CollectionCopyError::CollectionRestoreRunning,
            409,
            "COLLECTION_RESTORE_RUNNING",
            "Une restauration de la collection est déjà en cours.",
        ),
        (
            || CollectionCopyError::NotSetAside("disk full".to_owned()),
            500,
            "IO_ERROR",
            "La collection actuelle n'a pas pu être mise de côté : rien n'a été modifié.",
        ),
        (
            || CollectionCopyError::DatedNotSetAside("disk full".to_owned()),
            500,
            "IO_ERROR",
            "La collection datée en cours n'a pas pu être mise de côté : rien n'a été modifié.",
        ),
        (
            || CollectionCopyError::Unwritable("disk full".to_owned()),
            500,
            "IO_ERROR",
            "La collection n'a pas pu être écrite.",
        ),
    ];
    for (refusal, status, code, message) in cases {
        let app = app_with(None, Language::Fr);
        *app.collections.copy_refusal.lock().unwrap() = Some(refusal());
        let body = format!(r#"{{"day":"{}"}}"#, day());
        let (answer, logged) = captured_above_debug(|| {
            runtime.block_on(send(&app, "POST", "/api/collection/restore", Some(&body)))
        });
        assert_eq!(answer, (status, error_now(code, message)), "{code}");
        // the use case logged it: the route logs nothing more
        assert_eq!(logged, [], "{code}");
        assert_eq!(
            received(&app),
            [CollectionCommand::Restore(day(), None)],
            "{code}"
        );
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_collection_shown_is_the_global_one_by_default() {
    let app = app_with(None, Language::En);
    for path in [
        "/api/collection?which=global",
        "/api/collection?which=",
        "/api/collection?started=5",
    ] {
        let (status, answer) = send(&app, "GET", path, None).await;
        assert_eq!(
            (status, &answer["state"]),
            (200, &json!("notStarted")),
            "{path}"
        );
    }
    assert_eq!(
        received(&app),
        [
            CollectionCommand::View,
            CollectionCommand::View,
            CollectionCommand::View
        ]
    );
}

#[tag(unit)]
#[tokio::test]
async fn the_dated_collection_and_a_trophy_are_shown_like_the_global_one() {
    let app = app_with(None, Language::En);
    let (status, answer) = send(&app, "GET", "/api/collection?which=dated&started=7", None).await;
    assert_eq!((status, &answer["state"]), (200, &json!("notStarted")));
    let path = "/api/collection?which=trophy&started=1796083200000";
    let (status, answer) = send(&app, "GET", path, None).await;
    assert_eq!((status, &answer["state"]), (200, &json!("notStarted")));
    assert_eq!(
        received(&app),
        [
            CollectionCommand::DatedView,
            CollectionCommand::TrophyView(Timestamp::from_millis(1_796_083_200_000))
        ]
    );
}

#[tag(unit)]
#[tokio::test]
async fn a_collection_shown_badly_named_is_refused_before_any_command() {
    let app = app_with(None, Language::En);
    for (path, status, code, message) in [
        (
            "/api/collection?which=trophy",
            400,
            "MISSING_PARAMETER",
            "Missing parameter: started",
        ),
        (
            "/api/collection?which=trophy&started=",
            400,
            "MISSING_PARAMETER",
            "Missing parameter: started",
        ),
        (
            "/api/collection?which=trophy&started=soon",
            400,
            "BAD_REQUEST",
            "Invalid value of started: 'soon' (integer expected)",
        ),
        (
            "/api/collection?which=mine",
            400,
            "BAD_REQUEST",
            "Invalid value of which: 'mine' (global, dated or trophy expected)",
        ),
    ] {
        assert_eq!(
            send(&app, "GET", path, None).await,
            (status, error_now(code, message)),
            "{path}"
        );
    }
    assert_eq!(received(&app), []);
}

#[tag(unit)]
#[test]
fn a_dated_collection_refused_is_answered_with_its_code_and_not_logged_again() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let cases: [(&str, &str, DatedCollectionError, u16, &str, &str); 5] = [
        (
            "GET",
            "/api/collection?which=dated",
            DatedCollectionError::TurnedOff,
            409,
            "DATED_COLLECTIONS_TURNED_OFF",
            "Les collections datées sont désactivées.",
        ),
        (
            "GET",
            "/api/collection?which=trophy&started=5",
            DatedCollectionError::TrophyNotFound,
            404,
            "TROPHY_NOT_FOUND",
            "Aucun trophée n'a commencé à cette date.",
        ),
        (
            "POST",
            "/api/collection/dated",
            DatedCollectionError::UnreadableSave {
                save: "Archive/Lydia".to_owned(),
            },
            409,
            "DATED_COLLECTION_UNREADABLE_SAVE",
            "La sauvegarde Archive/Lydia est illisible. La collection datée n'est pas commencée.",
        ),
        (
            "POST",
            "/api/collection/dated",
            DatedCollectionError::Unwritable("disk full".to_owned()),
            500,
            "IO_ERROR",
            "La collection datée n'a pas pu être écrite. Elle n'est pas commencée.",
        ),
        (
            "DELETE",
            "/api/collection/dated",
            DatedCollectionError::NotFound,
            404,
            "DATED_COLLECTION_NOT_FOUND",
            "Il n'y a pas de collection datée.",
        ),
    ];
    for (method, path, refusal, status, code, message) in cases {
        let app = app_with(None, Language::Fr);
        *app.collections.dated_refusal.lock().unwrap() = Some(refusal);
        let (answer, logged) =
            captured_above_debug(|| runtime.block_on(send(&app, method, path, None)));
        assert_eq!(answer, (status, error_now(code, message)), "{code}");
        // the use case logged it when it had to: the route logs nothing more
        assert_eq!(logged, [], "{code}");
        assert_eq!(received(&app).len(), 1, "{code}");
    }
}

/// The dated collections of the fake: one in progress, a trophy.
fn dated_collections() -> DatedCollections {
    DatedCollections {
        enabled: true,
        total: 676,
        dated: DatedCollectionSummary {
            state: DatedCollectionState::Paused,
            started_at: Some(Timestamp::from_millis(9)),
            ended_at: None,
            found: 3,
        },
        trophies: vec![TrophyEntry {
            started_at: Timestamp::from_millis(1),
            ended_at: Timestamp::from_millis(2),
            found: 676,
        }],
        trophies_readable: true,
    }
}

#[tag(unit)]
#[tokio::test]
async fn the_dated_collections_of_the_mode_shown_are_listed_started_and_deleted() {
    let mut app = FakeApp::new();
    app.collections.overview = dated_collections;
    let app = Arc::new(app);
    assert_eq!(
        send(&app, "GET", "/api/collection/dated", None).await,
        (
            200,
            json!({"enabled": true, "total": 676,
                "dated": {"state": "paused", "startedAt": 9, "endedAt": null, "found": 3},
                "trophies": [{"startedAt": 1, "endedAt": 2, "found": 676}],
                "trophiesReadable": true})
        )
    );
    assert_eq!(
        send(&app, "POST", "/api/collection/dated", None).await,
        (201, json!({"startedAt": 5}))
    );
    assert_eq!(
        send(&app, "DELETE", "/api/collection/dated", None).await,
        (
            200,
            json!({"found": 12,
                "setAside": r"C:\data\set-aside\20261216\dated-collection-ROTW-143012.json"})
        )
    );
    assert_eq!(
        received(&app),
        [
            CollectionCommand::DatedOverview,
            CollectionCommand::StartDated,
            CollectionCommand::DeleteDated
        ]
    );
}

#[tag(integration)]
#[tokio::test]
async fn the_answers_of_the_dated_collections_respect_the_contract() {
    let contract = super::super::tests::contract();
    let check = |method: &str, path: &str, params: Value, status: u16, body: &Value| {
        let exchange = json!({
            "request": {"method": method, "path": path, "params": params, "body": null},
            "response": {"status": status, "contentType": "application/json", "body": body},
        });
        let errors = contract.check(&exchange).unwrap();
        assert!(errors.is_empty(), "{method} {path} {params}: {errors:?}");
    };
    let mut app = FakeApp::new();
    app.collections.overview = dated_collections;
    let app = Arc::new(app);
    for (method, path, query, params) in [
        ("GET", "/api/collection/dated", "", json!({})),
        ("POST", "/api/collection/dated", "", json!({})),
        ("DELETE", "/api/collection/dated", "", json!({})),
        (
            "GET",
            "/api/collection",
            "?which=trophy&started=1",
            json!({"which": "trophy", "started": "1"}),
        ),
        (
            "GET",
            "/api/collection",
            "?which=nope",
            json!({"which": "nope"}),
        ),
    ] {
        let (status, body) = send(&app, method, &format!("{path}{query}"), None).await;
        check(method, path, params, status, &body);
    }
    // a dated collection that could not be read, deleted (the setting on or off)
    let mut unreadable = FakeApp::new();
    unreadable.collections.deleted_found = None;
    let (status, body) = send(
        &Arc::new(unreadable),
        "DELETE",
        "/api/collection/dated",
        None,
    )
    .await;
    assert_eq!((status, &body["found"]), (200, &Value::Null));
    check("DELETE", "/api/collection/dated", json!({}), status, &body);
    let refused = app_with(None, Language::En);
    let trophy = || json!({"which": "trophy", "started": "1"});
    let cases = [
        ("POST", "", json!({}), DatedCollectionError::TurnedOff),
        ("POST", "", json!({}), DatedCollectionError::InProgress),
        ("POST", "", json!({}), DatedCollectionError::NotTrophyYet),
        (
            "POST",
            "",
            json!({}),
            DatedCollectionError::UnreadableSave {
                save: "Lydia".to_owned(),
            },
        ),
        ("POST", "", json!({}), DatedCollectionError::NoSaves),
        (
            "POST",
            "",
            json!({}),
            DatedCollectionError::Unwritable("disk full".to_owned()),
        ),
        ("DELETE", "", json!({}), DatedCollectionError::TurnedOff),
        (
            "DELETE",
            "",
            json!({}),
            DatedCollectionError::NotSetAside("disk full".to_owned()),
        ),
        (
            "DELETE",
            "",
            json!({}),
            DatedCollectionError::NotDeleted("disk full".to_owned()),
        ),
        (
            "GET",
            "?which=dated",
            json!({"which": "dated"}),
            DatedCollectionError::TurnedOff,
        ),
        (
            "GET",
            "?which=dated",
            json!({"which": "dated"}),
            DatedCollectionError::NotFound,
        ),
        (
            "GET",
            "?which=trophy&started=1",
            trophy(),
            DatedCollectionError::TurnedOff,
        ),
        (
            "GET",
            "?which=trophy&started=1",
            trophy(),
            DatedCollectionError::TrophyNotFound,
        ),
        (
            "GET",
            "?which=trophy&started=1",
            trophy(),
            DatedCollectionError::TrophiesUnreadable("bad".to_owned()),
        ),
    ];
    for (method, query, params, refusal) in cases {
        let path = if method == "GET" {
            "/api/collection"
        } else {
            "/api/collection/dated"
        };
        *refused.collections.dated_refusal.lock().unwrap() = Some(refusal);
        let (status, body) = send(&refused, method, &format!("{path}{query}"), None).await;
        check(method, path, params, status, &body);
    }
}

#[tag(integration)]
#[tokio::test]
async fn a_start_or_a_deletion_refused_while_a_work_runs_names_it_in_the_contract() {
    let contract = super::super::tests::contract();
    let works = [
        (None, "BACKUP_RUNNING"),
        (
            Some(ExclusiveWork::BackupDeletion),
            "BACKUP_DELETION_RUNNING",
        ),
        (
            Some(ExclusiveWork::CollectionRestore),
            "COLLECTION_RESTORE_RUNNING",
        ),
        (Some(ExclusiveWork::DataImport), "DATA_IMPORT_RUNNING"),
    ];
    for (method, action) in [
        ("POST", DatedAction::Start),
        ("DELETE", DatedAction::Deletion),
    ] {
        for (running, code) in works {
            let app = app_with(None, Language::En);
            let refusal = DatedCollectionError::Blocked(DatedBlocked { action, running });
            *app.collections.dated_refusal.lock().unwrap() = Some(refusal);
            let (status, body) = send(&app, method, "/api/collection/dated", None).await;
            assert_eq!(
                (status, &body["code"]),
                (409, &json!(code)),
                "{method} {code}"
            );
            let exchange = json!({
                "request": {
                    "method": method,
                    "path": "/api/collection/dated",
                    "params": {},
                    "body": null,
                },
                "response": {"status": status, "contentType": "application/json", "body": body},
            });
            let errors = contract.check(&exchange).unwrap();
            assert!(errors.is_empty(), "{method} {code}: {errors:?}");
        }
    }
}

#[tag(integration)]
#[tokio::test]
async fn the_copies_and_their_restore_respect_the_contract() {
    let contract = super::super::tests::contract();
    let check = |method: &str, path: &str, body: Option<&str>, status: u16, answer: &Value| {
        let exchange = json!({
            "request": {"method": method, "path": path, "params": {}, "body": body},
            "response": {"status": status, "contentType": "application/json", "body": answer},
        });
        let errors = contract.check(&exchange).unwrap();
        assert!(errors.is_empty(), "{method} {path} {body:?}: {errors:?}");
    };
    let mut app = FakeApp::new();
    app.collections.copies = vec![CollectionBackup {
        day: "20261216-ROTW".to_owned(),
        date: "2026-12-16".to_owned(),
        readable: true,
        started_at: Some(Timestamp::from_millis(5)),
        found: Some(12),
        dated_started_at: Some(Timestamp::from_millis(6)),
        dated_unreadable: false,
        trophies: Some(1),
        current_won_as_trophy: false,
    }];
    let app = Arc::new(app);
    let (status, answer) = send(&app, "GET", "/api/collection/copies", None).await;
    check("GET", "/api/collection/copies", None, status, &answer);
    let restore = "/api/collection/restore";
    for body in [
        r#"{"day":"20261216-ROTW"}"#,
        r#"{"day":"20261216-ROTW","dated":null}"#,
        r#"{"day":"20261216-ROTW","dated":"keep"}"#,
        r#"{"day":"20261216-ROTW","dated":"replace"}"#,
    ] {
        let (status, answer) = send(&app, "POST", restore, Some(body)).await;
        assert_eq!(status, 200, "{body}");
        check("POST", restore, Some(body), status, &answer);
    }
    let refusals: [MakeCopyRefusal; 3] = [
        || CollectionCopyError::DatedChoiceRequired,
        || CollectionCopyError::TrophiesUnreadable("bad json".to_owned()),
        || CollectionCopyError::DatedNotSetAside("disk full".to_owned()),
    ];
    let body = r#"{"day":"20261216-ROTW"}"#;
    for refusal in refusals {
        let app = app_with(None, Language::En);
        *app.collections.copy_refusal.lock().unwrap() = Some(refusal());
        let (status, answer) = send(&app, "POST", restore, Some(body)).await;
        check("POST", restore, Some(body), status, &answer);
    }
}
