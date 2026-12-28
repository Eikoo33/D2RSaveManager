//! Configuration of the executable: each property is read from the arguments
//! (`--name=value`, then `-Dname=value`), then from its environment variables, then takes
//! its default. Any other argument is ignored. The Windows setup passes `--name=value`
//! arguments and sets the user variable `D2R_SETTINGS_FILE`.

use std::fmt;
use std::path::PathBuf;

use d2r_app::settings::{ConfiguredSettings, DEFAULT_LANGUAGE};

/// The configuration of the executable.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// Defaults of the settings (`d2r.*` properties).
    pub configured: ConfiguredSettings,
    /// File of the settings (`d2r.settings-file`).
    pub settings_file: PathBuf,
    /// git executable, blank = `git` of the `PATH` (`d2r.git`).
    pub git: String,
    /// `GIT_SSH_COMMAND` is in the environment: the ssh chosen by the user, kept for the push.
    pub git_ssh_command: bool,
    /// Address the server listens on (`d2r.address`).
    pub address: String,
    /// Port the server listens on, 0 = any free port (`d2r.port`).
    pub port: u16,
    /// Folder of the compiled front end, none = the API only (`d2r.web-dir`).
    pub web_dir: Option<PathBuf>,
    /// Windows profile of the user (`USERPROFILE`), where the folder of the saves is looked for.
    pub user_profile: Option<PathBuf>,
    /// Home folder of the user: default folder of the settings, and of the saves failing all.
    pub user_home: PathBuf,
    /// Size beyond which the log file rolls, in MiB, at least 1 (`d2r.log.max-size-mb`).
    pub log_max_size_mb: u32,
    /// Rolled log files kept, at least 1 (`d2r.log.max-files`).
    pub log_max_files: u32,
    /// Icon in the notification area of the session (`d2r.tray`).
    pub tray: bool,
}

/// A property whose value cannot be converted: the backend refuses to start.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfigError {
    /// Name of the property.
    pub property: &'static str,
    /// The value as given.
    pub value: String,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Invalid value of {}: '{}'", self.property, self.value)
    }
}

impl Config {
    /// The configuration given by the arguments `args` (without the name of the program) and
    /// the environment variables read by `env`; `user_home` is the home folder of the user.
    pub fn read(
        args: &[String],
        env: &dyn Fn(&str) -> Option<String>,
        user_home: PathBuf,
    ) -> Result<Config, ConfigError> {
        let source = Source { args, env };
        let text = |property: &Property| source.value(property);
        let int = |property: &Property| match source.value(property) {
            None => Ok(property.default.parse().expect("an integer default")),
            Some(value) => parse_int(&value).ok_or(ConfigError {
                property: property.name,
                value,
            }),
        };
        let boolean = |property: &Property| match source.value(property) {
            None => Ok(property.default == "true"),
            Some(value) => parse_bool(&value).ok_or(ConfigError {
                property: property.name,
                value,
            }),
        };
        let port = match source.value(&PORT) {
            None => 8080,
            Some(value) => {
                u16::try_from(parse_int(&value).unwrap_or(-1)).map_err(|_| ConfigError {
                    property: PORT.name,
                    value,
                })?
            }
        };
        let at_least_one = |property: &Property| match source.value(property) {
            None => Ok(property.default.parse().expect("an integer default")),
            Some(value) => parse_int(&value)
                .and_then(|number| u32::try_from(number).ok())
                .filter(|number| *number >= 1)
                .ok_or(ConfigError {
                    property: property.name,
                    value,
                }),
        };
        Ok(Config {
            configured: ConfiguredSettings {
                saves_dir: text(&SAVES_DIR).unwrap_or_default(),
                language: text(&LANGUAGE).unwrap_or_else(|| LANGUAGE.default.to_owned()),
                item_language: text(&ITEM_LANGUAGE)
                    .unwrap_or_else(|| ITEM_LANGUAGE.default.to_owned()),
                scan_interval_minutes: int(&SCAN_INTERVAL)?,
                mule_regex: text(&MULE_REGEX).unwrap_or_else(|| MULE_REGEX.default.to_owned()),
                live_scan_seconds: int(&LIVE_SECONDS)?,
                backup_enabled: boolean(&BACKUP_ENABLED)?,
                backup_dir: text(&BACKUP_DIR).unwrap_or_default(),
                backup_on_startup: boolean(&BACKUP_ON_STARTUP)?,
                backup_game_interval_minutes: int(&BACKUP_GAME_INTERVAL)?,
                backup_daily_time: text(&BACKUP_DAILY_TIME)
                    .unwrap_or_else(|| BACKUP_DAILY_TIME.default.to_owned()),
                backup_git: boolean(&BACKUP_GIT)?,
                backup_git_message: text(&BACKUP_GIT_MESSAGE).unwrap_or_default(),
            },
            settings_file: text(&SETTINGS_FILE).map_or_else(
                || user_home.join(".d2r-save-manager").join("settings.json"),
                PathBuf::from,
            ),
            git: text(&GIT).unwrap_or_default(),
            git_ssh_command: env("GIT_SSH_COMMAND").is_some(),
            address: text(&ADDRESS).unwrap_or_else(|| ADDRESS.default.to_owned()),
            port,
            web_dir: text(&WEB_DIR)
                .filter(|folder| !folder.trim().is_empty())
                .map(PathBuf::from),
            user_profile: env("USERPROFILE").map(PathBuf::from),
            user_home,
            log_max_size_mb: at_least_one(&LOG_MAX_SIZE)?,
            log_max_files: at_least_one(&LOG_MAX_FILES)?,
            tray: boolean(&TRAY)?,
        })
    }
}

/// A property: its name, its environment variable and its default.
struct Property {
    name: &'static str,
    env: &'static str,
    default: &'static str,
}

const SAVES_DIR: Property = Property {
    name: "d2r.saves-dir",
    env: "D2R_SAVES_DIR",
    default: "",
};
const LANGUAGE: Property = Property {
    name: "d2r.language",
    env: "D2R_LANGUAGE",
    default: DEFAULT_LANGUAGE.key(),
};
const ITEM_LANGUAGE: Property = Property {
    name: "d2r.item-language",
    env: "D2R_ITEM_LANGUAGE",
    default: DEFAULT_LANGUAGE.key(),
};
const SCAN_INTERVAL: Property = Property {
    name: "d2r.scan.interval-minutes",
    env: "D2R_SCAN_INTERVAL",
    default: "10",
};
const LIVE_SECONDS: Property = Property {
    name: "d2r.scan.live-seconds",
    env: "D2R_LIVE_SCAN_SECONDS",
    default: "2",
};
const MULE_REGEX: Property = Property {
    name: "d2r.mule-regex",
    env: "D2R_MULE_REGEX",
    default: "^(Mule|Toto)",
};
const BACKUP_ENABLED: Property = Property {
    name: "d2r.backup.enabled",
    env: "D2R_BACKUP_ENABLED",
    default: "false",
};
const BACKUP_DIR: Property = Property {
    name: "d2r.backup.dir",
    env: "D2R_BACKUP_DIR",
    default: "",
};
const BACKUP_ON_STARTUP: Property = Property {
    name: "d2r.backup.on-startup",
    env: "D2R_BACKUP_ON_STARTUP",
    default: "true",
};
const BACKUP_GAME_INTERVAL: Property = Property {
    name: "d2r.backup.game-interval-minutes",
    env: "D2R_BACKUP_GAME_INTERVAL",
    default: "30",
};
const BACKUP_DAILY_TIME: Property = Property {
    name: "d2r.backup.daily-time",
    env: "D2R_BACKUP_DAILY_TIME",
    default: "22:00",
};
const BACKUP_GIT: Property = Property {
    name: "d2r.backup.git",
    env: "D2R_BACKUP_GIT",
    default: "false",
};
const BACKUP_GIT_MESSAGE: Property = Property {
    name: "d2r.backup.git-message",
    env: "D2R_BACKUP_GIT_MESSAGE",
    default: "",
};
const GIT: Property = Property {
    name: "d2r.git",
    env: "D2R_GIT",
    default: "",
};
const SETTINGS_FILE: Property = Property {
    name: "d2r.settings-file",
    env: "D2R_SETTINGS_FILE",
    default: "",
};
// added after the former backend: the size of the log file, which its Windows service rolled
const LOG_MAX_SIZE: Property = Property {
    name: "d2r.log.max-size-mb",
    env: "D2R_LOG_MAX_SIZE_MB",
    default: "10",
};
// added after the former backend: the rolled log files kept, 5 like its Windows service
const LOG_MAX_FILES: Property = Property {
    name: "d2r.log.max-files",
    env: "D2R_LOG_MAX_FILES",
    default: "5",
};
// added after the former backend: the icon of the notification area, off for a session-less
// run (a service)
const TRAY: Property = Property {
    name: "d2r.tray",
    env: "D2R_TRAY",
    default: "true",
};
const PORT: Property = Property {
    name: "d2r.port",
    env: "D2R_PORT",
    default: "8080",
};
const ADDRESS: Property = Property {
    name: "d2r.address",
    env: "D2R_ADDRESS",
    default: "127.0.0.1",
};
const WEB_DIR: Property = Property {
    name: "d2r.web-dir",
    env: "D2R_WEB_DIR",
    default: "",
};

/// Where the properties are read from.
struct Source<'a> {
    args: &'a [String],
    env: &'a dyn Fn(&str) -> Option<String>,
}

impl Source<'_> {
    /// The value of `property`: its last `--name=` argument, else its last `-Dname=`
    /// argument, else its environment variable; none if it is given nowhere.
    fn value(&self, property: &Property) -> Option<String> {
        let argument = |prefix: &str| {
            let prefix = format!("{prefix}{}=", property.name);
            self.args
                .iter()
                .rev()
                .find_map(|arg| arg.strip_prefix(&prefix))
                .map(str::to_owned)
        };
        argument("--")
            .or_else(|| argument("-D"))
            .or_else(|| (self.env)(property.env))
    }
}

/// An `i32`: trimmed, decimal, optionally signed.
fn parse_int(value: &str) -> Option<i32> {
    value.trim().parse().ok()
}

/// A `boolean`: `true`, `on`, `yes`, `1` or `false`, `off`, `no`, `0`, trimmed, any case.
fn parse_bool(value: &str) -> Option<bool> {
    match value.trim().to_lowercase().as_str() {
        "true" | "on" | "yes" | "1" => Some(true),
        "false" | "off" | "no" | "0" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::path::PathBuf;

    use d2r_app::settings::ConfiguredSettings;
    use d2r_test_tag::tag;

    use super::{Config, ConfigError};

    const HOME: &str = r"C:\Users\someone";

    /// The configuration of `args` and of the environment `vars`.
    fn read(args: &[&str], vars: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        let vars: HashMap<String, String> = vars
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        Config::read(&args, &|name| vars.get(name).cloned(), PathBuf::from(HOME))
    }

    #[tag(unit)]
    #[test]
    fn without_arguments_nor_variables_the_defaults_apply() {
        assert_eq!(
            read(&[], &[]),
            Ok(Config {
                configured: ConfiguredSettings::default(),
                settings_file: PathBuf::from(HOME)
                    .join(".d2r-save-manager")
                    .join("settings.json"),
                git: String::new(),
                git_ssh_command: false,
                address: "127.0.0.1".to_owned(),
                port: 8080,
                web_dir: None,
                user_profile: None,
                user_home: PathBuf::from(HOME),
                log_max_size_mb: 10,
                log_max_files: 5,
                tray: true,
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn by_default_the_interface_and_the_items_are_in_english() {
        let configured = read(&[], &[]).unwrap().configured;
        assert_eq!(
            (
                configured.language.as_str(),
                configured.item_language.as_str()
            ),
            ("en", "en")
        );
    }

    #[tag(unit)]
    #[test]
    fn the_environment_variables_give_the_values() {
        let config = read(
            &[],
            &[
                ("D2R_SAVES_DIR", r"D:\saves"),
                ("D2R_LANGUAGE", "en"),
                ("D2R_ITEM_LANGUAGE", "fr"),
                ("D2R_SCAN_INTERVAL", "5"),
                ("D2R_LIVE_SCAN_SECONDS", "0"),
                ("D2R_MULE_REGEX", "^Mule"),
                ("D2R_BACKUP_ENABLED", "true"),
                ("D2R_BACKUP_DIR", r"E:\copies"),
                ("D2R_BACKUP_ON_STARTUP", "false"),
                ("D2R_BACKUP_GAME_INTERVAL", "15"),
                ("D2R_BACKUP_DAILY_TIME", "21:30"),
                ("D2R_BACKUP_GIT", "true"),
                ("D2R_BACKUP_GIT_MESSAGE", "{date}"),
                ("D2R_GIT", r"C:\git\git.exe"),
                ("GIT_SSH_COMMAND", "ssh -v"),
                ("D2R_SETTINGS_FILE", r"C:\data\settings.json"),
                ("D2R_PORT", "18191"),
                ("D2R_ADDRESS", "::1"),
                ("D2R_WEB_DIR", r"C:\app\web"),
                ("USERPROFILE", r"C:\Users\profile"),
                ("D2R_LOG_MAX_SIZE_MB", "25"),
                ("D2R_LOG_MAX_FILES", "8"),
                ("D2R_TRAY", "false"),
            ],
        )
        .unwrap();
        assert_eq!(
            config,
            Config {
                configured: ConfiguredSettings {
                    saves_dir: r"D:\saves".to_owned(),
                    language: "en".to_owned(),
                    item_language: "fr".to_owned(),
                    scan_interval_minutes: 5,
                    mule_regex: "^Mule".to_owned(),
                    live_scan_seconds: 0,
                    backup_enabled: true,
                    backup_dir: r"E:\copies".to_owned(),
                    backup_on_startup: false,
                    backup_game_interval_minutes: 15,
                    backup_daily_time: "21:30".to_owned(),
                    backup_git: true,
                    backup_git_message: "{date}".to_owned(),
                },
                settings_file: PathBuf::from(r"C:\data\settings.json"),
                git: r"C:\git\git.exe".to_owned(),
                git_ssh_command: true,
                address: "::1".to_owned(),
                port: 18191,
                web_dir: Some(PathBuf::from(r"C:\app\web")),
                user_profile: Some(PathBuf::from(r"C:\Users\profile")),
                user_home: PathBuf::from(HOME),
                log_max_size_mb: 25,
                log_max_files: 8,
                tray: false,
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_former_names_of_the_port_address_and_web_folder_are_ignored() {
        assert_eq!(
            read(
                &[
                    "--server.port=1",
                    "-Dserver.address=::1",
                    "--spring.web.resources.static-locations=file:C:/app/web/",
                ],
                &[
                    ("PORT", "2"),
                    ("SERVER_PORT", "3"),
                    ("SERVER_ADDRESS", "::1"),
                    ("SPRING_WEB_RESOURCES_STATIC_LOCATIONS", "C:/app/web"),
                ],
            ),
            read(&[], &[])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_web_folder_is_a_plain_folder_with_or_without_a_final_slash() {
        for folder in ["C:/app/web/", "C:/app/web", "file:C:/app/web/"] {
            let config = read(&[&format!("--d2r.web-dir={folder}")], &[]).unwrap();
            assert_eq!(config.web_dir, Some(PathBuf::from(folder)));
        }
    }

    #[tag(unit)]
    #[test]
    fn a_blank_web_folder_serves_no_front_end() {
        let config = read(&[], &[("D2R_WEB_DIR", " ")]).unwrap();
        assert_eq!(config.web_dir, None);
    }

    #[tag(unit)]
    #[test]
    fn a_double_dash_argument_wins_over_a_jvm_property_which_wins_over_a_variable() {
        let both = read(&["--d2r.port=1", "-Dd2r.port=2"], &[("D2R_PORT", "3")]).unwrap();
        assert_eq!(both.port, 1);
        let jvm = read(&["-Dd2r.port=2"], &[("D2R_PORT", "3")]).unwrap();
        assert_eq!(jvm.port, 2);
    }

    #[tag(unit)]
    #[test]
    fn the_size_of_the_log_file_is_read_like_the_other_properties() {
        let config = read(
            &["--d2r.log.max-size-mb=1", "-Dd2r.log.max-size-mb=2"],
            &[("D2R_LOG_MAX_SIZE_MB", "3")],
        )
        .unwrap();
        assert_eq!(config.log_max_size_mb, 1);
        let config = read(&["-Dd2r.log.max-size-mb=2"], &[]).unwrap();
        assert_eq!(config.log_max_size_mb, 2);
    }

    #[tag(unit)]
    #[test]
    fn the_number_of_rolled_log_files_kept_is_read_like_the_other_properties() {
        let config = read(
            &["--d2r.log.max-files=1", "-Dd2r.log.max-files=2"],
            &[("D2R_LOG_MAX_FILES", "3")],
        )
        .unwrap();
        assert_eq!(config.log_max_files, 1);
        let config = read(&["-Dd2r.log.max-files=2"], &[]).unwrap();
        assert_eq!(config.log_max_files, 2);
    }

    #[tag(unit)]
    #[test]
    fn the_last_occurrence_of_an_argument_wins() {
        let config = read(&["--d2r.port=1", "--d2r.port=2"], &[]).unwrap();
        assert_eq!(config.port, 2);
    }

    #[tag(unit)]
    #[test]
    fn the_settings_file_of_the_windows_setup_is_read_from_its_jvm_property() {
        let config = read(
            &[r"-Dd2r.settings-file=C:\ProgramData\D2R\settings.json"],
            &[],
        )
        .unwrap();
        assert_eq!(
            config.settings_file,
            PathBuf::from(r"C:\ProgramData\D2R\settings.json")
        );
    }

    #[tag(unit)]
    #[test]
    fn other_arguments_are_ignored() {
        assert_eq!(
            read(&["-jar", "--unknown=1", "--d2r.port", "-Xmx1g"], &[]),
            read(&[], &[])
        );
    }

    #[tag(unit)]
    #[test]
    fn integers_are_trimmed_and_may_be_signed() {
        let config = read(&[], &[("D2R_SCAN_INTERVAL", " -3 "), ("D2R_PORT", "+80")]).unwrap();
        assert_eq!(config.configured.scan_interval_minutes, -3);
        assert_eq!(config.port, 80);
    }

    #[tag(unit)]
    #[test]
    fn booleans_are_read_as_true_on_yes_one_or_false_off_no_zero() {
        for (text, expected) in [
            ("true", true),
            (" On ", true),
            ("YES", true),
            ("1", true),
            ("false", false),
            ("off", false),
            ("No", false),
            ("0", false),
        ] {
            let config = read(&[], &[("D2R_BACKUP_ENABLED", text)]).unwrap();
            assert_eq!(config.configured.backup_enabled, expected, "{text}");
        }
    }

    #[tag(unit)]
    #[test]
    fn an_invalid_value_refuses_to_start() {
        for (name, property, value) in [
            ("D2R_SCAN_INTERVAL", "d2r.scan.interval-minutes", "ten"),
            ("D2R_LIVE_SCAN_SECONDS", "d2r.scan.live-seconds", ""),
            (
                "D2R_BACKUP_GAME_INTERVAL",
                "d2r.backup.game-interval-minutes",
                "9999999999",
            ),
            ("D2R_BACKUP_ENABLED", "d2r.backup.enabled", "maybe"),
            ("D2R_BACKUP_ON_STARTUP", "d2r.backup.on-startup", ""),
            ("D2R_BACKUP_GIT", "d2r.backup.git", "2"),
            ("D2R_TRAY", "d2r.tray", "none"),
            ("D2R_PORT", "d2r.port", "abc"),
            ("D2R_PORT", "d2r.port", "65536"),
            ("D2R_PORT", "d2r.port", "-1"),
            ("D2R_LOG_MAX_SIZE_MB", "d2r.log.max-size-mb", "0"),
            ("D2R_LOG_MAX_SIZE_MB", "d2r.log.max-size-mb", "ten"),
            ("D2R_LOG_MAX_FILES", "d2r.log.max-files", "0"),
            ("D2R_LOG_MAX_FILES", "d2r.log.max-files", "-2"),
            ("D2R_LOG_MAX_FILES", "d2r.log.max-files", "five"),
        ] {
            assert_eq!(
                read(&[], &[(name, value)]),
                Err(ConfigError {
                    property,
                    value: value.to_owned()
                }),
                "{name}={value}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_error_names_the_property_and_its_value() {
        let error = ConfigError {
            property: "d2r.port",
            value: "abc".to_owned(),
        };
        assert_eq!(error.to_string(), "Invalid value of d2r.port: 'abc'");
    }
}
