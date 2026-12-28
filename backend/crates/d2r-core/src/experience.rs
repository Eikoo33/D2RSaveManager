//! Experience of the characters (`experience.txt`): the experience that reaches each level, the
//! same for every class.

use std::collections::HashMap;

use d2r_save::txt_table::TxtTable;

use crate::game_mode::GameKind;
use crate::per_kind::{PerKind, excel};

/// Table of each kind of game, parsed on first use.
static GAME_TABLE: PerKind<Experience> = PerKind::new(
    || Experience::parse(excel!("expansion", "experience")),
    || Experience::parse(excel!("reign-of-the-warlock", "experience")),
);

/// The experience that reaches each level of a character.
pub struct Experience {
    /// Experience that reaches the level after the one of the row, by `Level`.
    by_level: HashMap<u8, u64>,
    /// Highest level (`Amazon` of the row `MaxLvl`).
    max_level: u8,
}

/// The experience that reaches a level of a character and the one that reaches the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelExperience {
    /// Experience that reaches the level.
    pub level_experience: u64,
    /// Experience that reaches the next level, `None` at the highest level.
    pub next_level_experience: Option<u64>,
}

impl Experience {
    /// Table of the kind of game `kind`, parsed on first use.
    pub fn game(kind: GameKind) -> &'static Experience {
        GAME_TABLE.get(kind)
    }

    /// Parses the text of `experience.txt`: the row `MaxLvl` gives the highest level, each
    /// other row `Level` the experience that reaches the level `Level + 1`. Every class has the
    /// same values, so only the column `Amazon` is read.
    pub fn parse(experience: &str) -> Experience {
        let table = TxtTable::parse(experience);
        let mut by_level = HashMap::new();
        let mut max_level = 0;
        for row in 0..table.size() {
            match table.get(row, "Level") {
                "MaxLvl" => max_level = table.get_number(row, "Amazon"),
                level => {
                    by_level.insert(
                        level.parse().unwrap_or_default(),
                        table.get_number(row, "Amazon"),
                    );
                }
            }
        }
        Experience {
            by_level,
            max_level,
        }
    }

    /// The experience that reaches `level` and the one that reaches the next level (`None` at
    /// the highest level); `None` for a level the table does not hold.
    pub fn level(&self, level: u8) -> Option<LevelExperience> {
        Some(LevelExperience {
            level_experience: self.reaching(level)?,
            next_level_experience: self.reaching(level + 1),
        })
    }

    /// Experience that reaches `level`: the value of the row of the level before; `None` for
    /// level 0 and above the highest level.
    fn reaching(&self, level: u8) -> Option<u64> {
        if level == 0 || level > self.max_level {
            return None;
        }
        self.by_level.get(&(level - 1)).copied()
    }
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{Experience, LevelExperience};
    use crate::game_mode::GameKind;

    #[tag(unit)]
    #[test]
    fn the_game_gives_the_experience_of_a_level_and_of_the_next_one() {
        let experience = Experience::game(GameKind::Warlock);
        assert_eq!(
            experience.level(1),
            Some(LevelExperience {
                level_experience: 0,
                next_level_experience: Some(500),
            })
        );
        assert_eq!(
            experience.level(2),
            Some(LevelExperience {
                level_experience: 500,
                next_level_experience: Some(1500),
            })
        );
        assert_eq!(
            experience.level(98),
            Some(LevelExperience {
                level_experience: 3_229_426_756,
                next_level_experience: Some(3_520_485_254),
            })
        );
        // the highest level of the table (`MaxLvl`) has no next level
        assert_eq!(
            experience.level(99),
            Some(LevelExperience {
                level_experience: 3_520_485_254,
                next_level_experience: None,
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_level_the_table_does_not_hold_has_no_experience() {
        let experience = Experience::game(GameKind::Warlock);
        assert_eq!(experience.level(0), None);
        assert_eq!(experience.level(100), None);
        assert_eq!(experience.level(u8::MAX), None);
    }

    #[tag(integration)]
    #[test]
    fn every_class_needs_the_same_experience() {
        // only the column `Amazon` is read: the other classes have the same values
        let text = include_str!("../donnees/excel/reign-of-the-warlock/experience.txt");
        for line in text.lines().skip(1) {
            let cells: Vec<&str> = line.split('\t').collect();
            assert!(cells[2..9].iter().all(|cell| *cell == cells[1]), "{line}");
        }
    }

    #[tag(unit)]
    #[test]
    fn each_kind_of_game_has_its_own_experience() {
        let level = |kind| Experience::game(kind).level(98);
        assert!(level(GameKind::Warlock).is_some());
        assert_eq!(level(GameKind::Expansion), level(GameKind::Warlock));
    }
}
