//! Rules on the names of the save files and folders, without input-output: base name and extension, extensions of a character's files, names
//! that cannot be an archive folder, validation of a name under the Windows rules, and of an archive folder name (the Windows rules, plus
//! the name of the set-aside folder reserved).

use thiserror::Error;

use crate::text::utf16_len;

/// Error of a name that breaks the Windows rules of a single-level file or folder name. Each
/// variant carries what the adapters need to write the message in their own language. Its
/// `Display` is an English text for the logs.
#[derive(Debug, PartialEq, Error)]
pub enum WindowsNameError {
    /// Name empty once trimmed.
    #[error("empty name")]
    Empty,
    /// Name too long, with a forbidden character, or starting or ending with a dot.
    #[error("invalid name '{name}'")]
    Invalid {
        /// Name as it was given, not trimmed.
        name: String,
    },
    /// Name reserved by Windows (`CON`, `NUL`, `COM1`…).
    #[error("name '{name}' reserved by Windows")]
    Reserved {
        /// Name as it was given, not trimmed.
        name: String,
    },
}

/// Error of an archive folder name. Each variant carries what the adapters need to write
/// the message in their own language. Its `Display` is an English text for the logs.
#[derive(Debug, PartialEq, Error)]
pub enum FolderNameError {
    /// No name at all.
    #[error("no folder name")]
    Missing,
    /// Name empty once trimmed.
    #[error("empty folder name")]
    Empty,
    /// Name too long, with a forbidden character, or starting or ending with a dot.
    #[error("invalid folder name '{name}'")]
    Invalid {
        /// Name as it was given, not trimmed.
        name: String,
    },
    /// Name reserved by Windows (`CON`, `NUL`, `COM1`…).
    #[error("folder name '{name}' reserved by Windows")]
    Reserved {
        /// Name as it was given, not trimmed.
        name: String,
    },
    /// Name of the folder of the set-aside versions ([`SET_ASIDE_FOLDER`], case ignored).
    #[error("folder name '{name}' reserved for the restore safety copies")]
    ReservedForBackup {
        /// Name as it was given, not trimmed.
        name: String,
    },
}

impl From<WindowsNameError> for FolderNameError {
    fn from(error: WindowsNameError) -> Self {
        match error {
            WindowsNameError::Empty => FolderNameError::Empty,
            WindowsNameError::Invalid { name } => FolderNameError::Invalid { name },
            WindowsNameError::Reserved { name } => FolderNameError::Reserved { name },
        }
    }
}

/// Folder of the saves folder holding the versions set aside by the restores from a backup;
/// its name (case ignored) is reserved, and it is an archive folder only when it holds a
/// character save at its top (an archive folder of the user named so before).
pub const SET_ASIDE_FOLDER: &str = "backup";

/// Longest folder name, in UTF-16 units.
const MAX_FOLDER_NAME_LENGTH: usize = 80;

/// Name without its extension (everything before the last dot).
pub fn base_name(file_name: &str) -> &str {
    file_name
        .rsplit_once('.')
        .map_or(file_name, |(base, _)| base)
}

/// Extension (everything after the last dot), empty without a dot.
pub fn extension(file_name: &str) -> &str {
    file_name
        .rsplit_once('.')
        .map_or("", |(_, extension)| extension)
}

/// Whether an extension belongs to a character's own files: `d2s`, `key`, `keyo`, `ctl`,
/// `ctlo`, `map` or `ma` followed by digits, regardless of case. Case and digits are ASCII
/// only.
pub fn is_character_extension(extension: &str) -> bool {
    let lower = extension.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "d2s" | "key" | "keyo" | "ctl" | "ctlo" | "map"
    ) || lower.strip_prefix("ma").is_some_and(is_ascii_number)
}

/// Whether an entry of this name may be an archive folder: not a hidden entry, nor a save
/// file (character, shared stash, filter). Whether it is a folder is left to the caller.
pub fn may_be_archive_folder(name: &str) -> bool {
    // lowered in Unicode: the Kelvin sign becomes an ASCII `k`
    let extension = extension(name).to_lowercase();
    !(name.starts_with('.')
        || is_character_extension(&extension)
        || extension == "d2i"
        || extension == "fltr")
}

/// Validates an archive folder name (a single level, Windows compatible, not the name of the
/// set-aside folder) and returns it trimmed of its Unicode whitespace. This is the rule of a
/// new name: an existing archive folder of the user may bear the set-aside name when it holds
/// a character save at its top (`RG-ARC-05`), which only the saves folder can tell.
pub fn validate_folder_name(name: Option<&str>) -> Result<String, FolderNameError> {
    let name = name.ok_or(FolderNameError::Missing)?;
    let trimmed = validate_windows_name(name)?;
    if is_set_aside_folder(&trimmed) {
        return Err(FolderNameError::ReservedForBackup {
            name: name.to_string(),
        });
    }
    Ok(trimmed)
}

/// Validates a single-level name under the Windows rules (length, characters, leading or
/// trailing dot, device names) and returns it trimmed of its Unicode whitespace.
pub fn validate_windows_name(name: &str) -> Result<String, WindowsNameError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(WindowsNameError::Empty);
    }
    // the length counts UTF-16 units, like Windows; a name starting with a dot covers `..`
    // as well
    if utf16_len(trimmed) > MAX_FOLDER_NAME_LENGTH
        || trimmed.chars().any(is_forbidden_in_folder_name)
        || trimmed.starts_with('.')
        || trimmed.ends_with('.')
    {
        return Err(WindowsNameError::Invalid {
            name: name.to_string(),
        });
    }
    if is_reserved_by_windows(&trimmed.to_uppercase()) {
        return Err(WindowsNameError::Reserved {
            name: name.to_string(),
        });
    }
    Ok(trimmed.to_string())
}

/// Whether a name is the one of the folder of the set-aside versions, ASCII case ignored.
pub fn is_set_aside_folder(name: &str) -> bool {
    name.eq_ignore_ascii_case(SET_ASIDE_FOLDER)
}

/// Characters that Windows forbids in a file name.
fn is_forbidden_in_folder_name(c: char) -> bool {
    matches!(
        c,
        '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\u{0}'..='\u{1F}'
    )
}

/// Device names reserved by Windows; the name is in upper case.
fn is_reserved_by_windows(upper: &str) -> bool {
    matches!(upper, "CON" | "PRN" | "AUX" | "NUL")
        || upper
            .strip_prefix("COM")
            .or_else(|| upper.strip_prefix("LPT"))
            .is_some_and(|digit| matches!(digit.as_bytes(), [b'0'..=b'9']))
}

/// One ASCII digit or more.
fn is_ascii_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::{
        FolderNameError, SET_ASIDE_FOLDER, WindowsNameError, base_name, extension,
        is_character_extension, is_set_aside_folder, may_be_archive_folder, validate_folder_name,
        validate_windows_name,
    };

    #[test]
    fn every_windows_name_error_has_an_english_text_for_the_logs() {
        let texts = [
            (WindowsNameError::Empty, "empty name"),
            (
                WindowsNameError::Invalid {
                    name: " a/b ".to_owned(),
                },
                "invalid name ' a/b '",
            ),
            (
                WindowsNameError::Reserved {
                    name: "NUL".to_owned(),
                },
                "name 'NUL' reserved by Windows",
            ),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text);
            assert!(std::error::Error::source(&error).is_none());
        }
    }

    #[test]
    fn the_windows_rules_accept_the_name_of_the_set_aside_folder() {
        for name in ["backup", "Backup", " BACKUP "] {
            assert_eq!(
                validate_windows_name(name),
                Ok(name.trim().to_string()),
                "{name:?}"
            );
        }
    }

    #[test]
    fn the_windows_rules_refuse_an_empty_an_invalid_or_a_reserved_name() {
        assert_eq!(validate_windows_name(" "), Err(WindowsNameError::Empty));
        assert_eq!(
            validate_windows_name("a/b"),
            Err(WindowsNameError::Invalid {
                name: "a/b".to_owned()
            })
        );
        assert_eq!(
            validate_windows_name(" nul "),
            Err(WindowsNameError::Reserved {
                name: " nul ".to_owned()
            })
        );
    }

    #[test]
    fn every_folder_name_error_has_an_english_text_for_the_logs() {
        let texts = [
            (FolderNameError::Missing, "no folder name"),
            (FolderNameError::Empty, "empty folder name"),
            (
                FolderNameError::Invalid {
                    name: " a/b ".to_owned(),
                },
                "invalid folder name ' a/b '",
            ),
            (
                FolderNameError::Reserved {
                    name: "NUL".to_owned(),
                },
                "folder name 'NUL' reserved by Windows",
            ),
            (
                FolderNameError::ReservedForBackup {
                    name: "Backup".to_owned(),
                },
                "folder name 'Backup' reserved for the restore safety copies",
            ),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text);
            assert!(std::error::Error::source(&error).is_none());
        }
    }

    fn invalid(name: &str) -> Result<String, FolderNameError> {
        Err(FolderNameError::Invalid {
            name: name.to_string(),
        })
    }

    fn reserved(name: &str) -> Result<String, FolderNameError> {
        Err(FolderNameError::Reserved {
            name: name.to_string(),
        })
    }

    #[test]
    fn base_name_and_extension_split_at_the_last_dot() {
        assert_eq!(base_name("Azula.d2s"), "Azula");
        assert_eq!(extension("Azula.d2s"), "d2s");
        assert_eq!(base_name("Mules"), "Mules");
        assert_eq!(extension("Mules"), "");
        assert_eq!(base_name("a.b.c"), "a.b");
        assert_eq!(extension("a.b.c"), "c");
        assert_eq!(base_name("fin."), "fin");
        assert_eq!(extension("fin."), "");
    }

    #[test]
    fn a_name_starting_with_a_dot_has_only_an_extension() {
        assert_eq!(base_name(".git"), "");
        assert_eq!(extension(".git"), "git");
    }

    #[test]
    fn extensions_of_a_character_regardless_of_case() {
        for ext in [
            "d2s", "key", "keyo", "ctl", "ctlo", "map", "ma1", "ma12", "D2S", "KEY", "CtLo", "MA0",
        ] {
            assert!(is_character_extension(ext), "{ext}");
        }
    }

    #[test]
    fn other_extensions_are_not_a_character_s() {
        for ext in [
            "",
            "fltr",
            "d2i",
            "txt",
            "ma",
            "ma1x",
            "xma1",
            "d2s ",
            "d2",
            "keyoo",
            "mapx",
            "m",
            // digits outside ASCII
            "ma\u{0661}",
            "ma\u{00B9}",
            // case folding limited to ASCII: Kelvin sign
            "\u{212A}ey",
        ] {
            assert!(!is_character_extension(ext), "{ext}");
        }
    }

    #[test]
    fn a_plain_name_may_be_an_archive_folder() {
        for name in ["Mules", "Absent", "Notes.txt", "Mules 2", "a.b.c"] {
            assert!(may_be_archive_folder(name), "{name}");
        }
    }

    #[test]
    fn a_hidden_entry_or_a_save_file_is_not_an_archive_folder() {
        for name in [
            ".git",
            ".",
            "..",
            "Azula.d2s",
            "Azula.KEY",
            "Azula.ma12",
            "Coffre.d2i",
            "Coffre.D2I",
            "Filtre.fltr",
            "Filtre.FLTR",
        ] {
            assert!(!may_be_archive_folder(name), "{name}");
        }
    }

    #[test]
    fn the_set_aside_folder_is_named_backup_whatever_its_ascii_case() {
        for name in [SET_ASIDE_FOLDER, "backup", "Backup", "BACKUP", "bAcKuP"] {
            assert!(is_set_aside_folder(name), "{name}");
        }
        // only the exact name, ASCII case ignored: the Kelvin sign is not a `k`
        for name in [
            "backups",
            "my backup",
            "backup.old",
            " backup",
            "bac\u{212A}up",
        ] {
            assert!(!is_set_aside_folder(name), "{name}");
        }
    }

    #[test]
    fn the_extension_is_lowered_in_unicode_before_being_compared() {
        // the Unicode lower case turns the Kelvin sign into an ASCII `k`
        assert!(!may_be_archive_folder("Azula.\u{212A}EY"));
    }

    #[test]
    fn a_valid_folder_name_is_returned_trimmed() {
        assert_eq!(
            validate_folder_name(Some(" Mules 2 ")),
            Ok("Mules 2".to_string())
        );
        assert_eq!(
            validate_folder_name(Some("\tMules\n")),
            Ok("Mules".to_string())
        );
        // the Unicode whitespace is trimmed, the non-breaking spaces included
        assert_eq!(
            validate_folder_name(Some("\u{A0}Mules\u{3000}")),
            Ok("Mules".to_string())
        );
        assert_eq!(
            validate_folder_name(Some("a\u{7F}b")),
            Ok("a\u{7F}b".to_string())
        );
    }

    #[test]
    fn a_missing_folder_name_is_refused() {
        assert_eq!(validate_folder_name(None), Err(FolderNameError::Missing));
    }

    #[test]
    fn an_empty_folder_name_is_refused() {
        for name in ["", "   ", "\t\n"] {
            assert_eq!(
                validate_folder_name(Some(name)),
                Err(FolderNameError::Empty),
                "{name:?}"
            );
        }
    }

    #[test]
    fn a_folder_name_with_a_forbidden_character_is_invalid() {
        for name in [
            "a<b", "a>b", "a:b", "a\"b", "a/b", "a\\b", "a|b", "a?b", "a*b", "a\u{0}b", "a\tb",
            "a\u{1F}b", "../x",
        ] {
            assert_eq!(validate_folder_name(Some(name)), invalid(name), "{name:?}");
        }
    }

    #[test]
    fn a_control_character_at_an_end_is_kept_so_the_name_is_invalid() {
        for name in ["\u{1}Mules", "Mules\u{1F}"] {
            assert_eq!(validate_folder_name(Some(name)), invalid(name), "{name:?}");
        }
    }

    #[test]
    fn a_folder_name_starting_or_ending_with_a_dot_is_invalid() {
        for name in ["..", ".cache", "fin.", " fin. "] {
            assert_eq!(validate_folder_name(Some(name)), invalid(name), "{name:?}");
        }
    }

    #[test]
    fn a_folder_name_is_limited_to_80_utf16_units() {
        let ascii = "x".repeat(80);
        assert_eq!(validate_folder_name(Some(&ascii)), Ok(ascii.clone()));
        let too_long = "x".repeat(81);
        assert_eq!(validate_folder_name(Some(&too_long)), invalid(&too_long));
        // 80 characters, 160 bytes: accepted
        let accented = "é".repeat(80);
        assert_eq!(validate_folder_name(Some(&accented)), Ok(accented.clone()));
        // a character outside the BMP counts twice, like in a Windows file name
        let emoji = "\u{1F600}".repeat(40);
        assert_eq!(validate_folder_name(Some(&emoji)), Ok(emoji.clone()));
        let emoji_too_long = format!("{emoji}x");
        assert_eq!(
            validate_folder_name(Some(&emoji_too_long)),
            invalid(&emoji_too_long)
        );
        // the limit applies to the trimmed name
        let padded = format!(" {ascii} ");
        assert_eq!(validate_folder_name(Some(&padded)), Ok(ascii));
    }

    #[test]
    fn a_name_reserved_by_windows_is_refused() {
        for name in [
            "CON", "PRN", "AUX", "NUL", "nul", "Com1", "COM9", "lpt0", "lpt9", " aux ",
        ] {
            assert_eq!(validate_folder_name(Some(name)), reserved(name), "{name:?}");
        }
    }

    #[test]
    fn a_name_only_resembling_a_reserved_name_is_allowed() {
        for name in [
            "CONSOLE",
            "NULL",
            "COM",
            "COM10",
            "LPTX",
            "AUX1",
            "COM\u{00B9}",
            "COM\u{0661}",
        ] {
            assert_eq!(
                validate_folder_name(Some(name)),
                Ok(name.to_string()),
                "{name:?}"
            );
        }
    }

    #[test]
    fn the_name_of_the_set_aside_folder_is_reserved_whatever_its_case() {
        for name in ["backup", "Backup", "BACKUP", " backup ", "\tBaCkUp\n"] {
            assert_eq!(
                validate_folder_name(Some(name)),
                Err(FolderNameError::ReservedForBackup {
                    name: name.to_string()
                }),
                "{name:?}"
            );
        }
        for name in ["backups", "backup 2", "old backup"] {
            assert_eq!(
                validate_folder_name(Some(name)),
                Ok(name.to_string()),
                "{name:?}"
            );
        }
    }

    #[test]
    fn an_invalid_name_is_reported_before_a_reserved_one() {
        assert_eq!(validate_folder_name(Some("CON.")), invalid("CON."));
    }
}
