//! Strength and dexterity required to use an item, computed as the game does: the requirement
//! of its base, changed by its requirement percent (truncated toward 0; that of its runeword
//! and of the jewels, gems and runes in its sockets counted, their stats joining those of
//! their holder), 10 less when it is ethereal, at least 0, then the highest with those of its
//! socketed items. The description of an item (`DescribedItem.strength_req` /
//! `dexterity_req`), the warnings of the equipment (`placement::equipment`) and the items that
//! count for their wearer (`placement::attributes`) all read them here.

use d2r_save::item::Item;

use super::item_describer::ItemDescriber;
use crate::placement::attributes::given_stats;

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

/// Strength and dexterity required to use `item`, its base, those of its socketed items and
/// the stats of its gems and runes read in the tables of `describer`.
///
/// # Panics
///
/// If the code of the item or of a socketed item is unknown: the reading refuses such an item.
pub(crate) fn required_attributes(describer: ItemDescriber<'_>, item: &Item) -> RequiredAttributes {
    let base = describer
        .codec
        .item(&item.code)
        .expect("base of a read item");
    let percent = given_stats(describer, item)
        .filter(|stat| stat.id == ITEM_REQ_PERCENT)
        .map(|stat| stat.value)
        .sum();
    let socketed: Vec<RequiredAttributes> = item
        .socketed
        .iter()
        .map(|child| required_attributes(describer, child))
        .collect();
    RequiredAttributes {
        strength: required_attribute(
            item,
            base.required_strength,
            percent,
            socketed.iter().filter_map(|child| child.strength),
        ),
        dexterity: required_attribute(
            item,
            base.required_dexterity,
            percent,
            socketed.iter().filter_map(|child| child.dexterity),
        ),
    }
}

/// Strength or dexterity required to use `item`, `None` without requirement: `base` (that of
/// its base, `reqstr` or `reqdex`), `percent` (its requirement percent) and `socketed` (those
/// of its socketed items) already known.
fn required_attribute(
    item: &Item,
    base: u32,
    percent: i32,
    socketed: impl IntoIterator<Item = i32>,
) -> Option<i32> {
    let base = i32::try_from(base).expect("requirement of a base of the game");
    let mut required = base + base * percent / 100;
    if item.flags.is_ethereal() {
        required -= ETHEREAL_REDUCTION;
    }
    Some(socketed.into_iter().fold(required, i32::max)).filter(|&required| required > 0)
}
