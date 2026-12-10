//! The axum router of the API (port of `ApiController`): the routes, their parameters and
//! bodies read like Spring, the application errors written `{ code, message }` and the errors
//! that Spring handled itself (unknown route, method not allowed, required parameter missing,
//! body missing, malformed or not JSON) written `{ timestamp, status, error, path }`.

use std::sync::Arc;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{RawPathParams, State};
use axum::http::header::{ACCEPT, CONTENT_TYPE};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodFilter, MethodRouter, on};
use d2r_app::error_messages::{ErrorCode, ToErrorReport, save_error_message};
use d2r_app::history::history_store::RunPage;
use d2r_app::models::CharacterInfo;
use d2r_app::scan::item_search::search_items;
use d2r_app::scan::library::ScanSettings;
use d2r_app::scan::read_queries;
use d2r_app::scan::search_index::{ItemQuery, Scope, Sort};
use d2r_app::scan::snapshot::Snapshot;
use d2r_app::scan::{Languages, SaveError};
use d2r_app::settings::Settings;
use d2r_core::language::Language;
use serde::Serialize;
use serde_json::{Value, json};

use crate::api_error::{ApiError, ErrorBody};
use crate::json_time::java_date;
use crate::params::{ParamError, Params};
use crate::ports::ApiState;
use crate::views::{BackupOverview, BackupRunRow, ScanRun, SettingsView, Status};
use backup_writes::{run_backup, update_backup};
use body::{BodyError, RequestBody};
use settings_update::{rescan, update_settings};

/// A route of the router: its method and path, as written in the contract, and its handler.
pub(crate) struct Route {
    /// `GET`.
    pub method: Method,
    /// `/api/status`.
    pub path: &'static str,
    handler: Handler,
    /// Status of its answers (`@ResponseStatus`): `200 OK` unless declared otherwise.
    status: StatusCode,
}

/// How a route answers.
#[derive(Clone, Copy)]
enum Handler {
    /// From the parameters of the request alone (query and path variables), its body ignored.
    Query(Read),
    /// From the parameters and the body of the request (see [`body`]).
    Body(Write),
}

/// Why a request was refused.
enum Failure {
    /// A parameter is missing or wrongly typed.
    Param(ParamError),
    /// The application refused it.
    App(ApiError),
    /// The body is missing, malformed or not JSON.
    Body(BodyError),
}

impl From<BodyError> for Failure {
    fn from(error: BodyError) -> Self {
        Failure::Body(error)
    }
}

impl From<ParamError> for Failure {
    fn from(error: ParamError) -> Self {
        Failure::Param(error)
    }
}

/// A read route: its answer to the parameters of the request, as a JSON body.
type Read = fn(&ApiState, &Params) -> Result<Value, Failure>;

/// A route that reads the body of the request: its answer to the parameters and the body, as
/// a JSON body.
type Write = fn(&ApiState, &Params, &RequestBody) -> Result<Value, Failure>;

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
        read("/api/set", set),
        read("/api/items", items),
        route(Method::PUT, "/api/settings", Handler::Body(update_settings)),
        route(Method::POST, "/api/rescan", Handler::Query(rescan)),
        route(Method::PUT, "/api/backup", Handler::Body(update_backup)),
        route(Method::POST, "/api/backup/run", Handler::Query(run_backup)),
        route(
            Method::POST,
            "/api/folders",
            Handler::Body(archive::create_folder),
        )
        .answering(StatusCode::CREATED),
        route(
            Method::POST,
            "/api/characters/move",
            Handler::Body(archive::move_characters),
        ),
        route(
            Method::PATCH,
            "/api/folders/{name}",
            Handler::Body(archive::rename_folder),
        ),
        route(
            Method::DELETE,
            "/api/folders/{name}",
            Handler::Query(archive::delete_folder),
        ),
    ]
}

/// The router of the API, on the application of `state`.
pub fn router(state: ApiState) -> Router {
    let mut router = Router::new();
    for route in routes() {
        let method = MethodFilter::try_from(route.method).expect("a method of the API");
        router = router.route(route.path, serve(method, route.handler, route.status));
    }
    router
        .fallback(unknown_route)
        .method_not_allowed_fallback(method_not_allowed)
        .with_state(state)
}

/// The `GET` route `path`, answered by `handler`.
fn read(path: &'static str, handler: Read) -> Route {
    route(Method::GET, path, Handler::Query(handler))
}

/// The route `method path`, answered by `handler`.
fn route(method: Method, path: &'static str, handler: Handler) -> Route {
    Route {
        method,
        path,
        handler,
        status: StatusCode::OK,
    }
}

impl Route {
    /// The same route, its answers of status `status`.
    fn answering(self, status: StatusCode) -> Route {
        Route { status, ..self }
    }
}

/// The requests of `method` answered by `handler`: its answer to the parameters (and the
/// body) of the request, or the answer to its refusal.
fn serve(method: MethodFilter, handler: Handler, status: StatusCode) -> MethodRouter<ApiState> {
    on(
        method,
        move |State(state): State<ApiState>,
              path: RawPathParams,
              uri: Uri,
              headers: HeaderMap,
              bytes: Bytes| async move {
            let params = Params::parse(uri.query()).with_path(&path);
            let answer = match handler {
                Handler::Query(handler) => handler(&state, &params),
                Handler::Body(handler) => handler(&state, &params, &RequestBody { headers, bytes }),
            };
            match answer {
                Ok(body) => json(status, &body),
                Err(failure) => refusal(&state, &uri, failure),
            }
        },
    )
}

/// `GET /api/status`.
fn status(state: &ApiState, _params: &Params) -> Result<Value, Failure> {
    let settings = state.app.settings();
    let snapshot = snapshot(state, &settings);
    let archived = snapshot.characters.iter().filter(|c| c.archived).count();
    Ok(to_json(Status {
        saves_dir: settings.saves_dir.to_string_lossy().into_owned(),
        saves_dir_exists: snapshot.root_exists,
        language: settings.language,
        item_language: settings.item_language,
        game_running: state.app.is_game_running(),
        character_count: snapshot.characters.len() - archived,
        archived_count: archived,
        item_count: snapshot.items.len(),
        scanned_at: snapshot.scanned_at,
        revision: format!("{:x}", snapshot.fingerprint),
        last_scan_trigger: state.app.last_scan_trigger(),
        scan_interval_minutes: settings.scan_interval_minutes,
        next_scan_at: state.app.next_scan_at().unwrap_or(0),
        mule_regex: settings.mule_regex,
        live_scan: state.app.is_live_scan(),
    }))
}

/// `GET /api/settings`.
fn settings(state: &ApiState, _params: &Params) -> Result<Value, Failure> {
    Ok(settings_view(state.app.settings()))
}

/// The settings as served.
fn settings_view(settings: Settings) -> Value {
    to_json(SettingsView {
        saves_dir: settings.saves_dir.to_string_lossy().into_owned(),
        language: settings.language,
        item_language: settings.item_language,
        scan_interval_minutes: settings.scan_interval_minutes,
        mule_regex: settings.mule_regex,
        live_scan_seconds: settings.live_scan_seconds,
    })
}

/// `GET /api/scans?page=&size=`: a page of the history of the scans, their read errors in the
/// interface language.
fn scans(state: &ApiState, params: &Params) -> Result<Value, Failure> {
    let (page, size) = (params.int_or("page", 0)?, params.int_or("size", 20)?);
    let language = state.app.settings().language;
    let runs = state.app.scan_page(page, size);
    Ok(to_json(RunPage {
        items: runs
            .items
            .iter()
            .map(|run| ScanRun::of(run, language))
            .collect(),
        total: runs.total,
        page: runs.page,
        size: runs.size,
    }))
}

/// `GET /api/backup`.
fn backup(state: &ApiState, _params: &Params) -> Result<Value, Failure> {
    let settings = state.app.settings();
    let saves_dir = std::path::absolute(&settings.saves_dir).unwrap_or(settings.saves_dir);
    let backup = settings.backup;
    Ok(to_json(BackupOverview {
        enabled: backup.enabled,
        dir: backup.dir,
        on_startup: backup.on_startup,
        game_interval_minutes: backup.game_interval_minutes,
        daily_time: backup.daily_time,
        git: backup.git,
        git_message: backup.git_message,
        git_ssh_key: backup.git_ssh_key,
        running: state.app.is_backup_running(),
        game_running: state.app.is_game_running(),
        next_daily_at: state.app.next_daily_backup_at().unwrap_or(0),
        next_game_at: state.app.next_game_backup_at().unwrap_or(0),
        last_run: state.app.last_backup().as_ref().map(BackupRunRow::of),
        git_repo: state.app.git_repo(&saves_dir),
    }))
}

/// `GET /api/backup/runs?page=&size=`: a page of the history of the copies.
fn backup_runs(state: &ApiState, params: &Params) -> Result<Value, Failure> {
    let (page, size) = (params.int_or("page", 0)?, params.int_or("size", 20)?);
    let runs = state.app.backup_page(page, size);
    Ok(to_json(RunPage {
        items: runs.items.iter().map(BackupRunRow::of).collect(),
        total: runs.total,
        page: runs.page,
        size: runs.size,
    }))
}

/// `GET /api/folders`.
fn folders(state: &ApiState, _params: &Params) -> Result<Value, Failure> {
    Ok(to_json(&current_snapshot(state).folders))
}

/// `GET /api/characters?folder=`: all of them, or those of `folder` (empty: the root).
fn characters(state: &ApiState, params: &Params) -> Result<Value, Failure> {
    let folder = params.text("folder");
    let snapshot = current_snapshot(state);
    let language = snapshot.languages.ui;
    let characters = read_queries::characters(&snapshot, folder.as_deref());
    let characters = characters.into_iter().map(|c| character_json(c, language));
    Ok(Value::Array(characters.collect()))
}

/// `GET /api/character?folder=&name=`.
fn character(state: &ApiState, params: &Params) -> Result<Value, Failure> {
    let folder = params.text_or("folder", "");
    let name = params.required_text("name")?;
    let settings = state.app.settings();
    let snapshot = snapshot(state, &settings);
    let detail = read_queries::character(&snapshot, &folder, &name)
        .map_err(|error| app_error(&error, &settings))?;
    let mut body = to_json(&detail);
    body["character"] = character_json(&detail.character, snapshot.languages.ui);
    Ok(body)
}

/// `GET /api/stashes`.
fn stashes(state: &ApiState, _params: &Params) -> Result<Value, Failure> {
    let snapshot = current_snapshot(state);
    let language = snapshot.languages.ui;
    let stashes = snapshot
        .stashes
        .iter()
        .map(|stash| with_error_text(to_json(stash), stash.error.as_ref(), language));
    Ok(Value::Array(stashes.collect()))
}

/// `GET /api/stash?id=`: the items of a stash, none if it is unknown.
fn stash(state: &ApiState, params: &Params) -> Result<Value, Failure> {
    let id = params.required_text("id")?;
    Ok(to_json(read_queries::owner_items(
        &current_snapshot(state),
        &id,
    )))
}

/// `GET /api/unique?id=`.
fn unique(state: &ApiState, params: &Params) -> Result<Value, Failure> {
    let id = params.required_int("id")?;
    let settings = state.app.settings();
    let snapshot = snapshot(state, &settings);
    let unique = read_queries::unique_info(&snapshot, id).map_err(|e| app_error(&e, &settings))?;
    Ok(to_json(unique))
}

/// `GET /api/set?key=`.
fn set(state: &ApiState, params: &Params) -> Result<Value, Failure> {
    let key = params.required_text("key")?;
    let settings = state.app.settings();
    let snapshot = snapshot(state, &settings);
    let set = read_queries::set_info(&snapshot, &state.describer, &key)
        .map_err(|error| app_error(&error, &settings))?;
    Ok(to_json(set))
}

/// `GET /api/items?q=&category=&code=&quality=&scope=&owner=&ethereal=&minSockets=&sort=&page=&size=`,
/// the parameters read in their Java order (the first wrongly typed one is refused).
fn items(state: &ApiState, params: &Params) -> Result<Value, Failure> {
    let query = ItemQuery {
        q: params.text("q"),
        category: params.text("category"),
        code: params.text("code"),
        quality: params.text("quality"),
        scope: match params.text("scope").as_deref() {
            Some("active") => Scope::Active,
            Some("archived") => Scope::Archived,
            _ => Scope::All,
        },
        owner: params.text("owner"),
        ethereal: params.optional_bool("ethereal")?,
        min_sockets: params.optional_int("minSockets")?,
        sort: match params.text("sort").as_deref() {
            Some("owner") => Sort::Owner,
            Some("quality") => Sort::Quality,
            Some("level") => Sort::Level,
            _ => Sort::Name,
        },
        page: params.int_or("page", 0)?,
        size: params.int_or("size", 100)?,
    };
    Ok(to_json(search_items(
        &current_snapshot(state).items,
        &query,
    )))
}

/// A character, the message of its error (if any) in `language`.
fn character_json(character: &CharacterInfo, language: Language) -> Value {
    with_error_text(to_json(character), character.error.as_ref(), language)
}

/// `body` (a character or a stash), its `error` written as the message of `error` in
/// `language`, like the Java (which kept the text of the exception).
fn with_error_text(mut body: Value, error: Option<&SaveError>, language: Language) -> Value {
    if let Some(error) = error {
        body["error"] = save_error_message(error, language).into();
    }
    body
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
    state.app.snapshot(&scan_settings(settings))
}

/// What a scan depends on in `settings`.
fn scan_settings(settings: &Settings) -> ScanSettings {
    ScanSettings {
        saves_dir: settings.saves_dir.clone(),
        languages: Languages {
            ui: settings.language,
            items: settings.item_language,
        },
    }
}

/// `body` as a JSON value.
fn to_json(body: impl Serialize) -> Value {
    serde_json::to_value(body).expect("a JSON value")
}

/// A path that no route serves.
async fn unknown_route(State(state): State<ApiState>, uri: Uri) -> Response {
    spring_error(&state, StatusCode::NOT_FOUND, &uri)
}

/// A method that the route of the path does not serve.
async fn method_not_allowed(State(state): State<ApiState>, uri: Uri) -> Response {
    spring_error(&state, StatusCode::METHOD_NOT_ALLOWED, &uri)
}

/// The answer to a refused request.
fn refusal(state: &ApiState, uri: &Uri, failure: Failure) -> Response {
    match failure {
        Failure::Param(ParamError::Missing) => spring_error(state, StatusCode::BAD_REQUEST, uri),
        Failure::Param(ParamError::Invalid(message)) => {
            let body = ErrorBody {
                code: ErrorCode::BadRequest,
                message,
            };
            json(StatusCode::BAD_REQUEST, &body)
        }
        Failure::App(error) => json(error.status, &error.body),
        Failure::Body(BodyError::Unreadable) => spring_error(state, StatusCode::BAD_REQUEST, uri),
        Failure::Body(BodyError::UnsupportedMediaType) => {
            let mut answer = spring_error(state, StatusCode::UNSUPPORTED_MEDIA_TYPE, uri);
            let accept = HeaderValue::from_static("application/json, application/*+json");
            answer.headers_mut().insert(ACCEPT, accept);
            answer
        }
    }
}

/// An error that Spring handled itself (`DefaultErrorAttributes`): `timestamp` (now, in UTC),
/// `status`, `error` (its reason phrase), `path` (without the query string).
fn spring_error(state: &ApiState, status: StatusCode, uri: &Uri) -> Response {
    let body = json!({
        "timestamp": java_date(state.app.now_millis()),
        "status": status.as_u16(),
        "error": status.canonical_reason(),
        "path": uri.path(),
    });
    json(status, &body)
}

/// A JSON answer.
fn json(status: StatusCode, body: &impl Serialize) -> Response {
    let body = serde_json::to_vec(body).expect("a JSON value");
    (status, [(CONTENT_TYPE, "application/json")], body).into_response()
}

mod archive;
mod backup_writes;
mod body;
mod settings_update;

#[cfg(test)]
mod tests;
