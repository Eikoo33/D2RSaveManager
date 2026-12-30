//! Texts of the description tables of `d2r-game-data`, one per kind of game.

/// The text of the description table `$name` (`uniqueitems`, `sets`…) of the folder `$kind`
/// (`expansion` or `reign-of-the-warlock`) of `donnees/excel/`, embedded in the binary.
macro_rules! excel {
    ($kind:literal, $name:literal) => {
        include_str!(concat!(
            "../../d2r-game-data/donnees/excel/",
            $kind,
            "/",
            $name,
            ".txt"
        ))
    };
}

pub(crate) use excel;
