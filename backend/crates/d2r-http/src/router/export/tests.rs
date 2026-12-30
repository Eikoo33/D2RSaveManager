//! The export of the inventory, answered by the router on a fake application ([`FakeApp`])
//! whose writers are fakes: the file of each format with its headers, and the refusals.

use std::path::PathBuf;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::{ALLOW, CONTENT_DISPOSITION, CONTENT_TYPE};
use d2r_app::export::inventory::tables;
use d2r_app::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};
use d2r_app::scan::library::ScanSettings;
use d2r_app::scan::search_index::IndexedItem;
use d2r_app::scan::snapshot::Snapshot;
use d2r_app::scan::{Languages, MiscItems};
use d2r_app::testing::table_writer::FakeTableWriter;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::game_mode::GameMode;
use d2r_core::scan_labels::Location;
use d2r_game_data::language::Language;
use d2r_save::item::{Item, QualityData};
use d2r_test_tag::tag;
use serde_json::{Value, json};
use tower::ServiceExt;
use tracing::Level;

use super::super::router;
use super::super::tests::contract;
use crate::fakes::{FakeApp, captured_above_debug, empty_snapshot, error_now, fake_export};
use d2r_game_data::game_kind::GameKind;

/// An answer of the router: status, headers read as text, and the bytes of its body.
struct Answer {
    status: u16,
    content_type: Option<String>,
    disposition: Option<String>,
    allow: Option<String>,
    body: Vec<u8>,
}

impl Answer {
    /// The body read as JSON.
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("a JSON body")
    }
}

/// The answer of the router on `app` to `method uri`.
async fn call(app: &Arc<FakeApp>, method: &str, uri: &str) -> Answer {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let response = router(FakeApp::state(app)).oneshot(request).await.unwrap();
    let header = |name| {
        response
            .headers()
            .get(name)
            .map(|value: &axum::http::HeaderValue| value.to_str().unwrap().to_owned())
    };
    let (content_type, disposition, allow) = (
        header(CONTENT_TYPE),
        header(CONTENT_DISPOSITION),
        header(ALLOW),
    );
    let status = response.status().as_u16();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Answer {
        status,
        content_type,
        disposition,
        allow,
        body: body.to_vec(),
    }
}

/// Row of no unique and no set item: the item keeps the name of its base.
const NO_ROW: u16 = 4095;
// quality data without affix nor known row
const NORMAL: QualityData = QualityData::Normal { charm_affix: None };
const UNIQUE: QualityData = QualityData::Unique { row: NO_ROW };

/// The item `n` of Aaron, of base `code` and of `quality`, described in English.
fn item(n: usize, code: &str, quality: QualityData) -> IndexedItem {
    IndexedItem::new(ItemRecord {
        id: format!("/Aaron#{n}"),
        item: ItemDescriber::game(GameKind::Warlock).describe_item(
            &Item {
                code: code.to_owned(),
                quality,
                ..Item::new(0)
            },
            1,
            Language::En,
        ),
        owner_type: OwnerKind::Character,
        owner_id: "/Aaron".to_owned(),
        owner_name: "Aaron".to_owned(),
        owner_class: Some("Warlock".to_owned()),
        owner_class_id: Some(7),
        folder: String::new(),
        archived: false,
        location: Location::Inventory,
        location_label: "Inventory".to_owned(),
        x: u16::try_from(n).unwrap(),
        y: 0,
        content_hash: ContentHash(0),
        compact: false,
        duplicate_id: false,
    })
}

/// A snapshot of `C:/saves` scanned in `language`, holding an Ort rune and a unique ring.
fn inventory(language: Language) -> Snapshot {
    let mut snapshot = empty_snapshot(PathBuf::from("C:/saves"));
    snapshot.languages = Languages {
        ui: language,
        items: Language::En,
    };
    snapshot.items = vec![item(0, "r09", NORMAL), item(1, "rin", UNIQUE)];
    snapshot
}

/// The fake application, its interface in `language`, on [`inventory`], its writers `csv`
/// and `xlsx`.
fn app(language: Language, csv: &FakeTableWriter, xlsx: &FakeTableWriter) -> Arc<FakeApp> {
    let mut app = FakeApp::new();
    app.settings.language = language;
    app.snapshot = Arc::new(inventory(language));
    app.export = fake_export(csv.clone(), xlsx.clone());
    Arc::new(app)
}

/// The writers of an export, whose files are `csv files` and `workbook`.
fn writers() -> (FakeTableWriter, FakeTableWriter) {
    (
        FakeTableWriter::returning(b"csv files"),
        FakeTableWriter::returning(b"workbook"),
    )
}

#[tag(unit)]
#[tokio::test]
async fn the_csv_export_is_the_zip_of_the_tables_of_the_inventory_as_an_attachment() {
    let (csv, xlsx) = writers();
    let app = app(Language::En, &csv, &xlsx);
    let answer = call(&app, "GET", "/api/items/export?format=csv").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/zip"));
    assert_eq!(
        answer.disposition.as_deref(),
        Some(r#"attachment; filename="d2r-inventory-2026-01-01.zip""#)
    );
    assert_eq!(answer.body, b"csv files");
    assert_eq!(csv.received(), [tables(&app.snapshot)]);
    assert_eq!(xlsx.received(), Vec::<Vec<_>>::new());
    // the snapshot of the current settings
    assert_eq!(
        *app.scanned_with.lock().unwrap(),
        [ScanSettings {
            saves_dir: PathBuf::from("C:/saves"),
            languages: Languages {
                ui: Language::En,
                items: Language::En,
            },
            misc_items: MiscItems::Hidden,
            game_mode: GameMode::default(),
        }]
    );
}

#[tag(unit)]
#[tokio::test]
async fn the_excel_export_is_the_workbook_of_the_tables_named_in_the_interface_language() {
    let (csv, xlsx) = writers();
    let app = app(Language::Fr, &csv, &xlsx);
    let answer = call(&app, "GET", "/api/items/export?format=xlsx").await;
    assert_eq!(answer.status, 200);
    assert_eq!(
        answer.content_type.as_deref(),
        Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
    );
    assert_eq!(
        answer.disposition.as_deref(),
        Some(r#"attachment; filename="d2r-inventaire-2026-01-01.xlsx""#)
    );
    assert_eq!(answer.body, b"workbook");
    assert_eq!(xlsx.received(), [tables(&app.snapshot)]);
    assert_eq!(csv.received(), Vec::<Vec<_>>::new());
}

#[tag(unit)]
#[tokio::test]
async fn the_json_export_is_the_sheets_of_the_items_written_like_the_other_answers() {
    let (csv, xlsx) = writers();
    let app = app(Language::En, &csv, &xlsx);
    let answer = call(&app, "GET", "/api/items/export?format=json").await;
    assert_eq!(answer.status, 200);
    assert_eq!(answer.content_type.as_deref(), Some("application/json"));
    assert_eq!(
        answer.disposition.as_deref(),
        Some(r#"attachment; filename="d2r-inventory-2026-01-01.json""#)
    );
    let record = |index: usize| serde_json::to_string(&app.snapshot.items[index].record).unwrap();
    assert_eq!(
        String::from_utf8(answer.body).unwrap(),
        format!(
            r#"[{{"sheet":"uniques","label":"Uniques","items":[{}]}},{{"sheet":"materials","label":"Runes, gems and materials","items":[{}]}}]"#,
            record(1),
            record(0)
        )
    );
    assert_eq!(csv.received(), Vec::<Vec<_>>::new());
    assert_eq!(xlsx.received(), Vec::<Vec<_>>::new());
}

#[tag(unit)]
#[tokio::test]
async fn the_format_is_required_and_refused_before_any_scan() {
    let (csv, xlsx) = writers();
    let app = app(Language::En, &csv, &xlsx);
    for uri in ["/api/items/export", "/api/items/export?other=csv"] {
        let answer = call(&app, "GET", uri).await;
        assert_eq!(answer.status, 400, "{uri}");
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        assert_eq!(answer.disposition, None);
        assert_eq!(
            answer.json(),
            error_now("MISSING_PARAMETER", "Missing parameter: format"),
            "{uri}"
        );
    }
    let french = self::app(Language::Fr, &csv, &xlsx);
    let answer = call(&french, "GET", "/api/items/export").await;
    assert_eq!(
        answer.json(),
        error_now("MISSING_PARAMETER", "Paramètre manquant : format")
    );
    assert!(app.scanned_with.lock().unwrap().is_empty());
    assert!(french.scanned_with.lock().unwrap().is_empty());
}

#[tag(unit)]
#[tokio::test]
async fn an_unknown_format_is_refused_naming_the_formats_before_any_scan() {
    let (csv, xlsx) = writers();
    let app = app(Language::En, &csv, &xlsx);
    for (value, uri) in [
        ("pdf", "/api/items/export?format=pdf"),
        ("CSV", "/api/items/export?format=CSV"),
        ("", "/api/items/export?format="),
    ] {
        let answer = call(&app, "GET", uri).await;
        assert_eq!(answer.status, 400, "{uri}");
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        assert_eq!(answer.disposition, None);
        let message = format!("Invalid value of format: '{value}' (csv, json or xlsx expected)");
        assert_eq!(answer.json(), error_now("BAD_REQUEST", &message), "{uri}");
    }
    let french = self::app(Language::Fr, &csv, &xlsx);
    let answer = call(&french, "GET", "/api/items/export?format=pdf").await;
    assert_eq!(
        answer.json(),
        error_now(
            "BAD_REQUEST",
            "Valeur invalide pour format : « pdf » (csv, json ou xlsx attendu)"
        )
    );
    assert!(app.scanned_with.lock().unwrap().is_empty());
    assert!(french.scanned_with.lock().unwrap().is_empty());
    assert_eq!(csv.received(), Vec::<Vec<_>>::new());
    assert_eq!(xlsx.received(), Vec::<Vec<_>>::new());
}

#[tag(unit)]
#[test]
fn a_file_that_cannot_be_written_is_an_input_output_error_logged_with_its_reason() {
    let csv = FakeTableWriter::failing("out of memory");
    let xlsx = FakeTableWriter::failing("disk full");
    let app = app(Language::En, &csv, &xlsx);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let (answers, logged) = captured_above_debug(|| {
        ["csv", "xlsx"].map(|format| {
            runtime.block_on(call(
                &app,
                "GET",
                &format!("/api/items/export?format={format}"),
            ))
        })
    });
    let messages = [
        "Cannot write the export file: out of memory",
        "Cannot write the export file: disk full",
    ];
    for (answer, message) in answers.iter().zip(messages) {
        assert_eq!(answer.status, 500);
        assert_eq!(answer.content_type.as_deref(), Some("application/json"));
        assert_eq!(answer.disposition, None);
        assert_eq!(answer.json(), error_now("IO_ERROR", message));
    }
    assert_eq!(
        logged,
        messages.map(|message| (Level::ERROR, format!("Input/output error: {message}")))
    );
}

#[tag(unit)]
#[tokio::test]
async fn the_export_is_only_served_to_a_get() {
    let (csv, xlsx) = writers();
    let app = app(Language::En, &csv, &xlsx);
    let answer = call(&app, "POST", "/api/items/export?format=csv").await;
    assert_eq!(answer.status, 405);
    assert_eq!(answer.allow.as_deref(), Some("GET,HEAD"));
    assert_eq!(
        answer.json(),
        error_now(
            "METHOD_NOT_ALLOWED",
            "Method POST not allowed on /api/items/export"
        )
    );
    assert_eq!(csv.received(), Vec::<Vec<_>>::new());
}

/// A request of the export checked against the contract: the application that answers it and
/// its parameters.
type ContractRequest<'a> = (&'a Arc<FakeApp>, &'a [(&'a str, &'a str)]);

#[tag(integration)]
#[tokio::test]
async fn the_answers_respect_the_contract() {
    let (csv, xlsx) = writers();
    let app = app(Language::En, &csv, &xlsx);
    let failing = self::app(
        Language::En,
        &FakeTableWriter::failing("out of memory"),
        &xlsx,
    );
    let requests: [ContractRequest; 6] = [
        (&app, &[("format", "csv")]),
        (&app, &[("format", "json")]),
        (&app, &[("format", "xlsx")]),
        (&app, &[("format", "pdf")]),
        (&app, &[]),
        (&failing, &[("format", "csv")]),
    ];
    let contract = contract();
    for (app, params) in requests {
        let query = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(params)
            .finish();
        let answer = call(app, "GET", &format!("/api/items/export?{query}")).await;
        // a file is checked as text: the contract describes it as a string of bytes
        let body = match answer.content_type.as_deref() {
            Some("application/json") => answer.json(),
            _ => Value::from(String::from_utf8(answer.body.clone()).unwrap()),
        };
        let exchange = json!({
            "request": {
                "method": "GET",
                "path": "/api/items/export",
                "params": params.iter().map(|(n, v)| (n.to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
                "body": null,
            },
            "response": {
                "status": answer.status,
                "contentType": answer.content_type,
                "body": body,
            },
        });
        let errors = contract.check(&exchange).unwrap();
        assert!(errors.is_empty(), "{params:?}: {errors:?}");
    }
}
