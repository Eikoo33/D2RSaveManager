//! The reference description (`describe_reference`) of every unique and set item: of the catalogue
//! of the collection, then of the whole tables, in both kinds of game.

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_core::describe::reference::{ReferenceItem, ReferenceSetBonus};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language::{self, En, Fr};
use d2r_test_tag::tag;

/// The keys of the unique and set items of the catalogue of `kind`.
fn catalogue_keys(kind: GameKind) -> Vec<String> {
    let entries = Catalogue::game(kind).entries().iter();
    let keys = entries.map(|entry| entry.key.clone());
    keys.filter(|key| key.starts_with("unique:") || key.starts_with("set:"))
        .collect()
}

/// The keys of the rows of `uniqueitems.txt` and of `setitems.txt` of `kind` that have a base.
fn table_keys(kind: GameKind) -> Vec<String> {
    let tables = ItemDescriber::game(kind).uniques_and_sets;
    let uniques = tables.uniques().into_iter();
    let set_items = tables.set_items().into_iter();
    uniques
        .filter(|row| !row.code.is_empty())
        .map(|row| format!("unique:{}", row.id))
        .chain(
            set_items
                .filter(|row| !row.code.is_empty())
                .map(|row| format!("set:{}", row.id)),
        )
        .collect()
}

fn describe(kind: GameKind, keys: &[String], language: Language) -> Vec<ReferenceItem> {
    let describer = ItemDescriber::game(kind);
    let describe = |key: &String| {
        let item = describer.describe_reference(key, language);
        item.unwrap_or_else(|error| panic!("{kind:?}: {error}"))
    };
    keys.iter().map(describe).collect()
}

/// What a list of descriptions holds.
#[derive(Debug, Default, PartialEq, Eq)]
struct Count {
    items: usize,
    /// Property lines.
    lines: usize,
    /// Property lines with a range.
    ranged: usize,
    sockets: usize,
    ethereal: usize,
    /// Properties not described, and the items that have some.
    undescribed: usize,
    partly_described: usize,
    /// Groups of set bonuses: of the item by number of pieces, of the item by given piece, of
    /// the set by number of pieces, of the full set.
    own: usize,
    with_a_piece: usize,
    partial: usize,
    full: usize,
    /// Lines of these groups.
    bonus_lines: usize,
}

fn count(items: &[ReferenceItem]) -> Count {
    let mut count = Count::default();
    for item in items {
        count.items += 1;
        count.lines += item.properties.len();
        let ranged = item.properties.iter().filter(|line| line.min.is_some());
        count.ranged += ranged.count();
        count.sockets += usize::from(item.sockets.is_some());
        count.ethereal += usize::from(item.ethereal);
        count.undescribed += item.undescribed;
        count.partly_described += usize::from(item.undescribed > 0);
        for bonus in &item.set_bonuses {
            assert!(!bonus.lines.is_empty(), "{}", item.base.key);
            count.bonus_lines += bonus.lines.len();
            match (bonus.own, bonus.full, bonus.pieces) {
                (true, false, Some(_)) => count.own += 1,
                (true, false, None) => count.with_a_piece += 1,
                (false, false, Some(_)) => count.partial += 1,
                (false, true, None) => count.full += 1,
                other => panic!("{}: {other:?}", item.base.key),
            }
        }
        // the order of the groups: the item, the set, the full set, by number of pieces
        let order = |bonus: &ReferenceSetBonus| (!bonus.own, bonus.full, bonus.pieces);
        assert!(
            item.set_bonuses.is_sorted_by_key(order),
            "{}",
            item.base.key
        );
        let lines = item.properties.iter().map(|line| &line.text);
        for text in lines.chain(item.set_bonuses.iter().flat_map(|bonus| &bonus.lines)) {
            // a skill or a monster without name is written `#<identifier>`
            assert!(!text.is_empty() && !text.contains('#'), "{}", item.base.key);
        }
    }
    count
}

#[tag(unit)]
#[test]
fn every_unique_and_set_item_of_the_catalogue_is_described() {
    for (kind, expected) in [
        (
            GameKind::Expansion,
            Count {
                items: 512,
                lines: 2810,
                ranged: 673,
                sockets: 25,
                ethereal: 4,
                undescribed: 11,
                partly_described: 11,
                own: 144,
                with_a_piece: 1,
                partial: 270,
                full: 127,
                bonus_lines: 1079,
            },
        ),
        (
            GameKind::Warlock,
            Count {
                items: 544,
                lines: 3010,
                ranged: 787,
                sockets: 26,
                ethereal: 4,
                undescribed: 52,
                partly_described: 27,
                own: 161,
                with_a_piece: 1,
                partial: 288,
                full: 135,
                bonus_lines: 1162,
            },
        ),
    ] {
        let keys = catalogue_keys(kind);
        let [english, french] = [En, Fr].map(|language| count(&describe(kind, &keys, language)));
        assert_eq!(english, french, "{kind:?}");
        assert_eq!(english, expected, "{kind:?}");
    }
}

#[tag(unit)]
#[test]
fn every_unique_and_set_item_of_the_tables_is_described() {
    for (kind, expected) in [
        (
            GameKind::Expansion,
            Count {
                items: 526,
                lines: 2855,
                ranged: 673,
                sockets: 25,
                ethereal: 4,
                undescribed: 11,
                partly_described: 11,
                own: 149,
                with_a_piece: 1,
                partial: 280,
                full: 132,
                bonus_lines: 1120,
            },
        ),
        (
            GameKind::Warlock,
            Count {
                items: 564,
                lines: 3067,
                ranged: 793,
                sockets: 26,
                ethereal: 4,
                undescribed: 52,
                partly_described: 27,
                own: 166,
                with_a_piece: 1,
                partial: 298,
                full: 140,
                bonus_lines: 1203,
            },
        ),
    ] {
        let described = describe(kind, &table_keys(kind), En);
        assert_eq!(count(&described), expected, "{kind:?}");
    }
}

#[tag(unit)]
#[test]
fn the_two_set_items_without_a_list_show_their_own_bonuses_among_their_properties() {
    for kind in GameKind::ALL {
        let describer = ItemDescriber::game(kind);
        let set_items = describer.uniques_and_sets.set_items().into_iter();
        let without_a_list: Vec<i32> = set_items
            .filter(|row| row.add_func == 0 && !row.own_bonuses.is_empty())
            .map(|row| row.id)
            .collect();
        assert_eq!(without_a_list, [2, 88], "{kind:?}");

        let lines = |key: &str, language| -> Vec<String> {
            let item = describer
                .describe_reference(key, language)
                .expect("its row");
            assert!(item.set_bonuses.iter().all(|bonus| !bonus.own), "{key}");
            assert_eq!(item.undescribed, 0, "{key}");
            item.properties.into_iter().map(|line| line.text).collect()
        };
        // Civerb's Cudgel: its maximum damage per level
        assert_eq!(
            lines("set:2", En),
            [
                "+(17-23) to Maximum Damage",
                "+1 to Maximum Damage Per Level",
                "+75 to Attack Rating",
            ],
            "{kind:?}"
        );
        assert_eq!(
            lines("set:2", Fr),
            [
                "+(17-23) aux dégâts max.",
                "+1 aux dégâts max. par niveau",
                "+75 au score d’attaque",
            ],
            "{kind:?}"
        );
        // Trang-Oul's Claws: their damage of the poison skills
        assert_eq!(
            lines("set:88", En),
            [
                "+2 to Curses (Necromancer Only)",
                "+20% Faster Cast Rate",
                "+25% to Poison Skill Damage",
                "+30 Defense",
                "Cold Resist +30%",
            ],
            "{kind:?}"
        );
        assert_eq!(
            lines("set:88", Fr),
            [
                "+2 en malédictions (Nécromancien uniquement)",
                "Vitesse de sort très rapide\u{a0}: +20%",
                "+25% aux dégâts de Poison",
                "+30 à la défense",
                "Résistance au Froid\u{a0}: +30%",
            ],
            "{kind:?}"
        );
    }
}
