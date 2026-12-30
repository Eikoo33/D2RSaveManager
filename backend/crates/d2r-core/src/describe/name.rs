//! Name of an item: base, magic, rare, set, unique and runeword names, and the ear name.

use d2r_game_data::chronicle_sources::source_entry;
use d2r_game_data::language::Language;
use d2r_game_data::string_table::Entry;
use d2r_save::item::{CharmAffix, Item, QualityData, RareAffixes, RareName};

use super::item_describer::ItemDescriber;
use super::text_format::{format_name, plain};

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
                .own_name(item, base_raw, language)
                .unwrap_or_else(|| plain(base_raw)),
        }
    }

    /// Name given by the runeword or the quality, `None` to keep the name of the base.
    fn own_name(&self, item: &Item, base_raw: &str, language: Language) -> Option<String> {
        let named = |key: &str| plain(self.text(key, language));
        if item.flags.is_runeword() {
            return self
                .runewords
                .runeword(item.runeword_id?)
                .map(|runeword| named(&runeword.name_key));
        }
        match item.quality {
            QualityData::Unique { row } => self
                .uniques_and_sets
                .unique(row)
                .map(|unique| named(&unique.name_key)),
            QualityData::Set { row } => self
                .uniques_and_sets
                .set_item(row)
                .map(|set_item| named(&set_item.name_key)),
            QualityData::Magic { prefix, suffix } => {
                self.magic_name(prefix, suffix, base_raw, language)
            }
            QualityData::Rare(RareAffixes { name, .. })
            | QualityData::Crafted(RareAffixes { name, .. })
            | QualityData::Tempered(name) => self.rare_name(name, language),
            QualityData::Inferior { row } => self.affixes.low_quality_key(row?).map(|low| {
                format_name(
                    self.text("LowqualityFormat", language),
                    &[self.text(low, language), base_raw],
                )
            }),
            QualityData::Superior { .. } => Some(format_name(
                self.text("HiqualityFormat", language),
                &[self.text("Hiquality", language), base_raw],
            )),
            // a normal charm is named by its affix
            QualityData::Normal {
                charm_affix: Some(CharmAffix::Prefix(prefix)),
            } => self.magic_name(prefix, 0, base_raw, language),
            QualityData::Normal {
                charm_affix: Some(CharmAffix::Suffix(suffix)),
            } => self.magic_name(0, suffix, base_raw, language),
            QualityData::Normal { charm_affix: None } | QualityData::Unknown(_) => None,
        }
    }

    /// Name of a magic item from its prefix and suffix (0 or an empty key is absent), `None`
    /// without affix.
    fn magic_name(
        &self,
        prefix: u16,
        suffix: u16,
        base_raw: &str,
        language: Language,
    ) -> Option<String> {
        let affix = |key: Option<&'a str>| {
            key.filter(|key| !key.is_empty())
                .map(|key| self.affix_text(key, language))
        };
        let prefix = affix(self.affixes.magic_prefix_key(prefix));
        let suffix = affix(self.affixes.magic_suffix_key(suffix));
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
    fn rare_name(&self, name: RareName, language: Language) -> Option<String> {
        let affix = |id: u8| {
            self.affixes
                .rare_affix_key(id)
                .map(|key| self.affix_text(key, language))
        };
        let first = affix(name.first);
        let second = affix(name.second);
        (first.is_some() || second.is_some()).then(|| {
            format_name(
                self.text("RareFormat", language),
                &[first.unwrap_or_default(), second.unwrap_or_default()],
            )
        })
    }

    /// Text of the magic or rare affix `key` in `language`, the key itself if unknown.
    fn affix_text(&self, key: &'a str, language: Language) -> &'a str {
        self.affix_entry(key)
            .map_or(key, |entry| entry.text(language))
    }

    /// Entry of the magic or rare affix `key`: from the texts of the items, else from the names
    /// of the monsters, characters and objects (the texts of `GhoulRI`, `scarab` or `Tainted`
    /// are only in `monsters.json`). `None` if neither has the key.
    fn affix_entry(&self, key: &str) -> Option<&'a Entry> {
        self.strings.entry(key).or_else(|| source_entry(key))
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::affixes::{AffixSources, Affixes};
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_game_data::string_table::StringTable;
    use d2r_save::item::{
        CharmAffix, FLAG_EAR, FLAG_RUNEWORD, Item, ItemFlags, QualityData, RareAffixes, RareName,
    };
    use d2r_test_tag::tag;

    use crate::describe::item_describer::ItemDescriber;

    const NORMAL: QualityData = QualityData::Normal { charm_affix: None };
    const SUPERIOR: QualityData = QualityData::Superior { row: 0 };

    /// Item of the code and quality data, the other fields at their default values.
    fn item(code: &str, quality: QualityData) -> Item {
        Item {
            code: code.to_owned(),
            quality,
            ..Item::new(0)
        }
    }

    /// Names of `item` in English and in French.
    fn names(item: &Item) -> (String, String) {
        let describer = ItemDescriber::game(GameKind::Warlock);
        (describer.name(item, En), describer.name(item, Fr))
    }

    fn pair(en: &str, fr: &str) -> (String, String) {
        (en.to_owned(), fr.to_owned())
    }

    /// Magic `Cap` (`[fs]Coiffe`) with these affixes.
    fn magic_cap(prefix: u16, suffix: u16) -> Item {
        item("cap", QualityData::Magic { prefix, suffix })
    }

    /// Whether the affix `key` has no text in English or in French.
    fn lacks_a_text(describer: &ItemDescriber<'_>, key: &str) -> bool {
        describer
            .affix_entry(key)
            .is_none_or(|entry| [&entry.en, &entry.fr].contains(&&String::new()))
    }

    // magicprefix.txt: 3 Glorious, 9 empty name; magicsuffix.txt: 170 of Alacrity, 4 empty name
    const GLORIOUS: u16 = 3;
    const EMPTY_PREFIX: u16 = 9;
    const OF_ALACRITY: u16 = 170;
    const EMPTY_SUFFIX: u16 = 4;

    #[tag(unit)]
    #[test]
    fn a_normal_item_is_named_by_its_base() {
        assert_eq!(names(&item("hlm", NORMAL)), pair("Helm", "Heaume"));
    }

    #[tag(unit)]
    #[test]
    fn a_runeword_is_named_by_its_runeword_whatever_its_quality() {
        let spirit = Item {
            flags: ItemFlags::new(FLAG_RUNEWORD),
            runeword_id: Some(20635),
            ..item("lsd", SUPERIOR)
        };
        assert_eq!(names(&spirit), pair("Spirit", "Esprit"));
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_runeword_is_named_by_its_base_whatever_its_quality() {
        let unknown = Item {
            flags: ItemFlags::new(FLAG_RUNEWORD),
            runeword_id: Some(181),
            ..item("lsd", SUPERIOR)
        };
        assert_eq!(names(&unknown), pair("Long Sword", "Rapière"));
    }

    #[tag(unit)]
    #[test]
    fn a_unique_is_named_by_its_row() {
        let harlequin_crest = item("uap", QualityData::Unique { row: 248 });
        assert_eq!(
            names(&harlequin_crest),
            pair("Harlequin Crest", "Cimier arlequin")
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_unique_is_named_by_its_base() {
        let unknown = item("uap", QualityData::Unique { row: 9999 });
        assert_eq!(names(&unknown), pair("Shako", "Shako"));
    }

    #[tag(unit)]
    #[test]
    fn a_set_item_is_named_by_its_row() {
        let icy_clutch = item("xtg", QualityData::Set { row: 92 });
        assert_eq!(
            names(&icy_clutch),
            pair("M'avina's Icy Clutch", "Étreinte glacée de M’avina")
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_set_item_is_named_by_its_base() {
        let unknown = item("xtg", QualityData::Set { row: 9999 });
        assert_eq!(
            names(&unknown),
            pair("Battle Gauntlets", "Gantelets de bataille")
        );
    }

    #[tag(unit)]
    #[test]
    fn a_magic_item_with_both_affixes_agrees_with_a_feminine_base() {
        assert_eq!(
            names(&magic_cap(GLORIOUS, OF_ALACRITY)),
            pair("Glorious Cap of Alacrity", "Coiffe glorieuse d’alacrité")
        );
    }

    #[tag(unit)]
    #[test]
    fn a_magic_item_with_a_prefix_only_agrees_with_its_base() {
        assert_eq!(
            names(&magic_cap(GLORIOUS, 0)),
            pair("Glorious Cap", "Coiffe glorieuse")
        );
        let helm = item(
            "hlm",
            QualityData::Magic {
                prefix: GLORIOUS,
                suffix: 0,
            },
        );
        assert_eq!(names(&helm), pair("Glorious Helm", "Heaume glorieux"));
    }

    #[tag(unit)]
    #[test]
    fn a_magic_item_with_a_suffix_only() {
        assert_eq!(
            names(&magic_cap(0, OF_ALACRITY)),
            pair("Cap of Alacrity", "Coiffe d’alacrité")
        );
    }

    #[tag(unit)]
    #[test]
    fn a_magic_item_without_affix_is_named_by_its_base() {
        assert_eq!(names(&magic_cap(0, 0)), pair("Cap", "Coiffe"));
        assert_eq!(names(&magic_cap(9999, 9999)), pair("Cap", "Coiffe"));
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn the_prefix_tainted_of_the_expansion_is_named_by_its_text() {
        // magicprefix.txt: 707 is Tainted in the Expansion, a key that only monsters.json has,
        // and TaintedAffix in Reign of the Warlock
        let names = |kind| {
            let describer = ItemDescriber::game(kind);
            let cap = magic_cap(707, 0);
            (describer.name(&cap, En), describer.name(&cap, Fr))
        };
        assert_eq!(
            names(GameKind::Expansion),
            pair("Tainted Cap", "Coiffe Corrompu")
        );
        assert_eq!(
            names(GameKind::Warlock),
            pair("Tainted Cap", "Coiffe corrompue")
        );
    }

    #[tag(unit)]
    #[test]
    fn every_magic_affix_of_the_game_has_a_text_in_english_and_in_french() {
        for kind in [GameKind::Warlock, GameKind::Expansion] {
            let describer = ItemDescriber::game(kind);
            let prefixes: Vec<&str> = (1..=u16::MAX)
                .map_while(|id| describer.affixes.magic_prefix_key(id))
                .collect();
            let suffixes: Vec<&str> = (1..=u16::MAX)
                .map_while(|id| describer.affixes.magic_suffix_key(id))
                .collect();
            // the rows of the two tables but their first one: the id 0 is no affix
            assert_eq!((prefixes.len(), suffixes.len()), (721, 785), "{kind:?}");
            let without_text: Vec<&str> = [prefixes, suffixes]
                .concat()
                .into_iter()
                // a row without name is an absent affix
                .filter(|key| !key.is_empty())
                .filter(|key| lacks_a_text(&describer, key))
                .collect();
            assert_eq!(without_text, [""; 0], "{kind:?}");
        }
    }

    /// Rare cap named by these rare affixes (156 Beast, 146 master, 0 none), without other
    /// affix.
    fn rare(first: u8, second: u8) -> Item {
        item("cap", QualityData::Rare(rare_affixes(first, second)))
    }

    fn rare_affixes(first: u8, second: u8) -> RareAffixes {
        RareAffixes {
            name: RareName { first, second },
            prefixes: [None; 3],
            suffixes: [None; 3],
        }
    }

    #[tag(unit)]
    #[test]
    fn a_rare_crafted_or_tempered_item_is_named_by_its_two_affixes() {
        // the other affixes do not name the item
        let affixes = RareAffixes {
            prefixes: [Some(1), None, Some(2)],
            suffixes: [Some(3), Some(4), None],
            ..rare_affixes(156, 146)
        };
        for data in [
            QualityData::Rare(affixes),
            QualityData::Crafted(affixes),
            QualityData::Tempered(affixes.name),
        ] {
            assert_eq!(
                names(&item("cap", data)),
                pair("Beast Master", "Maître de la bête"),
                "{data:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_rare_affix_that_only_the_names_of_the_monsters_have_is_named_by_its_text() {
        // raresuffix.txt: 25 crusher, 139 scarab; rareprefix.txt: 160 GhoulRI, 173 Wraithra,
        // 184 Fiendra
        for (id, en, fr) in [
            (25, "Crusher", "Broyeur"),
            (139, "Scarab", "Scarabée"),
            (160, "Ghoul", "Goule"),
            (173, "Wraith", "Spectre"),
            (184, "Fiend", "Fiel"),
        ] {
            assert_eq!(names(&rare(id, 0)), pair(en, fr), "{id}");
        }
    }

    #[tag(unit)]
    #[test]
    fn every_rare_affix_of_the_game_has_a_text_in_english_and_in_french() {
        for kind in [GameKind::Warlock, GameKind::Expansion] {
            let describer = ItemDescriber::game(kind);
            let keys: Vec<&str> = (1..=u8::MAX)
                .map_while(|id| describer.affixes.rare_affix_key(id))
                .collect();
            // the 155 rows of raresuffix.txt, then the 46 of rareprefix.txt
            assert_eq!(keys.len(), 201, "{kind:?}");
            let without_text: Vec<&str> = keys
                .into_iter()
                .filter(|key| lacks_a_text(&describer, key))
                .collect();
            assert_eq!(without_text, [""; 0], "{kind:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_rare_affix_takes_its_text_from_the_item_strings_first() {
        let strings = StringTable::parse(&[
            r#"[{"id":1,"Key":"RareFormat","enUS":"%0 %1","frFR":"%0 %1"},
                {"id":2,"Key":"scarab","enUS":"Item text","frFR":"Texte d’objet"}]"#,
        ]);
        let describer = ItemDescriber {
            strings: &strings,
            ..ItemDescriber::game(GameKind::Warlock)
        };
        // raresuffix.txt: 139 scarab, a key that monsters.json has too
        assert_eq!(describer.name(&rare(139, 0), En), "Item text");
        assert_eq!(describer.name(&rare(139, 0), Fr), "Texte d’objet");
    }

    #[tag(unit)]
    #[test]
    fn a_rare_affix_without_text_is_named_by_its_key() {
        let affixes = Affixes::parse(&AffixSources {
            magic_prefix: "",
            magic_suffix: "",
            rare_prefix: "",
            rare_suffix: "name\nUnknownAffix\n",
            low_quality: "",
            automagic: "",
        });
        let describer = ItemDescriber {
            affixes: &affixes,
            ..ItemDescriber::game(GameKind::Warlock)
        };
        assert_eq!(describer.name(&rare(1, 0), Fr), "UnknownAffix");
    }

    #[tag(unit)]
    #[test]
    fn a_missing_rare_affix_leaves_an_empty_text() {
        assert_eq!(names(&rare(0, 146)), pair("Master", "Maître"));
        assert_eq!(names(&rare(156, 0)), pair("Beast", "de la bête"));
    }

    #[tag(unit)]
    #[test]
    fn a_rare_item_without_affix_is_named_by_its_base() {
        assert_eq!(names(&rare(0, 0)), pair("Cap", "Coiffe"));
    }

    #[tag(unit)]
    #[test]
    fn an_inferior_item_agrees_its_low_quality_name() {
        let crude = item("cap", QualityData::Inferior { row: Some(0) });
        assert_eq!(names(&crude), pair("Crude Cap", "Coiffe primitive"));
        let low_quality = item("hlm", QualityData::Inferior { row: Some(3) });
        assert_eq!(
            names(&low_quality),
            pair("Low Quality Helm", "Heaume de faible qualité")
        );
    }

    #[tag(unit)]
    #[test]
    fn an_inferior_item_without_low_quality_name_is_named_by_its_base() {
        let unknown = item("cap", QualityData::Inferior { row: Some(4) });
        assert_eq!(names(&unknown), pair("Cap", "Coiffe"));
    }

    #[tag(unit)]
    #[test]
    fn an_item_without_its_row_is_named_by_its_base() {
        // an inferior item bought from the player has no row
        assert_eq!(
            names(&item("cap", QualityData::Inferior { row: None })),
            pair("Cap", "Coiffe")
        );
        let runeword = Item {
            flags: ItemFlags::new(FLAG_RUNEWORD),
            ..item("lsd", SUPERIOR)
        };
        assert_eq!(names(&runeword), pair("Long Sword", "Rapière"));
    }

    #[tag(unit)]
    #[test]
    fn a_superior_item_agrees_with_its_base() {
        assert_eq!(
            names(&item("cap", SUPERIOR)),
            pair("Superior Cap", "Coiffe supérieure")
        );
        assert_eq!(
            names(&item("hbt", SUPERIOR)),
            pair("Superior Greaves", "Grèves supérieures")
        );
    }

    #[tag(unit)]
    #[test]
    fn a_normal_charm_is_named_by_its_magic_affix() {
        let charm = |charm_affix| item("cm1", QualityData::Normal { charm_affix });
        assert_eq!(
            names(&charm(Some(CharmAffix::Prefix(GLORIOUS)))),
            pair("Glorious Small Charm", "Charme mineur glorieux")
        );
        assert_eq!(
            names(&charm(Some(CharmAffix::Suffix(OF_ALACRITY)))),
            pair("Small Charm of Alacrity", "Charme mineur d’alacrité")
        );
        assert_eq!(
            names(&charm(Some(CharmAffix::Prefix(0)))),
            pair("Small Charm", "Charme mineur")
        );
        assert_eq!(names(&charm(None)), pair("Small Charm", "Charme mineur"));
    }

    #[tag(unit)]
    #[test]
    fn an_item_of_unknown_quality_is_named_by_its_base() {
        assert_eq!(
            names(&item("cm1", QualityData::Unknown(12))),
            pair("Small Charm", "Charme mineur")
        );
    }

    #[tag(unit)]
    #[test]
    fn an_ear_is_named_by_its_character_base_and_level() {
        let ear = Item {
            flags: ItemFlags::new(FLAG_EAR),
            ear_name: Some("Lydia".to_owned()),
            ear_level: 42,
            ..item("ear", NORMAL)
        };
        assert_eq!(
            names(&ear),
            pair("Lydia — Ear (42)", "Lydia — Oreille (42)")
        );
    }
}
