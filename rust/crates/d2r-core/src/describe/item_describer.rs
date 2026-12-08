//! Describer of the items: port of the Java `ItemDescriber`. It borrows the game tables, so
//! that a test can swap one of them for a small table.

use crate::affixes::Affixes;
use crate::codec_tables::CodecTables;
use crate::language::Language;
use crate::runewords::Runewords;
use crate::skills_and_classes::SkillsAndClasses;
use crate::string_table::StringTable;
use crate::uniques_and_sets::UniquesAndSets;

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
}

impl ItemDescriber<'static> {
    /// Describer with the tables of the game.
    pub fn game() -> ItemDescriber<'static> {
        ItemDescriber {
            codec: CodecTables::game(),
            strings: StringTable::game(),
            affixes: Affixes::game(),
            runewords: Runewords::game(),
            uniques_and_sets: UniquesAndSets::game(),
            skills_and_classes: SkillsAndClasses::game(),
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
