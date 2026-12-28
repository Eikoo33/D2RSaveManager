//! Names of the quests and of the waypoints, from the game's string tables `quests.json`
//! (quest titles) and `levels.json` (area names), in the order of the save.

use std::sync::LazyLock;

use crate::language::Language;
use crate::string_table::StringTable;

/// Quest titles and waypoint area names of the game, parsed on first use.
static QUEST_STRINGS: LazyLock<StringTable> = LazyLock::new(|| {
    StringTable::parse(&[
        include_str!("../donnees/strings/quests.json"),
        include_str!("../donnees/strings/levels.json"),
    ])
});

/// Number of quests of a difficulty in the save.
pub const QUEST_COUNT: usize = 27;

/// Number of waypoints of a difficulty in the save.
pub const WAYPOINT_COUNT: usize = 39;

/// Number of quests of each act, in the order of the save.
const QUESTS_PER_ACT: [u8; 5] = [6, 6, 6, 3, 6];

/// Number of waypoints of each act, in the bit order of the save.
const WAYPOINTS_PER_ACT: [u8; 5] = [9, 9, 9, 3, 9];

/// Keys in `levels.json` of the areas of the waypoints, in the bit order of the save (the key
/// differs from the English name for some areas: `Kurast Docktown` is Kurast Docks).
const WAYPOINT_KEYS: [&str; WAYPOINT_COUNT] = [
    "Rogue Encampment",
    "Cold Plains",
    "Stony Field",
    "Dark Wood",
    "Black Marsh",
    "Outer Cloister",
    "Jail Level 1",
    "Inner Cloister",
    "Catacombs Level 2",
    "Lut Gholein",
    "Sewers Level 2",
    "Dry Hills",
    "Halls of the Dead Level 2",
    "Far Oasis",
    "Lost City",
    "Palace Cellar Level 1",
    "Arcane Sanctuary",
    "Canyon of the Magi",
    "Kurast Docktown",
    "Spider Forest",
    "Great Marsh",
    "Flayer Jungle",
    "Lower Kurast",
    "Kurast Bazaar",
    "Upper Kurast",
    "Travincal",
    "Durance of Hate Level 2",
    "The Pandemonium Fortress",
    "City of the Damned",
    "River of Flame",
    "Harrogath",
    "Rigid Highlands",
    "Arreat Plateau",
    "Crystalized Cavern Level 1",
    "Halls of Death's Calling",
    "Crystalized Cavern Level 2",
    "Tundra Wastelands",
    "Glacial Caves Level 1",
    "The Worldstone Keep Level 2",
];

/// Act (1–5) and number in its act (from 1) of the entry `index` of a list split by act,
/// `per_act` holding the number of entries of each act.
///
/// # Panics
///
/// If `index` is past the last entry.
fn act_and_number(per_act: [u8; 5], index: usize) -> (u8, u8) {
    (1..)
        .zip(per_act)
        .flat_map(|(act, count)| (1..=count).map(move |number| (act, number)))
        .nth(index)
        .expect("index within the list")
}

/// Act (1–5) and number in its act (1–6) of the quest `index` (0..27, order of the save).
///
/// # Panics
///
/// If `index` is 27 or more.
pub fn quest_act_number(index: usize) -> (u8, u8) {
    act_and_number(QUESTS_PER_ACT, index)
}

/// Title of the quest `index` (0..27, order of the save) in the language, trimmed: the text of
/// the key `qstsa<act>q<number>` of `quests.json`.
///
/// # Panics
///
/// If `index` is 27 or more.
pub fn quest_name(index: usize, language: Language) -> &'static str {
    let (act, number) = quest_act_number(index);
    game_text(&format!("qstsa{act}q{number}"), language)
}

/// Act (1–5) of the waypoint `index` (0..39, bit order of the save).
///
/// # Panics
///
/// If `index` is 39 or more.
pub fn waypoint_act(index: usize) -> u8 {
    act_and_number(WAYPOINTS_PER_ACT, index).0
}

/// Name of the area of the waypoint `index` (0..39, bit order of the save) in the language,
/// trimmed: the text of its key in `levels.json`.
///
/// # Panics
///
/// If `index` is 39 or more.
pub fn waypoint_name(index: usize, language: Language) -> &'static str {
    game_text(WAYPOINT_KEYS[index], language)
}

/// Text of an embedded key in the language, trimmed (some titles end with a space).
fn game_text(key: &str, language: Language) -> &'static str {
    QUEST_STRINGS
        .find(key, language)
        .expect("key of the embedded tables")
        .trim()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{
        QUEST_COUNT, WAYPOINT_COUNT, quest_act_number, quest_name, waypoint_act, waypoint_name,
    };
    use crate::language::Language::{self, En, Fr};

    #[tag(unit)]
    #[test]
    fn quests_in_the_order_of_the_save() {
        let quests: Vec<(u8, u8)> = (0..QUEST_COUNT).map(quest_act_number).collect();
        let mut expected = Vec::new();
        for (act, count) in [(1, 6), (2, 6), (3, 6), (4, 3), (5, 6)] {
            expected.extend((1..=count).map(|number| (act, number)));
        }
        assert_eq!(quests, expected);
    }

    #[tag(unit)]
    #[test]
    fn quest_titles_in_english_and_french() {
        assert_eq!(quest_name(0, En), "Den of Evil");
        assert_eq!(quest_name(0, Fr), "Le repaire du Mal");
        assert_eq!(quest_name(2, En), "Tools of the Trade");
        assert_eq!(quest_name(5, Fr), "Le carnage des Sœurs");
        assert_eq!(quest_name(19, En), "Terror's End");
        assert_eq!(quest_name(20, En), "Hell's Forge");
        assert_eq!(quest_name(26, En), "Eve of Destruction");
        assert_eq!(quest_name(26, Fr), "Crépuscule de la Destruction");
    }

    #[tag(unit)]
    #[test]
    fn waypoint_acts() {
        let acts: Vec<u8> = (0..WAYPOINT_COUNT).map(waypoint_act).collect();
        let mut expected = Vec::new();
        for (act, count) in [(1, 9), (2, 9), (3, 9), (4, 3), (5, 9)] {
            expected.extend(std::iter::repeat_n(act, count));
        }
        assert_eq!(acts, expected);
    }

    #[tag(unit)]
    #[test]
    fn waypoint_names_in_english_and_french() {
        assert_eq!(waypoint_name(0, En), "Rogue Encampment");
        assert_eq!(waypoint_name(0, Fr), "Le Camp des Rogues");
        assert_eq!(waypoint_name(18, En), "Kurast Docks");
        assert_eq!(waypoint_name(18, Fr), "Les Quais de Kurast");
        assert_eq!(waypoint_name(31, En), "Frigid Highlands");
        assert_eq!(waypoint_name(31, Fr), "Les Hautes-Glaces");
        assert_eq!(waypoint_name(37, En), "The Ancients' Way");
        assert_eq!(waypoint_name(38, En), "Worldstone Keep Level 2");
    }

    #[tag(unit)]
    #[test]
    fn every_name_is_present_and_trimmed_in_every_language() {
        for language in Language::ALL {
            let names = (0..QUEST_COUNT)
                .map(|index| quest_name(index, language))
                .chain((0..WAYPOINT_COUNT).map(|index| waypoint_name(index, language)));
            for name in names {
                assert_ne!(name, "");
                assert_eq!(name.trim(), name);
            }
        }
    }
}
