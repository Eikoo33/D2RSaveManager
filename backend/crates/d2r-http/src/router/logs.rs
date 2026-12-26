//! The routes of the logs: the last entries of the log files of the backend or of the overlay,
//! filtered by level and by category, and the folder of the logs opened in the file explorer.

use d2r_app::logs::logs_dto::RecentLogs;
use d2r_app::logs::recent_logs::{LogLineCount, LogQuery, LogSource};
use d2r_app::settings::log_level::LogLevel;
use serde::Deserialize;

use super::{Failure, app_error};
use crate::params::{IntegerRange, InvalidParameter, ParameterType, Query, in_range, number};
use crate::ports::ApiState;

/// Parameters of `GET /api/logs`, in a fixed order (the first refused one answers).
#[derive(Deserialize)]
pub(super) struct LogParams {
    #[serde(default, deserialize_with = "number")]
    lines: Option<i32>,
    level: Option<String>,
    category: Option<String>,
    source: Option<String>,
}

/// `GET /api/logs?lines=&level=&category=&source=`: the last `lines` entries (200 by default,
/// from 1 to 1000) from the level `level` up, of the category `category`, in the logs of `source`
/// (`application` by default, or `overlay`); an empty parameter is absent.
pub(super) fn recent_logs(
    state: &ApiState,
    Query(params): Query<LogParams>,
) -> Result<RecentLogs, Failure> {
    let query = log_query(params).map_err(|error| app_error(&error, &state.app.settings()))?;
    Ok(state.app.recent_logs(&query))
}

/// The query of `params`, or the refusal of the first parameter out of its range.
fn log_query(params: LogParams) -> Result<LogQuery, InvalidParameter> {
    let lines = match params.lines {
        None => LogLineCount::DEFAULT,
        Some(lines) => {
            let range = IntegerRange {
                min: LogLineCount::MIN,
                max: Some(LogLineCount::MAX),
            };
            in_range("lines", lines, range, LogLineCount::new)?
        }
    };
    let level = match params.level.filter(|level| !level.is_empty()) {
        None => None,
        Some(level) => Some(LogLevel::from_key(&level).ok_or(InvalidParameter {
            name: "level",
            value: level,
            expected: ParameterType::LogLevel,
        })?),
    };
    let source = match params.source.filter(|source| !source.is_empty()) {
        None => LogSource::default(),
        Some(source) => LogSource::from_key(&source).ok_or(InvalidParameter {
            name: "source",
            value: source,
            expected: ParameterType::LogSource,
        })?,
    };
    Ok(LogQuery {
        lines,
        level,
        category: params.category.filter(|category| !category.is_empty()),
        source,
    })
}

/// `POST /api/logs/open-folder`: the folder of the logs opened in the file explorer (answered
/// `204 No Content`).
pub(super) fn open_folder(state: &ApiState, (): ()) -> Result<(), Failure> {
    state.app.open_logs_folder();
    Ok(())
}

#[cfg(test)]
mod tests;
