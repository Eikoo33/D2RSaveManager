//! The items whose base the tables of a kind of game know. A save can hold an item of a base that
//! its kind of game does not have.

use d2r_game_data::codec_tables::CodecTables;
use d2r_save::item::Item;

/// Whether `tables` know the base of `item` and those of the items socketed in it.
pub fn knows(tables: &CodecTables, item: &Item) -> bool {
    tables.item(&item.code).is_some() && item.socketed.iter().all(|child| knows(tables, child))
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::CodecTables;
    use d2r_game_data::game_kind::GameKind;
    use d2r_save::item::Item;
    use d2r_test_tag::tag;

    use super::knows;

    #[tag(unit)]
    #[test]
    fn a_base_of_reign_of_the_warlock_only_is_unknown_to_the_expansion() {
        // the Crafted Sunder Charm is only in the tables of Reign of the Warlock
        let expansion = CodecTables::game(GameKind::Expansion);
        let warlock = CodecTables::game(GameKind::Warlock);
        let item = |code: &str, socketed: Vec<Item>| Item {
            code: code.to_owned(),
            socketed,
            ..Item::new(0)
        };
        let charm = item("cs2", Vec::new());
        let sword_with = |child: &Item| item("lsd", vec![item("r01", Vec::new()), child.clone()]);
        assert!(!knows(expansion, &charm));
        assert!(knows(warlock, &charm));
        // an item socketed with it is unknown too
        assert!(!knows(expansion, &sword_with(&charm)));
        assert!(knows(warlock, &sword_with(&charm)));
        assert!(knows(expansion, &sword_with(&item("r02", Vec::new()))));
    }
}
