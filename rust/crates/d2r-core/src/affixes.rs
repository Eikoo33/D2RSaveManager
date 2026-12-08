//! Affixes of the item names: magic prefixes and suffixes, rare names and low quality
//! names. Port of the matching part of the Java `GameData`.

use std::sync::LazyLock;

use d2r_save::txt_table::TxtTable;

/// Affixes of the game, parsed on first use.
static GAME_AFFIXES: LazyLock<Affixes> = LazyLock::new(|| {
    Affixes::parse(&AffixSources {
        magic_prefix: include_str!("../donnees/excel/magicprefix.txt"),
        magic_suffix: include_str!("../donnees/excel/magicsuffix.txt"),
        rare_prefix: include_str!("../donnees/excel/rareprefix.txt"),
        rare_suffix: include_str!("../donnees/excel/raresuffix.txt"),
        low_quality: include_str!("../donnees/excel/lowqualityitems.txt"),
    })
});

/// Texts of the affix files.
pub struct AffixSources<'a> {
    /// `magicprefix.txt`.
    pub magic_prefix: &'a str,
    /// `magicsuffix.txt`.
    pub magic_suffix: &'a str,
    /// `rareprefix.txt`.
    pub rare_prefix: &'a str,
    /// `raresuffix.txt`.
    pub rare_suffix: &'a str,
    /// `lowqualityitems.txt`.
    pub low_quality: &'a str,
}

/// Keys of the affix names, in the order of their files.
pub struct Affixes {
    magic_prefixes: Vec<String>,
    magic_suffixes: Vec<String>,
    /// Rare suffixes then rare prefixes.
    rare_affixes: Vec<String>,
    low_quality: Vec<String>,
}

impl Affixes {
    /// Affixes of the game, parsed on first use.
    pub fn game() -> &'static Affixes {
        &GAME_AFFIXES
    }

    /// Parses the affix files.
    pub fn parse(sources: &AffixSources<'_>) -> Affixes {
        Affixes {
            magic_prefixes: names(sources.magic_prefix),
            magic_suffixes: names(sources.magic_suffix),
            rare_affixes: [names(sources.rare_suffix), names(sources.rare_prefix)].concat(),
            low_quality: names(sources.low_quality),
        }
    }

    /// Key of the magic prefix saved as `id` (0: none), `None` if out of the table.
    pub fn magic_prefix_key(&self, id: i32) -> Option<&str> {
        magic_affix(&self.magic_prefixes, id)
    }

    /// Key of the magic suffix saved as `id` (0: none), `None` if out of the table.
    pub fn magic_suffix_key(&self, id: i32) -> Option<&str> {
        magic_affix(&self.magic_suffixes, id)
    }

    /// Key of the rare name affix saved as `id`: from 1, over the rare suffixes then the
    /// rare prefixes; `None` if out of the tables.
    pub fn rare_affix_key(&self, id: i32) -> Option<&str> {
        let index = usize::try_from(id).ok()?.checked_sub(1)?;
        self.rare_affixes.get(index).map(String::as_str)
    }

    /// Key of the low quality name saved as `id` (from 0), `None` if out of the table.
    pub fn low_quality_key(&self, id: i32) -> Option<&str> {
        self.low_quality
            .get(usize::try_from(id).ok()?)
            .map(String::as_str)
    }
}

/// Magic affix saved as `id` (0: none), `None` if out of the table.
fn magic_affix(affixes: &[String], id: i32) -> Option<&str> {
    let index = usize::try_from(id).ok().filter(|&index| index > 0)?;
    affixes.get(index).map(String::as_str)
}

/// Column `name` (any case) of each row of the table.
fn names(text: &str) -> Vec<String> {
    let table = TxtTable::parse(text);
    (0..table.size())
        .map(|row| table.get(row, "name").to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{AffixSources, Affixes};

    const NAMES: &str = "Name\nZero\nOne\nTwo\n";

    const EMPTY: AffixSources<'static> = AffixSources {
        magic_prefix: "",
        magic_suffix: "",
        rare_prefix: "",
        rare_suffix: "",
        low_quality: "",
    };

    fn affixes(sources: AffixSources<'_>) -> Affixes {
        Affixes::parse(&sources)
    }

    #[test]
    fn a_magic_prefix_from_1_to_the_last_row() {
        let affixes = affixes(AffixSources {
            magic_prefix: NAMES,
            ..EMPTY
        });
        assert_eq!(affixes.magic_prefix_key(0), None);
        assert_eq!(affixes.magic_prefix_key(1), Some("One"));
        assert_eq!(affixes.magic_prefix_key(2), Some("Two"));
        assert_eq!(affixes.magic_prefix_key(3), None);
        assert_eq!(affixes.magic_prefix_key(-1), None);
    }

    #[test]
    fn a_magic_suffix_from_1_to_the_last_row() {
        let affixes = affixes(AffixSources {
            magic_suffix: NAMES,
            ..EMPTY
        });
        assert_eq!(affixes.magic_suffix_key(0), None);
        assert_eq!(affixes.magic_suffix_key(1), Some("One"));
        assert_eq!(affixes.magic_suffix_key(2), Some("Two"));
        assert_eq!(affixes.magic_suffix_key(3), None);
        assert_eq!(affixes.magic_suffix_key(-1), None);
    }

    #[test]
    fn a_rare_affix_from_1_over_the_suffixes_then_the_prefixes() {
        let affixes = affixes(AffixSources {
            rare_suffix: "name\nbite\nscratch\n",
            rare_prefix: "name\nBeast\nEagle\n",
            ..EMPTY
        });
        assert_eq!(affixes.rare_affix_key(0), None);
        assert_eq!(affixes.rare_affix_key(1), Some("bite"));
        assert_eq!(affixes.rare_affix_key(2), Some("scratch"));
        assert_eq!(affixes.rare_affix_key(3), Some("Beast"));
        assert_eq!(affixes.rare_affix_key(4), Some("Eagle"));
        assert_eq!(affixes.rare_affix_key(5), None);
        assert_eq!(affixes.rare_affix_key(-1), None);
    }

    #[test]
    fn a_low_quality_name_from_0_to_the_last_row() {
        let affixes = affixes(AffixSources {
            low_quality: NAMES,
            ..EMPTY
        });
        assert_eq!(affixes.low_quality_key(0), Some("Zero"));
        assert_eq!(affixes.low_quality_key(2), Some("Two"));
        assert_eq!(affixes.low_quality_key(3), None);
        assert_eq!(affixes.low_quality_key(-1), None);
    }

    #[test]
    fn magic_affixes_of_the_game() {
        let affixes = Affixes::game();
        // "Archer's War Gauntlets of Alacrity" (golden of Lydia.d2s).
        assert_eq!(affixes.magic_prefix_key(435), Some("Archer's"));
        assert_eq!(affixes.magic_suffix_key(170), Some("of Alacrity"));
        // magicprefix.txt has 722 rows, magicsuffix.txt 786.
        assert_eq!(affixes.magic_prefix_key(0), None);
        assert_eq!(affixes.magic_prefix_key(1), Some("Sturdy"));
        assert_eq!(affixes.magic_prefix_key(721), Some("Breaching"));
        assert_eq!(affixes.magic_prefix_key(722), None);
        assert_eq!(affixes.magic_suffix_key(0), None);
        assert_eq!(affixes.magic_suffix_key(785), Some("of Apocalypse"));
        assert_eq!(affixes.magic_suffix_key(786), None);
    }

    #[test]
    fn rare_affixes_of_the_game() {
        let affixes = Affixes::game();
        // "Beast Master" (golden of Lydia.d2s): 155 suffixes, then the prefixes.
        assert_eq!(affixes.rare_affix_key(156), Some("Beast"));
        assert_eq!(affixes.rare_affix_key(146), Some("master"));
        assert_eq!(affixes.rare_affix_key(0), None);
        assert_eq!(affixes.rare_affix_key(1), Some("bite"));
        assert_eq!(affixes.rare_affix_key(201), Some("Corruption"));
        assert_eq!(affixes.rare_affix_key(202), None);
    }

    #[test]
    fn low_quality_names_of_the_game() {
        let affixes = Affixes::game();
        assert_eq!(affixes.low_quality_key(0), Some("Crude"));
        assert_eq!(affixes.low_quality_key(3), Some("Low Quality"));
        assert_eq!(affixes.low_quality_key(4), None);
        assert_eq!(affixes.low_quality_key(-1), None);
    }
}
