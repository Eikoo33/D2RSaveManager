//! Labels of the scan, without input-output (port of the static part of `SaveLibrary`): where
//! an item lies (key of the API and label), tab of the materials tab, name of the game version
//! and name of a shared stash. The language is an argument.

use d2r_save::item::Item;

use crate::codec_tables::Category;
use crate::language::Language;

/// Where an item lies, as the scan files it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    /// Worn by the character, with the slot number of the game (1 head … 12 left swap hand).
    Equipped(i32),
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

/// Names of the body slots 1 to 12, in French then in English.
const BODY_SLOTS: [(&str, &str); 12] = [
    ("Tête", "Head"),
    ("Cou", "Neck"),
    ("Torse", "Torso"),
    ("Main droite", "Right hand"),
    ("Main gauche", "Left hand"),
    ("Anneau droit", "Right ring"),
    ("Anneau gauche", "Left ring"),
    ("Ceinture", "Belt"),
    ("Pieds", "Feet"),
    ("Mains", "Gloves"),
    ("Main droite (arme secondaire)", "Right hand (swap)"),
    ("Main gauche (arme secondaire)", "Left hand (swap)"),
];

/// Text in `language`, from its French and English versions.
fn pick(language: Language, french: &'static str, english: &'static str) -> &'static str {
    match language {
        Language::Fr => french,
        Language::En => english,
    }
}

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
        let (french, english) = match self {
            Location::Equipped(slot) => {
                // a slot outside the game values (damaged file) is unknown
                let name = usize::try_from(slot)
                    .ok()
                    .and_then(|slot| slot.checked_sub(1))
                    .and_then(|index| BODY_SLOTS.get(index))
                    .map_or("?", |&(french, english)| pick(language, french, english));
                return format!("{}{name}", pick(language, "Équipé — ", "Equipped — "));
            }
            Location::StashTab(number) => {
                return format!("{} {number}", pick(language, "Onglet", "Tab"));
            }
            Location::Belt => ("Ceinture (potions)", "Belt"),
            Location::Cursor => ("Curseur", "Cursor"),
            Location::Inventory => ("Inventaire", "Inventory"),
            Location::Cube => ("Cube horadrique", "Horadric Cube"),
            Location::Stash => ("Coffre personnel", "Personal stash"),
            Location::Other => ("Autre", "Other"),
            Location::Mercenary => ("Mercenaire", "Mercenary"),
            Location::Corpse => ("Cadavre", "Corpse"),
            Location::Golem => ("Golem de fer", "Iron golem"),
            Location::StashRunes => ("Runes", "Runes"),
            Location::StashGems => ("Gemmes", "Gems"),
            Location::StashMaterials => ("Matériaux", "Materials"),
        };
        pick(language, french, english).to_string()
    }
}

/// Location of an item of a character, from its mode, body slot and store page.
pub fn character_location(item: &Item) -> Location {
    match item.mode {
        1 => Location::Equipped(item.body_location),
        2 => Location::Belt,
        4 => Location::Cursor,
        _ => match item.page {
            0 => Location::Inventory,
            3 => Location::Cube,
            4 => Location::Stash,
            _ => Location::Other,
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

/// Name of the game version of a character (1 classic, 2 Lord of Destruction, 3 Reign of the
/// Warlock), empty when unknown.
pub fn game_version_label(version: u8, language: Language) -> &'static str {
    match version {
        1 => pick(language, "Classique", "Classic"),
        2 => "Lord of Destruction",
        3 => "Reign of the Warlock",
        _ => "",
    }
}

/// Name of a shared stash from its file name: hardcore or softcore, and legacy format when the
/// name does not start with `modern` (case ignored, as `toLowerCase(Locale.ROOT)`).
pub fn stash_name(file_name: &str, language: Language) -> String {
    let lower = file_name.to_lowercase();
    let mode = if lower.contains("hardcore") {
        "HC"
    } else {
        "SC"
    };
    let base = pick(language, "Coffre partagé", "Shared stash");
    if lower.starts_with("modern") {
        format!("{base} {mode}")
    } else {
        let legacy = pick(language, "ancien format", "legacy");
        format!("{base} {mode} ({legacy})")
    }
}

#[cfg(test)]
mod tests {
    use d2r_save::item::Item;

    use super::{Location, character_location, game_version_label, materials_location, stash_name};
    use crate::codec_tables::Category;
    use crate::language::Language;

    fn item(mode: i32, body_location: i32, page: i32) -> Item {
        let mut item = Item::new(0);
        item.mode = mode;
        item.body_location = body_location;
        item.page = page;
        item
    }

    #[test]
    fn equipped_item_keeps_its_body_slot() {
        assert_eq!(character_location(&item(1, 1, 0)), Location::Equipped(1));
        assert_eq!(character_location(&item(1, 12, 5)), Location::Equipped(12));
    }

    #[test]
    fn belt_and_cursor_are_given_by_the_mode() {
        assert_eq!(character_location(&item(2, 3, 0)), Location::Belt);
        assert_eq!(character_location(&item(4, 3, 0)), Location::Cursor);
    }

    #[test]
    fn stored_item_is_located_by_its_store_page() {
        assert_eq!(character_location(&item(0, 1, 0)), Location::Inventory);
        assert_eq!(character_location(&item(0, 1, 3)), Location::Cube);
        assert_eq!(character_location(&item(0, 1, 4)), Location::Stash);
        // any other mode reads the store page too
        assert_eq!(character_location(&item(3, 1, 4)), Location::Stash);
        for page in [-1, 1, 2, 5] {
            assert_eq!(character_location(&item(0, 1, page)), Location::Other);
        }
    }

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

    fn labels(locations: &[Location], language: Language) -> Vec<String> {
        locations.iter().map(|l| l.label(language)).collect()
    }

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
                "Equipped — Right hand (swap)",
                "Equipped — Left hand (swap)"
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
                "Équipé — Main droite (arme secondaire)",
                "Équipé — Main gauche (arme secondaire)"
            ]
        );
    }

    #[test]
    fn body_slot_outside_the_game_values_is_unknown() {
        // damaged file
        let slots = [
            Location::Equipped(0),
            Location::Equipped(13),
            Location::Equipped(-1),
        ];
        assert_eq!(labels(&slots, Language::En), ["Equipped — ?"; 3]);
        assert_eq!(labels(&slots, Language::Fr), ["Équipé — ?"; 3]);
    }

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

    #[test]
    fn materials_tab_follows_the_category() {
        assert_eq!(materials_location(Category::Rune), Location::StashRunes);
        assert_eq!(materials_location(Category::Gem), Location::StashGems);
        for category in [Category::Misc, Category::Jewel, Category::Charm] {
            assert_eq!(materials_location(category), Location::StashMaterials);
        }
    }

    #[test]
    fn game_version_labels() {
        let versions = |language| -> Vec<&str> {
            (0..=4)
                .map(|version| game_version_label(version, language))
                .collect()
        };
        assert_eq!(
            versions(Language::En),
            [
                "",
                "Classic",
                "Lord of Destruction",
                "Reign of the Warlock",
                ""
            ]
        );
        assert_eq!(
            versions(Language::Fr),
            [
                "",
                "Classique",
                "Lord of Destruction",
                "Reign of the Warlock",
                ""
            ]
        );
    }

    #[test]
    fn stash_name_by_mode_and_format() {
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
                "Shared stash HC (legacy)",
                "Shared stash SC (legacy)"
            ]
        );
        assert_eq!(
            names(Language::Fr),
            [
                "Coffre partagé HC",
                "Coffre partagé SC",
                "Coffre partagé HC (ancien format)",
                "Coffre partagé SC (ancien format)"
            ]
        );
    }

    #[test]
    fn stash_name_ignores_case_and_looks_for_modern_only_at_the_start() {
        assert_eq!(
            stash_name("MODERNSHAREDSTASHHARDCOREV2.D2I", Language::En),
            "Shared stash HC"
        );
        assert_eq!(
            stash_name("SharedStashModernHardcore.d2i", Language::En),
            "Shared stash HC (legacy)"
        );
        // hardcore anywhere in the name, even at the start
        assert_eq!(
            stash_name("hardcore.d2i", Language::En),
            "Shared stash HC (legacy)"
        );
    }
}
