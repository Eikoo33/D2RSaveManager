//! Modes of the game: the kind of game (Expansion, Reign of the Warlock) and softcore or
//! hardcore. The game keeps the characters of each mode apart, and each mode has its own shared
//! stash. Classic, the game without its expansion, is not supported: its characters are
//! recognised ([`is_classic`]) to be ignored.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Kind of game of a save, written in JSON as its key (`expansion`, `rotw`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameKind {
    /// Expansion: Lord of Destruction (game version 2).
    Expansion,
    /// Reign of the Warlock (game version 3).
    #[serde(rename = "rotw")]
    Warlock,
}

impl GameKind {
    /// Every kind of game, in the order the game added them.
    pub const ALL: [GameKind; 2] = [GameKind::Expansion, GameKind::Warlock];

    /// Key of the kind in `settings.json` and in the API: `expansion` or `rotw`.
    pub const fn key(self) -> &'static str {
        match self {
            GameKind::Expansion => "expansion",
            GameKind::Warlock => "rotw",
        }
    }

    /// The kind whose key is exactly `key`, none for any other text.
    pub fn from_key(key: &str) -> Option<GameKind> {
        GameKind::ALL.into_iter().find(|kind| kind.key() == key)
    }

    /// The keys of every kind, in the order of [`GameKind::ALL`], separated by commas: the
    /// values the setting accepts.
    pub fn accepted_keys() -> String {
        GameKind::ALL.map(GameKind::key).join(", ")
    }

    /// The kind of a character of game version `version` (2 Lord of Destruction, 3 Reign of
    /// the Warlock); none for any other version (a Classic character, of version 1, or a save
    /// that could not be read).
    pub fn of_game_version(version: u8) -> Option<GameKind> {
        match version {
            2 => Some(GameKind::Expansion),
            3 => Some(GameKind::Warlock),
            _ => None,
        }
    }

    /// The kind of game whose tables describe a character of game version `version`: its kind
    /// ([`GameKind::of_game_version`]); for a version of no known kind, Reign of the Warlock,
    /// the latest kind (the application ignores the Classic characters).
    pub fn describing(version: u8) -> GameKind {
        GameKind::of_game_version(version).unwrap_or(GameKind::Warlock)
    }
}

/// Whether a character of game version `game_version` is a Classic one (game version 1): the
/// game without its expansion, which the application does not support (its saves are ignored).
pub const fn is_classic(game_version: u8) -> bool {
    game_version == 1
}

/// Mode of a save: its kind of game, softcore or hardcore. Written in JSON as
/// `{"gameKind": …, "hardcore": …}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameMode {
    /// Kind of game.
    pub game_kind: GameKind,
    /// Hardcore (otherwise softcore).
    pub hardcore: bool,
}

impl Default for GameMode {
    /// Reign of the Warlock, softcore.
    fn default() -> Self {
        GameMode {
            game_kind: GameKind::Warlock,
            hardcore: false,
        }
    }
}

impl GameMode {
    /// Every mode, in the order of the lists of modes: Reign of the Warlock, Expansion;
    /// softcore before hardcore.
    pub const ALL: [GameMode; 4] = [
        GameMode::new(GameKind::Warlock, false),
        GameMode::new(GameKind::Warlock, true),
        GameMode::new(GameKind::Expansion, false),
        GameMode::new(GameKind::Expansion, true),
    ];

    /// The mode of kind `game_kind`, hardcore or not.
    pub const fn new(game_kind: GameKind, hardcore: bool) -> Self {
        GameMode {
            game_kind,
            hardcore,
        }
    }

    /// The mode of a character of game version `game_version`, hardcore or not; none when the
    /// version is no kind of game (a save that could not be read).
    pub fn of_character(game_version: u8, hardcore: bool) -> Option<GameMode> {
        GameKind::of_game_version(game_version).map(|kind| GameMode::new(kind, hardcore))
    }

    /// The modes among `modes` (in any order, repeated or not), each once, in the order of
    /// [`GameMode::ALL`].
    pub fn in_order(modes: impl IntoIterator<Item = GameMode>) -> Vec<GameMode> {
        let modes: Vec<GameMode> = modes.into_iter().collect();
        GameMode::ALL
            .into_iter()
            .filter(|mode| modes.contains(mode))
            .collect()
    }

    /// Suffix of the dated folders of the backups of this mode (`YYYYMMDD-<suffix>`), the same
    /// in every language.
    pub const fn backup_suffix(self) -> &'static str {
        match (self.game_kind, self.hardcore) {
            (GameKind::Warlock, false) => "ROTW",
            (GameKind::Warlock, true) => "ROTW-HC",
            (GameKind::Expansion, false) => "EXPANSION",
            (GameKind::Expansion, true) => "EXPANSION-HC",
        }
    }

    /// The mode of the shared stash of file name `file_name`: Reign of the Warlock when the
    /// name starts with `modern`, the Expansion otherwise;
    /// hardcore when it holds `hardcore`. Case is ignored, independently of the locale.
    pub fn of_shared_stash(file_name: &str) -> GameMode {
        let lower = file_name.to_lowercase();
        let game_kind = if lower.starts_with("modern") {
            GameKind::Warlock
        } else {
            GameKind::Expansion
        };
        GameMode::new(game_kind, lower.contains("hardcore"))
    }
}

impl fmt::Display for GameMode {
    /// The mode in English, for the logs: `Expansion, hardcore`, `Reign of the Warlock,
    /// softcore`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self.game_kind {
            GameKind::Expansion => "Expansion",
            GameKind::Warlock => "Reign of the Warlock",
        };
        let hardcore = if self.hardcore {
            "hardcore"
        } else {
            "softcore"
        };
        write!(f, "{kind}, {hardcore}")
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::GameKind::{self, Expansion, Warlock};
    use super::GameMode;

    #[tag(unit)]
    #[test]
    fn the_key_of_a_kind_is_its_short_lower_case_name_and_reads_back() {
        assert_eq!(GameKind::ALL.map(GameKind::key), ["expansion", "rotw"]);
        for kind in GameKind::ALL {
            assert_eq!(GameKind::from_key(kind.key()), Some(kind));
            let json = serde_json::to_string(&kind).expect("written");
            assert_eq!(json, format!("\"{}\"", kind.key()));
        }
        for value in ["", "classic", " rotw", "warlock", "lod", "hardcore"] {
            assert_eq!(GameKind::from_key(value), None, "{value:?}");
        }
        assert_eq!(GameKind::accepted_keys(), "expansion, rotw");
    }

    #[tag(unit)]
    #[test]
    fn the_kind_of_a_character_is_its_game_version_and_classic_is_none() {
        let kinds: Vec<_> = (0..=4).map(GameKind::of_game_version).collect();
        assert_eq!(kinds, [None, None, Some(Expansion), Some(Warlock), None]);
    }

    #[tag(unit)]
    #[test]
    fn a_character_is_described_with_the_tables_of_its_kind_else_of_reign_of_the_warlock() {
        assert_eq!(GameKind::describing(2), GameKind::Expansion);
        assert_eq!(GameKind::describing(3), GameKind::Warlock);
        assert_eq!(GameKind::describing(0), GameKind::Warlock);
        assert_eq!(GameKind::describing(4), GameKind::Warlock);
    }

    #[tag(unit)]
    #[test]
    fn a_classic_character_is_one_of_game_version_one_only() {
        let classic: Vec<_> = (0..=4).map(super::is_classic).collect();
        assert_eq!(classic, [false, true, false, false, false]);
    }

    #[tag(unit)]
    #[test]
    fn the_mode_of_a_character_is_its_kind_and_its_hardcore_flag() {
        assert_eq!(
            GameMode::of_character(2, true),
            Some(GameMode::new(Expansion, true))
        );
        assert_eq!(
            GameMode::of_character(3, false),
            Some(GameMode::new(Warlock, false))
        );
        assert_eq!(GameMode::of_character(0, true), None);
    }

    #[tag(unit)]
    #[test]
    fn the_mode_of_a_shared_stash_is_read_from_its_file_name() {
        let modes = [
            "ModernSharedStashSoftCoreV2.d2i",
            "ModernSharedStashHardCoreV2.d2i",
            "SharedStashSoftCoreV2.d2i",
            "SharedStashHardCoreV2.d2i",
            "MODERNSHAREDSTASHHARDCOREV2.D2I",
            // modern only at the start, hardcore anywhere
            "SharedStashModernHardcore.d2i",
        ]
        .map(GameMode::of_shared_stash);
        assert_eq!(
            modes,
            [
                GameMode::new(Warlock, false),
                GameMode::new(Warlock, true),
                GameMode::new(Expansion, false),
                GameMode::new(Expansion, true),
                GameMode::new(Warlock, true),
                GameMode::new(Expansion, true),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_mode_is_written_in_json_with_the_keys_of_the_api() {
        assert_eq!(
            serde_json::to_string(&GameMode::new(Expansion, true)).expect("written"),
            r#"{"gameKind":"expansion","hardcore":true}"#
        );
        assert_eq!(GameMode::default(), GameMode::new(Warlock, false));
    }

    #[tag(unit)]
    #[test]
    fn the_modes_are_listed_warlock_first_and_softcore_before_hardcore() {
        let keys = GameMode::ALL.map(|mode| (mode.game_kind.key(), mode.hardcore));
        assert_eq!(
            keys,
            [
                ("rotw", false),
                ("rotw", true),
                ("expansion", false),
                ("expansion", true),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_suffix_of_the_dated_backups_of_a_mode_is_fixed_and_upper_case() {
        let suffixes = GameMode::ALL.map(GameMode::backup_suffix);
        assert_eq!(suffixes, ["ROTW", "ROTW-HC", "EXPANSION", "EXPANSION-HC"]);
    }

    #[tag(unit)]
    #[test]
    fn a_mode_is_written_in_english_for_the_logs() {
        let texts = GameMode::ALL.map(|mode| mode.to_string());
        assert_eq!(
            texts,
            [
                "Reign of the Warlock, softcore",
                "Reign of the Warlock, hardcore",
                "Expansion, softcore",
                "Expansion, hardcore",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_modes_found_are_listed_once_in_the_order_of_all_the_modes() {
        let found = GameMode::in_order([
            GameMode::new(Expansion, true),
            GameMode::new(Warlock, false),
            GameMode::new(Expansion, true),
            GameMode::new(Expansion, false),
        ]);
        assert_eq!(
            found,
            [
                GameMode::new(Warlock, false),
                GameMode::new(Expansion, false),
                GameMode::new(Expansion, true),
            ]
        );
    }
}
