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
        for row in 0..table.size() {
            if table.get_int(row, "Version") != EXPANSION {
                continue;
            }
            let Some(kind) = kind(table.get(row, "Class")) else {
                continue;
            };
            let code = table.get(row, "equivalentcharclass");
            by_id
                .entry(table.get_int(row, "Id"))
                .or_insert_with(|| MercenaryDef {
                    kind,
                    class_id: class_id(code),
                });
        }
        Mercenaries { by_id }
    }

    /// Mercenary type `mercenary_type` (`Character.mercenary_type`), `None` if unknown.
    pub fn mercenary(&self, mercenary_type: u16) -> Option<&MercenaryDef> {
        self.by_id.get(&i32::from(mercenary_type))
    }
}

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
    use super::{Mercenaries, MercenaryDef, MercenaryKind};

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
