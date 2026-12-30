//! Describer of the items. It borrows the game tables, so
//! that a test can swap one of them for a small table.

use d2r_game_data::affixes::Affixes;
use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::gems::Gems;
use d2r_game_data::language::Language;
use d2r_game_data::properties::Properties;
use d2r_game_data::runewords::Runewords;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_game_data::string_table::StringTable;
use d2r_game_data::uniques_and_sets::UniquesAndSets;

/// Tables used to describe an item.
#[derive(Clone, Copy)]
pub struct ItemDescriber<'a> {
    /// Item bases and stats.
    pub codec: &'a CodecTables,
    /// Localized strings.
    pub strings: &'a StringTable,
    /// Magic, rare and low quality affixes.
    pub affixes: &'a Affixes,
    /// Runewords.
    pub runewords: &'a Runewords,
    /// Uniques and set items.
    pub uniques_and_sets: &'a UniquesAndSets,
    /// Skills and character classes.
    pub skills_and_classes: &'a SkillsAndClasses,
    /// The stats each property code gives.
    pub properties: &'a Properties,
    /// The properties of the runes and gems in a socket.
    pub gems: &'a Gems,
}

impl ItemDescriber<'static> {
    /// Describer with the tables of the kind of game `kind`.
    pub fn game(kind: GameKind) -> ItemDescriber<'static> {
        ItemDescriber {
            codec: CodecTables::game(kind),
            strings: StringTable::game(),
            affixes: Affixes::game(kind),
            runewords: Runewords::game(kind),
            uniques_and_sets: UniquesAndSets::game(kind),
            skills_and_classes: SkillsAndClasses::game(kind),
            properties: Properties::game(kind),
            gems: Gems::game(kind),
        }
    }
}

impl<'a> ItemDescriber<'a> {
    /// Text of `key` in `language`, the key itself if unknown.
    pub(super) fn text<'b>(&self, key: &'b str, language: Language) -> &'b str
    where
        'a: 'b,
    {
        self.strings.get(key, language)
    }
}
