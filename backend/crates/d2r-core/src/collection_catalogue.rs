//! Catalogue of the collection ("Holy Grail"): everything there is to find, built from the
//! game tables. Four categories: the uniques (`uniqueitems.txt`), the set items
//! (`setitems.txt`), the runes (base items of type `rune`) and the runewords (`runes.txt`).
//! One catalogue per kind of game: the tables do not tell what only exists in one kind, so two
//! lists kept by hand ([`KindOnlyList`]) name what only exists in the Expansion and what only
//! exists in Reign of the Warlock, and the catalogue of each kind leaves out the list of the
//! other.

use std::collections::HashMap;
use std::sync::LazyLock;

use d2r_game_data::codec_tables::{Category, CodecTables, ItemBase};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_game_data::runewords::Runewords;
use d2r_game_data::string_table::StringTable;
use d2r_game_data::uniques_and_sets::UniquesAndSets;
use d2r_save::item::{Item, QualityData};

use crate::describe::described_item::DescribedItem;
use crate::describe::text_format::plain;
use crate::search::normalize;

mod kind_only_list;
mod search;

pub use kind_only_list::{KindOnlyList, ListError};
pub use search::{NameMatch, search_names};

/// The list, kept by hand, of what only exists in the Expansion.
const EXPANSION_ONLY_LIST: &str = include_str!("../donnees/collection/expansion-only.txt");

/// The list, kept by hand, of what only exists in Reign of the Warlock.
const WARLOCK_ONLY_LIST: &str = include_str!("../donnees/collection/reign-of-the-warlock-only.txt");

/// Catalogue of everything the game tables count, built on first use: the one of each kind of
/// game leaves out the list of the other kind. Both come from the tables of Reign of the
/// Warlock, the only ones with `disableChronicle`: so the Expansion leaves out what the
/// Chronicle leaves out.
static TABLES_CATALOGUE: LazyLock<Catalogue> = LazyLock::new(|| {
    Catalogue::build(&CatalogueTables {
        uniques_and_sets: UniquesAndSets::game(GameKind::Warlock),
        codec: CodecTables::game(GameKind::Warlock),
        runewords: Runewords::game(GameKind::Warlock),
        strings: StringTable::game(),
    })
});

/// Catalogue of Reign of the Warlock: the one of the tables without what only exists in the
/// Expansion, built on first use.
static WARLOCK_CATALOGUE: LazyLock<Catalogue> =
    LazyLock::new(|| tables_catalogue_without(EXPANSION_ONLY_LIST));

/// Catalogue of the Expansion: the one of the tables without what only exists in Reign of the
/// Warlock, built on first use.
static EXPANSION_CATALOGUE: LazyLock<Catalogue> =
    LazyLock::new(|| tables_catalogue_without(WARLOCK_ONLY_LIST));

/// The catalogue of the tables without the entries of the embedded list `text`.
fn tables_catalogue_without(text: &str) -> Catalogue {
    let list = KindOnlyList::parse(text, &TABLES_CATALOGUE).expect(
        "the embedded lists of what only exists in one kind of game are checked by their tests",
    );
    TABLES_CATALOGUE.without(&list)
}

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
        /// Codes of its runes, in the order they go into the item: its picture.
        runes: Vec<String>,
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
    /// Index in `entries` of each runeword, by the identifier of its name in the strings.
    runewords_by_name_id: HashMap<i64, usize>,
}

impl Catalogue {
    /// Catalogue of the kind of game `kind`, built on first use.
    pub fn game(kind: GameKind) -> &'static Catalogue {
        match kind {
            GameKind::Expansion => &EXPANSION_CATALOGUE,
            GameKind::Warlock => &WARLOCK_CATALOGUE,
        }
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
                    runes: runeword.runes.clone(),
                };
                entry(key, &runeword.name_key, None, kind)
            });
        Catalogue::of_entries(
            uniques
                .chain(set_items)
                .chain(runes)
                .chain(runeword_entries)
                .collect(),
        )
    }

    /// This catalogue without the entries of `list`.
    pub fn without(&self, list: &KindOnlyList) -> Catalogue {
        Catalogue::of_entries(
            self.entries
                .iter()
                .filter(|entry| !list.contains(&entry.key))
                .cloned()
                .collect(),
        )
    }

    /// The catalogue of `entries`, indexed.
    fn of_entries(entries: Vec<CatalogueEntry>) -> Catalogue {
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
        let runewords_by_name_id = entries
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| match entry.kind {
                EntryKind::Runeword { name_id, .. } => Some((name_id, index)),
                _ => None,
            })
            .collect();
        Catalogue {
            entries,
            by_key,
            runewords_by_name,
            runewords_by_name_id,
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

    /// Key of the entry of `item` as a save holds it, without describing it: the same as
    /// [`Catalogue::key_of`] on its description, its unique and set item rows and its runeword
    /// looked up in `uniques_and_sets` and `runewords`.
    pub fn key_of_saved(
        &self,
        item: &Item,
        uniques_and_sets: &UniquesAndSets,
        runewords: &Runewords,
    ) -> Option<&str> {
        let entry = match item.quality {
            QualityData::Unique { row } if uniques_and_sets.unique(row).is_some() => {
                self.entry(&format!("unique:{row}"))
            }
            QualityData::Set { row } if uniques_and_sets.set_item(row).is_some() => {
                self.entry(&format!("set:{row}"))
            }
            _ if item.flags.is_runeword() => item
                .runeword_id
                .and_then(|id| runewords.runeword(id))
                .and_then(|runeword| self.runewords_by_name_id.get(&runeword.name_id))
                .map(|&index| &self.entries[index]),
            _ => self.entry(&format!("rune:{}", item.code)),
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
/// without a known base, one whose base is a quest item, or one the Chronicle leaves out
/// (`chronicle_disabled`) unless its base is a charm.
fn collected_base<'a>(
    codec: &'a CodecTables,
    code: &str,
    chronicle_disabled: bool,
) -> Option<&'a ItemBase> {
    codec
        .item(code)
        .filter(|base| !base.quest_item && (!chronicle_disabled || base.charm))
}

#[cfg(test)]
mod tests;
