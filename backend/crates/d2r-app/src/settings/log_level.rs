//! Level of the logs (`logLevel` setting), and the port that applies it to the logs of the
//! process at once; the adapter lives in the assembly (`d2r-server`).

/// The lowest level of the events written to the logs, a level lower than the more detailed
/// ones (`Error < Debug`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    /// The errors only.
    Error,
    /// The warnings and the errors.
    Warn,
    /// The information, the warnings and the errors.
    #[default]
    Info,
    /// Everything, with the details of each request.
    Debug,
}

impl LogLevel {
    /// Every level, from the least to the most detailed.
    pub const ALL: [LogLevel; 4] = [
        LogLevel::Error,
        LogLevel::Warn,
        LogLevel::Info,
        LogLevel::Debug,
    ];

    /// Key of the level in `settings.json` and in the API: `error`, `warn`, `info` or `debug`.
    pub const fn key(self) -> &'static str {
        match self {
            LogLevel::Error => "error",
            LogLevel::Warn => "warn",
            LogLevel::Info => "info",
            LogLevel::Debug => "debug",
        }
    }

    /// Label of the level in a line of the logs and in the API: `ERROR`, `WARN`, `INFO` or
    /// `DEBUG`, as `tracing` writes it.
    pub const fn label(self) -> &'static str {
        match self {
            LogLevel::Error => "ERROR",
            LogLevel::Warn => "WARN",
            LogLevel::Info => "INFO",
            LogLevel::Debug => "DEBUG",
        }
    }

    /// The level whose label is exactly `label`, none for any other text.
    pub fn from_label(label: &str) -> Option<LogLevel> {
        LogLevel::ALL
            .into_iter()
            .find(|level| level.label() == label)
    }

    /// The level whose key is exactly `key`, none for any other text.
    pub fn from_key(key: &str) -> Option<LogLevel> {
        LogLevel::ALL.into_iter().find(|level| level.key() == key)
    }

    /// The keys of every level, in the order of [`LogLevel::ALL`], separated by commas: the
    /// values the setting accepts.
    pub fn accepted_keys() -> String {
        LogLevel::ALL.map(LogLevel::key).join(", ")
    }
}

/// Applies a level to the logs of the process, at once.
pub trait LogLevelSwitch {
    /// From now on, the events from `level` up are written.
    fn set(&self, level: LogLevel);
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::LogLevel::{self, Debug, Error, Info, Warn};

    #[tag(unit)]
    #[test]
    fn the_key_of_a_level_is_its_lower_case_name() {
        assert_eq!(
            LogLevel::ALL.map(LogLevel::key),
            ["error", "warn", "info", "debug"]
        );
        assert_eq!(LogLevel::ALL, [Error, Warn, Info, Debug]);
    }

    #[tag(unit)]
    #[test]
    fn a_level_is_found_by_its_exact_key_only() {
        for level in LogLevel::ALL {
            assert_eq!(LogLevel::from_key(level.key()), Some(level));
        }
        for other in ["INFO", " info", "warning", "trace", ""] {
            assert_eq!(LogLevel::from_key(other), None, "{other:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_label_of_a_level_is_its_upper_case_name_found_back_exactly() {
        assert_eq!(
            LogLevel::ALL.map(LogLevel::label),
            ["ERROR", "WARN", "INFO", "DEBUG"]
        );
        for level in LogLevel::ALL {
            assert_eq!(LogLevel::from_label(level.label()), Some(level));
        }
        for other in ["info", "WARN ", "TRACE", ""] {
            assert_eq!(LogLevel::from_label(other), None, "{other:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_level_is_lower_than_the_more_detailed_ones() {
        let mut levels = [Debug, Info, Error, Warn];
        levels.sort();
        assert_eq!(levels, [Error, Warn, Info, Debug]);
    }

    #[tag(unit)]
    #[test]
    fn the_accepted_keys_are_those_of_every_level_in_order() {
        assert_eq!(LogLevel::accepted_keys(), "error, warn, info, debug");
    }

    #[tag(unit)]
    #[test]
    fn the_default_level_is_info() {
        assert_eq!(LogLevel::default(), Info);
    }
}
