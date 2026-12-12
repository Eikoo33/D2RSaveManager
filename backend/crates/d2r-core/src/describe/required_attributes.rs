//! Strength and dexterity required to use an item, computed as the game does: the requirement
//! of its base, changed by its requirement percent (truncated toward 0; that of its socketed
//! items counted, their stats joining those of their holder), 10 less when it is ethereal,
//! at least 0, then the highest with those of its socketed items.

use d2r_save::item::Item;

/// Points an ethereal item requires less, in strength and in dexterity.
const ETHEREAL_REDUCTION: i32 = 10;

// itemstatcost.txt
const ITEM_REQ_PERCENT: i32 = 91;

/// Strength or dexterity required to use `item`, `None` without requirement: `base` (that of
/// its base, `reqstr` or `reqdex`) and `socketed` (those of its socketed items) already known.
pub(super) fn required_attribute(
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
