//! Kinds of game: Expansion and Reign of the Warlock. Each kind has its own tables.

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

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::GameKind::{self, Expansion, Warlock};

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
}
