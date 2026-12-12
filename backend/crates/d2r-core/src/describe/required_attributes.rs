//! Strength and dexterity required to use an item, computed as the game does: the requirement
//! of its base, changed by its requirement percent (truncated toward 0; that of its socketed
//! items counted, their stats joining those of their holder), 10 less when it is ethereal,
//! at least 0, then the highest with those of its socketed items. The description of an item
//! (`DescribedItem.strength_req` / `dexterity_req`) and the warnings of the equipment
//! (`placement::equipment`) both read them here.

use d2r_save::item::Item;

use crate::codec_tables::CodecTables;

/// Points an ethereal item requires less, in strength and in dexterity.
const ETHEREAL_REDUCTION: i32 = 10;

// itemstatcost.txt
const ITEM_REQ_PERCENT: i32 = 91;

/// Strength and dexterity an item requires, `None` without requirement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RequiredAttributes {
    /// Required strength.
    pub(crate) strength: Option<i32>,
    /// Required dexterity.
    pub(crate) dexterity: Option<i32>,
}

/// Strength and dexterity required to use `item`, its bases and those of its socketed items
/// read in `tables`.
///
/// # Panics
///
/// If the code of the item or of a socketed item is unknown: the reading refuses such an item.
pub(crate) fn required_attributes(tables: &CodecTables, item: &Item) -> RequiredAttributes {
    let base = tables.item(&item.code).expect("base of a read item");
    let socketed: Vec<RequiredAttributes> = item
        .socketed
        .iter()
        .map(|child| required_attributes(tables, child))
        .collect();
    RequiredAttributes {
        strength: required_attribute(
            item,
            base.required_strength,
            socketed.iter().filter_map(|child| child.strength),
        ),
        dexterity: required_attribute(
            item,
            base.required_dexterity,
            socketed.iter().filter_map(|child| child.dexterity),
        ),
    }
}

/// Strength or dexterity required to use `item`, `None` without requirement: `base` (that of
/// its base, `reqstr` or `reqdex`) and `socketed` (those of its socketed items) already known.
fn required_attribute(
    item: &Item,
    base: u32,
    socketed: impl IntoIterator<Item = i32>,
) -> Option<i32> {
    let base = i32::try_from(base).expect("requirement of a base of the game");
    let percent: i32 = item
        .stats
        .iter()
        .chain(&item.runeword_stats)
        .chain(item.socketed.iter().flat_map(|child| &child.stats))
        .filter(|stat| stat.id == ITEM_REQ_PERCENT)
        .map(|stat| stat.value)
        .sum();
    let mut required = base + base * percent / 100;
    if item.flags.is_ethereal() {
        required -= ETHEREAL_REDUCTION;
    }
    Some(socketed.into_iter().fold(required, i32::max)).filter(|&required| required > 0)
}
