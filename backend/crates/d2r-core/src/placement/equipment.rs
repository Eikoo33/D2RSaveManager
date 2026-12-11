//! Body slots: whether an item can be equipped on a slot of a character. The slot must accept
//! the type of the item (`BodyLoc1`, `BodyLoc2` of `itemtypes.txt`) and be free, and the two
//! hands of a weapon set must follow the rules of the game (two-handed weapons, two weapons,
//! quivers). A class restriction and a base strength or dexterity below the requirement of
//! the base of the item do not block: they are warnings for the preview.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use d2r_save::character::Character;
use d2r_save::codec_tables::{ItemTypes, SOURCES_105};
use d2r_save::item::{Item, Mode};
use d2r_save::txt_table::TxtTable;

use crate::codec_tables::{CodecTables, ItemBase};
use crate::skills_and_classes::CLASS_CODES;

/// A body slot, numbered as in the saves (`Item.body_location`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// 1, `head`.
    Head = 1,
    /// 2, `neck`.
    Neck,
    /// 3, `tors`.
    Torso,
    /// 4, `rarm`.
    RightHand,
    /// 5, `larm`.
    LeftHand,
    /// 6, `rrin`.
    RightRing,
    /// 7, `lrin`.
    LeftRing,
    /// 8, `belt`.
    Belt,
    /// 9, `feet`.
    Feet,
    /// 10, `glov`.
    Gloves,
    /// 11, `rarm` of the other weapon set (expansion only).
    RightHandSwap,
    /// 12, `larm` of the other weapon set (expansion only).
    LeftHandSwap,
}

impl Slot {
    /// Every slot, in the order of their numbers.
    const ALL: [Slot; 12] = [
        Slot::Head,
        Slot::Neck,
        Slot::Torso,
        Slot::RightHand,
        Slot::LeftHand,
        Slot::RightRing,
        Slot::LeftRing,
        Slot::Belt,
        Slot::Feet,
        Slot::Gloves,
        Slot::RightHandSwap,
        Slot::LeftHandSwap,
    ];

    /// The slot of number `number` in the saves, `None` outside 1 to 12.
    pub fn from_number(number: u8) -> Option<Slot> {
        Self::ALL.get(usize::from(number).checked_sub(1)?).copied()
    }

    /// The other hand of the same weapon set, `None` for a slot that is not a hand.
    fn other_hand(self) -> Option<Slot> {
        match self {
            Slot::RightHand => Some(Slot::LeftHand),
            Slot::LeftHand => Some(Slot::RightHand),
            Slot::RightHandSwap => Some(Slot::LeftHandSwap),
            Slot::LeftHandSwap => Some(Slot::RightHandSwap),
            _ => None,
        }
    }

    /// A hand of the other weapon set.
    fn is_swap(self) -> bool {
        matches!(self, Slot::RightHandSwap | Slot::LeftHandSwap)
    }

    /// Code of the body location of the slot in `itemtypes.txt`; the slots 11 and 12 are
    /// the hands of the other weapon set.
    fn code(self) -> &'static str {
        match self {
            Slot::Head => "head",
            Slot::Neck => "neck",
            Slot::Torso => "tors",
            Slot::RightHand | Slot::RightHandSwap => "rarm",
            Slot::LeftHand | Slot::LeftHandSwap => "larm",
            Slot::RightRing => "rrin",
            Slot::LeftRing => "lrin",
            Slot::Belt => "belt",
            Slot::Feet => "feet",
            Slot::Gloves => "glov",
        }
    }
}

/// Who wears the item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wearer {
    /// The character.
    Character,
    /// Its mercenary.
    Mercenary,
}

/// Why an item cannot be equipped on a slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EquipRefusal {
    /// The base of the item is unknown.
    UnknownItem,
    /// The type of the item goes on no body slot (rune, potion…).
    NotEquippable,
    /// The slot does not accept the type of the item, which goes on `accepted`.
    WrongSlot {
        /// Slots that accept the item.
        accepted: Vec<Slot>,
    },
    /// The slot already holds an item.
    SlotTaken,
    /// A two-handed weapon needs the other hand of its set free (but for its quiver).
    NeedsBothHands,
    /// The class cannot hold two weapons (barbarian only) or two claws (assassin only).
    TwoWeaponsNotAllowed,
    /// Arrows go only with a bow, bolts only with a crossbow.
    QuiverMismatch,
    /// The slots 11 and 12 only exist for an expansion character.
    SwapSlotsNeedExpansion,
    /// Equipping the mercenary is not supported yet.
    MercenaryNotSupported,
}

/// What the preview shows without blocking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipWarning {
    /// The item is restricted to another class.
    Class {
        /// Class identifier of the item (`Character.class_id`).
        required_class_id: u8,
    },
    /// The base strength of the character is below the strength the base of the item needs.
    Strength {
        /// Strength the base of the item needs (`reqstr`).
        required: u32,
        /// Base strength of the character (`Character.strength`).
        actual: u32,
    },
    /// The base dexterity of the character is below the dexterity the base of the item needs.
    Dexterity {
        /// Dexterity the base of the item needs (`reqdex`).
        required: u32,
        /// Base dexterity of the character (`Character.dexterity`).
        actual: u32,
    },
}

/// Whether `item` can be equipped by `wearer` of `character` on `slot`, given the items the
/// character already wears; the warnings when it can.
pub fn check_equip(
    tables: &CodecTables,
    character: &Character,
    item: &Item,
    wearer: Wearer,
    slot: Slot,
) -> Result<Vec<EquipWarning>, EquipRefusal> {
    if wearer == Wearer::Mercenary {
        return Err(EquipRefusal::MercenaryNotSupported);
    }
    let base = tables.item(&item.code).ok_or(EquipRefusal::UnknownItem)?;
    let accepted = TYPES.slots(&base.type_code);
    if accepted.is_empty() {
        return Err(EquipRefusal::NotEquippable);
    }
    if !accepted.contains(&slot) {
        return Err(EquipRefusal::WrongSlot { accepted });
    }
    if worn_on(character, slot).is_some() {
        return Err(EquipRefusal::SlotTaken);
    }
    if slot.is_swap() && !character.expansion {
        return Err(EquipRefusal::SwapSlotsNeedExpansion);
    }
    let other_hand = slot
        .other_hand()
        .and_then(|hand| worn_on(character, hand))
        .and_then(|other| tables.item(&other.code));
    if let Some(other) = other_hand {
        check_hands(class_code(character.class_id), base, other)?;
    }
    let class = TYPES
        .class_id(&base.type_code)
        .filter(|&class_id| class_id != character.class_id)
        .map(|required_class_id| EquipWarning::Class { required_class_id });
    let strength =
        (character.strength < base.required_strength).then_some(EquipWarning::Strength {
            required: base.required_strength,
            actual: character.strength,
        });
    let dexterity =
        (character.dexterity < base.required_dexterity).then_some(EquipWarning::Dexterity {
            required: base.required_dexterity,
            actual: character.dexterity,
        });
    Ok([class, strength, dexterity].into_iter().flatten().collect())
}

/// Whether a class (code of `charstats.txt`, `None` if unknown) can hold `item` in one hand
/// of a weapon set and `other` in the other hand.
fn check_hands(class: Option<&str>, item: &ItemBase, other: &ItemBase) -> Result<(), EquipRefusal> {
    let quiver = TYPES
        .launchers(item)
        .map(|launchers| (launchers, other))
        .or_else(|| TYPES.launchers(other).map(|launchers| (launchers, item)));
    if let Some((launchers, weapon)) = quiver {
        return if launchers.contains(&weapon.type_code) {
            Ok(())
        } else {
            Err(EquipRefusal::QuiverMismatch)
        };
    }
    if [item, other].iter().any(|base| in_both_hands(class, base)) {
        return Err(EquipRefusal::NeedsBothHands);
    }
    let weapon = |base: &ItemBase| TYPES.weapons.contains(&base.type_code);
    let claw = |base: &ItemBase| TYPES.claws.contains(&base.type_code);
    if weapon(item) && weapon(other) {
        let allowed = match (claw(item), claw(other)) {
            (true, true) => class == Some(ASSASSIN),
            (false, false) => class == Some(BARBARIAN),
            _ => false,
        };
        if !allowed {
            return Err(EquipRefusal::TwoWeaponsNotAllowed);
        }
    }
    Ok(())
}

/// The weapon takes both hands of `class`: a barbarian holds a `1or2handed` sword in one.
fn in_both_hands(class: Option<&str>, base: &ItemBase) -> bool {
    base.two_handed && !(base.one_or_two_handed && class == Some(BARBARIAN))
}

/// Code of the barbarian class, the only one that holds two weapons.
const BARBARIAN: &str = "bar";
/// Code of the assassin class, the only one that holds two claws.
const ASSASSIN: &str = "ass";

/// Code of the class `class_id` (`Character.class_id`), `None` if unknown.
fn class_code(class_id: u8) -> Option<&'static str> {
    CLASS_CODES.get(usize::from(class_id)).copied()
}

/// The item `character` wears on `slot`.
fn worn_on(character: &Character, slot: Slot) -> Option<&Item> {
    character
        .items
        .iter()
        .find(|item| item.mode == Mode::Equipped && item.body_location == slot as u8)
}

/// Item types of the game, as far as the body slots need them.
static TYPES: LazyLock<EquipmentTypes> =
    LazyLock::new(|| EquipmentTypes::parse(SOURCES_105.itemtypes));

/// A row of `itemtypes.txt`, as far as the body slots need it.
struct TypeRow {
    /// `BodyLoc1`, `BodyLoc2`.
    body_locations: [String; 2],
    /// Class the type is restricted to (`Class`), empty for all classes.
    class: String,
}

/// The rows of the item types and the families the hands need.
struct EquipmentTypes {
    rows: HashMap<String, TypeRow>,
    /// Descendants of `weap`.
    weapons: HashSet<String>,
    /// Descendants of `h2h`.
    claws: HashSet<String>,
    /// Quivers and the weapons that shoot from them: arrows (`bowq`) for the bows (`bow`),
    /// bolts (`xboq`) for the crossbows (`xbow`).
    quivers: [(HashSet<String>, HashSet<String>); 2],
}

impl EquipmentTypes {
    /// Reads `itemtypes.txt`.
    fn parse(itemtypes: &str) -> EquipmentTypes {
        let table = TxtTable::parse(itemtypes);
        let rows = (0..table.size())
            .map(|row| {
                let column = |name| table.get(row, name).to_owned();
                let type_row = TypeRow {
                    body_locations: [column("BodyLoc1"), column("BodyLoc2")],
                    class: column("Class"),
                };
                (column("Code"), type_row)
            })
            .collect();
        let tree = ItemTypes::parse(itemtypes);
        let family = |root| {
            tree.descendants(root)
                .into_iter()
                .map(str::to_owned)
                .collect()
        };
        EquipmentTypes {
            rows,
            weapons: family("weap"),
            claws: family("h2h"),
            quivers: [
                (family("bowq"), family("bow")),
                (family("xboq"), family("xbow")),
            ],
        }
    }

    /// Slots that accept an item of type `type_code`, in the order of their numbers.
    fn slots(&self, type_code: &str) -> Vec<Slot> {
        let row = self.rows.get(type_code);
        Slot::ALL
            .into_iter()
            .filter(|slot| {
                row.is_some_and(|row| row.body_locations.iter().any(|code| code == slot.code()))
            })
            .collect()
    }

    /// Identifier of the class that items of type `type_code` are restricted to, `None` for
    /// all classes.
    fn class_id(&self, type_code: &str) -> Option<u8> {
        let class = &self.rows.get(type_code)?.class;
        (0..)
            .zip(CLASS_CODES)
            .find(|&(_, code)| code == class)
            .map(|(class_id, _)| class_id)
    }

    /// The weapons that shoot from `base` if it is a quiver.
    fn launchers(&self, base: &ItemBase) -> Option<&HashSet<String>> {
        self.quivers
            .iter()
            .find(|(quivers, _)| quivers.contains(&base.type_code))
            .map(|(_, launchers)| launchers)
    }
}

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_save::item::{Item, Mode};

    use super::{EquipRefusal, EquipWarning, Slot, Wearer, check_equip};
    use crate::codec_tables::CodecTables;

    const AMAZON: u8 = 0;
    const SORCERESS: u8 = 1;
    const BARBARIAN: u8 = 4;
    const ASSASSIN: u8 = 6;
    /// Every class identifier of the game.
    const CLASSES: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    /// Base strength and dexterity above every requirement of the game.
    const STRONG: u32 = 500;

    /// Item of base `code`, not yet placed.
    fn item(code: &str) -> Item {
        Item {
            code: code.to_owned(),
            ..Item::new(0)
        }
    }

    /// Item of base `code` worn on `slot`.
    fn worn(code: &str, slot: Slot) -> Item {
        Item {
            mode: Mode::Equipped,
            body_location: slot as u8,
            ..item(code)
        }
    }

    /// Expansion character of class `class_id` wearing `items`, each on its slot, strong and
    /// dexterous enough for every item.
    fn character(class_id: u8, items: &[(&str, Slot)]) -> Character {
        Character {
            class_id,
            expansion: true,
            strength: STRONG,
            dexterity: STRONG,
            items: items.iter().map(|&(code, slot)| worn(code, slot)).collect(),
            ..Character::default()
        }
    }

    /// Naked expansion character of class `class_id` with these base strength and dexterity.
    fn with_stats(class_id: u8, strength: u32, dexterity: u32) -> Character {
        Character {
            strength,
            dexterity,
            ..character(class_id, &[])
        }
    }

    /// Checks the equipping of `code` by `character` itself on `slot`.
    fn check(
        character: &Character,
        code: &str,
        slot: Slot,
    ) -> Result<Vec<EquipWarning>, EquipRefusal> {
        check_equip(
            CodecTables::game(),
            character,
            &item(code),
            Wearer::Character,
            slot,
        )
    }

    #[test]
    fn slots_are_numbered_as_in_the_saves() {
        let slots = [
            Slot::Head,
            Slot::Neck,
            Slot::Torso,
            Slot::RightHand,
            Slot::LeftHand,
            Slot::RightRing,
            Slot::LeftRing,
            Slot::Belt,
            Slot::Feet,
            Slot::Gloves,
            Slot::RightHandSwap,
            Slot::LeftHandSwap,
        ];
        for (number, slot) in (1..).zip(slots) {
            assert_eq!(Slot::from_number(number), Some(slot), "slot {number}");
        }
        assert_eq!(Slot::from_number(0), None);
        assert_eq!(Slot::from_number(13), None);
    }

    #[test]
    fn a_helm_goes_on_the_head() {
        assert_eq!(
            check(&character(AMAZON, &[]), "cap", Slot::Head),
            Ok(vec![])
        );
    }

    #[test]
    fn a_helm_is_refused_in_a_hand() {
        assert_eq!(
            check(&character(AMAZON, &[]), "cap", Slot::RightHand),
            Err(EquipRefusal::WrongSlot {
                accepted: vec![Slot::Head]
            })
        );
    }

    #[test]
    fn jewellery_goes_on_its_slots() {
        let naked = character(AMAZON, &[]);
        assert_eq!(check(&naked, "rin", Slot::RightRing), Ok(vec![]));
        assert_eq!(check(&naked, "rin", Slot::LeftRing), Ok(vec![]));
        assert_eq!(check(&naked, "amu", Slot::Neck), Ok(vec![]));
        assert_eq!(
            check(&naked, "rin", Slot::Neck),
            Err(EquipRefusal::WrongSlot {
                accepted: vec![Slot::RightRing, Slot::LeftRing]
            })
        );
    }

    #[test]
    fn a_taken_slot_is_refused() {
        let capped = character(AMAZON, &[("cap", Slot::Head)]);
        assert_eq!(
            check(&capped, "cap", Slot::Head),
            Err(EquipRefusal::SlotTaken)
        );
    }

    #[test]
    fn a_rune_is_not_equippable() {
        assert_eq!(
            check(&character(AMAZON, &[]), "r08", Slot::RightHand),
            Err(EquipRefusal::NotEquippable)
        );
    }

    #[test]
    fn an_unknown_item_is_refused() {
        assert_eq!(
            check(&character(AMAZON, &[]), "zzz", Slot::Head),
            Err(EquipRefusal::UnknownItem)
        );
    }

    #[test]
    fn swap_slots_are_refused_to_a_classic_character() {
        let classic = Character {
            expansion: false,
            ..character(AMAZON, &[])
        };
        for slot in [Slot::RightHandSwap, Slot::LeftHandSwap] {
            assert_eq!(
                check(&classic, "hax", slot),
                Err(EquipRefusal::SwapSlotsNeedExpansion)
            );
            assert_eq!(check(&character(AMAZON, &[]), "hax", slot), Ok(vec![]));
        }
        assert_eq!(check(&classic, "hax", Slot::RightHand), Ok(vec![]));
    }

    #[test]
    fn a_two_handed_weapon_goes_in_either_hand_when_the_other_is_free() {
        let naked = character(BARBARIAN, &[]);
        assert_eq!(check(&naked, "lax", Slot::RightHand), Ok(vec![]));
        assert_eq!(check(&naked, "lax", Slot::LeftHand), Ok(vec![]));
    }

    #[test]
    fn a_two_handed_weapon_needs_the_other_hand_free() {
        for (taken, free) in [
            (Slot::LeftHand, Slot::RightHand),
            (Slot::RightHand, Slot::LeftHand),
        ] {
            let shielded = character(BARBARIAN, &[("buc", taken)]);
            assert_eq!(
                check(&shielded, "lax", free),
                Err(EquipRefusal::NeedsBothHands),
                "{taken:?}"
            );
        }
    }

    #[test]
    fn a_hand_is_refused_next_to_a_two_handed_weapon() {
        for (taken, free) in [
            (Slot::RightHand, Slot::LeftHand),
            (Slot::LeftHand, Slot::RightHand),
        ] {
            let wielding = character(BARBARIAN, &[("lax", taken)]);
            assert_eq!(
                check(&wielding, "buc", free),
                Err(EquipRefusal::NeedsBothHands),
                "{taken:?}"
            );
        }
    }

    #[test]
    fn the_swap_hands_follow_the_same_rules() {
        let wielding = character(BARBARIAN, &[("lax", Slot::RightHandSwap)]);
        assert_eq!(
            check(&wielding, "buc", Slot::LeftHandSwap),
            Err(EquipRefusal::NeedsBothHands)
        );
        assert_eq!(check(&wielding, "buc", Slot::LeftHand), Ok(vec![]));
        let first_set = character(BARBARIAN, &[("lax", Slot::RightHand)]);
        assert_eq!(check(&first_set, "buc", Slot::LeftHandSwap), Ok(vec![]));
        let left = character(BARBARIAN, &[("lax", Slot::LeftHandSwap)]);
        assert_eq!(
            check(&left, "buc", Slot::RightHandSwap),
            Err(EquipRefusal::NeedsBothHands)
        );
    }

    #[test]
    fn a_shield_goes_in_either_hand() {
        for (taken, free) in [
            (Slot::RightHand, Slot::LeftHand),
            (Slot::LeftHand, Slot::RightHand),
        ] {
            let armed = character(AMAZON, &[("hax", taken)]);
            assert_eq!(check(&armed, "buc", free), Ok(vec![]), "{free:?}");
        }
    }

    #[test]
    fn a_barbarian_holds_two_one_handed_weapons() {
        let armed = character(BARBARIAN, &[("hax", Slot::RightHand)]);
        assert_eq!(check(&armed, "ssd", Slot::LeftHand), Ok(vec![]));
    }

    #[test]
    fn other_classes_cannot_hold_two_weapons() {
        for class_id in CLASSES.into_iter().filter(|&class| class != BARBARIAN) {
            let armed = character(class_id, &[("hax", Slot::RightHand)]);
            assert_eq!(
                check(&armed, "ssd", Slot::LeftHand),
                Err(EquipRefusal::TwoWeaponsNotAllowed),
                "class {class_id}"
            );
        }
    }

    #[test]
    fn a_barbarian_holds_a_one_or_two_handed_sword_in_one_hand() {
        let sword = character(BARBARIAN, &[("2hs", Slot::RightHand)]);
        assert_eq!(check(&sword, "buc", Slot::LeftHand), Ok(vec![]));
        assert_eq!(check(&sword, "hax", Slot::LeftHand), Ok(vec![]));
        let shielded = character(BARBARIAN, &[("buc", Slot::RightHand)]);
        assert_eq!(check(&shielded, "2hs", Slot::LeftHand), Ok(vec![]));
    }

    #[test]
    fn a_one_or_two_handed_sword_takes_both_hands_of_other_classes() {
        let sword = character(AMAZON, &[("2hs", Slot::RightHand)]);
        assert_eq!(
            check(&sword, "buc", Slot::LeftHand),
            Err(EquipRefusal::NeedsBothHands)
        );
        let shielded = character(AMAZON, &[("buc", Slot::RightHand)]);
        assert_eq!(
            check(&shielded, "2hs", Slot::LeftHand),
            Err(EquipRefusal::NeedsBothHands)
        );
    }

    #[test]
    fn an_assassin_holds_two_claws() {
        let clawed = character(ASSASSIN, &[("ktr", Slot::RightHand)]);
        assert_eq!(check(&clawed, "ktr", Slot::LeftHand), Ok(vec![]));
    }

    #[test]
    fn only_an_assassin_holds_two_claws() {
        for class_id in CLASSES.into_iter().filter(|&class| class != ASSASSIN) {
            let clawed = character(class_id, &[("ktr", Slot::RightHand)]);
            assert_eq!(
                check(&clawed, "ktr", Slot::LeftHand),
                Err(EquipRefusal::TwoWeaponsNotAllowed),
                "class {class_id}"
            );
        }
    }

    #[test]
    fn an_assassin_cannot_hold_a_claw_and_another_weapon() {
        let clawed = character(ASSASSIN, &[("ktr", Slot::RightHand)]);
        assert_eq!(
            check(&clawed, "hax", Slot::LeftHand),
            Err(EquipRefusal::TwoWeaponsNotAllowed)
        );
    }

    #[test]
    fn a_bow_takes_arrows_and_a_crossbow_bolts() {
        for (weapon, quiver) in [("sbw", "aqv"), ("lxb", "cqv")] {
            let armed = character(AMAZON, &[(weapon, Slot::RightHand)]);
            assert_eq!(
                check(&armed, quiver, Slot::LeftHand),
                Ok(vec![]),
                "{weapon}"
            );
            let carrying = character(AMAZON, &[(quiver, Slot::LeftHand)]);
            assert_eq!(
                check(&carrying, weapon, Slot::RightHand),
                Ok(vec![]),
                "{weapon}"
            );
        }
    }

    #[test]
    fn a_bow_refuses_bolts_and_a_crossbow_arrows() {
        for (weapon, quiver) in [("sbw", "cqv"), ("lxb", "aqv")] {
            let armed = character(AMAZON, &[(weapon, Slot::RightHand)]);
            assert_eq!(
                check(&armed, quiver, Slot::LeftHand),
                Err(EquipRefusal::QuiverMismatch),
                "{weapon}"
            );
            let carrying = character(AMAZON, &[(quiver, Slot::LeftHand)]);
            assert_eq!(
                check(&carrying, weapon, Slot::RightHand),
                Err(EquipRefusal::QuiverMismatch),
                "{weapon}"
            );
        }
    }

    #[test]
    fn a_quiver_goes_alone_but_not_next_to_another_weapon() {
        assert_eq!(
            check(&character(AMAZON, &[]), "aqv", Slot::LeftHand),
            Ok(vec![])
        );
        let armed = character(AMAZON, &[("hax", Slot::RightHand)]);
        assert_eq!(
            check(&armed, "aqv", Slot::LeftHand),
            Err(EquipRefusal::QuiverMismatch)
        );
    }

    #[test]
    fn a_class_item_of_another_class_is_a_warning() {
        assert_eq!(
            check(&character(SORCERESS, &[]), "am1", Slot::RightHand),
            Ok(vec![EquipWarning::Class {
                required_class_id: AMAZON
            }])
        );
        assert_eq!(
            check(&character(AMAZON, &[]), "am1", Slot::RightHand),
            Ok(vec![])
        );
    }

    #[test]
    fn equipping_the_mercenary_is_refused() {
        assert_eq!(
            check_equip(
                CodecTables::game(),
                &character(AMAZON, &[]),
                &item("cap"),
                Wearer::Mercenary,
                Slot::Head,
            ),
            Err(EquipRefusal::MercenaryNotSupported)
        );
    }

    #[test]
    fn only_a_worn_item_takes_a_slot() {
        let stored = Character {
            items: vec![Item {
                body_location: Slot::Head as u8,
                ..item("cap")
            }],
            ..character(AMAZON, &[])
        };
        assert_eq!(check(&stored, "cap", Slot::Head), Ok(vec![]));
    }

    #[test]
    fn an_unknown_item_in_the_other_hand_does_not_block() {
        let unknown = character(AMAZON, &[("zzz", Slot::RightHand)]);
        assert_eq!(check(&unknown, "lax", Slot::LeftHand), Ok(vec![]));
    }

    #[test]
    fn a_strength_below_the_requirement_is_a_warning() {
        // lax (Large Axe): reqstr 35
        assert_eq!(
            check(&with_stats(BARBARIAN, 34, 0), "lax", Slot::RightHand),
            Ok(vec![EquipWarning::Strength {
                required: 35,
                actual: 34
            }])
        );
        assert_eq!(
            check(&with_stats(BARBARIAN, 35, 0), "lax", Slot::RightHand),
            Ok(vec![])
        );
    }

    #[test]
    fn a_dexterity_below_the_requirement_is_a_warning() {
        // sbw (Short Bow): no reqstr, reqdex 15
        assert_eq!(
            check(&with_stats(AMAZON, 0, 14), "sbw", Slot::RightHand),
            Ok(vec![EquipWarning::Dexterity {
                required: 15,
                actual: 14
            }])
        );
        assert_eq!(
            check(&with_stats(AMAZON, 0, 15), "sbw", Slot::RightHand),
            Ok(vec![])
        );
    }

    #[test]
    fn an_armor_requirement_is_checked_too() {
        // uap (Shako): reqstr 50
        assert_eq!(
            check(&with_stats(AMAZON, 49, 0), "uap", Slot::Head),
            Ok(vec![EquipWarning::Strength {
                required: 50,
                actual: 49
            }])
        );
    }

    #[test]
    fn class_strength_and_dexterity_warnings_come_together_in_this_order() {
        // am1 (Stag Bow, amazon only): reqstr 30, reqdex 45
        assert_eq!(
            check(&with_stats(SORCERESS, 29, 44), "am1", Slot::RightHand),
            Ok(vec![
                EquipWarning::Class {
                    required_class_id: AMAZON
                },
                EquipWarning::Strength {
                    required: 30,
                    actual: 29
                },
                EquipWarning::Dexterity {
                    required: 45,
                    actual: 44
                },
            ])
        );
    }

    #[test]
    fn an_item_without_requirement_warns_nothing() {
        let weakling = with_stats(AMAZON, 0, 0);
        assert_eq!(check(&weakling, "cap", Slot::Head), Ok(vec![]));
        assert_eq!(check(&weakling, "rin", Slot::RightRing), Ok(vec![]));
    }

    #[test]
    fn a_lack_of_strength_does_not_hide_a_refusal() {
        let capped = Character {
            items: vec![worn("cap", Slot::Head)],
            ..with_stats(AMAZON, 0, 0)
        };
        assert_eq!(
            check(&capped, "uap", Slot::Head),
            Err(EquipRefusal::SlotTaken)
        );
    }
}
