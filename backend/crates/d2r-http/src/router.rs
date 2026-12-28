//! The axum router of the API: the routes, their parameters and bodies, the errors of the
//! application and of the HTTP layer (unknown route, method not allowed, body missing,
//! malformed, not JSON or too large, required parameter missing) written
//! `{ code, message, timestamp }`. The answers are JSON, except the files of the export of the
//! inventory.

use std::fmt::Display;
use std::sync::Arc;

use axum::Router;
use axum::body::Bytes;
use axum::extract::rejection::BytesRejection;
use axum::extract::{DefaultBodyLimit, FromRequestParts, State};
use axum::http::header::{ACCEPT, CONTENT_TYPE};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::from_fn_with_state;
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodFilter, MethodRouter, on};
use d2r_app::error_messages::ToErrorReport;
use d2r_app::history::history_store::RunPage;
use d2r_app::page_size::PageSize;
use d2r_app::scan::item_search::{found_ids, search_items};
use d2r_app::scan::items_dto::ItemPage;
use d2r_app::scan::library::ScanSettings;
use d2r_app::scan::read_queries;
use d2r_app::scan::scan_history::ScanFilter;
use d2r_app::scan::search_index::{ItemQuery, Scope, Sort};
use d2r_app::scan::sets_and_uniques_dto::{RunewordInfo, SetInfo, UniqueInfo};
use d2r_app::scan::snapshot::Snapshot;
use d2r_app::settings::mule_pattern::MulePattern;
use d2r_app::settings::{Settings, VersionedSettings, daily_time_text, default_git_message};
use d2r_app::spare::spare_dto::SpareItems;
use d2r_app::spare::spare_items::spare_items;
use d2r_app::time::timestamp::Timestamp;
use d2r_core::translations::{text, text_with};
use serde::{Deserialize, Serialize};

use crate::api_error::{ApiError, ErrorBody, HttpErrorCode};
use crate::json_time::rfc3339_millis;
use crate::params::{
    IntegerRange, InvalidParameter, Query, boolean, in_range, missing_text, number, required_number,
};
use crate::ports::ApiState;
use crate::views::{
    BackupOverview, BackupRunRow, CharacterDetailBody, Characters, Folders, ScanRun, SettingsView,
    StashDetailBody, Stashes, Status,
};
use backup_writes::{run_backup, update_backup};
use body::{BodyError, RequestBody, zip_body};
use request_log::log_request;
use settings_update::{rescan, update_settings};

/// A route of the router: its method and path, as written in the contract, and its handler.
pub(crate) struct Route {
    /// `GET`.
    pub method: Method,
    /// `/api/status`.
    pub path: &'static str,
    handler: Handler,
    /// Status of its answers: `200 OK` unless declared otherwise.
    status: StatusCode,
    /// Largest body it reads, in bytes: the default limit of axum (2 MiB) unless declared
    /// otherwise.
    body_limit: Option<usize>,
}

/// How a route answers: its handler, serving the requests of a method with a status of
/// success.
type Handler = Box<dyn FnOnce(MethodFilter, StatusCode) -> MethodRouter<ApiState>>;

/// Why a request was refused (a refused parameter is answered by its extractor, see
/// [`Query`]).
enum Failure {
    /// The application refused it.
    App(ApiError),
    /// The body is missing, malformed or not JSON.
    Body(BodyError),
    /// A required field of the body is missing, named by its JSON path (`destination.place`,
    /// `items[1].itemId`).
    Missing(String),
}

impl From<BodyError> for Failure {
    fn from(error: BodyError) -> Self {
        Failure::Body(error)
    }
}

/// A read route: its answer to the parameters `P` of the request (`()`, a [`Query`] or a
/// [`Path`](axum::extract::Path)), the body `R` served as JSON.
type Read<P, R> = fn(&ApiState, P) -> Result<R, Failure>;

/// A route that reads the body of the request: its answer to the parameters `P` and the body,
/// the body `R` served as JSON.
type Write<P, R> = fn(&ApiState, P, &RequestBody) -> Result<R, Failure>;

/// A read route whose handler writes its whole answer (a file to download), its refusal
/// answered like the others.
type Download<P> = fn(&ApiState, P) -> Result<Response, Failure>;

/// A route that reads the zip of its body (see [`with_zip`]): its answer to the parameters `P`
/// of the request and the bytes of the zip, the body `R` served as JSON.
type Upload<P, R> = fn(&ApiState, P, &[u8]) -> Result<R, Failure>;

/// A route that only runs a command, from the parameters `P` of the request, and answers
/// without a body unless it is refused.
type Command<P> = fn(&ApiState, P) -> Result<(), Failure>;

/// The routes of the router.
pub(crate) fn routes() -> Vec<Route> {
    vec![
        read("/api/status", status),
        read("/api/settings", settings),
        read("/api/scans", scans),
        read("/api/backup", backup),
        read("/api/backup/runs", backup_runs),
        read("/api/folders", folders),
        read("/api/characters", characters),
        read("/api/character", character),
        read("/api/stashes", stashes),
        read("/api/stash", stash),
        read("/api/unique", unique),
        read("/api/runeword", runeword),
        read("/api/set", set),
        read("/api/spare", spare),
        read("/api/items", items),
        read("/api/items/ids", item_ids),
        route(
            Method::GET,
            "/api/items/export",
            download(export::export_inventory),
        ),
        route(Method::PUT, "/api/settings", with_body(update_settings)),
        route(Method::POST, "/api/rescan", without_body(rescan)),
        route(Method::PUT, "/api/backup", with_body(update_backup)),
        route(Method::POST, "/api/backup/run", without_body(run_backup)),
        read("/api/backup/copies", restore::backup_copies),
        read(
            "/api/backup/copies/{day}/characters",
            restore::backup_characters,
        ),
        read(
            "/api/backup/copies/{day}/character",
            restore::backup_character,
        ),
        route(
            Method::POST,
            "/api/backup/copies/{day}/restore",
            with_body(restore::restore_character),
        ),
        route(
            Method::DELETE,
            "/api/backup/copies/{day}",
            without_answer(restore::delete_backup),
        ),
        route(
            Method::POST,
            "/api/backup/open-folder",
            without_answer(restore::open_backup_folder),
        ),
        route(
            Method::POST,
            "/api/backup/copies/{day}/open-folder",
            without_answer(restore::open_backup_copy_folder),
        ),
        route(
            Method::POST,
            "/api/folders",
            with_body(archive::create_folder),
        )
        .answering(StatusCode::CREATED),
        route(
            Method::POST,
            "/api/characters/move",
            with_body(archive::move_characters),
        ),
        route(
            Method::PATCH,
            "/api/folders/{name}",
            with_body(archive::rename_folder),
        ),
        route(
            Method::DELETE,
            "/api/folders/{name}",
            without_body(archive::delete_folder),
        ),
        route(
            Method::POST,
            "/api/items/move/preview",
            with_body(item_move::preview_move),
        ),
        route(
            Method::POST,
            "/api/items/move/preview-series",
            with_body(item_move::preview_series),
        ),
        route(
            Method::POST,
            "/api/items/move",
            with_body(item_move::execute_move),
        ),
        read("/api/buffer", buffer::list_buffer),
        route(
            Method::POST,
            "/api/buffer",
            with_body(buffer::add_to_buffer),
        )
        .answering(StatusCode::CREATED),
        route(
            Method::POST,
            "/api/buffer/remove",
            with_body(buffer::remove_from_buffer),
        ),
        route(
            Method::DELETE,
            "/api/buffer",
            without_body(buffer::clear_buffer),
        ),
        read("/api/favourites", favourites::favourites),
        route(
            Method::POST,
            "/api/favourites",
            with_body(favourites::create_list),
        )
        .answering(StatusCode::CREATED),
        route(
            Method::PATCH,
            "/api/favourites/{name}",
            with_body(favourites::rename_list),
        ),
        route(
            Method::DELETE,
            "/api/favourites/{name}",
            without_body(favourites::delete_list),
        ),
        route(
            Method::POST,
            "/api/favourites/{name}/items",
            with_body(favourites::add_item),
        ),
        route(
            Method::DELETE,
            "/api/favourites/{name}/items/{id}",
            without_body(favourites::remove_item),
        ),
        route(
            Method::POST,
            "/api/favourites/{name}/buffer",
            without_body(favourites::put_in_buffer),
        ),
        read("/api/collection", collection::collection),
        route(
            Method::POST,
            "/api/collection/seen",
            without_body(collection::seen),
        ),
        read("/api/collection/dated", collection::dated),
        route(
            Method::POST,
            "/api/collection/dated",
            without_body(collection::start_dated),
        )
        .answering(StatusCode::CREATED),
        route(
            Method::DELETE,
            "/api/collection/dated",
            without_body(collection::delete_dated),
        ),
        read("/api/collection/copies", collection::copies),
        route(
            Method::POST,
            "/api/collection/restore",
            with_body(collection::restore),
        ),
        read("/api/catalogue", collection::catalogue),
        read("/api/reference", collection::reference),
        route(Method::GET, "/api/data/export", download(data::export_data)),
        route(
            Method::POST,
            "/api/data/import/inspect",
            with_zip(data::inspect_import),
        )
        .limited(data::IMPORT_LIMIT),
        route(Method::POST, "/api/data/import", with_zip(data::import)).limited(data::IMPORT_LIMIT),
        read("/api/logs", logs::recent_logs),
        route(
            Method::POST,
            "/api/logs/open-folder",
            without_answer(logs::open_folder),
        ),
    ]
}

/// The router of the API, on the application of `state`.
pub fn router(state: ApiState) -> Router {
    let mut router = Router::new();
    for route in routes() {
        let method = MethodFilter::try_from(route.method).expect("a method of the API");
        let mut handler = (route.handler)(method, route.status);
        if let Some(limit) = route.body_limit {
            handler = handler.layer(DefaultBodyLimit::max(limit));
        }
        router = router.route(route.path, handler);
    }
    router
        .fallback(unknown_route)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(from_fn_with_state(state.clone(), log_request))
        .with_state(state)
}

/// The `GET` route `path`, answered by `handler`.
fn read<P: Extracted, R: Answered>(path: &'static str, handler: Read<P, R>) -> Route {
    route(Method::GET, path, without_body(handler))
}

/// The route `method path`, answered by `handler`.
fn route(method: Method, path: &'static str, handler: Handler) -> Route {
    Route {
        method,
        path,
        handler,
        status: StatusCode::OK,
        body_limit: None,
    }
}

impl Route {
    /// The same route, its answers of status `status`.
    fn answering(self, status: StatusCode) -> Route {
        Route { status, ..self }
    }

    /// The same route, reading bodies of up to `bytes` bytes.
    fn limited(self, bytes: usize) -> Route {
        Route {
            body_limit: Some(bytes),
            ..self
        }
    }
}

/// The parameters of a request, as a handler receives them: extracted from its path or its
/// query string, the extractor answering their refusal.
trait Extracted: FromRequestParts<ApiState> + Send + 'static {}

impl<P: FromRequestParts<ApiState> + Send + 'static> Extracted for P {}

/// The body of an answer, as a handler returns it: serialized once, when the answer is
/// written.
trait Answered: Serialize + 'static {}

impl<R: Serialize + 'static> Answered for R {}

/// A handler that answers from the parameters of the request alone, its body ignored.
fn without_body<P: Extracted, R: Answered>(handler: Read<P, R>) -> Handler {
    Box::new(move |method, status| {
        on(
            method,
            move |State(state): State<ApiState>, params: P| async move {
                answer(&state, status, handler(&state, params))
            },
        )
    })
}

/// A handler that answers from the parameters and the body of the request (see [`body`]); a
/// body that axum could not read, too large or cut, is refused before the handler.
fn with_body<P: Extracted, R: Answered>(handler: Write<P, R>) -> Handler {
    reading_body(move |state, params, body| handler(state, params, &body?))
}

/// A handler that answers from the parameters and the zip of the body of the request (see
/// [`body::zip_body`]); a body that axum could not read, too large (beyond the limit of the
/// zip) or cut, is refused before the handler.
fn with_zip<P: Extracted, R: Answered>(handler: Upload<P, R>) -> Handler {
    reading_body(move |state, params, body| {
        let body = body.map_err(BodyError::of_zip)?;
        handler(state, params, zip_body(&body)?)
    })
}

/// A handler that answers from the parameters of the request and its body, as read by axum:
/// the body, or why axum could not read it.
fn reading_body<P, R, F>(handler: F) -> Handler
where
    P: Extracted,
    R: Answered,
    F: Fn(&ApiState, P, Result<RequestBody, BodyError>) -> Result<R, Failure>
        + Copy
        + Send
        + Sync
        + 'static,
{
    Box::new(move |method, status| {
        on(
            method,
            move |State(state): State<ApiState>,
                  params: P,
                  headers: HeaderMap,
                  bytes: Result<Bytes, BytesRejection>| async move {
                let body = bytes
                    .map(|bytes| RequestBody { headers, bytes })
                    .map_err(BodyError::from);
                answer(&state, status, handler(&state, params, body))
            },
        )
    })
}

/// A command that runs from the parameters of the request alone, its body ignored, answered
/// `204 No Content` (whatever the status of the route), or its refusal.
fn without_answer<P: Extracted>(handler: Command<P>) -> Handler {
    Box::new(move |method, _| {
        on(
            method,
            move |State(state): State<ApiState>, params: P| async move {
                match handler(&state, params) {
                    Ok(()) => StatusCode::NO_CONTENT.into_response(),
                    Err(failure) => refusal(&state, failure),
                }
            },
        )
    })
}

/// A handler that answers from the parameters of the request alone with the answer it writes
/// (always `200 OK`), its body ignored.
fn download<P: Extracted>(handler: Download<P>) -> Handler {
    Box::new(move |method, _| {
        on(
            method,
            move |State(state): State<ApiState>, params: P| async move {
                handler(&state, params).unwrap_or_else(|failure| refusal(&state, failure))
            },
        )
    })
}

/// The answer of a handler: its body with `status`, or the answer to its refusal.
fn answer(
    state: &ApiState,
    status: StatusCode,
    answer: Result<impl Serialize, Failure>,
) -> Response {
    match answer {
        Ok(body) => json(status, &body),
        Err(failure) => refusal(state, failure),
    }
}

/// `GET /api/status`.
fn status(state: &ApiState, (): ()) -> Result<Status, Failure> {
    let VersionedSettings {
        settings, version, ..
    } = state.app.versioned_settings();
    let snapshot = snapshot(state, &settings);
    let snapshot_status = read_queries::snapshot_status(&snapshot);
    Ok(Status {
        saves_dir: settings.saves_dir.to_string_lossy().into_owned(),
        saves_dir_exists: snapshot.root_exists,
        language: settings.language,
        item_language: settings.item_language,
        game_running: state.app.is_game_running(),
        character_count: snapshot_status.character_count,
        archived_count: snapshot_status.archived_count,
        item_count: snapshot_status.item_count,
        scanned_at: snapshot.scanned_at.as_millis(),
        revision: snapshot_status.revision,
        game_mode: snapshot_status.game_mode,
        game_modes: snapshot_status.game_modes,
        last_scan_trigger: state.app.last_scan_trigger(),
        scan_interval_minutes: settings.scan_interval_minutes,
        // 0: no scan scheduled
        next_scan_at: state.app.next_scan_at().map_or(0, Timestamp::as_millis),
        mule_regex: settings.mule_regex,
        live_scan: state.app.is_live_scan(),
        version: env!("CARGO_PKG_VERSION"),
        settings_version: version,
        collection_novelties: state.app.collection_novelties(snapshot.game_mode),
    })
}

/// `GET /api/settings`.
fn settings(state: &ApiState, (): ()) -> Result<SettingsView, Failure> {
    Ok(settings_view(state.app.versioned_settings()))
}

/// The settings as served, with their version.
fn settings_view(
    VersionedSettings {
        settings,
        version,
        saves_dir_imposed,
    }: VersionedSettings,
) -> SettingsView {
    SettingsView {
        saves_dir: settings.saves_dir.to_string_lossy().into_owned(),
        saves_dir_imposed,
        language: settings.language,
        item_language: settings.item_language,
        scan_interval_minutes: settings.scan_interval_minutes,
        mule_regex: settings.mule_regex,
        live_scan_seconds: settings.live_scan_seconds,
        show_misc_items: settings.show_misc_items,
        dated_collections: settings.dated_collections,
        log_level: settings.log_level.key(),
        game_kind: settings.game_mode.game_kind,
        hardcore: settings.game_mode.hardcore,
        game_mode_locked: settings.game_mode_locked,
        max_floating_cards: settings.max_floating_cards,
        overlay_opacity: settings.overlay_opacity,
        overlay_start_with_game: settings.overlay_start_with_game,
        overlay_place: settings.overlay_place.key(),
        overlay_shortcut: settings.overlay_shortcut.to_string(),
        settings_version: version,
    }
}

/// Parameters of the pages of a history: `?page=&size=`, read by [`page_and_size`] with a size
/// of [`HistoryPageSize`](d2r_app::history::history_store::HistoryPageSize).
#[derive(Deserialize)]
struct Paging {
    #[serde(default, deserialize_with = "number")]
    page: Option<i32>,
    #[serde(default, deserialize_with = "number")]
    size: Option<i32>,
}

/// The page `page` (0 if absent) and its size `size` ([`PageSize::DEFAULT`] if absent): the
/// first one out of its range (a page from 0, a size from [`PageSize::MIN`] to
/// [`PageSize::MAX`]) refused in the interface language.
fn page_and_size<const LARGEST: u32, const USUAL: u32>(
    state: &ApiState,
    page: Option<i32>,
    size: Option<i32>,
) -> Result<(u32, PageSize<LARGEST, USUAL>), Failure> {
    let read = || {
        let page = match page {
            None => 0,
            Some(page) => in_range("page", page, IntegerRange { min: 0, max: None }, Some)?,
        };
        let size = match size {
            None => PageSize::DEFAULT,
            Some(size) => {
                let range = IntegerRange {
                    min: PageSize::<LARGEST, USUAL>::MIN,
                    max: Some(PageSize::<LARGEST, USUAL>::MAX),
                };
                in_range("size", size, range, PageSize::new)?
            }
        };
        Ok((page, size))
    };
    read().map_err(|error: InvalidParameter| app_error(&error, &state.app.settings()))
}

/// Parameters of `GET /api/scans`: those of [`Paging`], then the filter of the scans.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScansParams {
    #[serde(default, deserialize_with = "number")]
    page: Option<i32>,
    #[serde(default, deserialize_with = "number")]
    size: Option<i32>,
    #[serde(default, deserialize_with = "boolean")]
    hide_unchanged: Option<bool>,
}

/// `GET /api/scans?page=&size=&hideUnchanged=`: a page of the history of the scans, their read
/// errors in the interface language; `hideUnchanged=true` leaves out the scans that
/// [`ScanFilter::HideUnchanged`] hides.
fn scans(state: &ApiState, Query(params): Query<ScansParams>) -> Result<RunPage<ScanRun>, Failure> {
    let (page, size) = page_and_size(state, params.page, params.size)?;
    let filter = if params.hide_unchanged == Some(true) {
        ScanFilter::HideUnchanged
    } else {
        ScanFilter::All
    };
    let language = state.app.settings().language;
    let runs = state.app.scan_page(filter, page, size);
    Ok(RunPage {
        items: runs
            .items
            .iter()
            .map(|run| ScanRun::of(run, language))
            .collect(),
        total: runs.total,
        page: runs.page,
        size: runs.size,
    })
}

/// `GET /api/backup`.
fn backup(state: &ApiState, (): ()) -> Result<BackupOverview, Failure> {
    let VersionedSettings {
        settings, version, ..
    } = state.app.versioned_settings();
    let dir_exists = state.app.backup_dir_exists(&settings);
    let saves_dir = std::path::absolute(&settings.saves_dir).unwrap_or(settings.saves_dir);
    let backup = settings.backup;
    Ok(BackupOverview {
        enabled: backup.enabled,
        dir: backup.dir,
        dir_exists,
        on_startup: backup.on_startup,
        game_interval_minutes: backup.game_interval_minutes,
        daily_time: daily_time_text(backup.daily_time),
        git: backup.git,
        git_message: backup.git_message,
        default_git_message: default_git_message(settings.language),
        git_ssh_key: backup.git_ssh_key,
        kept_copies: backup.kept_copies,
        running: state.app.is_backup_running(),
        game_running: state.app.is_game_running(),
        // 0: no copy scheduled
        next_daily_at: state
            .app
            .next_daily_backup_at()
            .map_or(0, Timestamp::as_millis),
        next_game_at: state
            .app
            .next_game_backup_at()
            .map_or(0, Timestamp::as_millis),
        last_run: state.app.last_backup().as_ref().map(BackupRunRow::of),
        git_repo: state.app.git_repo(&saves_dir),
        settings_version: version,
    })
}

/// `GET /api/backup/runs?page=&size=`: a page of the history of the copies.
fn backup_runs(
    state: &ApiState,
    Query(paging): Query<Paging>,
) -> Result<RunPage<BackupRunRow>, Failure> {
    let (page, size) = page_and_size(state, paging.page, paging.size)?;
    let runs = state.app.backup_page(page, size);
    Ok(RunPage {
        items: runs.items.iter().map(BackupRunRow::of).collect(),
        total: runs.total,
        page: runs.page,
        size: runs.size,
    })
}

/// `GET /api/folders`.
fn folders(state: &ApiState, (): ()) -> Result<Folders, Failure> {
    Ok(Folders(current_snapshot(state)))
}

/// Parameters of `GET /api/characters`.
#[derive(Deserialize)]
struct CharactersParams {
    /// Folder of the characters, empty for the root.
    folder: Option<String>,
}

/// `GET /api/characters?folder=`: all of them, or those of `folder` (empty: the root).
fn characters(
    state: &ApiState,
    Query(CharactersParams { folder }): Query<CharactersParams>,
) -> Result<Characters, Failure> {
    let snapshot = current_snapshot(state);
    Ok(Characters { snapshot, folder })
}

/// Parameters of `GET /api/character`.
#[derive(Deserialize)]
struct CharacterParams {
    /// Folder of the character, none or empty for the root.
    folder: Option<String>,
    /// Name of the character.
    name: String,
    /// Keys of the auras that count, separated by commas; without it, those of the default choice.
    auras: Option<String>,
}

/// `GET /api/character?folder=&name=&auras=`.
fn character(
    state: &ApiState,
    Query(CharacterParams {
        folder,
        name,
        auras,
    }): Query<CharacterParams>,
) -> Result<CharacterDetailBody, Failure> {
    let folder = folder.unwrap_or_default();
    let settings = state.app.settings();
    let snapshot = snapshot(state, &settings);
    let detail = read_queries::character(&snapshot, &folder, &name, auras.as_deref())
        .map_err(|error| app_error(&error, &settings))?;
    let language = snapshot.languages.ui;
    Ok(CharacterDetailBody { detail, language })
}

/// `GET /api/stashes`.
fn stashes(state: &ApiState, (): ()) -> Result<Stashes, Failure> {
    Ok(Stashes(current_snapshot(state)))
}

/// Parameters of `GET /api/stash`.
#[derive(Deserialize)]
struct StashParams {
    /// Identifier of the stash.
    id: String,
}

/// `GET /api/stash?id=`: the items of a stash and its hidden ones, none if it is unknown.
fn stash(
    state: &ApiState,
    Query(StashParams { id }): Query<StashParams>,
) -> Result<StashDetailBody, Failure> {
    let snapshot = current_snapshot(state);
    Ok(StashDetailBody {
        snapshot,
        stash: id,
    })
}

/// Parameters of `GET /api/unique`.
#[derive(Deserialize)]
struct UniqueParams {
    /// Number of the unique.
    #[serde(deserialize_with = "required_number")]
    id: i32,
}

/// `GET /api/unique?id=`.
fn unique(
    state: &ApiState,
    Query(UniqueParams { id }): Query<UniqueParams>,
) -> Result<UniqueInfo, Failure> {
    let settings = state.app.settings();
    let snapshot = snapshot(state, &settings);
    read_queries::unique_info(&snapshot, id).map_err(|e| app_error(&e, &settings))
}

/// Parameters of `GET /api/runeword`.
#[derive(Deserialize)]
struct RunewordParams {
    /// Name of the runeword.
    name: String,
    /// Category key of the base the runeword is made in (`weap`, `tors`, `helm`, `shld`).
    category: String,
}

/// `GET /api/runeword?name=&category=`.
fn runeword(
    state: &ApiState,
    Query(RunewordParams { name, category }): Query<RunewordParams>,
) -> Result<RunewordInfo, Failure> {
    let settings = state.app.settings();
    let snapshot = snapshot(state, &settings);
    read_queries::runeword_info(&snapshot, &name, &category)
        .map_err(|error| app_error(&error, &settings))
}

/// Parameters of `GET /api/set`.
#[derive(Deserialize)]
struct SetParams {
    /// Key of the set.
    key: String,
}

/// `GET /api/set?key=`.
fn set(state: &ApiState, Query(SetParams { key }): Query<SetParams>) -> Result<SetInfo, Failure> {
    let settings = state.app.settings();
    let snapshot = snapshot(state, &settings);
    read_queries::set_info(&snapshot, &key).map_err(|error| app_error(&error, &settings))
}

/// `GET /api/spare`: the copies that can be given away, and the stored copies better than those
/// that are worn, in every folder.
fn spare(state: &ApiState, (): ()) -> Result<SpareItems, Failure> {
    let settings = state.app.settings();
    let snapshot = snapshot(state, &settings);
    let mules = MulePattern::of(&settings.mule_regex);
    Ok(spare_items(&snapshot, &mules))
}

/// Parameters of `GET /api/items`, in a fixed order (the first wrongly typed one is
/// refused).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ItemParams {
    q: Option<String>,
    category: Option<String>,
    code: Option<String>,
    quality: Option<String>,
    scope: Option<String>,
    owner: Option<String>,
    #[serde(default, deserialize_with = "boolean")]
    ethereal: Option<bool>,
    #[serde(default, deserialize_with = "boolean")]
    buffered: Option<bool>,
    #[serde(default, deserialize_with = "number")]
    min_sockets: Option<i32>,
    key: Option<String>,
    sort: Option<String>,
    #[serde(default, deserialize_with = "number")]
    page: Option<i32>,
    #[serde(default, deserialize_with = "number")]
    size: Option<i32>,
}

/// `GET /api/items?q=&category=&code=&quality=&scope=&owner=&ethereal=&buffered=&minSockets=&key=&sort=&page=&size=`;
/// `category`, `code` and `quality` each take one value or several separated by commas;
/// `buffered=true` keeps only the items of the move buffer, as `GET /api/buffer` lists them;
/// `key` keeps only the copies of one group (`ItemGroup.key`).
fn items(state: &ApiState, Query(params): Query<ItemParams>) -> Result<ItemPage, Failure> {
    let (page, size) = page_and_size(state, params.page, params.size)?;
    let query = ItemQuery {
        q: params.q,
        category: params.category,
        code: params.code,
        quality: params.quality,
        scope: match params.scope.as_deref() {
            Some("active") => Scope::Active,
            Some("archived") => Scope::Archived,
            _ => Scope::All,
        },
        owner: params.owner,
        ethereal: params.ethereal,
        min_sockets: params.min_sockets.map(|min| min.max(0).unsigned_abs()),
        ids: (params.buffered == Some(true)).then(|| state.app.list_buffer().item_ids()),
        key: params.key,
        sort: match params.sort.as_deref() {
            Some("owner") => Sort::Owner,
            Some("quality") => Sort::Quality,
            Some("level") => Sort::Level,
            _ => Sort::Name,
        },
        page,
        size,
    };
    Ok(search_items(&current_snapshot(state), &query))
}

/// Parameters of `GET /api/items/ids`.
#[derive(Deserialize)]
struct ItemIdsParams {
    /// Searched text, as in `GET /api/items`.
    q: Option<String>,
}

/// `GET /api/items/ids?q=`: the identifiers of the items that `GET /api/items?q=` finds, every
/// copy, in the order of the scan.
fn item_ids(
    state: &ApiState,
    Query(ItemIdsParams { q }): Query<ItemIdsParams>,
) -> Result<Vec<String>, Failure> {
    Ok(found_ids(&current_snapshot(state).items, q))
}

/// The snapshot of the saves for the current settings.
fn current_snapshot(state: &ApiState) -> Arc<Snapshot> {
    snapshot(state, &state.app.settings())
}

/// The application error `error`, its message in the interface language.
fn app_error(error: &impl ToErrorReport, settings: &Settings) -> Failure {
    Failure::App(ApiError::of(error, settings.language))
}

/// The snapshot of the saves for `settings`.
fn snapshot(state: &ApiState, settings: &Settings) -> Arc<Snapshot> {
    state.app.snapshot(&ScanSettings::of(settings))
}

/// A path that no route serves.
async fn unknown_route(State(state): State<ApiState>, method: Method, uri: Uri) -> Response {
    let message = request_text(&state, "error.http.routeNotFound", &method, &uri);
    http_error(&state, HttpErrorCode::RouteNotFound, message)
}

/// A method that the route of the path does not serve; axum adds the `Allow` header, the
/// methods that the route serves.
async fn method_not_allowed(State(state): State<ApiState>, method: Method, uri: Uri) -> Response {
    let message = request_text(&state, "error.http.methodNotAllowed", &method, &uri);
    http_error(&state, HttpErrorCode::MethodNotAllowed, message)
}

/// The text `key` in the interface language, naming the method and the path of the request
/// (without its query string).
fn request_text(state: &ApiState, key: &str, method: &Method, uri: &Uri) -> String {
    let values: [(&str, &dyn Display); 2] = [("method", method), ("path", &uri.path())];
    text_with(state.app.settings().language, key, &values)
}

/// A refusal of the HTTP layer, with its message.
pub(crate) fn http_error(state: &ApiState, code: HttpErrorCode, message: String) -> Response {
    let body = ErrorBody {
        code,
        message,
        timestamp: rfc3339_millis(state.app.now()),
    };
    json(code.status(), &body)
}

/// The answer to a refused request.
fn refusal(state: &ApiState, failure: Failure) -> Response {
    match failure {
        Failure::App(error) => json(error.status, &error.body(state.app.now())),
        Failure::Body(error) => body_refusal(state, error),
        Failure::Missing(field) => {
            let message = missing_text(state.app.settings().language, &field);
            http_error(state, HttpErrorCode::MissingParameter, message)
        }
    }
}

/// The answer to a refused body, its message in the interface language.
fn body_refusal(state: &ApiState, error: BodyError) -> Response {
    let language = state.app.settings().language;
    match error {
        BodyError::Missing => {
            let message = text(language, "error.http.missingBody").to_owned();
            http_error(state, HttpErrorCode::MalformedBody, message)
        }
        BodyError::Malformed(detail) => {
            let values: [(&str, &dyn Display); 1] = [("detail", &detail)];
            let message = text_with(language, "error.http.malformedBody", &values);
            http_error(state, HttpErrorCode::MalformedBody, message)
        }
        BodyError::UnsupportedMediaType => {
            let message = text(language, "error.http.unsupportedMediaType").to_owned();
            let mut answer = http_error(state, HttpErrorCode::UnsupportedMediaType, message);
            let accept = HeaderValue::from_static("application/json, application/*+json");
            answer.headers_mut().insert(ACCEPT, accept);
            answer
        }
        BodyError::TooLarge => {
            let message = text(language, "error.http.payloadTooLarge").to_owned();
            http_error(state, HttpErrorCode::PayloadTooLarge, message)
        }
        BodyError::MissingZip => {
            let message = text(language, "error.http.missingZipBody").to_owned();
            http_error(state, HttpErrorCode::MalformedBody, message)
        }
        BodyError::NotAZip => {
            let message = text(language, "error.http.unsupportedZipType").to_owned();
            let mut answer = http_error(state, HttpErrorCode::UnsupportedMediaType, message);
            let accept = HeaderValue::from_static("application/zip");
            answer.headers_mut().insert(ACCEPT, accept);
            answer
        }
        BodyError::ZipTooLarge => {
            let message = text(language, "error.http.zipTooLarge").to_owned();
            http_error(state, HttpErrorCode::PayloadTooLarge, message)
        }
    }
}

/// A JSON answer.
pub(crate) fn json(status: StatusCode, body: &impl Serialize) -> Response {
    let body = serde_json::to_vec(body).expect("a JSON value");
    (status, [(CONTENT_TYPE, "application/json")], body).into_response()
}

mod archive;
mod backup_writes;
mod body;
mod buffer;
mod collection;
mod data;
mod export;
mod favourites;
mod item_move;
mod logs;
mod request_log;
mod restore;
mod settings_update;

#[cfg(test)]
mod tests;
