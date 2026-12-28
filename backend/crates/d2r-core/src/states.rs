//! The states of the game (`states.txt`): what a skill puts on the one it reaches. Two states of
//! the same group (`group`) exclude each other: the last one replaces the other.

use std::collections::HashMap;

use d2r_save::txt_table::TxtTable;

use crate::game_mode::GameKind;
use crate::per_kind::{PerKind, excel};

/// Table of each kind of game, parsed on first use.
static GAME_TABLE: PerKind<States> = PerKind::new(
    || States::parse(excel!("expansion", "states")),
    || States::parse(excel!("reign-of-the-warlock", "states")),
);

/// The states of a kind of game.
pub struct States {
    /// The group of each state that has one, by name (`state`).
    groups: HashMap<String, u32>,
}

impl States {
    /// Table of the kind of game `kind`, parsed on first use.
    pub fn game(kind: GameKind) -> &'static States {
        GAME_TABLE.get(kind)
    }

    /// Parses the text of `states.txt`.
    pub fn parse(states: &str) -> States {
        let table = TxtTable::parse(states);
        let groups = (0..table.size())
            .map(|row| {
                let group = table.get_number(row, "group");
                (table.get(row, "state").to_owned(), group)
            })
            .filter(|&(_, group)| group != 0)
            .collect();
        States { groups }
    }

    /// The group of the state named `name` (`state`), `None` for a state without a group and for
    /// an unknown one.
    pub fn group(&self, name: &str) -> Option<u32> {
        self.groups.get(name).copied()
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::States;
    use crate::game_mode::GameKind;

    #[tag(unit)]
    #[test]
    fn a_state_has_the_group_of_its_row() {
        let states = States::parse("state\tgroup\nfade\t2\nshout\t\nenchant\t0\n");
        assert_eq!(states.group("fade"), Some(2));
        for without in ["shout", "enchant", "unknown"] {
            assert_eq!(states.group(without), None, "{without}");
        }
    }

    /// A changed group shows here: it changes the skills that exclude each other.
    #[tag(unit)]
    #[test]
    fn the_states_of_a_group_are_these() {
        let expansion = [
            ("bear", 3),
            ("bonearmor", 1),
            ("chillingarmor", 1),
            ("confuse", 8),
            ("delerium", 3),
            ("fade", 2),
            ("feralrage", 3),
            ("frozenarmor", 1),
            ("justhit", 1),
            ("markbear", 4),
            ("markwolf", 5),
            ("maul", 3),
            ("monsterset", 3),
            ("quickness", 2),
            ("shiverarmor", 1),
            ("wolf", 3),
        ];
        let warlock = [
            ("consume", 9),
            ("hexbane", 6),
            ("hexbanedebuff", 7),
            ("hexpurge", 6),
            ("hexpurgedebuff", 7),
            ("hexsiphon", 6),
            ("hexsiphondebuff", 7),
            ("mindbarrier", 1),
            ("psychicward", 1),
            ("sigilrancor", 8),
        ];
        for (kind, more) in [
            (GameKind::Expansion, &[][..]),
            (GameKind::Warlock, &warlock[..]),
        ] {
            let groups = States::game(kind).groups.iter();
            let mut groups: Vec<(&str, u32)> = groups
                .map(|(state, &group)| (state.as_str(), group))
                .collect();
            groups.sort_unstable();
            let mut expected = [&expansion[..], more].concat();
            expected.sort_unstable();
            assert_eq!(groups, expected, "{kind:?}");
        }
    }
}
