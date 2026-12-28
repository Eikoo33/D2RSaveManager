//! A game table of each kind of game. The Expansion and Reign of the Warlock each have their own
//! tables (`donnees/excel/expansion/` and `donnees/excel/reign-of-the-warlock/`): a save is
//! described with the tables of its kind of game.

use std::sync::LazyLock;

use crate::game_mode::GameKind;

/// A table of each kind of game, each parsed on its first use.
pub(crate) struct PerKind<T> {
    expansion: LazyLock<T>,
    warlock: LazyLock<T>,
}

impl<T> PerKind<T> {
    /// The table of the Expansion, built by `expansion`, and the one of Reign of the Warlock,
    /// built by `warlock`.
    pub(crate) const fn new(expansion: fn() -> T, warlock: fn() -> T) -> Self {
        PerKind {
            expansion: LazyLock::new(expansion),
            warlock: LazyLock::new(warlock),
        }
    }

    /// The table of the kind of game `kind`.
    pub(crate) fn get(&self, kind: GameKind) -> &T {
        match kind {
            GameKind::Expansion => &self.expansion,
            GameKind::Warlock => &self.warlock,
        }
    }
}

/// The text of the description table `$name` (`uniqueitems`, `sets`…) of the folder `$kind`
/// (`expansion` or `reign-of-the-warlock`) of `donnees/excel/`, embedded in the binary.
macro_rules! excel {
    ($kind:literal, $name:literal) => {
        include_str!(concat!("../donnees/excel/", $kind, "/", $name, ".txt"))
    };
}

pub(crate) use excel;

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::PerKind;
    use crate::game_mode::GameKind;

    #[tag(unit)]
    #[test]
    fn each_kind_of_game_has_its_own_table() {
        // built at run time: a `static` would build it at compile time, out of the coverage
        let names: PerKind<&str> = PerKind::new(|| "expansion", || "rotw");
        assert_eq!(*names.get(GameKind::Expansion), "expansion");
        assert_eq!(*names.get(GameKind::Warlock), "rotw");
    }
}
