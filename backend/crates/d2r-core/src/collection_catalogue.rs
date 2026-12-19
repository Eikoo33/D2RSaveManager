//! Catalogue of the collection ("Holy Grail"): everything there is to find, built from the
//! game tables. Four categories: the uniques (`uniqueitems.txt`), the set items
//! (`setitems.txt`), the runes (base items of type `rune`) and the runewords (`runes.txt`).
//! One catalogue serves both kinds of game: the tables do not tell what only exists in Reign
//! of the Warlock.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::codec_tables::{Category, CodecTables, ItemBase};
use crate::describe::described_item::DescribedItem;
use crate::describe::text_format::plain;
use crate::language::Language;
use crate::runewords::Runewords;
use crate::search::normalize;
use crate::string_table::StringTable;
use crate::uniques_and_sets::UniquesAndSets;

/// Catalogue of the game tables, built on first use.
static GAME_CATALOGUE: LazyLock<Catalogue> = LazyLock::new(|| {
    Catalogue::build(&CatalogueTables {
        uniques_and_sets: UniquesAndSets::game(),
        codec: CodecTables::game(),
        runewords: Runewords::game(),
        strings: StringTable::game(),
    })
});

/// The game tables a catalogue is built from.
pub struct CatalogueTables<'a> {
    /// Uniques, set items and sets.
    pub uniques_and_sets: &'a UniquesAndSets,
    /// Base items.
    pub codec: &'a CodecTables,
    /// Runewords.
    pub runewords: &'a Runewords,
    /// Texts of the names.
    pub strings: &'a StringTable,
}

/// Family of a unique, its sub-group in the catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UniqueFamily {
    /// Weapons: bases of category `weap`.
    Weapons,
    /// Armour: helms, body armour, shields, gloves, boots and belts.
    Armour,
    /// Jewellery and charms: rings, amulets, jewels and charms.
    JewelleryAndCharms,
}

/// A text in every language.
#[derive(Clone, Debug, PartialEq)]
pub struct Localized(HashMap<Language, String>);

impl Localized {
    /// The text of `key` in every language, without gender tags nor colour codes; the key
    /// itself when the strings do not know it.
    fn of(strings: &StringTable, key: &str) -> Localized {
        Localized(
            Language::ALL
                .into_iter()
                .map(|language| (language, plain(strings.get(key, language))))
                .collect(),
        )
    }

    /// The text in `language`.
    pub fn text(&self, language: Language) -> &str {
        &self.0[&language]
    }
}

/// Category of a catalogue entry, with its identifiers and its sub-group.
#[derive(Clone, Debug, PartialEq)]
pub enum EntryKind {
    /// A unique item, in the sub-group of its family, then of the item type of its base.
    Unique {
        /// Identifier (`*ID` of `uniqueitems.txt`).
        id: i32,
        /// Family of its base.
        family: UniqueFamily,
        /// Item type of its base (`type` of `weapons.txt`, `armor.txt` or `misc.txt`).
        item_type: String,
    },
    /// A set item, in the sub-group of its set.
    SetItem {
        /// Identifier (`*ID` of `setitems.txt`).
        id: i32,
        /// Its set (`set`, the index in `sets.txt`).
        set_key: String,
        /// Name of its set.
        set_name: Localized,
    },
    /// A rune.
    Rune,
    /// A runeword.
    Runeword {
        /// Identifier of its name in the strings, what a save holds for the runeword.
        name_id: i64,
    },
}

/// Something to find.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogueEntry {
    /// Stable key: `unique:<id>`, `set:<id>`, `rune:<code>` or `runeword:<name>`, the name
    /// in English, normalized.
    pub key: String,
    /// Key of the name in the strings.
    pub name_key: String,
    /// Name.
    pub name: Localized,
    /// Code of the base item, for its picture; none for a runeword, which has no single base.
    pub code: Option<String>,
    /// Category, identifiers and sub-group.
    pub kind: EntryKind,
}

/// The catalogue: uniques, set items, runes then runewords.
pub struct Catalogue {
    entries: Vec<CatalogueEntry>,
    /// Index in `entries` by key.
    by_key: HashMap<String, usize>,
    /// Index in `entries` of each runeword, by language and normalized name.
    runewords_by_name: HashMap<(Language, String), usize>,
}

impl Catalogue {
    /// Catalogue of the game tables, built on first use.
    pub fn game() -> &'static Catalogue {
        &GAME_CATALOGUE
    }

    /// Builds the catalogue of `tables`.
    pub fn build(tables: &CatalogueTables<'_>) -> Catalogue {
        let CatalogueTables {
            uniques_and_sets,
            codec,
            runewords,
            strings,
        } = *tables;
        let entry = |key: String, name_key: &str, code: Option<&str>, kind| CatalogueEntry {
            key,
            name_key: name_key.to_owned(),
            name: Localized::of(strings, name_key),
            code: code.map(str::to_owned),
            kind,
        };
        let uniques = uniques_and_sets.uniques().into_iter().filter_map(|unique| {
            let base = collected_base(codec, &unique.code, unique.chronicle_disabled)?;
            let kind = EntryKind::Unique {
                id: unique.id,
                family: UniqueFamily::of(base.category),
                item_type: base.type_code.clone(),
            };
            let key = format!("unique:{}", unique.id);
            Some(entry(key, &unique.name_key, Some(&unique.code), kind))
        });
        let set_items = uniques_and_sets.set_items().into_iter().filter_map(|item| {
            collected_base(codec, &item.code, item.chronicle_disabled)?;
            let kind = EntryKind::SetItem {
                id: item.id,
                set_key: item.set_key.clone(),
                set_name: Localized::of(strings, uniques_and_sets.set_name_key(&item.set_key)),
            };
            let key = format!("set:{}", item.id);
            Some(entry(key, &item.name_key, Some(&item.code), kind))
        });
        let runes = codec.items_of(Category::Rune).into_iter().map(|rune| {
            let key = format!("rune:{}", rune.code);
            entry(key, &rune.name_key, Some(&rune.code), EntryKind::Rune)
        });
        let runeword_entries = runewords
            .all()
            .iter()
            .filter(|runeword| runeword.complete)
            .map(|runeword| {
                let english = plain(strings.get(&runeword.name_key, Language::En));
                let key = format!("runeword:{}", normalize(&english));
                let kind = EntryKind::Runeword {
                    name_id: runeword.name_id,
                };
                entry(key, &runeword.name_key, None, kind)
            });
        let entries: Vec<CatalogueEntry> = uniques
            .chain(set_items)
            .chain(runes)
            .chain(runeword_entries)
            .collect();
        let by_key = entries
            .iter()
            .enumerate()
            .map(|(index, entry)| (entry.key.clone(), index))
            .collect();
        let runewords_by_name = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| matches!(entry.kind, EntryKind::Runeword { .. }))
            .flat_map(|(index, entry)| {
                Language::ALL
                    .map(|language| ((language, normalize(entry.name.text(language))), index))
            })
            .collect();
        Catalogue {
            entries,
            by_key,
            runewords_by_name,
        }
    }

    /// Every entry: the uniques and the set items by identifier, the runes by code, the
    /// runewords in the order of `runes.txt`.
    pub fn entries(&self) -> &[CatalogueEntry] {
        &self.entries
    }

    /// The entry of key `key`, none if the catalogue has none.
    pub fn entry(&self, key: &str) -> Option<&CatalogueEntry> {
        self.by_key.get(key).map(|&index| &self.entries[index])
    }

    /// Key of the entry of `item`, described in `language`; none for an item the catalogue
    /// does not hold. A runeword is found by its name in `language`, the description holding
    /// no identifier of it.
    pub fn key_of(&self, item: &DescribedItem, language: Language) -> Option<&str> {
        let entry = if let Some(id) = item.unique_id {
            self.entry(&format!("unique:{id}"))
        } else if let Some(id) = item.set_item_id {
            self.entry(&format!("set:{id}"))
        } else if item.runeword {
            self.runewords_by_name
                .get(&(language, normalize(&item.name)))
                .map(|&index| &self.entries[index])
        } else {
            self.entry(&format!("rune:{}", item.code))
        };
        entry.map(|entry| entry.key.as_str())
    }
}

impl UniqueFamily {
    /// Family of a base of category `category`: armour and jewellery by their category, the
    /// rest weapons (the game has no unique on another base).
    fn of(category: Category) -> UniqueFamily {
        match category {
            Category::Helm
            | Category::BodyArmor
            | Category::Shield
            | Category::Gloves
            | Category::Boots
            | Category::Belt => UniqueFamily::Armour,
            Category::Ring | Category::Amulet | Category::Jewel | Category::Charm => {
                UniqueFamily::JewelleryAndCharms
            }
            _ => UniqueFamily::Weapons,
        }
    }
}

/// The base of a unique or set item of base `code` the collection counts, none for a row
/// without a known base or one the Chronicle leaves out (`chronicle_disabled`), unless its
/// base is a charm.
fn collected_base<'a>(
    codec: &'a CodecTables,
    code: &str,
    chronicle_disabled: bool,
) -> Option<&'a ItemBase> {
    codec
        .item(code)
        .filter(|base| !chronicle_disabled || base.charm)
}

#[cfg(test)]
mod tests;
