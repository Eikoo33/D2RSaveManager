//! API DTOs of the spare copies.

use serde::Serialize;

use crate::scan::items_dto::ItemRecord;

/// The copies that can be given away and those that would improve what is worn.
#[derive(Debug, PartialEq, Serialize)]
pub struct SpareItems {
    /// The stored copies better than a worn one, in the order of the names, then of the scan.
    pub better: Vec<BetterCopy>,
    /// The copies that can be given away, in the same order.
    pub spare: Vec<SpareItem>,
    /// Number of cells of the grids that the spare copies take.
    pub cells: u32,
}

/// A stored copy better than a worn one.
#[derive(Debug, PartialEq, Serialize)]
pub struct BetterCopy {
    /// The copy worn by a character that is not a mule, or by its mercenary.
    pub worn: ItemRecord,
    /// The better copy.
    pub stored: ItemRecord,
}

/// A copy that can be given away without losing anything.
#[derive(Debug, PartialEq, Serialize)]
pub struct SpareItem {
    /// The spare copy.
    pub copy: ItemRecord,
    /// The copy that makes it spare: alike, at least as good, and kept.
    pub kept: ItemRecord,
    /// Number of cells of a grid it takes: none when a mule or its mercenary wears it.
    pub cells: u32,
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{BetterCopy, SpareItem, SpareItems};
    use crate::scan::items_dto::tests::rune;

    #[tag(unit)]
    #[test]
    fn the_spare_items_are_written_with_the_names_of_the_api() {
        let items = SpareItems {
            better: vec![BetterCopy {
                worn: rune(),
                stored: rune(),
            }],
            spare: vec![SpareItem {
                copy: rune(),
                kept: rune(),
                cells: 4,
            }],
            cells: 4,
        };
        let rune = serde_json::to_string(&rune()).expect("serializable");
        assert_eq!(
            serde_json::to_string(&items).expect("serializable"),
            format!(
                r#"{{"better":[{{"worn":{rune},"stored":{rune}}}],"spare":[{{"copy":{rune},"kept":{rune},"cells":4}}],"cells":4}}"#
            )
        );
    }
}
