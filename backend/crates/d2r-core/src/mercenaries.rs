//! Mercenaries of the game (`hireling.txt`): kind and equivalent class of each mercenary type
//! of an expansion character.

use std::collections::HashMap;
use std::sync::LazyLock;

use d2r_save::txt_table::TxtTable;

use crate::skills_and_classes::CLASS_CODES;

/// Table of the game, parsed on first use.
static GAME_TABLE: LazyLock<Mercenaries> =
    LazyLock::new(|| Mercenaries::parse(include_str!("../donnees/excel/hireling.txt")));

/// Kind of a mercenary, from its monster class (`Class`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MercenaryKind {
    /// Rogue of act 1 (`271`).
    Rogue,
    /// Desert mercenary of act 2 (`338`).
    Desert,
    /// Iron wolf of act 3 (`359`).
    IronWolf,
    /// Barbarian of act 5, two-handed (`561`) or one-handed (`560`) sword.
    Barbarian,
}

/// A mercenary type of `hireling.txt`.
#[derive(Debug, PartialEq)]
pub struct MercenaryDef {
    /// Kind of the mercenary.
    pub kind: MercenaryKind,
    /// Identifier of its equivalent character class (`equivalentcharclass`, an index of the
    /// class codes, like `Character.class_id`), `None` if empty or unknown.
    pub class_id: Option<u8>,
}

/// Mercenary types of an expansion character.
pub struct Mercenaries {
    /// Mercenary types by identifier (`Id`).
    by_id: HashMap<i32, MercenaryDef>,
    /// Level steps of each mercenary type (`Id`), in the order of the table.
    steps_by_id: HashMap<i32, Vec<LevelStep>>,
}

/// A row of a mercenary type in `hireling.txt`: from its level on, the experience factor of
/// the next level and the base strength and dexterity.
struct LevelStep {
    /// First level of the row (`Level`).
    level: u8,
    /// Experience factor (`Exp/Lvl`).
    experience_per_level: u64,
    /// Strength at the level of the row (`Str`).
    strength: u32,
    /// Strength gained per level, in eighths (`Str/Lvl`).
    strength_per_level: u32,
    /// Dexterity at the level of the row (`Dex`).
    dexterity: u32,
    /// Dexterity gained per level, in eighths (`Dex/Lvl`).
    dexterity_per_level: u32,
}

impl LevelStep {
    /// The row of `steps` that applies at `level`: the last one whose `Level` is at most
    /// `level`, otherwise the first one.
    fn at(steps: &[LevelStep], level: u8) -> &LevelStep {
        steps
            .iter()
            .rfind(|step| step.level <= level)
            .unwrap_or(&steps[0])
    }
}

impl Mercenaries {
    /// Table of the game, parsed on first use.
    pub fn game() -> &'static Mercenaries {
        &GAME_TABLE
    }

    /// Parses the text of `hireling.txt`: only the expansion rows (`Version` 100) of a known
    /// monster class are kept, the first row of an identifier winning (the table has one row
    /// per level step).
    pub fn parse(hireling: &str) -> Mercenaries {
        let table = TxtTable::parse(hireling);
        let mut by_id = HashMap::new();
        let mut steps_by_id: HashMap<i32, Vec<LevelStep>> = HashMap::new();
        for row in 0..table.size() {
            if table.get_int(row, "Version") != EXPANSION {
                continue;
            }
            let Some(kind) = kind(table.get(row, "Class")) else {
                continue;
            };
            let id = table.get_int(row, "Id");
            let code = table.get(row, "equivalentcharclass");
            by_id.entry(id).or_insert_with(|| MercenaryDef {
                kind,
                class_id: class_id(code),
            });
            steps_by_id.entry(id).or_default().push(LevelStep {
                level: table.get_number(row, "Level"),
                experience_per_level: table.get_number(row, "Exp/Lvl"),
                strength: table.get_number(row, "Str"),
                strength_per_level: table.get_number(row, "Str/Lvl"),
                dexterity: table.get_number(row, "Dex"),
                dexterity_per_level: table.get_number(row, "Dex/Lvl"),
            });
        }
        Mercenaries { by_id, steps_by_id }
    }

    /// Mercenary type `mercenary_type` (`Character.mercenary_type`), `None` if unknown.
    pub fn mercenary(&self, mercenary_type: u16) -> Option<&MercenaryDef> {
        self.by_id.get(&i32::from(mercenary_type))
    }

    /// Level of a mercenary of type `mercenary_type` (`Character.mercenary_type`) that has
    /// `experience` (`Character.mercenary_experience`), `None` if the type is unknown.
    ///
    /// As in the game, a mercenary of level `L` reaches `L + 1` with
    /// `Exp/Lvl × (L + 1)² × (L + 2)` experience, `Exp/Lvl` read in the row of level `L` (the
    /// last row whose `Level` is at most `L`, otherwise the first one); the level stops at
    /// [`MAX_LEVEL`].
    pub fn level(&self, mercenary_type: u16, experience: u32) -> Option<u8> {
        let steps = self.steps_by_id.get(&i32::from(mercenary_type))?;
        let experience = u64::from(experience);
        // the first level whose next level is out of reach: a bounded search, never endless
        let level = (1..MAX_LEVEL)
            .find(|&level| {
                let step = LevelStep::at(steps, level);
                let next = u64::from(level) + 1;
                experience < step.experience_per_level * next * next * (next + 1)
            })
            .unwrap_or(MAX_LEVEL);
        Some(level)
    }

    /// Base strength and dexterity of a mercenary of type `mercenary_type`
    /// (`Character.mercenary_type`) at `level`, without the bonuses of its items, `None` if the
    /// type is unknown.
    ///
    /// As in the game, the row of `level` (the last row whose `Level` is at most `level`,
    /// otherwise the first one) gives `Str` and `Dex` at its level, raised by `Str/Lvl` and
    /// `Dex/Lvl` eighths per level above it, rounded down; below its first row, a mercenary
    /// has the values of that row.
    pub fn attributes(&self, mercenary_type: u16, level: u8) -> Option<MercenaryAttributes> {
        let steps = self.steps_by_id.get(&i32::from(mercenary_type))?;
        let step = LevelStep::at(steps, level);
        let levels = u32::from(level.saturating_sub(step.level));
        Some(MercenaryAttributes {
            strength: step.strength + step.strength_per_level * levels / 8,
            dexterity: step.dexterity + step.dexterity_per_level * levels / 8,
        })
    }
}

/// Base strength and dexterity of a mercenary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MercenaryAttributes {
    /// Base strength.
    pub strength: u32,
    /// Base dexterity.
    pub dexterity: u32,
}

/// Highest level of a mercenary: the highest level of a character (99) minus one.
const MAX_LEVEL: u8 = 98;

/// `Version` of the rows of an expansion character, the only one with an equipable mercenary.
const EXPANSION: i32 = 100;

/// Kind of the monster class `class` (`Class`), `None` if unknown.
fn kind(class: &str) -> Option<MercenaryKind> {
    match class {
        "271" => Some(MercenaryKind::Rogue),
        "338" => Some(MercenaryKind::Desert),
        "359" => Some(MercenaryKind::IronWolf),
        "560" | "561" => Some(MercenaryKind::Barbarian),
        _ => None,
    }
}

/// Identifier of the class of code `code` (an index of the class codes), `None` if unknown.
fn class_id(code: &str) -> Option<u8> {
    (0..)
        .zip(CLASS_CODES)
        .find(|&(_, class)| class == code)
        .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::{Mercenaries, MercenaryAttributes, MercenaryDef, MercenaryKind};

    const HEADER: &str = "Hireling\tVersion\tId\tClass\tequivalentcharclass\n";

    fn parse(rows: &str) -> Mercenaries {
        Mercenaries::parse(&format!("{HEADER}{rows}"))
    }

    fn definition(kind: MercenaryKind, class_id: Option<u8>) -> MercenaryDef {
        MercenaryDef { kind, class_id }
    }

    #[test]
    fn the_kind_comes_from_the_monster_class_and_the_class_from_its_code() {
        let mercenaries = parse(
            "Rogue Scout\t100\t0\t271\tama\n\
             Desert Mercenary\t100\t6\t338\t\n\
             Eastern Sorceror\t100\t15\t359\t\n\
             Barbarian\t100\t24\t561\tbar\n\
             Barbarian\t100\t36\t560\tbar\n",
        );
        assert_eq!(
            mercenaries.mercenary(0),
            Some(&definition(MercenaryKind::Rogue, Some(0)))
        );
        assert_eq!(
            mercenaries.mercenary(6),
            Some(&definition(MercenaryKind::Desert, None))
        );
        assert_eq!(
            mercenaries.mercenary(15),
            Some(&definition(MercenaryKind::IronWolf, None))
        );
        assert_eq!(
            mercenaries.mercenary(24),
            Some(&definition(MercenaryKind::Barbarian, Some(4)))
        );
        assert_eq!(
            mercenaries.mercenary(36),
            Some(&definition(MercenaryKind::Barbarian, Some(4)))
        );
        assert_eq!(mercenaries.mercenary(1), None);
    }

    #[test]
    fn the_first_expansion_row_of_an_id_wins() {
        let mercenaries = parse(
            "Rogue Scout\t100\t3\t271\tama\n\
             Barbarian\t100\t3\t561\tbar\n",
        );
        assert_eq!(
            mercenaries.mercenary(3),
            Some(&definition(MercenaryKind::Rogue, Some(0)))
        );
    }

    #[test]
    fn classic_rows_are_ignored() {
        let mercenaries = parse(
            "Rogue Scout\t0\t3\t271\tama\n\
             Barbarian\t100\t3\t561\tbar\n\
             Desert Mercenary\t0\t7\t338\t\n",
        );
        assert_eq!(
            mercenaries.mercenary(3),
            Some(&definition(MercenaryKind::Barbarian, Some(4)))
        );
        assert_eq!(mercenaries.mercenary(7), None);
    }

    #[test]
    fn a_row_of_an_unknown_monster_class_is_ignored() {
        let mercenaries = parse(
            "Unknown\t100\t5\t999\tama\n\
             Rogue Scout\t100\t5\t271\tama\n\
             Unknown\t100\t8\t270\t\n",
        );
        assert_eq!(
            mercenaries.mercenary(5),
            Some(&definition(MercenaryKind::Rogue, Some(0)))
        );
        assert_eq!(mercenaries.mercenary(8), None);
    }

    #[test]
    fn an_unknown_class_code_gives_no_class() {
        let mercenaries = parse("Rogue Scout\t100\t2\t271\txyz\n");
        assert_eq!(
            mercenaries.mercenary(2),
            Some(&definition(MercenaryKind::Rogue, None))
        );
    }

    /// Header of the level tests: the columns that make the level.
    const LEVEL_HEADER: &str = "Hireling\tVersion\tId\tClass\tLevel\tExp/Lvl\n";

    /// A rogue (`Id` 0) whose `Exp/Lvl` is 100 from level 3, 110 from level 36 and 120 from
    /// level 67, like the first rogue of the game.
    fn rogue() -> Mercenaries {
        Mercenaries::parse(&format!(
            "{LEVEL_HEADER}\
             Rogue Scout\t100\t0\t271\t3\t100\n\
             Rogue Scout\t100\t0\t271\t36\t110\n\
             Rogue Scout\t100\t0\t271\t67\t120\n"
        ))
    }

    #[test]
    fn a_mercenary_without_experience_is_level_one() {
        assert_eq!(rogue().level(0, 0), Some(1));
    }

    #[test]
    fn a_level_is_reached_exactly_at_its_experience() {
        // below the first row (level 3), the first row gives Exp/Lvl: 100 × 2² × 3
        let rogue = rogue();
        assert_eq!(rogue.level(0, 1199), Some(1));
        assert_eq!(rogue.level(0, 1200), Some(2));
        // level 5 needs 100 × 5² × 6
        assert_eq!(rogue.level(0, 14_999), Some(4));
        assert_eq!(rogue.level(0, 15_000), Some(5));
    }

    #[test]
    fn the_row_of_the_current_level_gives_the_experience_of_the_next() {
        let rogue = rogue();
        // level 36 is reached at level 35, with the row of level 3: 100 × 36² × 37
        assert_eq!(rogue.level(0, 4_795_199), Some(35));
        assert_eq!(rogue.level(0, 4_795_200), Some(36));
        // level 37 is reached at level 36, with the row of level 36: 110 × 37² × 38
        // (100 × 37² × 38 = 5 202 200 is not enough)
        assert_eq!(rogue.level(0, 5_202_200), Some(36));
        assert_eq!(rogue.level(0, 5_722_419), Some(36));
        assert_eq!(rogue.level(0, 5_722_420), Some(37));
        // level 71 is reached at level 70, with the last row at or below it (level 67):
        // 120 × 71² × 72 (110 × 71² × 72 = 39 924 720 only reaches level 68, as level 69
        // needs 120 × 69² × 70 = 39 992 400)
        assert_eq!(rogue.level(0, 39_924_720), Some(68));
        assert_eq!(rogue.level(0, 43_554_239), Some(70));
        assert_eq!(rogue.level(0, 43_554_240), Some(71));
    }

    #[test]
    fn the_level_of_a_mercenary_stops_at_98() {
        let rogue = rogue();
        // level 98 needs 120 × 98² × 99
        assert_eq!(rogue.level(0, 114_095_519), Some(97));
        assert_eq!(rogue.level(0, 114_095_520), Some(98));
        // 120 × 99² × 100 would give level 99
        assert_eq!(rogue.level(0, 117_612_000), Some(98));
        assert_eq!(rogue.level(0, u32::MAX), Some(98));
    }

    #[test]
    fn only_the_expansion_rows_of_a_known_type_give_a_level() {
        let mercenaries = Mercenaries::parse(&format!(
            "{LEVEL_HEADER}\
             Rogue Scout\t0\t3\t271\t1\t200\n\
             Rogue Scout\t100\t3\t271\t1\t100\n\
             Rogue Scout\t0\t7\t271\t1\t100\n\
             Unknown\t100\t8\t270\t1\t100\n"
        ));
        // the classic row (200) is ignored: level 2 needs 100 × 2² × 3
        assert_eq!(mercenaries.level(3, 1200), Some(2));
        assert_eq!(mercenaries.level(7, 1200), None);
        assert_eq!(mercenaries.level(8, 1200), None);
        assert_eq!(mercenaries.level(1, 1200), None);
    }

    /// Header of the attribute tests: the columns that make the strength and dexterity.
    const ATTRIBUTES_HEADER: &str =
        "Hireling\tVersion\tId\tClass\tLevel\tStr\tStr/Lvl\tDex\tDex/Lvl\n";

    /// A rogue (`Id` 0) whose strength and dexterity are 35 (+10/8 per level) and 45 (+16/8)
    /// from level 3, 77 (+10/8) and 111 (+16/8) from level 36, like the first rogue of the
    /// game.
    fn rogue_attributes() -> Mercenaries {
        Mercenaries::parse(&format!(
            "{ATTRIBUTES_HEADER}\
             Rogue Scout\t100\t0\t271\t3\t35\t10\t45\t16\n\
             Rogue Scout\t100\t0\t271\t36\t77\t10\t111\t16\n"
        ))
    }

    /// Base attributes of a mercenary.
    fn attributes(strength: u32, dexterity: u32) -> Option<MercenaryAttributes> {
        Some(MercenaryAttributes {
            strength,
            dexterity,
        })
    }

    #[test]
    fn the_attributes_of_a_mercenary_grow_by_eighths_from_its_row() {
        let rogue = rogue_attributes();
        // the level of the row gives its values
        assert_eq!(rogue.attributes(0, 3), attributes(35, 45));
        // 35 + 10 × 4 / 8 = 40, 45 + 16 × 4 / 8 = 53
        assert_eq!(rogue.attributes(0, 7), attributes(40, 53));
        // the eighths are rounded down: 35 + 10 × 3 / 8 = 38.75
        assert_eq!(rogue.attributes(0, 6), attributes(38, 51));
        // the last row at or below the level: 77 + 10 × 10 / 8 = 89.5
        assert_eq!(rogue.attributes(0, 46), attributes(89, 131));
    }

    #[test]
    fn below_its_first_row_a_mercenary_has_the_values_of_that_row() {
        assert_eq!(rogue_attributes().attributes(0, 1), attributes(35, 45));
    }

    #[test]
    fn an_unknown_mercenary_has_no_attributes() {
        assert_eq!(rogue_attributes().attributes(1, 10), None);
    }

    /// Base attributes of the act 2 mercenaries of the reference characters, level 94: from
    /// the row of level 75 of their type, Eikar's (34, Hell: 173 + 14 × 19 / 8,
    /// 139 + 12 × 19 / 8) and Lydia's (11, Nightmare: same row).
    #[test]
    fn attributes_of_the_mercenaries_of_the_game() {
        let game = Mercenaries::game();
        assert_eq!(game.attributes(34, 94), attributes(206, 167));
        assert_eq!(game.attributes(11, 94), attributes(206, 167));
    }

    /// Levels of the act 2 mercenaries of the reference characters, from their type and
    /// experience (`backend/testdata/saves/`): Eikar's (34, Exp/Lvl 130 from level 75) and
    /// Lydia's (11, Exp/Lvl 120 from level 43, 120 from level 75).
    #[test]
    fn levels_of_the_mercenaries_of_the_game() {
        let game = Mercenaries::game();
        assert_eq!(game.level(34, 110_609_912), Some(94));
        assert_eq!(game.level(11, 100_734_770), Some(94));
        // first rogue of the game: 100, then 110 from level 36
        assert_eq!(game.level(0, 5_722_419), Some(36));
        assert_eq!(game.level(0, 5_722_420), Some(37));
        assert_eq!(game.level(39, u32::MAX), None);
    }

    /// Mercenary types of the game (3.4.95032): Eikar (34) is a desert mercenary of act 2 in
    /// Hell, Lydia (11) one of act 2 in Nightmare.
    #[test]
    fn mercenaries_of_the_game() {
        use MercenaryKind::{Barbarian, Desert, IronWolf, Rogue};
        let game = Mercenaries::game();
        let all: Vec<_> = (0..=39)
            .map(|id| {
                game.mercenary(id)
                    .map(|mercenary| (mercenary.kind, mercenary.class_id))
            })
            .collect();
        let rogue = Some((Rogue, Some(0)));
        let desert = Some((Desert, None));
        let iron_wolf = Some((IronWolf, None));
        let barbarian = Some((Barbarian, Some(4)));
        let mut expected = vec![rogue; 6];
        expected.extend([desert; 9]);
        expected.extend([iron_wolf; 9]);
        expected.extend([barbarian; 6]);
        expected.extend([desert; 6]);
        expected.extend([barbarian; 3]);
        expected.push(None);
        assert_eq!(all, expected);
        assert_eq!(
            game.mercenary(34).map(|mercenary| mercenary.kind),
            Some(Desert)
        );
        assert_eq!(
            game.mercenary(11).map(|mercenary| mercenary.kind),
            Some(Desert)
        );
    }
}
