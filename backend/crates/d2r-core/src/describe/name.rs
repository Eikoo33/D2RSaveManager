//! Name of an item: base, magic, rare, set, unique and runeword names, and the ear name.

use d2r_save::item::{Item, Quality};

use super::item_describer::ItemDescriber;
use super::text_format::{format_name, plain};
use crate::language::Language;

impl<'a> ItemDescriber<'a> {
    /// Name of `item` in `language`: an ear is named by its character, its base and its level.
    ///
    /// # Panics
    ///
    /// If the code of the item is unknown: the reading refuses such an item.
    pub fn name(&self, item: &Item, language: Language) -> String {
        let base = self.codec.item(&item.code).expect("base of a read item");
        let base_raw = self.text(&base.name_key, language);
        match &item.ear_name {
            Some(character) => format!("{character} — {} ({})", plain(base_raw), item.ear_level),
            None => self
                .own_name(item, base.charm, base_raw, language)
                .unwrap_or_else(|| plain(base_raw)),
        }
    }

    /// Name given by the runeword or the quality, `None` to keep the name of the base.
    fn own_name(
        &self,
        item: &Item,
        charm: bool,
        base_raw: &str,
        language: Language,
    ) -> Option<String> {
        let named = |key: &str| plain(self.text(key, language));
        if item.flags.is_runeword() {
            return self
                .runewords
                .runeword(item.runeword_id?)
                .map(|runeword| named(&runeword.name_key));
        }
        match item.quality {
            Quality::Unique => self
                .uniques_and_sets
                .unique(item.file_index?)
                .map(|unique| named(&unique.name_key)),
            Quality::Set => self
                .uniques_and_sets
                .set_item(item.file_index?)
                .map(|set_item| named(&set_item.name_key)),
            Quality::Magic => self.magic_name(item, base_raw, language),
            Quality::Rare | Quality::Crafted | Quality::Tempered => self.rare_name(item, language),
            Quality::Inferior => self
                .affixes
                .low_quality_key(i32::from(item.file_index?))
                .map(|low| {
                    format_name(
                        self.text("LowqualityFormat", language),
                        &[self.text(low, language), base_raw],
                    )
                }),
            Quality::Superior => Some(format_name(
                self.text("HiqualityFormat", language),
                &[self.text("Hiquality", language), base_raw],
            )),
            // a normal charm is named by its affixes
            _ if charm => self.magic_name(item, base_raw, language),
            _ => None,
        }
    }

    /// Name of a magic item from its prefix and suffix (an empty key is absent), `None` without
    /// affix.
    fn magic_name(&self, item: &Item, base_raw: &str, language: Language) -> Option<String> {
        let affix = |key: Option<&'a str>| {
            key.filter(|key| !key.is_empty())
                .map(|key| self.text(key, language))
        };
        let prefix = affix(self.affixes.magic_prefix_key(item.magic_prefix));
        let suffix = affix(self.affixes.magic_suffix_key(item.magic_suffix));
        let (format, args) = match (prefix, suffix) {
            (Some(prefix), Some(suffix)) => ("MagicFormat", vec![prefix, base_raw, suffix]),
            (Some(prefix), None) => ("ItemNameMagicFormatPrefixOnly", vec![prefix, base_raw]),
            (None, Some(suffix)) => ("ItemNameMagicFormatSuffixOnly", vec![base_raw, suffix]),
            (None, None) => return None,
        };
        Some(format_name(self.text(format, language), &args))
    }

    /// Name of a rare, crafted or tempered item from its two affixes (a missing one is an empty
    /// text), `None` without affix.
    fn rare_name(&self, item: &Item, language: Language) -> Option<String> {
        let affix = |id| {
            self.affixes
                .rare_affix_key(id)
                .map(|key| self.text(key, language))
        };
        let first = affix(item.rare_name_1);
        let second = affix(item.rare_name_2);
        (first.is_some() || second.is_some()).then(|| {
            format_name(
                self.text("RareFormat", language),
                &[first.unwrap_or_default(), second.unwrap_or_default()],
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use d2r_save::item::{FLAG_EAR, FLAG_RUNEWORD, Item, ItemFlags, Quality};

    use crate::describe::item_describer::ItemDescriber;
    use crate::language::Language::{En, Fr};

    /// Item of the code and quality, the other fields at their default values.
    fn item(code: &str, quality: Quality) -> Item {
        Item {
            code: code.to_owned(),
            quality,
            ..Item::new(0)
        }
    }

    /// Names of `item` in English and in French.
    fn names(item: &Item) -> (String, String) {
        let describer = ItemDescriber::game();
        (describer.name(item, En), describer.name(item, Fr))
    }

    fn pair(en: &str, fr: &str) -> (String, String) {
        (en.to_owned(), fr.to_owned())
    }

    /// Magic `Cap` (`[fs]Coiffe`) with these affixes.
    fn magic_cap(prefix: i32, suffix: i32) -> Item {
        Item {
            magic_prefix: prefix,
            magic_suffix: suffix,
            ..item("cap", Quality::Magic)
        }
    }

    // magicprefix.txt: 3 Glorious, 9 empty name; magicsuffix.txt: 170 of Alacrity, 4 empty name
    const GLORIOUS: i32 = 3;
    const EMPTY_PREFIX: i32 = 9;
    const OF_ALACRITY: i32 = 170;
    const EMPTY_SUFFIX: i32 = 4;

    #[test]
    fn a_normal_item_is_named_by_its_base() {
        assert_eq!(names(&item("hlm", Quality::Normal)), pair("Helm", "Heaume"));
    }

    #[test]
    fn a_runeword_is_named_by_its_runeword_whatever_its_quality() {
        let spirit = Item {
            flags: ItemFlags::new(FLAG_RUNEWORD),
            runeword_id: Some(20635),
            ..item("lsd", Quality::Superior)
        };
        assert_eq!(names(&spirit), pair("Spirit", "Esprit"));
    }

    #[test]
    fn an_unknown_runeword_is_named_by_its_base_whatever_its_quality() {
        let unknown = Item {
            flags: ItemFlags::new(FLAG_RUNEWORD),
            runeword_id: Some(181),
            ..item("lsd", Quality::Superior)
        };
        assert_eq!(names(&unknown), pair("Long Sword", "Rapière"));
    }

    #[test]
    fn a_unique_is_named_by_its_row() {
        let harlequin_crest = Item {
            file_index: Some(248),
            ..item("uap", Quality::Unique)
        };
        assert_eq!(
            names(&harlequin_crest),
            pair("Harlequin Crest", "Cimier arlequin")
        );
    }

    #[test]
    fn an_unknown_unique_is_named_by_its_base() {
        let unknown = Item {
            file_index: Some(9999),
            ..item("uap", Quality::Unique)
        };
        assert_eq!(names(&unknown), pair("Shako", "Shako"));
    }

    #[test]
    fn a_set_item_is_named_by_its_row() {
        let icy_clutch = Item {
            file_index: Some(92),
            ..item("xtg", Quality::Set)
        };
        assert_eq!(
            names(&icy_clutch),
            pair("M'avina's Icy Clutch", "Étreinte glacée de M’avina")
        );
    }

    #[test]
    fn an_unknown_set_item_is_named_by_its_base() {
        let unknown = Item {
            file_index: Some(9999),
            ..item("xtg", Quality::Set)
        };
        assert_eq!(
            names(&unknown),
            pair("Battle Gauntlets", "Gantelets de bataille")
        );
    }

    #[test]
    fn a_magic_item_with_both_affixes_agrees_with_a_feminine_base() {
        assert_eq!(
            names(&magic_cap(GLORIOUS, OF_ALACRITY)),
            pair("Glorious Cap of Alacrity", "Coiffe glorieuse d’alacrité")
        );
    }

    #[test]
    fn a_magic_item_with_a_prefix_only_agrees_with_its_base() {
        assert_eq!(
            names(&magic_cap(GLORIOUS, 0)),
            pair("Glorious Cap", "Coiffe glorieuse")
        );
        let helm = Item {
            magic_prefix: GLORIOUS,
            ..item("hlm", Quality::Magic)
        };
        assert_eq!(names(&helm), pair("Glorious Helm", "Heaume glorieux"));
    }

    #[test]
    fn a_magic_item_with_a_suffix_only() {
        assert_eq!(
            names(&magic_cap(0, OF_ALACRITY)),
            pair("Cap of Alacrity", "Coiffe d’alacrité")
        );
    }

    #[test]
    fn a_magic_item_without_affix_is_named_by_its_base() {
        assert_eq!(names(&magic_cap(0, 0)), pair("Cap", "Coiffe"));
        assert_eq!(names(&magic_cap(9999, 9999)), pair("Cap", "Coiffe"));
    }

    #[test]
    fn an_affix_with_an_empty_name_is_absent() {
        assert_eq!(
            names(&magic_cap(EMPTY_PREFIX, OF_ALACRITY)),
            pair("Cap of Alacrity", "Coiffe d’alacrité")
        );
        assert_eq!(
            names(&magic_cap(GLORIOUS, EMPTY_SUFFIX)),
            pair("Glorious Cap", "Coiffe glorieuse")
        );
    }

    /// Item of the quality named by these rare affixes (156 Beast, 146 master, 0 none).
    fn rare(quality: Quality, first: i32, second: i32) -> Item {
        Item {
            rare_name_1: first,
            rare_name_2: second,
            ..item("cap", quality)
        }
    }

    #[test]
    fn a_rare_crafted_or_tempered_item_is_named_by_its_two_affixes() {
        for quality in [Quality::Rare, Quality::Crafted, Quality::Tempered] {
            assert_eq!(
                names(&rare(quality, 156, 146)),
                pair("Beast Master", "Maître de la bête")
            );
        }
    }

    #[test]
    fn a_missing_rare_affix_leaves_an_empty_text() {
        assert_eq!(
            names(&rare(Quality::Rare, 0, 146)),
            pair("Master", "Maître")
        );
        assert_eq!(
            names(&rare(Quality::Rare, 156, 0)),
            pair("Beast", "de la bête")
        );
    }

    #[test]
    fn a_rare_item_without_affix_is_named_by_its_base() {
        assert_eq!(names(&rare(Quality::Rare, 0, 0)), pair("Cap", "Coiffe"));
    }

    #[test]
    fn an_inferior_item_agrees_its_low_quality_name() {
        let crude = Item {
            file_index: Some(0),
            ..item("cap", Quality::Inferior)
        };
        assert_eq!(names(&crude), pair("Crude Cap", "Coiffe primitive"));
        let low_quality = Item {
            file_index: Some(3),
            ..item("hlm", Quality::Inferior)
        };
        assert_eq!(
            names(&low_quality),
            pair("Low Quality Helm", "Heaume de faible qualité")
        );
    }

    #[test]
    fn an_inferior_item_without_low_quality_name_is_named_by_its_base() {
        let unknown = Item {
            file_index: Some(4),
            ..item("cap", Quality::Inferior)
        };
        assert_eq!(names(&unknown), pair("Cap", "Coiffe"));
    }

    #[test]
    fn an_item_without_its_row_is_named_by_its_base() {
        // an inferior item bought from the player has no file index
        for quality in [Quality::Inferior, Quality::Unique, Quality::Set] {
            assert_eq!(
                names(&item("cap", quality)),
                pair("Cap", "Coiffe"),
                "{quality:?}"
            );
        }
        let runeword = Item {
            flags: ItemFlags::new(FLAG_RUNEWORD),
            ..item("lsd", Quality::Superior)
        };
        assert_eq!(names(&runeword), pair("Long Sword", "Rapière"));
    }

    #[test]
    fn a_superior_item_agrees_with_its_base() {
        assert_eq!(
            names(&item("cap", Quality::Superior)),
            pair("Superior Cap", "Coiffe supérieure")
        );
        assert_eq!(
            names(&item("hbt", Quality::Superior)),
            pair("Superior Greaves", "Grèves supérieures")
        );
    }

    #[test]
    fn a_normal_charm_is_named_by_its_magic_affixes() {
        let charm = Item {
            magic_prefix: GLORIOUS,
            ..item("cm1", Quality::Normal)
        };
        assert_eq!(
            names(&charm),
            pair("Glorious Small Charm", "Charme mineur glorieux")
        );
        assert_eq!(
            names(&item("cm1", Quality::Normal)),
            pair("Small Charm", "Charme mineur")
        );
    }

    #[test]
    fn the_affixes_of_another_normal_item_are_ignored() {
        let helm = Item {
            magic_prefix: GLORIOUS,
            magic_suffix: OF_ALACRITY,
            ..item("hlm", Quality::Normal)
        };
        assert_eq!(names(&helm), pair("Helm", "Heaume"));
    }

    #[test]
    fn an_ear_is_named_by_its_character_base_and_level() {
        let ear = Item {
            flags: ItemFlags::new(FLAG_EAR),
            ear_name: Some("Lydia".to_owned()),
            ear_level: 42,
            ..item("ear", Quality::Normal)
        };
        assert_eq!(
            names(&ear),
            pair("Lydia — Ear (42)", "Lydia — Oreille (42)")
        );
    }
}
