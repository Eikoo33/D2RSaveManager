//! Affixes of the items: magic prefixes and suffixes (names and required levels), automatic
//! affixes (required levels), rare names and low quality names.

use d2r_save::txt_table::TxtTable;

use crate::game_mode::GameKind;
use crate::per_kind::{PerKind, excel};

/// The affix files of the folder `$kind` of `donnees/excel/`.
macro_rules! affix_sources {
    ($kind:literal) => {
        AffixSources {
            magic_prefix: excel!($kind, "magicprefix"),
            magic_suffix: excel!($kind, "magicsuffix"),
            rare_prefix: excel!($kind, "rareprefix"),
            rare_suffix: excel!($kind, "raresuffix"),
            low_quality: excel!($kind, "lowqualityitems"),
            automagic: excel!($kind, "automagic"),
        }
    };
}

/// Affixes of each kind of game, parsed on first use.
static GAME_AFFIXES: PerKind<Affixes> = PerKind::new(
    || Affixes::parse(&affix_sources!("expansion")),
    || Affixes::parse(&affix_sources!("reign-of-the-warlock")),
);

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
    /// `automagic.txt`.
    pub automagic: &'a str,
}

/// A magic affix: key of its name and required level (`levelreq`, 0 if empty).
struct MagicAffix {
    name: String,
    level_req: i32,
}

/// Affixes, in the order of their files.
pub struct Affixes {
    magic_prefixes: Vec<MagicAffix>,
    magic_suffixes: Vec<MagicAffix>,
    /// Required level of each automatic affix.
    automagic_levels: Vec<i32>,
    /// Rare suffixes then rare prefixes.
    rare_affixes: Vec<String>,
    low_quality: Vec<String>,
}

impl Affixes {
    /// Affixes of the kind of game `kind`, parsed on first use.
    pub fn game(kind: GameKind) -> &'static Affixes {
        GAME_AFFIXES.get(kind)
    }

    /// Parses the affix files.
    pub fn parse(sources: &AffixSources<'_>) -> Affixes {
        Affixes {
            magic_prefixes: magic_affixes(sources.magic_prefix),
            magic_suffixes: magic_affixes(sources.magic_suffix),
            automagic_levels: magic_affixes(sources.automagic)
                .into_iter()
                .map(|affix| affix.level_req)
                .collect(),
            rare_affixes: [names(sources.rare_suffix), names(sources.rare_prefix)].concat(),
            low_quality: names(sources.low_quality),
        }
    }

    /// Key of the magic prefix saved as `id` (0: none), `None` if out of the table.
    pub fn magic_prefix_key(&self, id: u16) -> Option<&str> {
        magic_affix(&self.magic_prefixes, id).map(|affix| affix.name.as_str())
    }

    /// Required level of the magic prefix saved as `id` (0: none), `None` if out of the
    /// table.
    pub fn magic_prefix_level(&self, id: u16) -> Option<i32> {
        magic_affix(&self.magic_prefixes, id).map(|affix| affix.level_req)
    }

    /// Key of the magic suffix saved as `id` (0: none), `None` if out of the table.
    pub fn magic_suffix_key(&self, id: u16) -> Option<&str> {
        magic_affix(&self.magic_suffixes, id).map(|affix| affix.name.as_str())
    }

    /// Required level of the magic suffix saved as `id` (0: none), `None` if out of the
    /// table.
    pub fn magic_suffix_level(&self, id: u16) -> Option<i32> {
        magic_affix(&self.magic_suffixes, id).map(|affix| affix.level_req)
    }

    /// Required level of the automatic affix saved as `id`: from 1, over the rows of
    /// `automagic.txt`; `None` if out of the table.
    pub fn automatic_affix_level(&self, id: u16) -> Option<i32> {
        let index = usize::from(id).checked_sub(1)?;
        self.automagic_levels.get(index).copied()
    }

    /// Key of the rare name affix saved as `id`: from 1, over the rare suffixes then the
    /// rare prefixes; `None` if out of the tables.
    pub fn rare_affix_key(&self, id: u8) -> Option<&str> {
        let index = usize::from(id).checked_sub(1)?;
        self.rare_affixes.get(index).map(String::as_str)
    }

    /// Key of the low quality name saved as `id` (from 0), `None` if out of the table.
    pub fn low_quality_key(&self, id: u8) -> Option<&str> {
        self.low_quality.get(usize::from(id)).map(String::as_str)
    }
}

/// Magic affix saved as `id` (0: none), `None` if out of the table.
fn magic_affix(affixes: &[MagicAffix], id: u16) -> Option<&MagicAffix> {
    if id == 0 {
        return None;
    }
    affixes.get(usize::from(id))
}

/// Column `name` and required level (`levelreq`) of each row of a magic affix table.
fn magic_affixes(text: &str) -> Vec<MagicAffix> {
    let table = TxtTable::parse(text);
    (0..table.size())
        .map(|row| MagicAffix {
            name: table.get(row, "name").to_owned(),
            level_req: table.get_int(row, "levelreq"),
        })
        .collect()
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
    use d2r_test_tag::tag;

    use super::{AffixSources, Affixes};
    use crate::game_mode::GameKind;

    const NAMES: &str = "Name\nZero\nOne\nTwo\n";

    const EMPTY: AffixSources<'static> = AffixSources {
        magic_prefix: "",
        magic_suffix: "",
        rare_prefix: "",
        rare_suffix: "",
        low_quality: "",
        automagic: "",
    };

    fn affixes(sources: AffixSources<'_>) -> Affixes {
        Affixes::parse(&sources)
    }

    #[tag(unit)]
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
    }

    #[tag(unit)]
    #[test]
    fn a_magic_affix_has_the_required_level_of_its_row_0_if_empty() {
        let table = "Name\tlevelreq\nZero\t5\nOne\t7\nTwo\t\n";
        let affixes = affixes(AffixSources {
            magic_prefix: table,
            magic_suffix: table,
            ..EMPTY
        });
        for level in [Affixes::magic_prefix_level, Affixes::magic_suffix_level] {
            assert_eq!(level(&affixes, 0), None);
            assert_eq!(level(&affixes, 1), Some(7));
            assert_eq!(level(&affixes, 2), Some(0));
            assert_eq!(level(&affixes, 3), None);
        }
    }

    #[tag(unit)]
    #[test]
    fn an_automatic_affix_from_1_over_the_rows() {
        let affixes = affixes(AffixSources {
            automagic: "Name\tlevelreq\nFirst\t15\nSecond\t30\n",
            ..EMPTY
        });
        assert_eq!(affixes.automatic_affix_level(0), None);
        assert_eq!(affixes.automatic_affix_level(1), Some(15));
        assert_eq!(affixes.automatic_affix_level(2), Some(30));
        assert_eq!(affixes.automatic_affix_level(3), None);
    }

    #[tag(unit)]
    #[test]
    fn automatic_affixes_of_the_game() {
        let affixes = Affixes::game(GameKind::Warlock);
        // Archer's: the +3 to Bow and Crossbow Skills of Lydia's Ice, saved as 3
        assert_eq!(affixes.automatic_affix_level(3), Some(45));
        // automagic.txt has 44 rows, the last one of Inferno
        assert_eq!(affixes.automatic_affix_level(44), Some(25));
        assert_eq!(affixes.automatic_affix_level(45), None);
    }

    #[tag(unit)]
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
    }

    #[tag(unit)]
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
    }

    #[tag(unit)]
    #[test]
    fn a_low_quality_name_from_0_to_the_last_row() {
        let affixes = affixes(AffixSources {
            low_quality: NAMES,
            ..EMPTY
        });
        assert_eq!(affixes.low_quality_key(0), Some("Zero"));
        assert_eq!(affixes.low_quality_key(2), Some("Two"));
        assert_eq!(affixes.low_quality_key(3), None);
    }

    #[tag(unit)]
    #[test]
    fn magic_affixes_of_the_game() {
        let affixes = Affixes::game(GameKind::Warlock);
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

    #[tag(unit)]
    #[test]
    fn rare_affixes_of_the_game() {
        let affixes = Affixes::game(GameKind::Warlock);
        // "Beast Master" (golden of Lydia.d2s): 155 suffixes, then the prefixes.
        assert_eq!(affixes.rare_affix_key(156), Some("Beast"));
        assert_eq!(affixes.rare_affix_key(146), Some("master"));
        assert_eq!(affixes.rare_affix_key(0), None);
        assert_eq!(affixes.rare_affix_key(1), Some("bite"));
        assert_eq!(affixes.rare_affix_key(201), Some("Corruption"));
        assert_eq!(affixes.rare_affix_key(202), None);
    }

    #[tag(unit)]
    #[test]
    fn low_quality_names_of_the_game() {
        let affixes = Affixes::game(GameKind::Warlock);
        assert_eq!(affixes.low_quality_key(0), Some("Crude"));
        assert_eq!(affixes.low_quality_key(3), Some("Low Quality"));
        assert_eq!(affixes.low_quality_key(4), None);
    }

    #[tag(unit)]
    #[test]
    fn each_kind_of_game_has_its_own_affixes() {
        // the prefix 707, of Reign of the Warlock only, is named differently in the Expansion
        let name = |kind| Affixes::game(kind).magic_prefix_key(707).map(str::to_owned);
        assert_eq!(name(GameKind::Expansion).as_deref(), Some("Tainted"));
        assert_eq!(name(GameKind::Warlock).as_deref(), Some("TaintedAffix"));
    }
}
