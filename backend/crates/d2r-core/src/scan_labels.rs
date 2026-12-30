//! Labels of the scan, without input-output: where an item lies (key of the API and label), tab
//! of the materials tab, label of an item category, name of the game version and name of a
//! shared stash. The language is an argument, the texts are in the translation files
//! ([`crate::translations`]).

use d2r_game_data::codec_tables::Category;
use d2r_game_data::language::Language;
use d2r_save::item::{Item, Mode};
use serde::{Serialize, Serializer};

use crate::game_mode::GameMode;
use crate::translations::{text, text_with};

/// Where an item lies, as the scan files it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    /// Worn by the character, with the slot number (1 head … 12 left hand of the
    /// weapon set II).
    Equipped(u8),
    /// In the belt.
    Belt,
    /// Held by the cursor.
    Cursor,
    /// In the inventory.
    Inventory,
    /// In the Horadric Cube.
    Cube,
    /// In the personal stash.
    Stash,
    /// Anywhere else.
    Other,
    /// Worn or carried by the mercenary.
    Mercenary,
    /// On a corpse of the character.
    Corpse,
    /// Item that made the iron golem.
    Golem,
    /// Normal tab of a shared stash, numbered from 1 among the normal tabs only.
    StashTab(u32),
    /// Runes tab of the materials tab of a shared stash.
    StashRunes,
    /// Gems tab of the materials tab of a shared stash.
    StashGems,
    /// Materials tab of the materials tab of a shared stash.
    StashMaterials,
}

/// Keys of the names of the body slots 1 to 12.
const BODY_SLOTS: [&str; 12] = [
    "location.slot.head",
    "location.slot.neck",
    "location.slot.torso",
    "location.slot.rightHand",
    "location.slot.leftHand",
    "location.slot.rightRing",
    "location.slot.leftRing",
    "location.slot.belt",
    "location.slot.feet",
    "location.slot.gloves",
    "location.slot.rightHandSwap",
    "location.slot.leftHandSwap",
];

impl Location {
    /// Key of the location in the API (`equipped`, `stash-runes`…).
    pub fn key(self) -> String {
        let key = match self {
            Location::Equipped(_) => "equipped",
            Location::Belt => "belt",
            Location::Cursor => "cursor",
            Location::Inventory => "inventory",
            Location::Cube => "cube",
            Location::Stash => "stash",
            Location::Other => "other",
            Location::Mercenary => "mercenary",
            Location::Corpse => "corpse",
            Location::Golem => "golem",
            Location::StashTab(number) => return format!("stash-tab-{number}"),
            Location::StashRunes => "stash-runes",
            Location::StashGems => "stash-gems",
            Location::StashMaterials => "stash-materials",
        };
        key.to_string()
    }

    /// Label of the location in `language`.
    pub fn label(self, language: Language) -> String {
        let key = match self {
            Location::Equipped(slot) => {
                let name = slot_name(slot, language);
                return text_with(language, "location.equipped", &[("slot", &name)]);
            }
            Location::StashTab(number) => {
                return text_with(language, "location.stashTab", &[("number", &number)]);
            }
            Location::Belt => "location.belt",
            Location::Cursor => "location.cursor",
            Location::Inventory => "location.inventory",
            Location::Cube => "location.cube",
            Location::Stash => "location.stash",
            Location::Other => "location.other",
            Location::Mercenary => "location.mercenary",
            Location::Corpse => "location.corpse",
            Location::Golem => "location.golem",
            Location::StashRunes => "location.stashRunes",
            Location::StashGems => "location.stashGems",
            Location::StashMaterials => "location.stashMaterials",
        };
        text(language, key).to_string()
    }
}

/// Name of the body slot `slot` (1 head … 12 left hand of the weapon set II) in
/// `language`; a slot outside
/// the game values (damaged file) is unknown, `?`.
pub fn slot_name(slot: u8, language: Language) -> &'static str {
    usize::from(slot)
        .checked_sub(1)
        .and_then(|index| BODY_SLOTS.get(index))
        .map_or("?", |&key| text(language, key))
}

/// A location is written as its key in the API.
impl Serialize for Location {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.key())
    }
}

/// Location of an item of a character, from its mode, body slot and store page.
pub fn character_location(item: &Item) -> Location {
    match item.mode {
        Mode::Equipped => Location::Equipped(item.body_location),
        Mode::Belt => Location::Belt,
        Mode::Cursor => Location::Cursor,
        Mode::Stored | Mode::Ground | Mode::Other(_) => match item.page {
            Some(0) => Location::Inventory,
            Some(3) => Location::Cube,
            Some(4) => Location::Stash,
            Some(_) | None => Location::Other,
        },
    }
}

/// Tab of the materials tab that holds an item of this category.
pub fn materials_location(category: Category) -> Location {
    match category {
        Category::Rune => Location::StashRunes,
        Category::Gem => Location::StashGems,
        _ => Location::StashMaterials,
    }
}

/// Label of the item category `category` in `language`.
pub fn category_label(category: Category, language: Language) -> &'static str {
    let key = match category {
        Category::Rune => "category.rune",
        Category::Gem => "category.gem",
        Category::Jewel => "category.jewel",
        Category::Charm => "category.charm",
        Category::Ring => "category.ring",
        Category::Amulet => "category.amulet",
        Category::Helm => "category.helm",
        Category::BodyArmor => "category.bodyArmor",
        Category::Shield => "category.shield",
        Category::Gloves => "category.gloves",
        Category::Boots => "category.boots",
        Category::Belt => "category.belt",
        Category::Weapon => "category.weapon",
        Category::Potion => "category.potion",
        Category::Misc => "category.misc",
    };
    text(language, key)
}

/// Name of the game version of a character (2 Lord of Destruction, 3 Reign of the Warlock),
/// empty otherwise: a Classic character (1) is left out by the scan.
pub fn game_version_label(version: u8, language: Language) -> &'static str {
    match version {
        2 => text(language, "gameVersion.lordOfDestruction"),
        3 => text(language, "gameVersion.reignOfTheWarlock"),
        _ => "",
    }
}

/// Name of a shared stash from its file name: hardcore or softcore, as its mode tells
/// ([`GameMode::of_shared_stash`]); the stashes of Reign of the Warlock and of the Expansion
/// are named alike.
pub fn stash_name(file_name: &str, language: Language) -> String {
    let hardcore = if GameMode::of_shared_stash(file_name).hardcore {
        "HC"
    } else {
        "SC"
    };
    text_with(language, "stash.shared", &[("mode", &hardcore)])
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::Category;
    use d2r_game_data::language::Language;
    use d2r_save::item::{Item, Mode};
    use d2r_test_tag::tag;

    use super::{
        Location, category_label, character_location, game_version_label, materials_location,
        stash_name,
    };

    fn item(mode: Mode, body_location: u8, page: Option<u8>) -> Item {
        let mut item = Item::new(0);
        item.mode = mode;
        item.body_location = body_location;
        item.page = page;
        item
    }

    #[tag(unit)]
    #[test]
    fn equipped_item_keeps_its_body_slot() {
        assert_eq!(
            character_location(&item(Mode::Equipped, 1, Some(0))),
            Location::Equipped(1)
        );
        assert_eq!(
            character_location(&item(Mode::Equipped, 12, Some(5))),
            Location::Equipped(12)
        );
    }

    #[tag(unit)]
    #[test]
    fn belt_and_cursor_are_given_by_the_mode() {
        assert_eq!(
            character_location(&item(Mode::Belt, 3, Some(0))),
            Location::Belt
        );
        assert_eq!(
            character_location(&item(Mode::Cursor, 3, Some(0))),
            Location::Cursor
        );
    }

    #[tag(unit)]
    #[test]
    fn stored_item_is_located_by_its_store_page() {
        assert_eq!(
            character_location(&item(Mode::Stored, 1, Some(0))),
            Location::Inventory
        );
        assert_eq!(
            character_location(&item(Mode::Stored, 1, Some(3))),
            Location::Cube
        );
        assert_eq!(
            character_location(&item(Mode::Stored, 1, Some(4))),
            Location::Stash
        );
        // any other mode reads the store page too
        assert_eq!(
            character_location(&item(Mode::Ground, 1, Some(4))),
            Location::Stash
        );
        assert_eq!(
            character_location(&item(Mode::Other(6), 1, Some(3))),
            Location::Cube
        );
        for page in [None, Some(1), Some(2), Some(5)] {
            assert_eq!(
                character_location(&item(Mode::Stored, 1, page)),
                Location::Other
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn keys_of_the_api() {
        let keys: Vec<String> = [
            Location::Equipped(4),
            Location::Belt,
            Location::Cursor,
            Location::Inventory,
            Location::Cube,
            Location::Stash,
            Location::Other,
            Location::Mercenary,
            Location::Corpse,
            Location::Golem,
            Location::StashTab(1),
            Location::StashTab(12),
            Location::StashRunes,
            Location::StashGems,
            Location::StashMaterials,
        ]
        .into_iter()
        .map(Location::key)
        .collect();
        assert_eq!(
            keys,
            [
                "equipped",
                "belt",
                "cursor",
                "inventory",
                "cube",
                "stash",
                "other",
                "mercenary",
                "corpse",
                "golem",
                "stash-tab-1",
                "stash-tab-12",
                "stash-runes",
                "stash-gems",
                "stash-materials"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_location_is_written_as_its_key() {
        assert_eq!(
            serde_json::to_string(&[
                Location::Equipped(4),
                Location::Inventory,
                Location::StashTab(12)
            ])
            .expect("serializable"),
            r#"["equipped","inventory","stash-tab-12"]"#
        );
    }

    fn labels(locations: &[Location], language: Language) -> Vec<String> {
        locations.iter().map(|l| l.label(language)).collect()
    }

    #[tag(unit)]
    #[test]
    fn labels_of_the_body_slots() {
        let slots: Vec<Location> = (1..=12).map(Location::Equipped).collect();
        assert_eq!(
            labels(&slots, Language::En),
            [
                "Equipped — Head",
                "Equipped — Neck",
                "Equipped — Torso",
                "Equipped — Right hand",
                "Equipped — Left hand",
                "Equipped — Right ring",
                "Equipped — Left ring",
                "Equipped — Belt",
                "Equipped — Feet",
                "Equipped — Gloves",
                "Equipped — Right hand (weapon set II)",
                "Equipped — Left hand (weapon set II)"
            ]
        );
        assert_eq!(
            labels(&slots, Language::Fr),
            [
                "Équipé — Tête",
                "Équipé — Cou",
                "Équipé — Torse",
                "Équipé — Main droite",
                "Équipé — Main gauche",
                "Équipé — Anneau droit",
                "Équipé — Anneau gauche",
                "Équipé — Ceinture",
                "Équipé — Pieds",
                "Équipé — Mains",
                "Équipé — Main droite (jeu d'armes II)",
                "Équipé — Main gauche (jeu d'armes II)"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn body_slot_outside_the_game_values_is_unknown() {
        // damaged file
        let slots = [
            Location::Equipped(0),
            Location::Equipped(13),
            Location::Equipped(u8::MAX),
        ];
        assert_eq!(labels(&slots, Language::En), ["Equipped — ?"; 3]);
        assert_eq!(labels(&slots, Language::Fr), ["Équipé — ?"; 3]);
    }

    #[tag(unit)]
    #[test]
    fn labels_of_the_other_locations() {
        let locations = [
            Location::Belt,
            Location::Cursor,
            Location::Inventory,
            Location::Cube,
            Location::Stash,
            Location::Other,
            Location::Mercenary,
            Location::Corpse,
            Location::Golem,
            Location::StashTab(1),
            Location::StashTab(12),
            Location::StashRunes,
            Location::StashGems,
            Location::StashMaterials,
        ];
        assert_eq!(
            labels(&locations, Language::En),
            [
                "Belt",
                "Cursor",
                "Inventory",
                "Horadric Cube",
                "Personal stash",
                "Other",
                "Mercenary",
                "Corpse",
                "Iron golem",
                "Tab 1",
                "Tab 12",
                "Runes",
                "Gems",
                "Materials"
            ]
        );
        assert_eq!(
            labels(&locations, Language::Fr),
            [
                "Ceinture (potions)",
                "Curseur",
                "Inventaire",
                "Cube horadrique",
                "Coffre personnel",
                "Autre",
                "Mercenaire",
                "Cadavre",
                "Golem de fer",
                "Onglet 1",
                "Onglet 12",
                "Runes",
                "Gemmes",
                "Matériaux"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn materials_tab_follows_the_category() {
        assert_eq!(materials_location(Category::Rune), Location::StashRunes);
        assert_eq!(materials_location(Category::Gem), Location::StashGems);
        for category in [Category::Misc, Category::Jewel, Category::Charm] {
            assert_eq!(materials_location(category), Location::StashMaterials);
        }
    }

    #[tag(unit)]
    #[test]
    fn labels_of_the_categories_in_french_and_in_english() {
        let labels: Vec<_> = Category::PRIORITY
            .iter()
            .map(|category| {
                (
                    category_label(*category, Language::Fr),
                    category_label(*category, Language::En),
                )
            })
            .collect();
        assert_eq!(
            labels,
            [
                ("Runes", "Runes"),
                ("Gemmes", "Gems"),
                ("Joyaux", "Jewels"),
                ("Charmes", "Charms"),
                ("Anneaux", "Rings"),
                ("Amulettes", "Amulets"),
                ("Casques", "Helms"),
                ("Armures de corps", "Body armor"),
                ("Boucliers", "Shields"),
                ("Gants", "Gloves"),
                ("Bottes", "Boots"),
                ("Ceintures", "Belts"),
                ("Armes", "Weapons"),
                ("Potions", "Potions"),
                ("Divers", "Misc"),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn game_version_labels() {
        let versions = |language| -> Vec<&str> {
            (0..=4)
                .map(|version| game_version_label(version, language))
                .collect()
        };
        assert_eq!(
            versions(Language::En),
            ["", "", "Lord of Destruction", "Reign of the Warlock", ""]
        );
        assert_eq!(
            versions(Language::Fr),
            ["", "", "Lord of Destruction", "Reign of the Warlock", ""]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_shared_stash_is_named_by_its_hardcore_flag_whatever_its_kind_of_game() {
        // Reign of the Warlock, then the Expansion
        let files = [
            "ModernSharedStashHardCoreV2.d2i",
            "ModernSharedStashSoftCoreV2.d2i",
            "SharedStashHardCoreV2.d2i",
            "SharedStashSoftCoreV2.d2i",
        ];
        let names = |language| -> Vec<String> {
            files
                .iter()
                .map(|file| stash_name(file, language))
                .collect()
        };
        assert_eq!(
            names(Language::En),
            [
                "Shared stash HC",
                "Shared stash SC",
                "Shared stash HC",
                "Shared stash SC"
            ]
        );
        assert_eq!(
            names(Language::Fr),
            [
                "Coffre partagé HC",
                "Coffre partagé SC",
                "Coffre partagé HC",
                "Coffre partagé SC"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn stash_name_looks_for_hardcore_regardless_of_case_anywhere_in_the_name() {
        assert_eq!(
            stash_name("MODERNSHAREDSTASHHARDCOREV2.D2I", Language::En),
            "Shared stash HC"
        );
        assert_eq!(stash_name("hardcore.d2i", Language::En), "Shared stash HC");
        assert_eq!(stash_name("Shared.d2i", Language::En), "Shared stash SC");
    }
}
