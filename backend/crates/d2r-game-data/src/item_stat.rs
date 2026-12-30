//! Stat carried by an item, as a save holds it.

/// Stat of an item: identifier, layer (parameter) and value.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemStat {
    /// Identifier (row of `itemstatcost.txt`).
    pub id: i32,
    /// Layer: parameter of the stat (skill, class…).
    pub layer: i32,
    /// Value, `Save Add` already subtracted.
    pub value: i32,
}
