use std::collections::BTreeSet;

use d2r_game_data::codec_sources::CodecSources;
use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind::{self, Expansion, Warlock};
use d2r_game_data::language::Language::{self, En, Fr};
use d2r_game_data::runewords::Runewords;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_game_data::string_table::StringTable;
use d2r_game_data::uniques_and_sets::UniquesAndSets;
use d2r_save::item::{FLAG_RUNEWORD, Item, ItemFlags, QualityData};
use d2r_test_tag::tag;

use super::{
    Catalogue, CatalogueEntry, CatalogueTables, EntryKind, Localized, TABLES_CATALOGUE,
    UniqueFamily,
};
use crate::describe::item_describer::ItemDescriber;

const ITEM_TYPES: &str = "Code\tEquiv1\tEquiv2\n\
                          weap\t\t\nswor\tweap\t\nhelm\t\t\nchar\t\t\nlcha\tchar\t\n\
                          ring\t\t\nrune\t\t\nmisc\t\t\n";
const WEAPONS: &str = "code\ttype\tnamestr\tquest\nlsd\tswor\tlsd\t0\nhst\tswor\thst\t10\n";
const ARMOR: &str = "code\ttype\tnamestr\ncap\thelm\tcap\n";
const MISC: &str = "code\ttype\tnamestr\ncm3\tlcha\tcm3\nrin\tring\trin\n\
                    r02\trune\tr02\nr01\trune\tr01\nkey\tmisc\tkey\n";
const UNIQUES: &str = "index\t*ID\tcode\tdisableChronicle\n\
                       Lightsabre\t259\tlsd\t\n\
                       Harlequin Crest\t248\tcap\t\n\
                       Azurewrath\t29\tlsd\t1\n\
                       Cold Rupture\t401\tcm3\t1\n\
                       Gore Ripper\t295\t\t1\n\
                       Nameless\t300\t\t\n\
                       The Stone of Jordan\t122\trin\t\n\
                       Horadric Staff\t125\thst\t\n";
const SET_ITEMS: &str = "index\t*ID\tset\titem\tdisableChronicle\n\
                         Civerb's Ward\t0\tCiverb's Vestments\tcap\t\n\
                         Warlord's Conquest\t127\tWarlord's Glory\tcap\t1\n\
                         Unknown Base\t3\tCiverb's Vestments\txxx\t\n\
                         Quest Base\t4\tCiverb's Vestments\thst\t\n";
const SETS: &str = "index\tname\nCiverb's Vestments\tCiverbs\n";
const RUNES: &str = "Name\tcomplete\tRune1\tRune2\n\
                     Runeword1\t1\tr02\tr01\nRuneword2\t\t\t\n";
const STRINGS: &str = r#"[
    {"id":1,"Key":"Harlequin Crest","enUS":"Harlequin Crest","frFR":"Crête d'arlequin"},
    {"id":2,"Key":"Civerbs","enUS":"Civerb's Vestments","frFR":"Habits de Civerb"},
    {"id":3,"Key":"r01","enUS":"El Rune","frFR":"[fs]Rune El"},
    {"id":20507,"Key":"Runeword1","enUS":"Ancients' Pledge","frFR":"Anathème des Anciens"},
    {"id":20508,"Key":"Runeword2","enUS":"Armageddon","frFR":""}]"#;

/// Catalogue of the small tables above.
fn catalogue() -> Catalogue {
    let codec = CodecTables::parse(&CodecSources {
        itemstatcost: "Stat\n",
        itemtypes: ITEM_TYPES,
        weapons: WEAPONS,
        armor: ARMOR,
        misc: MISC,
    });
    let strings = StringTable::parse(&[STRINGS]);
    let skills = SkillsAndClasses::game(GameKind::Warlock);
    Catalogue::build(&CatalogueTables {
        uniques_and_sets: &UniquesAndSets::parse(UNIQUES, SET_ITEMS, SETS, skills),
        codec: &codec,
        runewords: &Runewords::parse(RUNES, &strings, skills),
        strings: &strings,
    })
}

fn keys(catalogue: &Catalogue) -> Vec<&str> {
    catalogue
        .entries()
        .iter()
        .map(|entry| entry.key.as_str())
        .collect()
}

/// The same text in every language.
fn everywhere(text: &str) -> Localized {
    localized(text, text)
}

fn localized(en: &str, fr: &str) -> Localized {
    Localized([(En, en.to_owned()), (Fr, fr.to_owned())].into())
}

#[tag(unit)]
#[test]
fn the_uniques_and_set_items_by_identifier_then_the_runes_by_code_then_the_runewords() {
    assert_eq!(
        keys(&catalogue()),
        [
            "unique:122",
            "unique:248",
            "unique:259",
            "unique:401",
            "set:0",
            "rune:r01",
            "rune:r02",
            "runeword:ancients' pledge",
        ]
    );
}

#[tag(unit)]
#[test]
fn a_row_the_chronicle_leaves_out_is_left_out_unless_its_base_is_a_charm() {
    let catalogue = catalogue();
    // Azurewrath and Warlord's Conquest are left out, Cold Rupture is a charm
    assert!(catalogue.entry("unique:29").is_none());
    assert!(catalogue.entry("set:127").is_none());
    assert!(catalogue.entry("unique:401").is_some());
}

#[tag(unit)]
#[test]
fn a_row_without_a_known_base_is_left_out() {
    let catalogue = catalogue();
    assert!(catalogue.entry("unique:300").is_none());
    assert!(catalogue.entry("set:3").is_none());
}

#[tag(unit)]
#[test]
fn a_row_whose_base_is_a_quest_item_is_left_out() {
    let catalogue = catalogue();
    // the Horadric Staff and a set item on its base
    assert!(catalogue.entry("unique:125").is_none());
    assert!(catalogue.entry("set:4").is_none());
}

#[tag(unit)]
#[test]
fn a_runeword_the_game_does_not_make_is_left_out() {
    assert!(catalogue().entry("runeword:armageddon").is_none());
}

#[tag(unit)]
#[test]
fn an_entry_by_its_key() {
    let catalogue = catalogue();
    assert_eq!(
        catalogue.entry("unique:248"),
        Some(&CatalogueEntry {
            key: "unique:248".to_owned(),
            name_key: "Harlequin Crest".to_owned(),
            name: localized("Harlequin Crest", "Crête d'arlequin"),
            code: Some("cap".to_owned()),
            kind: EntryKind::Unique {
                id: 248,
                family: UniqueFamily::Armour,
                item_type: "helm".to_owned(),
            },
        })
    );
    assert_eq!(
        catalogue.entry("set:0"),
        Some(&CatalogueEntry {
            key: "set:0".to_owned(),
            name_key: "Civerb's Ward".to_owned(),
            name: everywhere("Civerb's Ward"),
            code: Some("cap".to_owned()),
            kind: EntryKind::SetItem {
                id: 0,
                set_key: "Civerb's Vestments".to_owned(),
                set_name: localized("Civerb's Vestments", "Habits de Civerb"),
            },
        })
    );
    assert_eq!(
        catalogue.entry("rune:r01"),
        Some(&CatalogueEntry {
            key: "rune:r01".to_owned(),
            name_key: "r01".to_owned(),
            name: localized("El Rune", "Rune El"),
            code: Some("r01".to_owned()),
            kind: EntryKind::Rune,
        })
    );
    assert_eq!(
        catalogue.entry("runeword:ancients' pledge"),
        Some(&CatalogueEntry {
            key: "runeword:ancients' pledge".to_owned(),
            name_key: "Runeword1".to_owned(),
            name: localized("Ancients' Pledge", "Anathème des Anciens"),
            code: None,
            kind: EntryKind::Runeword {
                name_id: 20507,
                runes: vec!["r02".to_owned(), "r01".to_owned()],
            },
        })
    );
    assert_eq!(catalogue.entry("unique:1"), None);
}

#[tag(unit)]
#[test]
fn a_unique_is_in_the_family_of_its_base() {
    let catalogue = catalogue();
    let family = |key| match catalogue.entry(key).map(|entry| &entry.kind) {
        Some(EntryKind::Unique { family, .. }) => Some(*family),
        _ => None,
    };
    assert_eq!(family("unique:259"), Some(UniqueFamily::Weapons));
    assert_eq!(family("unique:248"), Some(UniqueFamily::Armour));
    assert_eq!(family("unique:122"), Some(UniqueFamily::JewelleryAndCharms));
    assert_eq!(family("unique:401"), Some(UniqueFamily::JewelleryAndCharms));
}

/// Key of the catalogue of Reign of the Warlock for `item`, described in `language`.
fn game_key(item: &Item, language: Language) -> Option<&'static str> {
    kind_key(Warlock, item, language)
}

/// Key of the catalogue of the kind of game `kind` for `item`, described in `language`.
fn kind_key(kind: GameKind, item: &Item, language: Language) -> Option<&'static str> {
    let described = ItemDescriber::game(kind).describe_item(item, 50, language);
    Catalogue::game(kind).key_of(&described, language)
}

fn item(code: &str, quality: QualityData) -> Item {
    Item {
        code: code.to_owned(),
        quality,
        ..Item::new(0)
    }
}

const NORMAL: QualityData = QualityData::Normal { charm_affix: None };

#[tag(unit)]
#[test]
fn the_key_of_a_described_item() {
    let harlequin_crest = item("uap", QualityData::Unique { row: 248 });
    assert_eq!(game_key(&harlequin_crest, En), Some("unique:248"));
    let mavinas_icy_clutch = item("xtg", QualityData::Set { row: 92 });
    assert_eq!(game_key(&mavinas_icy_clutch, Fr), Some("set:92"));
    assert_eq!(game_key(&item("r33", NORMAL), En), Some("rune:r33"));
    let spirit = Item {
        flags: ItemFlags::new(FLAG_RUNEWORD),
        runeword_id: Some(20635),
        ..item("lsd", NORMAL)
    };
    // the runeword is found by its name in the language of the description
    assert_eq!(game_key(&spirit, En), Some("runeword:spirit"));
    assert_eq!(game_key(&spirit, Fr), Some("runeword:spirit"));
}

#[tag(unit)]
#[test]
fn an_item_the_catalogue_does_not_hold_has_no_key() {
    // a plain helm, a gem, Azurewrath, Warlord's Conquest, an unknown runeword
    assert_eq!(game_key(&item("cap", NORMAL), En), None);
    assert_eq!(game_key(&item("gpy", NORMAL), En), None);
    assert_eq!(
        game_key(&item("crs", QualityData::Unique { row: 29 }), En),
        None
    );
    assert_eq!(
        game_key(&item("hgl", QualityData::Set { row: 127 }), En),
        None
    );
    let unknown = Item {
        flags: ItemFlags::new(FLAG_RUNEWORD),
        runeword_id: Some(181),
        ..item("lsd", NORMAL)
    };
    assert_eq!(game_key(&unknown, En), None);
}

/// Key of the catalogue of the kind of game `kind` for `item`, as saved, without describing it.
fn saved_key(kind: GameKind, item: &Item) -> Option<&'static str> {
    let describer = ItemDescriber::game(kind);
    Catalogue::game(kind).key_of_saved(item, describer.uniques_and_sets, describer.runewords)
}

/// A runeword item saved with the runeword `runeword_id`, on the base `code`.
fn saved_runeword(code: &str, runeword_id: Option<u16>) -> Item {
    Item {
        flags: ItemFlags::new(FLAG_RUNEWORD),
        runeword_id,
        ..item(code, NORMAL)
    }
}

#[tag(unit)]
#[test]
fn the_key_of_a_saved_item_is_the_key_of_its_description() {
    let items = [
        // Harlequin Crest, Azurewrath (left out), a unique row the tables do not know
        (
            item("uap", QualityData::Unique { row: 248 }),
            Some("unique:248"),
        ),
        (item("crs", QualityData::Unique { row: 29 }), None),
        (
            item("r05", QualityData::Unique { row: 4000 }),
            Some("rune:r05"),
        ),
        // M'avina's Icy Clutch, Warlord's Conquest (left out), a set row the tables do not know
        (item("xtg", QualityData::Set { row: 92 }), Some("set:92")),
        (item("hgl", QualityData::Set { row: 127 }), None),
        (
            item("r06", QualityData::Set { row: 4000 }),
            Some("rune:r06"),
        ),
        // Spirit, Coven, an unknown runeword, a runeword item without its identifier
        (saved_runeword("lsd", Some(20635)), Some("runeword:spirit")),
        (saved_runeword("cap", Some(27650)), Some("runeword:coven")),
        (saved_runeword("lsd", Some(181)), None),
        (saved_runeword("r01", None), None),
        // a rune, a gem, a plain helm
        (item("r33", NORMAL), Some("rune:r33")),
        (item("gpy", NORMAL), None),
        (item("cap", NORMAL), None),
    ];
    for (item, expected) in &items {
        assert_eq!(saved_key(Warlock, item), *expected, "{item:?}");
        for kind in [Expansion, Warlock] {
            for language in Language::ALL {
                assert_eq!(
                    saved_key(kind, item),
                    kind_key(kind, item, language),
                    "{kind:?} {language:?} {item:?}"
                );
            }
        }
    }
    // Coven only exists in Reign of the Warlock
    assert_eq!(
        saved_key(Expansion, &saved_runeword("cap", Some(27650))),
        None
    );
}

/// Identifiers of the entries of the catalogue of the game tables whose kind `id` gives one.
fn tables_ids(id: impl Fn(&EntryKind) -> Option<i32>) -> BTreeSet<i32> {
    TABLES_CATALOGUE
        .entries()
        .iter()
        .filter_map(|entry| id(&entry.kind))
        .collect()
}

fn unique_id(kind: &EntryKind) -> Option<i32> {
    match kind {
        EntryKind::Unique { id, .. } => Some(*id),
        _ => None,
    }
}

fn set_item_id(kind: &EntryKind) -> Option<i32> {
    match kind {
        EntryKind::SetItem { id, .. } => Some(*id),
        _ => None,
    }
}

/// Number of uniques, set items, runes and runewords of the catalogue of `kind`.
fn counts(kind: GameKind) -> [usize; 4] {
    let entries = Catalogue::game(kind).entries();
    let count = |kind: fn(&EntryKind) -> bool| entries.iter().filter(|e| kind(&e.kind)).count();
    [
        count(|kind| matches!(kind, EntryKind::Unique { .. })),
        count(|kind| matches!(kind, EntryKind::SetItem { .. })),
        count(|kind| matches!(kind, EntryKind::Rune)),
        count(|kind| matches!(kind, EntryKind::Runeword { .. })),
    ]
}

#[tag(unit)]
#[test]
fn the_catalogue_of_reign_of_the_warlock_counts_409_uniques_135_set_items_33_runes_and_99_runewords()
 {
    assert_eq!(counts(Warlock), [409, 135, 33, 99]);
}

#[tag(unit)]
#[test]
fn the_catalogue_of_the_expansion_counts_385_uniques_127_set_items_33_runes_and_94_runewords() {
    assert_eq!(counts(Expansion), [385, 127, 33, 94]);
}

#[tag(unit)]
#[test]
fn the_catalogue_of_each_kind_of_game_leaves_out_the_list_of_the_other_kind() {
    let expansion = Catalogue::game(Expansion);
    let warlock = Catalogue::game(Warlock);
    // what only exists in Reign of the Warlock, the latent and renewed sunder charms included
    for key in [
        "unique:408",
        "unique:419",
        "unique:425",
        "unique:426",
        "unique:437",
        "set:132",
        "set:139",
        "runeword:coven",
    ] {
        assert!(expansion.entry(key).is_none(), "{key}");
        assert!(warlock.entry(key).is_some(), "{key}");
    }
    // what only exists in the Expansion: the original sunder charms
    for key in ["unique:401", "unique:406"] {
        assert!(expansion.entry(key).is_some(), "{key}");
        assert!(warlock.entry(key).is_none(), "{key}");
    }
    // the rest is the catalogue of the tables, in the same order
    for catalogue in [expansion, warlock] {
        let tables_keys: Vec<&str> = keys(&TABLES_CATALOGUE)
            .into_iter()
            .filter(|key| catalogue.entry(key).is_some())
            .collect();
        assert_eq!(keys(catalogue), tables_keys);
    }
    // Coven is not found in the Expansion, Spirit is
    let runeword = |runeword_id| Item {
        flags: ItemFlags::new(FLAG_RUNEWORD),
        runeword_id: Some(runeword_id),
        ..item("cap", NORMAL)
    };
    assert_eq!(kind_key(Expansion, &runeword(27650), En), None);
    assert_eq!(
        kind_key(Warlock, &runeword(27650), En),
        Some("runeword:coven")
    );
    assert_eq!(
        kind_key(Expansion, &runeword(20635), Fr),
        Some("runeword:spirit")
    );
    // an original Cold Rupture is only found in the Expansion
    let cold_rupture = item("cm3", QualityData::Unique { row: 401 });
    assert_eq!(kind_key(Expansion, &cold_rupture, En), Some("unique:401"));
    assert_eq!(kind_key(Warlock, &cold_rupture, En), None);
}

#[tag(unit)]
#[test]
fn a_runeword_entry_gives_its_runes_in_order() {
    let runes = |key| match Catalogue::game(Warlock).entry(key).map(|entry| &entry.kind) {
        Some(EntryKind::Runeword { runes, .. }) => runes.join(" "),
        _ => String::new(),
    };
    // Spirit: Tal Thul Ort Amn
    assert_eq!(runes("runeword:spirit"), "r07 r10 r09 r11");
    // Enigma: Jah Ith Ber
    assert_eq!(runes("runeword:enigma"), "r31 r06 r30");
}

#[tag(unit)]
#[test]
fn the_catalogue_of_the_tables_leaves_out_the_quest_items_and_what_the_chronicle_leaves_out_but_the_twelve_charms()
 {
    let tables = UniquesAndSets::game(GameKind::Warlock);
    let left_out_uniques: BTreeSet<i32> = tables
        .uniques()
        .iter()
        .map(|unique| unique.id)
        .filter(|id| !tables_ids(unique_id).contains(id))
        .collect();
    // Azurewrath, Constricting Ring, Darkfear, the nine uniques without a base and the six
    // on a quest item: the Amulet of the Viper, the Staff of Kings, the Horadric Staff, the
    // Hell Forge Hammer, Khalim's Flail and Khalim's Will
    assert_eq!(
        left_out_uniques,
        [
            29, 123, 124, 125, 126, 127, 128, 263, 295, 303, 305, 318, 339, 346, 352, 362, 372, 377
        ]
        .into()
    );
    let left_out_set_items: BTreeSet<i32> = tables
        .set_items()
        .iter()
        .map(|item| item.id)
        .filter(|id| !tables_ids(set_item_id).contains(id))
        .collect();
    // Warlord's Glory
    assert_eq!(left_out_set_items, [127, 128, 129, 130, 131].into());
    // the six sunder charms and their crafted versions
    let uniques = tables_ids(unique_id);
    for id in [401, 402, 403, 404, 405, 406, 427, 433, 434, 435, 436, 437] {
        assert!(uniques.contains(&id), "unique {id}");
    }
}

#[tag(unit)]
#[test]
fn the_catalogue_of_the_expansion_leaves_out_what_the_chronicle_of_reign_of_the_warlock_leaves_out()
{
    // the tables of the Expansion have no `disableChronicle` column: they leave nothing out
    let tables = UniquesAndSets::game(Expansion);
    assert!(
        tables
            .uniques()
            .iter()
            .all(|unique| !unique.chronicle_disabled)
    );
    assert!(
        tables
            .set_items()
            .iter()
            .all(|item| !item.chronicle_disabled)
    );
    // Azurewrath, Constricting Ring, Darkfear and Warlord's Glory have a base in the Expansion,
    // but the game does not drop them: its catalogue leaves them out, as Reign of the Warlock
    let catalogue = Catalogue::game(Expansion);
    for id in [29, 263, 346] {
        assert!(
            tables
                .unique(id)
                .is_some_and(|unique| !unique.code.is_empty())
        );
        assert!(catalogue.entry(&format!("unique:{id}")).is_none(), "{id}");
    }
    for id in 127..=131 {
        assert!(
            tables
                .set_item(id)
                .is_some_and(|item| !item.code.is_empty())
        );
        assert!(catalogue.entry(&format!("set:{id}")).is_none(), "{id}");
    }
    // every entry of the catalogue of the Expansion is a row of its own tables, on the same base
    for entry in catalogue.entries() {
        let code = match &entry.kind {
            EntryKind::Unique { id, .. } => tables.unique(id_of(*id)).map(|unique| &unique.code),
            EntryKind::SetItem { id, .. } => tables.set_item(id_of(*id)).map(|item| &item.code),
            EntryKind::Rune | EntryKind::Runeword { .. } => entry.code.as_ref(),
        };
        assert_eq!(code, entry.code.as_ref(), "{}", entry.key);
    }
}

/// The row `id` of a unique or a set item, as a save holds it.
fn id_of(id: i32) -> u16 {
    u16::try_from(id).expect("a row of the tables")
}

#[tag(unit)]
#[test]
fn the_game_catalogue_names_its_entries_and_their_sets() {
    let catalogue = Catalogue::game(Warlock);
    let entry = |key| catalogue.entry(key).expect("an entry");
    assert_eq!(entry("unique:248").name.text(Fr), "Cimier arlequin");
    assert_eq!(entry("rune:r33").name.text(Fr), "Rune Zod");
    assert_eq!(entry("runeword:spirit").name.text(Fr), "Esprit");
    let EntryKind::SetItem { set_name, .. } = &entry("set:92").kind else {
        panic!("a set item");
    };
    assert_eq!(set_name.text(En), "M'avina's Battle Hymn");
}

#[tag(unit)]
#[test]
fn the_keys_of_the_game_catalogues_and_the_names_of_their_runewords_are_unique() {
    for (kind, runewords) in [(Warlock, 99), (Expansion, 94)] {
        let catalogue = Catalogue::game(kind);
        assert_eq!(catalogue.by_key.len(), catalogue.entries().len());
        // each runeword with a name of its own in every language
        assert_eq!(
            catalogue.runewords_by_name.len(),
            runewords * Language::ALL.len()
        );
    }
}
