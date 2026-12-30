//! Body slots: whether an item can be equipped on a slot of a character. The slot must accept
//! the type of the item (`BodyLoc1`, `BodyLoc2` of `itemtypes.txt`) and be free, and the two
//! hands of a weapon set must follow the rules of the game (two-handed weapons, two weapons,
//! quivers, grimoires). A class restriction, a level below the required level of the item and
//! a strength or dexterity below the complete requirement of the item (that of its
//! description: requirement percent, ethereal, socketed items) do not block: they are warnings
//! for the preview. The strength and dexterity are those of the wearer with the bonuses of the
//! items active on it ([`attributes`](super::attributes)), with the weapon set of the slot when
//! it is a hand, and with the one in hand at the last save otherwise.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use d2r_game_data::codec_tables::{CodecTables, ItemBase};
use d2r_game_data::mercenaries::{Mercenaries, MercenaryKind};
use d2r_game_data::skills_and_classes::CLASS_CODES;
use d2r_save::character::Character;
use d2r_save::codec_tables::{ItemTypes, SOURCES_105};
use d2r_save::item::{Item, Mode};
use d2r_save::txt_table::TxtTable;

use crate::describe::item_describer::ItemDescriber;
use crate::describe::required_attributes::required_attributes;
use crate::game_mode::GameKind;
use crate::placement::attributes::{
    Attributes, WeaponSet, character_attributes, mercenary_attributes,
};

/// A body slot, numbered as `Item.body_location` of an item of `Character.items`: its hands are
/// those of the tabs I and II of the game, whichever was in hand at the save. The hands of a
/// mercenary are 4 and 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// 1, `head`.
    Head = 1,
    /// 2, `neck`.
    Neck,
    /// 3, `tors`.
    Torso,
    /// 4, `rarm` of the weapon set I.
    RightHand,
    /// 5, `larm` of the weapon set I.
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
    /// 11, `rarm` of the weapon set II.
    RightHandSwap,
    /// 12, `larm` of the weapon set II.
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

    /// The slot of number `number`, `None` outside 1 to 12.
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

    /// The weapon set of the slot, `None` for a slot that is not a hand.
    fn weapon_set(self) -> Option<WeaponSet> {
        match self {
            Slot::RightHand | Slot::LeftHand => Some(WeaponSet::First),
            Slot::RightHandSwap | Slot::LeftHandSwap => Some(WeaponSet::Second),
            _ => None,
        }
    }

    /// Code of the body location of the slot in `itemtypes.txt`, the same for the hands of the
    /// two weapon sets.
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
    /// A two-handed weapon needs the other hand of its set free, but for the quiver of a bow
    /// or a crossbow. A warlock gets [`EquipRefusal::OnlyAGrimoire`] for any other weapon.
    NeedsBothHands,
    /// A warlock holds only a grimoire next to a two-handed weapon other than a bow or a
    /// crossbow.
    OnlyAGrimoire,
    /// The class cannot hold two weapons (barbarian only) or two claws (assassin only).
    TwoWeaponsNotAllowed,
    /// Arrows go only with a bow, bolts only with a crossbow.
    QuiverMismatch,
    /// The character has no mercenary (`Character.mercenary_type` is `None`).
    NoMercenary,
    /// The type of the mercenary is not a mercenary of `hireling.txt`.
    UnknownMercenary,
    /// The mercenary does not use this slot: neck, rings, belt, feet, gloves, the other
    /// weapon set, and the left hand of the rogue and of the desert mercenary.
    NotAMercenarySlot,
    /// The mercenary takes this type of item on none of its slots.
    MercenaryCannotUse,
    /// The item is restricted to another class than the equivalent class of the mercenary.
    ClassRestricted {
        /// Class identifier of the item (`Character.class_id`).
        required_class_id: u8,
    },
}

/// What the preview shows without blocking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipWarning {
    /// The item is restricted to another class.
    Class {
        /// Class identifier of the item (`Character.class_id`).
        required_class_id: u8,
    },
    /// The level of the wearer is below the complete required level of the item
    /// (`DescribedItem.level_req`).
    Level {
        /// Level the item requires.
        required: u32,
        /// Level of the wearer: `Character.level` for the character, the level of its
        /// experience for the mercenary (`Mercenaries::level`).
        actual: u32,
    },
    /// The strength of the wearer, with the bonuses of its active items
    /// ([`attributes`](super::attributes)), is below the complete required strength of the
    /// item (`DescribedItem.strength_req`).
    Strength {
        /// Strength the item requires.
        required: u32,
        /// Strength of the wearer with the bonuses of its active items.
        actual: u32,
        /// Strength of the wearer without them: `Character.strength` for the character, the
        /// value of its type and level for the mercenary.
        base: u32,
    },
    /// The dexterity of the wearer, with the bonuses of its active items, is below the
    /// complete required dexterity of the item (`DescribedItem.dexterity_req`).
    Dexterity {
        /// Dexterity the item requires.
        required: u32,
        /// Dexterity of the wearer with the bonuses of its active items.
        actual: u32,
        /// Dexterity of the wearer without them.
        base: u32,
    },
}

/// Whether `item`, which requires the level `required_level` (none without requirement), can
/// be equipped by `wearer` of `character` on `slot`, given the items the character already
/// wears; the warnings when it can. The strength and dexterity `item` requires are computed
/// here from `item` and the tables of the kind of game `kind`, by the rule of its description.
/// Those of the character are read with the weapon set of `slot` when it is a hand, and with the
/// set in hand at the last save for another slot.
pub fn check_equip(
    kind: GameKind,
    character: &Character,
    item: &Item,
    required_level: Option<u32>,
    wearer: Wearer,
    slot: Slot,
) -> Result<Vec<EquipWarning>, EquipRefusal> {
    if wearer == Wearer::Mercenary {
        return check_mercenary_equip(kind, character, item, required_level, slot);
    }
    let tables = CodecTables::game(kind);
    let base = equippable_base(tables, item)?;
    let accepted = TYPES.slots(&base.type_code);
    if !accepted.contains(&slot) {
        return Err(EquipRefusal::WrongSlot { accepted });
    }
    if worn_on(&character.items, slot).is_some() {
        return Err(EquipRefusal::SlotTaken);
    }
    if let Some(other) = in_other_hand(tables, &character.items, slot) {
        check_hands(class_code(character.class_id), base, other)?;
    }
    let class = required_class_id(&base.type_code)
        .filter(|&class_id| class_id != character.class_id)
        .map(|required_class_id| EquipWarning::Class { required_class_id });
    let level = level_warning(required_level, u32::from(character.level));
    // an item for a hand is used with the weapon set of that hand
    let weapon_set = slot.weapon_set().unwrap_or(character.weapon_set_in_hand);
    let attributes = character_attributes(kind, character, weapon_set);
    let [strength, dexterity] = attribute_warnings(kind, item, &attributes);
    Ok([class, level, strength, dexterity]
        .into_iter()
        .flatten()
        .collect())
}

/// The warnings of a wearer of `attributes` for `item`: its strength, then its dexterity, if
/// below the complete requirement of the item (`DescribedItem.strength_req` /
/// `dexterity_req`), read in the tables of `kind`.
fn attribute_warnings(
    kind: GameKind,
    item: &Item,
    attributes: &Attributes,
) -> [Option<EquipWarning>; 2] {
    let Attributes {
        strength,
        dexterity,
    } = *attributes;
    let required = required_attributes(ItemDescriber::game(kind), item);
    let below = |required: Option<i32>, actual: u32| {
        required
            .map(i32::unsigned_abs)
            .filter(|&required| actual < required)
    };
    [
        below(required.strength, strength.effective).map(|required| EquipWarning::Strength {
            required,
            actual: strength.effective,
            base: strength.base,
        }),
        below(required.dexterity, dexterity.effective).map(|required| EquipWarning::Dexterity {
            required,
            actual: dexterity.effective,
            base: dexterity.base,
        }),
    ]
}

/// The first slot where `wearer` of `character` can equip `item` by every rule of
/// [`check_equip`], and its warnings. The slots are tried in the order of their numbers, the
/// hands of the weapon set that was not in hand at the last save after all the others. When none can, the first refusal
/// by a rule (the other hand, a class…, or an item every slot refuses), and
/// [`EquipRefusal::SlotTaken`] when every slot that takes the type of the item is taken.
pub fn first_free_slot(
    kind: GameKind,
    character: &Character,
    item: &Item,
    required_level: Option<u32>,
    wearer: Wearer,
) -> Result<(Slot, Vec<EquipWarning>), EquipRefusal> {
    let mut slots = Slot::ALL;
    slots.sort_by_key(|slot| {
        slot.weapon_set()
            .is_some_and(|weapon_set| weapon_set != character.weapon_set_in_hand)
    });
    let mut refusal = None;
    for slot in slots {
        match check_equip(kind, character, item, required_level, wearer, slot) {
            Ok(warnings) => return Ok((slot, warnings)),
            Err(EquipRefusal::WrongSlot { .. } | EquipRefusal::NotAMercenarySlot) => {}
            Err(other) => {
                if matches!(refusal, None | Some(EquipRefusal::SlotTaken)) {
                    refusal = Some(other);
                }
            }
        }
    }
    // a type no slot takes is refused by every slot as not equippable, and a mercenary that
    // takes it on none of its slots refuses it on its head
    Err(refusal.expect("a refusal other than a wrong slot"))
}

/// Numbers of the slots of a character (1 to 12, both weapon sets) that accept an item of
/// type `type_code` (`ItemBase.type_code`), ascending, as [`check_equip`] accepts them;
/// empty for a type that goes on no body slot.
pub fn accepted_slot_numbers(type_code: &str) -> Vec<u8> {
    TYPES
        .slots(type_code)
        .into_iter()
        .map(|slot| slot as u8)
        .collect()
}

/// Identifier of the class (`Character.class_id`) that items of type `type_code`
/// (`ItemBase.type_code`) are restricted to (`Class` of `itemtypes.txt`), `None` for every
/// class.
pub fn required_class_id(type_code: &str) -> Option<u8> {
    TYPES.class_id(type_code)
}

/// The warning of a wearer of level `actual` for an item that requires the level
/// `required_level` (none without requirement), if it is below.
fn level_warning(required_level: Option<u32>, actual: u32) -> Option<EquipWarning> {
    required_level
        .filter(|&required| actual < required)
        .map(|required| EquipWarning::Level { required, actual })
}

/// Whether `item`, which requires the level `required_level`, can be equipped by the
/// mercenary of `character` on `slot`. The mercenary takes on each of its slots the item
/// types of its kind, and no item restricted to another class than its equivalent class; it
/// is warned when its level, computed from its experience, is below `required_level`, or when
/// its strength or dexterity (those of its type and level, with the bonuses of the items it
/// wears) is below the complete requirement of the item; none of these warnings when its
/// experience is unknown.
fn check_mercenary_equip(
    kind: GameKind,
    character: &Character,
    item: &Item,
    required_level: Option<u32>,
    slot: Slot,
) -> Result<Vec<EquipWarning>, EquipRefusal> {
    let tables = CodecTables::game(kind);
    let mercenary_type = character.mercenary_type.ok_or(EquipRefusal::NoMercenary)?;
    let mercenary = Mercenaries::game(kind)
        .mercenary(mercenary_type)
        .ok_or(EquipRefusal::UnknownMercenary)?;
    let base = equippable_base(tables, item)?;
    let slots = mercenary_slots(mercenary.kind);
    if !slots.iter().any(|takes| takes.slot == slot) {
        return Err(EquipRefusal::NotAMercenarySlot);
    }
    let accepted: Vec<Slot> = slots
        .iter()
        .filter(|takes| TYPES.mercenary_takes(takes, base))
        .map(|takes| takes.slot)
        .collect();
    if accepted.is_empty() {
        return Err(EquipRefusal::MercenaryCannotUse);
    }
    if !accepted.contains(&slot) {
        return Err(EquipRefusal::WrongSlot { accepted });
    }
    if let Some(required_class_id) =
        required_class_id(&base.type_code).filter(|&class_id| Some(class_id) != mercenary.class_id)
    {
        return Err(EquipRefusal::ClassRestricted { required_class_id });
    }
    if worn_on(&character.merc_items, slot).is_some() {
        return Err(EquipRefusal::SlotTaken);
    }
    if let Some(other) = in_other_hand(tables, &character.merc_items, slot)
        && (base.two_handed || other.two_handed)
    {
        return Err(EquipRefusal::NeedsBothHands);
    }
    let level = character
        .mercenary_experience
        .and_then(|experience| Mercenaries::game(kind).level(mercenary_type, experience))
        .and_then(|actual| level_warning(required_level, u32::from(actual)));
    let attributes = mercenary_attributes(kind, character)
        .map(|attributes| attribute_warnings(kind, item, &attributes))
        .unwrap_or_default();
    Ok([level].into_iter().chain(attributes).flatten().collect())
}

/// A slot of a mercenary and the item types it takes there.
struct MercenarySlot {
    /// The slot.
    slot: Slot,
    /// Roots of the families of item types (`itemtypes.txt`) the slot takes.
    families: &'static [&'static str],
    /// Only the one-handed items of these families.
    one_handed: bool,
}

/// Any helm, the head of every mercenary.
const HEAD: MercenarySlot = MercenarySlot {
    slot: Slot::Head,
    families: &["helm"],
    one_handed: false,
};
/// Any body armour, the torso of every mercenary.
const TORSO: MercenarySlot = MercenarySlot {
    slot: Slot::Torso,
    families: &["tors"],
    one_handed: false,
};
/// A one-handed sword in the right hand (iron wolf).
const ONE_HANDED_SWORD: MercenarySlot = MercenarySlot {
    slot: Slot::RightHand,
    families: &["swor"],
    one_handed: true,
};

/// The slots a mercenary of kind `kind` uses, with what it takes on each: any helm and body
/// armour; a bow (rogue), a spear, polearm or javelin (desert mercenary), a one-handed sword
/// and a shield (iron wolf), a sword and a second one-handed sword (barbarian).
fn mercenary_slots(kind: MercenaryKind) -> &'static [MercenarySlot] {
    const ROGUE: &[MercenarySlot] = &[
        HEAD,
        TORSO,
        MercenarySlot {
            slot: Slot::RightHand,
            families: &["bow"],
            one_handed: false,
        },
    ];
    const DESERT: &[MercenarySlot] = &[
        HEAD,
        TORSO,
        MercenarySlot {
            slot: Slot::RightHand,
            families: &["spea", "pole"],
            one_handed: false,
        },
    ];
    const IRON_WOLF: &[MercenarySlot] = &[
        HEAD,
        TORSO,
        ONE_HANDED_SWORD,
        MercenarySlot {
            slot: Slot::LeftHand,
            families: &["shld"],
            one_handed: false,
        },
    ];
    const BARBARIAN: &[MercenarySlot] = &[
        HEAD,
        TORSO,
        MercenarySlot {
            one_handed: false,
            ..ONE_HANDED_SWORD
        },
        MercenarySlot {
            slot: Slot::LeftHand,
            ..ONE_HANDED_SWORD
        },
    ];
    match kind {
        MercenaryKind::Rogue => ROGUE,
        MercenaryKind::Desert => DESERT,
        MercenaryKind::IronWolf => IRON_WOLF,
        MercenaryKind::Barbarian => BARBARIAN,
    }
}

/// Roots of every family of item types a mercenary takes (`MercenarySlot.families`).
const MERCENARY_FAMILIES: [&str; 7] = ["helm", "tors", "bow", "spea", "pole", "swor", "shld"];

/// The base of `item`, if it is known and goes on a body slot.
fn equippable_base<'a>(tables: &'a CodecTables, item: &Item) -> Result<&'a ItemBase, EquipRefusal> {
    let base = tables.item(&item.code).ok_or(EquipRefusal::UnknownItem)?;
    if TYPES.slots(&base.type_code).is_empty() {
        return Err(EquipRefusal::NotEquippable);
    }
    Ok(base)
}

/// The base of the item of `items` worn in the other hand of the weapon set of `slot`, if
/// known.
fn in_other_hand<'a>(tables: &'a CodecTables, items: &[Item], slot: Slot) -> Option<&'a ItemBase> {
    slot.other_hand()
        .and_then(|hand| worn_on(items, hand))
        .and_then(|other| tables.item(&other.code))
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
    let hands = [(item, other), (other, item)];
    if hands.iter().any(|(base, beside)| {
        in_both_hands(class, base) && !held_with_a_grimoire(class, base, beside)
    }) {
        return Err(
            if hands.iter().any(|(base, _)| takes_a_grimoire(class, base)) {
                EquipRefusal::OnlyAGrimoire
            } else {
                EquipRefusal::NeedsBothHands
            },
        );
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

/// The weapon takes both hands of `class`: a barbarian holds a `1or2handed` sword in one. The
/// grimoire of a warlock is the exception of [`held_with_a_grimoire`].
fn in_both_hands(class: Option<&str>, base: &ItemBase) -> bool {
    base.two_handed && !(base.one_or_two_handed && class == Some(BARBARIAN))
}

/// `beside` is a grimoire that `class` holds next to the two-handed `weapon`
/// ([`takes_a_grimoire`]).
fn held_with_a_grimoire(class: Option<&str>, weapon: &ItemBase, beside: &ItemBase) -> bool {
    takes_a_grimoire(class, weapon) && TYPES.grimoires.contains(&beside.type_code)
}

/// `base` is a two-handed weapon that `class` can hold with a grimoire: any of them but a bow
/// or a crossbow, for a warlock.
fn takes_a_grimoire(class: Option<&str>, base: &ItemBase) -> bool {
    class == Some(WARLOCK) && in_both_hands(class, base) && !TYPES.is_launcher(base)
}

/// Code of the barbarian class, the only one that holds two weapons.
const BARBARIAN: &str = "bar";
/// Code of the assassin class, the only one that holds two claws.
const ASSASSIN: &str = "ass";
/// Code of the warlock class, the only one that holds a two-handed weapon with a grimoire.
const WARLOCK: &str = "war";

/// Code of the class `class_id` (`Character.class_id`), `None` if unknown.
fn class_code(class_id: u8) -> Option<&'static str> {
    CLASS_CODES.get(usize::from(class_id)).copied()
}

/// The item of `items` worn on `slot`.
fn worn_on(items: &[Item], slot: Slot) -> Option<&Item> {
    items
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
    /// Descendants of `grim`.
    grimoires: HashSet<String>,
    /// Quivers and the weapons that shoot from them: arrows (`bowq`) for the bows (`bow`),
    /// bolts (`xboq`) for the crossbows (`xbow`).
    quivers: [(HashSet<String>, HashSet<String>); 2],
    /// Descendants of each root of `MERCENARY_FAMILIES`.
    mercenary_families: HashMap<&'static str, HashSet<String>>,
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
            grimoires: family("grim"),
            quivers: [
                (family("bowq"), family("bow")),
                (family("xboq"), family("xbow")),
            ],
            mercenary_families: MERCENARY_FAMILIES
                .into_iter()
                .map(|root| (root, family(root)))
                .collect(),
        }
    }

    /// Whether a mercenary takes `base` on the slot `takes`.
    fn mercenary_takes(&self, takes: &MercenarySlot, base: &ItemBase) -> bool {
        let in_family = takes
            .families
            .iter()
            .any(|root| self.mercenary_families[root].contains(&base.type_code));
        in_family && !(takes.one_handed && base.two_handed)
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

    /// Whether `base` is a bow or a crossbow.
    fn is_launcher(&self, base: &ItemBase) -> bool {
        self.quivers
            .iter()
            .any(|(_, launchers)| launchers.contains(&base.type_code))
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::CodecTables;
    use d2r_save::character::{Character, read_d2s};
    use d2r_save::item::{FLAG_ETHEREAL, FLAG_IDENTIFIED, Item, ItemFlags, ItemStat, Mode};
    use d2r_test_tag::tag;

    use super::{
        EquipRefusal, EquipWarning, Slot, Wearer, accepted_slot_numbers, check_equip,
        first_free_slot,
    };
    use crate::game_mode::GameKind;
    use crate::placement::attributes::WeaponSet;

    const AMAZON: u8 = 0;
    const SORCERESS: u8 = 1;
    const BARBARIAN: u8 = 4;
    const ASSASSIN: u8 = 6;
    const WARLOCK: u8 = 7;
    /// Every class identifier of the game.
    const CLASSES: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    /// Base strength and dexterity above every requirement of the game.
    const STRONG: u32 = 500;

    const STRENGTH: i32 = 0;
    const DEXTERITY: i32 = 2;
    const ITEM_REQ_PERCENT: i32 = 91;

    /// Stat `id` of `value`.
    fn stat(id: i32, value: i32) -> ItemStat {
        ItemStat {
            id,
            layer: 0,
            value,
        }
    }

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

    /// Character of class `class_id` wearing `items`, each on its slot, strong and dexterous
    /// enough for every item.
    fn character(class_id: u8, items: &[(&str, Slot)]) -> Character {
        Character {
            class_id,
            strength: STRONG,
            dexterity: STRONG,
            items: items.iter().map(|&(code, slot)| worn(code, slot)).collect(),
            ..Character::default()
        }
    }

    /// Naked character of class `class_id` with these base strength and dexterity.
    fn with_stats(class_id: u8, strength: u32, dexterity: u32) -> Character {
        Character {
            strength,
            dexterity,
            ..character(class_id, &[])
        }
    }

    /// Naked character of class `class_id` and of level `level`, strong and dexterous enough
    /// for every item.
    fn at_level(class_id: u8, level: u8) -> Character {
        Character {
            level,
            ..character(class_id, &[])
        }
    }

    /// Checks the equipping of `code`, without level requirement, by `character` itself on
    /// `slot`.
    fn check(
        character: &Character,
        code: &str,
        slot: Slot,
    ) -> Result<Vec<EquipWarning>, EquipRefusal> {
        check_leveled(character, code, None, slot)
    }

    /// Checks the equipping of `code`, which requires the level `required_level`, by
    /// `character` itself on `slot`.
    fn check_leveled(
        character: &Character,
        code: &str,
        required_level: Option<u32>,
        slot: Slot,
    ) -> Result<Vec<EquipWarning>, EquipRefusal> {
        check_equip(
            GameKind::Warlock,
            character,
            &item(code),
            required_level,
            Wearer::Character,
            slot,
        )
    }

    #[tag(unit)]
    #[test]
    fn slots_are_numbered_from_1_to_12() {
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

    #[tag(unit)]
    #[test]
    fn a_helm_goes_on_the_head() {
        assert_eq!(
            check(&character(AMAZON, &[]), "cap", Slot::Head),
            Ok(vec![])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_helm_is_refused_in_a_hand() {
        assert_eq!(
            check(&character(AMAZON, &[]), "cap", Slot::RightHand),
            Err(EquipRefusal::WrongSlot {
                accepted: vec![Slot::Head]
            })
        );
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn the_accepted_slots_of_a_type_are_those_where_a_naked_character_can_equip_it() {
        let hands = vec![4, 5, 11, 12];
        let cases = [
            ("cap", vec![1]),
            ("amu", vec![2]),
            ("qui", vec![3]),
            ("rin", vec![6, 7]),
            ("lbl", vec![8]),
            ("lbt", vec![9]),
            ("lgl", vec![10]),
            // a one-handed and a two-handed weapon, a shield, arrows
            ("hax", hands.clone()),
            ("7gd", hands.clone()),
            ("buc", hands.clone()),
            ("aqv", hands),
            // a rune, a charm, a jewel, a potion: no body slot
            ("r08", vec![]),
            ("cm1", vec![]),
            ("jew", vec![]),
            ("hp1", vec![]),
        ];
        let naked = character(AMAZON, &[]);
        for (code, expected) in cases {
            let type_code = &CodecTables::game(GameKind::Warlock)
                .item(code)
                .expect("a base")
                .type_code;
            assert_eq!(accepted_slot_numbers(type_code), expected, "{code}");
            let equippable: Vec<u8> = (1..=12)
                .filter(|&number| {
                    let slot = Slot::from_number(number).expect("a slot");
                    check(&naked, code, slot).is_ok()
                })
                .collect();
            assert_eq!(equippable, expected, "{code} by check_equip");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_taken_slot_is_refused() {
        let capped = character(AMAZON, &[("cap", Slot::Head)]);
        assert_eq!(
            check(&capped, "cap", Slot::Head),
            Err(EquipRefusal::SlotTaken)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_rune_is_not_equippable() {
        assert_eq!(
            check(&character(AMAZON, &[]), "r08", Slot::RightHand),
            Err(EquipRefusal::NotEquippable)
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_item_is_refused() {
        assert_eq!(
            check(&character(AMAZON, &[]), "zzz", Slot::Head),
            Err(EquipRefusal::UnknownItem)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_two_handed_weapon_goes_in_either_hand_when_the_other_is_free() {
        let naked = character(BARBARIAN, &[]);
        assert_eq!(check(&naked, "lax", Slot::RightHand), Ok(vec![]));
        assert_eq!(check(&naked, "lax", Slot::LeftHand), Ok(vec![]));
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_barbarian_holds_two_one_handed_weapons() {
        let armed = character(BARBARIAN, &[("hax", Slot::RightHand)]);
        assert_eq!(check(&armed, "ssd", Slot::LeftHand), Ok(vec![]));
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn a_barbarian_holds_a_one_or_two_handed_sword_in_one_hand() {
        let sword = character(BARBARIAN, &[("2hs", Slot::RightHand)]);
        assert_eq!(check(&sword, "buc", Slot::LeftHand), Ok(vec![]));
        assert_eq!(check(&sword, "hax", Slot::LeftHand), Ok(vec![]));
        let shielded = character(BARBARIAN, &[("buc", Slot::RightHand)]);
        assert_eq!(check(&shielded, "2hs", Slot::LeftHand), Ok(vec![]));
    }

    #[tag(unit)]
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

    /// The two hands of each weapon set, in both orders.
    const HANDS: [(Slot, Slot); 4] = [
        (Slot::RightHand, Slot::LeftHand),
        (Slot::LeftHand, Slot::RightHand),
        (Slot::RightHandSwap, Slot::LeftHandSwap),
        (Slot::LeftHandSwap, Slot::RightHandSwap),
    ];

    #[tag(unit)]
    #[test]
    fn a_warlock_holds_a_two_handed_weapon_with_a_grimoire() {
        // 6cs (Elder Staff): 2handed; 2hs (Two-Handed Sword): 1or2handed too; wa6 (Burnt
        // Text): a grimoire
        for (taken, free) in HANDS {
            for weapon in ["6cs", "lax", "2hs"] {
                let wielding = character(WARLOCK, &[(weapon, taken)]);
                assert_eq!(
                    check(&wielding, "wa6", free),
                    Ok(vec![]),
                    "a grimoire next to {weapon} on {taken:?}"
                );
                let reading = character(WARLOCK, &[("wa6", taken)]);
                assert_eq!(
                    check(&reading, weapon, free),
                    Ok(vec![]),
                    "{weapon} next to a grimoire on {taken:?}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_grimoire_does_not_free_a_two_handed_weapon_for_another_class() {
        for class_id in CLASSES.into_iter().filter(|&class| class != WARLOCK) {
            for (taken, free) in HANDS {
                let wielding = character(class_id, &[("6cs", taken)]);
                assert_eq!(
                    check(&wielding, "wa6", free),
                    Err(EquipRefusal::NeedsBothHands),
                    "class {class_id}, a grimoire on {free:?}"
                );
                let reading = character(class_id, &[("wa6", taken)]);
                assert_eq!(
                    check(&reading, "6cs", free),
                    Err(EquipRefusal::NeedsBothHands),
                    "class {class_id}, a staff on {free:?}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_barbarian_holds_a_one_or_two_handed_sword_with_a_grimoire_as_any_class_item() {
        // 2hs (Two-Handed Sword): 1or2handed, held in one hand
        let class_warning = Ok(vec![EquipWarning::Class {
            required_class_id: WARLOCK,
        }]);
        for (taken, free) in HANDS {
            let wielding = character(BARBARIAN, &[("2hs", taken)]);
            assert_eq!(check(&wielding, "wa6", free), class_warning, "{free:?}");
            let reading = character(BARBARIAN, &[("wa6", taken)]);
            assert_eq!(check(&reading, "2hs", free), Ok(vec![]), "{free:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_warlock_holds_no_bow_nor_crossbow_with_a_grimoire() {
        // sbw (Short Bow); am1 (Stag Bow), of a type that descends from the bows; lxb (Light
        // Crossbow)
        for (taken, free) in HANDS {
            for launcher in ["sbw", "am1", "lxb"] {
                let shooting = character(WARLOCK, &[(launcher, taken)]);
                assert_eq!(
                    check(&shooting, "wa6", free),
                    Err(EquipRefusal::NeedsBothHands),
                    "a grimoire next to {launcher} on {taken:?}"
                );
                let reading = character(WARLOCK, &[("wa6", taken)]);
                assert_eq!(
                    check(&reading, launcher, free),
                    Err(EquipRefusal::NeedsBothHands),
                    "{launcher} next to a grimoire on {taken:?}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_warlock_holds_only_a_grimoire_next_to_a_two_handed_weapon() {
        // 6cs (Elder Staff): 2handed; 2hs (Two-Handed Sword): 1or2handed too; a shield, the
        // class shields of the paladin and of the necromancer, a one-handed weapon, another
        // two-handed weapon, a bow
        for (taken, free) in HANDS {
            for weapon in ["6cs", "2hs"] {
                for code in ["buc", "pa1", "ne1", "hax", "lax", "sbw"] {
                    let wielding = character(WARLOCK, &[(weapon, taken)]);
                    assert_eq!(
                        check(&wielding, code, free),
                        Err(EquipRefusal::OnlyAGrimoire),
                        "{code} next to {weapon} on {taken:?}"
                    );
                    let holding = character(WARLOCK, &[(code, taken)]);
                    assert_eq!(
                        check(&holding, weapon, free),
                        Err(EquipRefusal::OnlyAGrimoire),
                        "{weapon} next to {code} on {taken:?}"
                    );
                }
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_bow_or_a_crossbow_of_a_warlock_needs_the_other_hand_free() {
        for (taken, free) in HANDS {
            for launcher in ["sbw", "am1", "lxb"] {
                for code in ["buc", "hax"] {
                    let shooting = character(WARLOCK, &[(launcher, taken)]);
                    assert_eq!(
                        check(&shooting, code, free),
                        Err(EquipRefusal::NeedsBothHands),
                        "{code} next to {launcher} on {taken:?}"
                    );
                    let holding = character(WARLOCK, &[(code, taken)]);
                    assert_eq!(
                        check(&holding, launcher, free),
                        Err(EquipRefusal::NeedsBothHands),
                        "{launcher} next to {code} on {taken:?}"
                    );
                }
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_two_handed_weapon_of_another_class_needs_the_other_hand_free() {
        for class_id in CLASSES.into_iter().filter(|&class| class != WARLOCK) {
            for (taken, free) in HANDS {
                let wielding = character(class_id, &[("6cs", taken)]);
                assert_eq!(
                    check(&wielding, "buc", free),
                    Err(EquipRefusal::NeedsBothHands),
                    "class {class_id}, a shield on {free:?}"
                );
                let shielded = character(class_id, &[("buc", taken)]);
                assert_eq!(
                    check(&shielded, "6cs", free),
                    Err(EquipRefusal::NeedsBothHands),
                    "class {class_id}, a staff on {free:?}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_quiver_next_to_a_two_handed_weapon_of_a_warlock_still_asks_for_its_launcher() {
        // aqv (Arrows)
        for (taken, free) in HANDS {
            let wielding = character(WARLOCK, &[("6cs", taken)]);
            assert_eq!(
                check(&wielding, "aqv", free),
                Err(EquipRefusal::QuiverMismatch),
                "arrows on {free:?}"
            );
            let loaded = character(WARLOCK, &[("aqv", taken)]);
            assert_eq!(
                check(&loaded, "6cs", free),
                Err(EquipRefusal::QuiverMismatch),
                "a staff on {free:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_grimoire_goes_in_a_free_hand_like_a_shield() {
        for (taken, free) in HANDS {
            let naked = character(WARLOCK, &[]);
            assert_eq!(check(&naked, "wa6", free), Ok(vec![]), "alone on {free:?}");
            let armed = character(WARLOCK, &[("hax", taken)]);
            assert_eq!(check(&armed, "wa6", free), Ok(vec![]), "{free:?}");
            let reading = character(WARLOCK, &[("wa6", taken)]);
            assert_eq!(check(&reading, "hax", free), Ok(vec![]), "{free:?}");
        }
    }

    #[tag(integration)]
    #[test]
    fn the_reference_warlock_can_equip_again_its_staff_and_its_grimoire() {
        let eikar = read_d2s(include_bytes!("../../../../testdata/saves/Eikar.d2s"))
            .expect("a reference save");
        assert_eq!(eikar.class_id, WARLOCK);
        for (slot, code) in [(Slot::RightHand, "6cs"), (Slot::LeftHand, "wa6")] {
            let mut without = eikar.clone();
            let index = without
                .items
                .iter()
                .position(|item| item.mode == Mode::Equipped && item.body_location == slot as u8)
                .expect("an item in the hand");
            let held = without.items.remove(index);
            assert_eq!(held.code, code);
            assert!(check_item(&without, &held, slot).is_ok(), "{code}");
        }
    }

    #[tag(unit)]
    #[test]
    fn an_assassin_holds_two_claws() {
        let clawed = character(ASSASSIN, &[("ktr", Slot::RightHand)]);
        assert_eq!(check(&clawed, "ktr", Slot::LeftHand), Ok(vec![]));
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn an_assassin_cannot_hold_a_claw_and_another_weapon() {
        let clawed = character(ASSASSIN, &[("ktr", Slot::RightHand)]);
        assert_eq!(
            check(&clawed, "hax", Slot::LeftHand),
            Err(EquipRefusal::TwoWeaponsNotAllowed)
        );
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    /// Mercenary types of `hireling.txt` (`Character.mercenary_type`), one of each kind.
    const ROGUE: u16 = 0;
    const DESERT: u16 = 6;
    const IRON_WOLF: u16 = 15;
    const BARBARIAN_MERCENARY: u16 = 24;
    /// Every kind of mercenary.
    const MERCENARIES: [u16; 4] = [ROGUE, DESERT, IRON_WOLF, BARBARIAN_MERCENARY];
    const NECROMANCER: u8 = 2;
    const PALADIN: u8 = 3;
    const DRUID: u8 = 5;

    /// Sorceress whose mercenary of type `mercenary_type` wears `items`, each on its slot; the
    /// sorceress herself is naked and weak, so that nothing of hers changes the answer.
    fn mercenary(mercenary_type: u16, items: &[(&str, Slot)]) -> Character {
        Character {
            has_mercenary: true,
            mercenary_type: Some(mercenary_type),
            merc_items: items.iter().map(|&(code, slot)| worn(code, slot)).collect(),
            ..with_stats(SORCERESS, 0, 0)
        }
    }

    /// Checks the equipping of `code` by the mercenary of `character` on `slot`.
    fn check_mercenary(
        character: &Character,
        code: &str,
        slot: Slot,
    ) -> Result<Vec<EquipWarning>, EquipRefusal> {
        check_equip(
            GameKind::Warlock,
            character,
            &item(code),
            None,
            Wearer::Mercenary,
            slot,
        )
    }

    #[tag(unit)]
    #[test]
    fn a_character_without_a_mercenary_cannot_equip_one() {
        let alone = character(SORCERESS, &[]);
        assert_eq!(
            check_mercenary(&alone, "cap", Slot::Head),
            Err(EquipRefusal::NoMercenary)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_type_unknown_to_the_game_is_refused() {
        // 39: no expansion row of `hireling.txt`
        assert_eq!(
            check_mercenary(&mercenary(39, &[]), "cap", Slot::Head),
            Err(EquipRefusal::UnknownMercenary)
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_or_unequippable_item_is_refused_to_the_mercenary() {
        let naked = mercenary(IRON_WOLF, &[]);
        assert_eq!(
            check_mercenary(&naked, "zzz", Slot::Head),
            Err(EquipRefusal::UnknownItem)
        );
        assert_eq!(
            check_mercenary(&naked, "r08", Slot::RightHand),
            Err(EquipRefusal::NotEquippable)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_has_no_jewellery_gloves_belt_boots_nor_second_weapon_set() {
        for mercenary_type in MERCENARIES {
            let naked = mercenary(mercenary_type, &[]);
            for (code, slot) in [
                ("amu", Slot::Neck),
                ("rin", Slot::RightRing),
                ("rin", Slot::LeftRing),
                ("lbl", Slot::Belt),
                ("lbt", Slot::Feet),
                ("lgl", Slot::Gloves),
                ("ssd", Slot::RightHandSwap),
                ("buc", Slot::LeftHandSwap),
            ] {
                assert_eq!(
                    check_mercenary(&naked, code, slot),
                    Err(EquipRefusal::NotAMercenarySlot),
                    "mercenary {mercenary_type}, {code} on {slot:?}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_no_slot_of_the_mercenary_takes_is_refused() {
        for mercenary_type in MERCENARIES {
            let naked = mercenary(mercenary_type, &[]);
            assert_eq!(
                check_mercenary(&naked, "rin", Slot::Head),
                Err(EquipRefusal::MercenaryCannotUse),
                "mercenary {mercenary_type}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn every_mercenary_wears_any_helm_circlet_and_body_armour() {
        for mercenary_type in MERCENARIES {
            let naked = mercenary(mercenary_type, &[]);
            assert_eq!(
                check_mercenary(&naked, "cap", Slot::Head),
                Ok(vec![]),
                "mercenary {mercenary_type}"
            );
            assert_eq!(
                check_mercenary(&naked, "ci0", Slot::Head),
                Ok(vec![]),
                "mercenary {mercenary_type}"
            );
            assert_eq!(
                check_mercenary(&naked, "qui", Slot::Torso),
                Ok(vec![]),
                "mercenary {mercenary_type}"
            );
            assert_eq!(
                check_mercenary(&naked, "cap", Slot::Torso),
                Err(EquipRefusal::WrongSlot {
                    accepted: vec![Slot::Head]
                }),
                "mercenary {mercenary_type}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_druid_pelt_is_refused_to_every_mercenary() {
        for mercenary_type in MERCENARIES {
            assert_eq!(
                check_mercenary(&mercenary(mercenary_type, &[]), "dr1", Slot::Head),
                Err(EquipRefusal::ClassRestricted {
                    required_class_id: DRUID
                }),
                "mercenary {mercenary_type}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_barbarian_helm_goes_only_to_the_barbarian_mercenary() {
        assert_eq!(
            check_mercenary(&mercenary(BARBARIAN_MERCENARY, &[]), "ba1", Slot::Head),
            Ok(vec![])
        );
        for mercenary_type in [ROGUE, DESERT, IRON_WOLF] {
            assert_eq!(
                check_mercenary(&mercenary(mercenary_type, &[]), "ba1", Slot::Head),
                Err(EquipRefusal::ClassRestricted {
                    required_class_id: BARBARIAN
                }),
                "mercenary {mercenary_type}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_rogue_takes_bows_and_amazon_bows() {
        let naked = mercenary(ROGUE, &[]);
        assert_eq!(check_mercenary(&naked, "sbw", Slot::RightHand), Ok(vec![]));
        assert_eq!(check_mercenary(&naked, "am1", Slot::RightHand), Ok(vec![]));
    }

    #[tag(unit)]
    #[test]
    fn a_rogue_refuses_a_crossbow_and_other_weapons() {
        let naked = mercenary(ROGUE, &[]);
        for code in ["lxb", "ssd", "spr"] {
            assert_eq!(
                check_mercenary(&naked, code, Slot::RightHand),
                Err(EquipRefusal::MercenaryCannotUse),
                "{code}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_desert_mercenary_takes_spears_polearms_and_javelins() {
        let naked = mercenary(DESERT, &[]);
        for code in ["spr", "bar", "jav"] {
            assert_eq!(
                check_mercenary(&naked, code, Slot::RightHand),
                Ok(vec![]),
                "{code}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_desert_mercenary_refuses_amazon_spears_and_other_weapons() {
        let naked = mercenary(DESERT, &[]);
        for code in ["am3", "am5"] {
            assert_eq!(
                check_mercenary(&naked, code, Slot::RightHand),
                Err(EquipRefusal::ClassRestricted {
                    required_class_id: AMAZON
                }),
                "{code}"
            );
        }
        for code in ["sbw", "ssd"] {
            assert_eq!(
                check_mercenary(&naked, code, Slot::RightHand),
                Err(EquipRefusal::MercenaryCannotUse),
                "{code}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_rogue_and_a_desert_mercenary_use_no_left_hand() {
        for mercenary_type in [ROGUE, DESERT] {
            let naked = mercenary(mercenary_type, &[]);
            for code in ["buc", "aqv", "jav"] {
                assert_eq!(
                    check_mercenary(&naked, code, Slot::LeftHand),
                    Err(EquipRefusal::NotAMercenarySlot),
                    "mercenary {mercenary_type}, {code}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn an_iron_wolf_takes_a_one_handed_sword_and_a_shield() {
        let naked = mercenary(IRON_WOLF, &[]);
        assert_eq!(check_mercenary(&naked, "ssd", Slot::RightHand), Ok(vec![]));
        assert_eq!(check_mercenary(&naked, "buc", Slot::LeftHand), Ok(vec![]));
        let armed = mercenary(IRON_WOLF, &[("ssd", Slot::RightHand)]);
        assert_eq!(check_mercenary(&armed, "buc", Slot::LeftHand), Ok(vec![]));
        let shielded = mercenary(IRON_WOLF, &[("buc", Slot::LeftHand)]);
        assert_eq!(
            check_mercenary(&shielded, "ssd", Slot::RightHand),
            Ok(vec![])
        );
    }

    #[tag(unit)]
    #[test]
    fn an_iron_wolf_refuses_a_two_handed_sword_and_other_weapons() {
        let naked = mercenary(IRON_WOLF, &[]);
        for code in ["2hs", "hax", "sbw"] {
            assert_eq!(
                check_mercenary(&naked, code, Slot::RightHand),
                Err(EquipRefusal::MercenaryCannotUse),
                "{code}"
            );
        }
        assert_eq!(
            check_mercenary(&naked, "ssd", Slot::LeftHand),
            Err(EquipRefusal::WrongSlot {
                accepted: vec![Slot::RightHand]
            })
        );
        assert_eq!(
            check_mercenary(&naked, "buc", Slot::RightHand),
            Err(EquipRefusal::WrongSlot {
                accepted: vec![Slot::LeftHand]
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn an_iron_wolf_refuses_the_class_shields() {
        let naked = mercenary(IRON_WOLF, &[]);
        assert_eq!(
            check_mercenary(&naked, "pa1", Slot::LeftHand),
            Err(EquipRefusal::ClassRestricted {
                required_class_id: PALADIN
            })
        );
        assert_eq!(
            check_mercenary(&naked, "ne1", Slot::LeftHand),
            Err(EquipRefusal::ClassRestricted {
                required_class_id: NECROMANCER
            })
        );
        assert_eq!(
            check_mercenary(&naked, "wa6", Slot::LeftHand),
            Err(EquipRefusal::ClassRestricted {
                required_class_id: WARLOCK
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_barbarian_mercenary_takes_a_sword_one_or_two_handed() {
        let naked = mercenary(BARBARIAN_MERCENARY, &[]);
        for code in ["ssd", "2hs"] {
            assert_eq!(
                check_mercenary(&naked, code, Slot::RightHand),
                Ok(vec![]),
                "{code}"
            );
        }
        assert_eq!(
            check_mercenary(&naked, "hax", Slot::RightHand),
            Err(EquipRefusal::MercenaryCannotUse)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_barbarian_mercenary_takes_a_second_one_handed_sword_but_no_shield() {
        let armed = mercenary(BARBARIAN_MERCENARY, &[("ssd", Slot::RightHand)]);
        assert_eq!(check_mercenary(&armed, "ssd", Slot::LeftHand), Ok(vec![]));
        assert_eq!(
            check_mercenary(&armed, "2hs", Slot::LeftHand),
            Err(EquipRefusal::WrongSlot {
                accepted: vec![Slot::RightHand]
            })
        );
        assert_eq!(
            check_mercenary(&armed, "buc", Slot::LeftHand),
            Err(EquipRefusal::MercenaryCannotUse)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_two_handed_sword_takes_both_hands_of_the_barbarian_mercenary() {
        let two_handed = mercenary(BARBARIAN_MERCENARY, &[("2hs", Slot::RightHand)]);
        assert_eq!(
            check_mercenary(&two_handed, "ssd", Slot::LeftHand),
            Err(EquipRefusal::NeedsBothHands)
        );
        let one_handed = mercenary(BARBARIAN_MERCENARY, &[("ssd", Slot::LeftHand)]);
        assert_eq!(
            check_mercenary(&one_handed, "2hs", Slot::RightHand),
            Err(EquipRefusal::NeedsBothHands)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_slot_taken_on_the_mercenary_is_refused() {
        let capped = mercenary(IRON_WOLF, &[("cap", Slot::Head)]);
        assert_eq!(
            check_mercenary(&capped, "cap", Slot::Head),
            Err(EquipRefusal::SlotTaken)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_items_of_the_character_do_not_take_the_slots_of_the_mercenary() {
        let capped = Character {
            items: vec![worn("cap", Slot::Head)],
            ..mercenary(IRON_WOLF, &[])
        };
        assert_eq!(check_mercenary(&capped, "cap", Slot::Head), Ok(vec![]));
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_of_unknown_experience_gets_no_strength_nor_dexterity_warning() {
        // its level, and so its strength and dexterity, are unknown; uap (Shako): reqstr 50;
        // sbw (Short Bow): reqdex 15
        assert_eq!(
            check_mercenary(&mercenary(IRON_WOLF, &[]), "uap", Slot::Head),
            Ok(vec![])
        );
        assert_eq!(
            check_mercenary(&mercenary(ROGUE, &[]), "sbw", Slot::RightHand),
            Ok(vec![])
        );
    }

    /// Rogue mercenary of level 1 (no experience: strength 35, dexterity 45, the values of the
    /// first row of its type), who wears `items` with their stats.
    fn rogue_wearing(items: Vec<Item>) -> Character {
        Character {
            mercenary_experience: Some(0),
            merc_items: items,
            ..mercenary(ROGUE, &[])
        }
    }

    #[tag(unit)]
    #[test]
    fn the_strength_and_dexterity_of_the_mercenary_are_those_of_its_type_and_level() {
        // uap (Shako): reqstr 50; lbw (Long Bow): reqstr 22, reqdex 19; 6lb (Shadow Bow):
        // reqstr 52, reqdex 188
        let naked = rogue_wearing(vec![]);
        assert_eq!(
            check_mercenary(&naked, "uap", Slot::Head),
            Ok(vec![EquipWarning::Strength {
                required: 50,
                actual: 35,
                base: 35
            }])
        );
        assert_eq!(check_mercenary(&naked, "lbw", Slot::RightHand), Ok(vec![]));
        assert_eq!(
            check_mercenary(&naked, "6lb", Slot::RightHand),
            Ok(vec![
                EquipWarning::Strength {
                    required: 52,
                    actual: 35,
                    base: 35
                },
                EquipWarning::Dexterity {
                    required: 188,
                    actual: 45,
                    base: 45
                }
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_items_the_mercenary_wears_raise_its_strength_and_dexterity() {
        let torso = Item {
            stats: vec![stat(STRENGTH, 15), stat(DEXTERITY, 143)],
            ..worn("qui", Slot::Torso)
        };
        let dressed = rogue_wearing(vec![torso.clone()]);
        assert_eq!(check_mercenary(&dressed, "uap", Slot::Head), Ok(vec![]));
        assert_eq!(
            check_mercenary(&dressed, "6lb", Slot::RightHand),
            Ok(vec![EquipWarning::Strength {
                required: 52,
                actual: 50,
                base: 35
            }])
        );
        let less_dexterous = Item {
            stats: vec![stat(STRENGTH, 17), stat(DEXTERITY, 142)],
            ..torso
        };
        assert_eq!(
            check_mercenary(&rogue_wearing(vec![less_dexterous]), "6lb", Slot::RightHand),
            Ok(vec![EquipWarning::Dexterity {
                required: 188,
                actual: 187,
                base: 45
            }])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_charms_of_the_character_do_not_raise_the_mercenary() {
        let charm = Item {
            page: Some(0),
            stats: vec![stat(STRENGTH, 20)],
            ..item("cm1")
        };
        let charmed = Character {
            items: vec![charm],
            ..rogue_wearing(vec![])
        };
        assert_eq!(
            check_mercenary(&charmed, "uap", Slot::Head),
            Ok(vec![EquipWarning::Strength {
                required: 50,
                actual: 35,
                base: 35
            }])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_mercenary_warns_against_the_complete_requirement_of_the_item() {
        // uap (Shako): reqstr 50, ethereal 40; the rogue of level 1 has 35
        assert_eq!(
            check_equip(
                GameKind::Warlock,
                &rogue_wearing(vec![]),
                &ethereal("uap"),
                None,
                Wearer::Mercenary,
                Slot::Head
            ),
            Ok(vec![EquipWarning::Strength {
                required: 40,
                actual: 35,
                base: 35
            }])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_active_items_of_the_character_raise_its_strength_and_dexterity() {
        // lax (Large Axe): reqstr 35; sbw (Short Bow): reqdex 15
        let charm = |page, strength, dexterity| Item {
            page: Some(page),
            stats: vec![stat(STRENGTH, strength), stat(DEXTERITY, dexterity)],
            ..item("cm1")
        };
        let ring = Item {
            stats: vec![stat(STRENGTH, 5), stat(DEXTERITY, 5)],
            ..worn("rin", Slot::RightRing)
        };
        let charmed = Character {
            items: vec![charm(0, 5, 5), ring.clone()],
            ..with_stats(BARBARIAN, 25, 5)
        };
        assert_eq!(check(&charmed, "lax", Slot::RightHand), Ok(vec![]));
        assert_eq!(check(&charmed, "sbw", Slot::RightHand), Ok(vec![]));
        // a charm of the stash does not count
        let stashed = Character {
            items: vec![charm(4, 5, 5), ring],
            ..with_stats(BARBARIAN, 25, 5)
        };
        assert_eq!(
            check(&stashed, "lax", Slot::RightHand),
            Ok(vec![EquipWarning::Strength {
                required: 35,
                actual: 30,
                base: 25
            }])
        );
        assert_eq!(
            check(&stashed, "sbw", Slot::RightHand),
            Ok(vec![EquipWarning::Dexterity {
                required: 15,
                actual: 10,
                base: 5
            }])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_hand_is_warned_with_its_weapon_set_and_another_slot_with_the_set_in_hand() {
        // the shield of the set I gives 10 strength, that of the set II 20
        let shield = |slot, strength| Item {
            stats: vec![stat(STRENGTH, strength)],
            ..worn("buc", slot)
        };
        let armed = |weapon_set_in_hand| Character {
            weapon_set_in_hand,
            items: vec![shield(Slot::LeftHand, 10), shield(Slot::LeftHandSwap, 20)],
            ..with_stats(BARBARIAN, 20, 5)
        };
        // War Axe, held in one hand: 67 strength asked for; War Boots: 125
        let warned = |required, actual| {
            let base = 20;
            Ok(vec![EquipWarning::Strength {
                required,
                actual,
                base,
            }])
        };
        for (in_hand, with_it) in [(WeaponSet::First, 30), (WeaponSet::Second, 40)] {
            let character = armed(in_hand);
            assert_eq!(check(&character, "wax", Slot::RightHand), warned(67, 30));
            assert_eq!(
                check(&character, "wax", Slot::RightHandSwap),
                warned(67, 40)
            );
            assert_eq!(check(&character, "xhb", Slot::Feet), warned(125, with_it));
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_the_wearer_cannot_use_does_not_raise_its_strength() {
        // xhb (War Boots): reqstr 125, which their own +10 strength does not make
        let boots = Item {
            stats: vec![stat(STRENGTH, 10)],
            ..worn("xhb", Slot::Feet)
        };
        let booted = Character {
            level: 99,
            items: vec![boots],
            ..with_stats(BARBARIAN, 30, 5)
        };
        assert_eq!(
            check(&booted, "lax", Slot::RightHand),
            Ok(vec![EquipWarning::Strength {
                required: 35,
                actual: 30,
                base: 30
            }])
        );
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn an_unknown_item_in_the_other_hand_does_not_block() {
        let unknown = character(AMAZON, &[("zzz", Slot::RightHand)]);
        assert_eq!(check(&unknown, "lax", Slot::LeftHand), Ok(vec![]));
    }

    #[tag(unit)]
    #[test]
    fn a_strength_below_the_requirement_is_a_warning() {
        // lax (Large Axe): reqstr 35
        assert_eq!(
            check(&with_stats(BARBARIAN, 34, 0), "lax", Slot::RightHand),
            Ok(vec![EquipWarning::Strength {
                required: 35,
                actual: 34,
                base: 34
            }])
        );
        assert_eq!(
            check(&with_stats(BARBARIAN, 35, 0), "lax", Slot::RightHand),
            Ok(vec![])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_dexterity_below_the_requirement_is_a_warning() {
        // sbw (Short Bow): no reqstr, reqdex 15
        assert_eq!(
            check(&with_stats(AMAZON, 0, 14), "sbw", Slot::RightHand),
            Ok(vec![EquipWarning::Dexterity {
                required: 15,
                actual: 14,
                base: 14
            }])
        );
        assert_eq!(
            check(&with_stats(AMAZON, 0, 15), "sbw", Slot::RightHand),
            Ok(vec![])
        );
    }

    #[tag(unit)]
    #[test]
    fn an_armor_requirement_is_checked_too() {
        // uap (Shako): reqstr 50
        assert_eq!(
            check(&with_stats(AMAZON, 49, 0), "uap", Slot::Head),
            Ok(vec![EquipWarning::Strength {
                required: 50,
                actual: 49,
                base: 49
            }])
        );
    }

    #[tag(unit)]
    #[test]
    fn class_level_strength_and_dexterity_warnings_come_together_in_this_order() {
        // am1 (Stag Bow, amazon only): reqstr 30, reqdex 45
        let weak_beginner = Character {
            level: 1,
            ..with_stats(SORCERESS, 29, 44)
        };
        assert_eq!(
            check_leveled(&weak_beginner, "am1", Some(18), Slot::RightHand),
            Ok(vec![
                EquipWarning::Class {
                    required_class_id: AMAZON
                },
                EquipWarning::Level {
                    required: 18,
                    actual: 1
                },
                EquipWarning::Strength {
                    required: 30,
                    actual: 29,
                    base: 29
                },
                EquipWarning::Dexterity {
                    required: 45,
                    actual: 44,
                    base: 44
                },
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_without_requirement_warns_nothing() {
        let weakling = with_stats(AMAZON, 0, 0);
        assert_eq!(check(&weakling, "cap", Slot::Head), Ok(vec![]));
        assert_eq!(check(&weakling, "rin", Slot::RightRing), Ok(vec![]));
    }

    /// Checks the equipping of `item`, without level requirement, by `character` itself on
    /// `slot`.
    fn check_item(
        character: &Character,
        item: &Item,
        slot: Slot,
    ) -> Result<Vec<EquipWarning>, EquipRefusal> {
        check_equip(
            GameKind::Warlock,
            character,
            item,
            None,
            Wearer::Character,
            slot,
        )
    }

    /// Ethereal item of base `code`.
    fn ethereal(code: &str) -> Item {
        Item {
            flags: ItemFlags::new(FLAG_IDENTIFIED | FLAG_ETHEREAL),
            ..item(code)
        }
    }

    #[tag(unit)]
    #[test]
    fn an_ethereal_item_warns_against_its_requirement_10_points_lower() {
        // am1 (Stag Bow): reqstr 30, reqdex 45, ethereal 20 and 35
        let bow = ethereal("am1");
        assert_eq!(
            check_item(&with_stats(AMAZON, 19, 34), &bow, Slot::RightHand),
            Ok(vec![
                EquipWarning::Strength {
                    required: 20,
                    actual: 19,
                    base: 19
                },
                EquipWarning::Dexterity {
                    required: 35,
                    actual: 34,
                    base: 34
                }
            ])
        );
        assert_eq!(
            check_item(&with_stats(AMAZON, 20, 35), &bow, Slot::RightHand),
            Ok(vec![])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_requirement_percent_of_the_item_changes_its_warnings() {
        // 7s8 (Thresher): reqstr 152, reqdex 118; -25 % (the Reaper's Toll): 114 and 89
        let reapers_toll = Item {
            stats: vec![stat(ITEM_REQ_PERCENT, -25)],
            ..item("7s8")
        };
        assert_eq!(
            check_item(
                &with_stats(BARBARIAN, 113, 88),
                &reapers_toll,
                Slot::RightHand
            ),
            Ok(vec![
                EquipWarning::Strength {
                    required: 114,
                    actual: 113,
                    base: 113
                },
                EquipWarning::Dexterity {
                    required: 89,
                    actual: 88,
                    base: 88
                }
            ])
        );
        assert_eq!(
            check_item(
                &with_stats(BARBARIAN, 114, 89),
                &reapers_toll,
                Slot::RightHand
            ),
            Ok(vec![])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_socketed_jewel_lowers_the_requirement_its_holder_warns_against() {
        // uap (Shako): reqstr 50; a jewel of -20 %: 40
        let shako = Item {
            socketed: vec![Item {
                stats: vec![stat(ITEM_REQ_PERCENT, -20)],
                ..item("jew")
            }],
            ..item("uap")
        };
        assert_eq!(
            check_item(&with_stats(AMAZON, 39, 0), &shako, Slot::Head),
            Ok(vec![EquipWarning::Strength {
                required: 40,
                actual: 39,
                base: 39
            }])
        );
        assert_eq!(
            check_item(&with_stats(AMAZON, 40, 0), &shako, Slot::Head),
            Ok(vec![])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_socketed_hel_rune_lowers_the_requirement_its_holder_warns_against() {
        // uap (Shako): reqstr 50; a Hel gives -15 % to a helm: 50 - 7.5
        let shako = Item {
            socketed: vec![item("r15")],
            ..item("uap")
        };
        assert_eq!(
            check_item(&with_stats(AMAZON, 42, 0), &shako, Slot::Head),
            Ok(vec![EquipWarning::Strength {
                required: 43,
                actual: 42,
                base: 42
            }])
        );
        assert_eq!(
            check_item(&with_stats(AMAZON, 43, 0), &shako, Slot::Head),
            Ok(vec![])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_level_below_the_required_level_is_a_warning() {
        assert_eq!(
            check_leveled(&at_level(AMAZON, 42), "uap", Some(43), Slot::Head),
            Ok(vec![EquipWarning::Level {
                required: 43,
                actual: 42
            }])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_level_equal_to_or_above_the_required_level_warns_nothing() {
        assert_eq!(
            check_leveled(&at_level(AMAZON, 43), "uap", Some(43), Slot::Head),
            Ok(vec![])
        );
        assert_eq!(
            check_leveled(&at_level(AMAZON, 44), "uap", Some(43), Slot::Head),
            Ok(vec![])
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_without_required_level_warns_nothing_at_level_one() {
        assert_eq!(
            check_leveled(&at_level(AMAZON, 1), "cap", None, Slot::Head),
            Ok(vec![])
        );
    }

    /// Type of Lydia's mercenary, a desert mercenary of the expansion.
    const LYDIAS_MERCENARY: u16 = 11;
    /// Experience of Lydia's mercenary: level 94.
    const LEVEL_94: u32 = 100_734_770;

    /// Sorceress of level `level` whose mercenary of type `LYDIAS_MERCENARY` has `experience`
    /// (none if unknown) and wears nothing.
    fn experienced_mercenary(experience: Option<u32>, level: u8) -> Character {
        Character {
            level,
            mercenary_experience: experience,
            ..mercenary(LYDIAS_MERCENARY, &[])
        }
    }

    /// Checks the equipping of `code`, which requires the level `required_level`, by the
    /// mercenary of `character` on `slot`.
    fn check_mercenary_leveled(
        character: &Character,
        code: &str,
        required_level: Option<u32>,
        slot: Slot,
    ) -> Result<Vec<EquipWarning>, EquipRefusal> {
        check_equip(
            GameKind::Warlock,
            character,
            &item(code),
            required_level,
            Wearer::Mercenary,
            slot,
        )
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_below_the_required_level_is_a_warning_against_its_own_level() {
        // the level of the sorceress (99) is not the one of her mercenary (94)
        assert_eq!(
            check_mercenary_leveled(
                &experienced_mercenary(Some(LEVEL_94), 99),
                "cap",
                Some(95),
                Slot::Head
            ),
            Ok(vec![EquipWarning::Level {
                required: 95,
                actual: 94
            }])
        );
        // a mercenary without experience is of level 1
        assert_eq!(
            check_mercenary_leveled(
                &experienced_mercenary(Some(0), 99),
                "cap",
                Some(2),
                Slot::Head
            ),
            Ok(vec![EquipWarning::Level {
                required: 2,
                actual: 1
            }])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_at_or_above_the_required_level_gets_no_warning() {
        // the level of the sorceress (1) is not the one of her mercenary (94)
        let veteran = experienced_mercenary(Some(LEVEL_94), 1);
        for required in [None, Some(93), Some(94)] {
            assert_eq!(
                check_mercenary_leveled(&veteran, "cap", required, Slot::Head),
                Ok(vec![]),
                "required level {required:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_of_unknown_experience_gets_no_level_warning() {
        assert_eq!(
            check_mercenary_leveled(&experienced_mercenary(None, 1), "cap", Some(99), Slot::Head),
            Ok(vec![])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_lack_of_level_does_not_hide_a_refusal_of_the_mercenary() {
        // a class item of another class is a refusal for the mercenary, not a warning; an
        // unknown mercenary type is refused whatever its experience
        assert_eq!(
            check_mercenary_leveled(
                &experienced_mercenary(Some(0), 1),
                "ba1",
                Some(3),
                Slot::Head
            ),
            Err(EquipRefusal::ClassRestricted {
                required_class_id: BARBARIAN
            })
        );
        let unknown = Character {
            mercenary_type: Some(39),
            ..experienced_mercenary(Some(0), 1)
        };
        assert_eq!(
            check_mercenary_leveled(&unknown, "cap", Some(3), Slot::Head),
            Err(EquipRefusal::UnknownMercenary)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_lack_of_level_does_not_hide_a_refusal() {
        let capped = Character {
            items: vec![worn("cap", Slot::Head)],
            ..at_level(AMAZON, 1)
        };
        assert_eq!(
            check_leveled(&capped, "uap", Some(43), Slot::Head),
            Err(EquipRefusal::SlotTaken)
        );
    }

    #[tag(unit)]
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

    /// The first free slot where `wearer` of `character` can equip `code`, which requires the
    /// level `required_level`.
    fn first_free(
        character: &Character,
        code: &str,
        required_level: Option<u32>,
        wearer: Wearer,
    ) -> Result<(Slot, Vec<EquipWarning>), EquipRefusal> {
        first_free_slot(
            GameKind::Warlock,
            character,
            &item(code),
            required_level,
            wearer,
        )
    }

    #[tag(unit)]
    #[test]
    fn a_ring_goes_to_the_first_free_ring_slot() {
        let character_with = |items: &[(&str, Slot)]| character(SORCERESS, items);
        assert_eq!(
            first_free(&character_with(&[]), "rin", None, Wearer::Character),
            Ok((Slot::RightRing, vec![]))
        );
        assert_eq!(
            first_free(
                &character_with(&[("rin", Slot::RightRing)]),
                "rin",
                None,
                Wearer::Character
            ),
            Ok((Slot::LeftRing, vec![]))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_first_free_slot_comes_with_its_warnings() {
        assert_eq!(
            first_free(&at_level(AMAZON, 1), "uap", Some(43), Wearer::Character),
            Ok((
                Slot::Head,
                vec![EquipWarning::Level {
                    required: 43,
                    actual: 1
                }]
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_without_a_slot_goes_to_a_hand_of_the_set_in_hand_then_of_the_other_one() {
        let first = [Slot::RightHand, Slot::LeftHand];
        let second = [Slot::RightHandSwap, Slot::LeftHandSwap];
        for (weapon_set_in_hand, in_hand, other) in [
            (WeaponSet::First, first, second),
            (WeaponSet::Second, second, first),
        ] {
            let mut worn_items = vec![];
            for (code, slot) in [
                ("dgr", in_hand[0]),
                ("buc", in_hand[1]),
                ("dgr", other[0]),
                ("buc", other[1]),
            ] {
                let armed = Character {
                    weapon_set_in_hand,
                    strength: 99,
                    dexterity: 99,
                    ..character(SORCERESS, &worn_items)
                };
                assert_eq!(
                    first_free(&armed, code, None, Wearer::Character),
                    Ok((slot, vec![]))
                );
                worn_items.push((code, slot));
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn the_first_free_hand_of_the_mercenary_does_not_follow_the_set_in_hand() {
        let naked = Character {
            weapon_set_in_hand: WeaponSet::Second,
            ..mercenary(DESERT, &[])
        };
        assert_eq!(
            first_free(&naked, "spr", None, Wearer::Mercenary),
            Ok((Slot::RightHand, vec![]))
        );
        let armed = Character {
            weapon_set_in_hand: WeaponSet::Second,
            ..mercenary(DESERT, &[("spr", Slot::RightHand)])
        };
        assert_eq!(
            first_free(&armed, "spr", None, Wearer::Mercenary),
            Err(EquipRefusal::SlotTaken)
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_whose_slots_are_all_taken_finds_its_slot_taken() {
        let ringed = character(
            SORCERESS,
            &[("rin", Slot::RightRing), ("rin", Slot::LeftRing)],
        );
        assert_eq!(
            first_free(&ringed, "rin", None, Wearer::Character),
            Err(EquipRefusal::SlotTaken)
        );
    }

    /// What `class_id` answers to `code` without a slot, when it wears `items` and its second
    /// weapon set is full.
    fn first_free_in_the_first_set(
        class_id: u8,
        items: &[(&str, Slot)],
        code: &str,
    ) -> Result<(Slot, Vec<EquipWarning>), EquipRefusal> {
        let second_set = [("hax", Slot::RightHandSwap), ("buc", Slot::LeftHandSwap)];
        let worn = [items, &second_set].concat();
        first_free(&character(class_id, &worn), code, None, Wearer::Character)
    }

    #[tag(unit)]
    #[test]
    fn a_shield_refused_by_the_free_hand_of_a_warlock_says_that_only_a_grimoire_goes_there() {
        for taken in [Slot::RightHand, Slot::LeftHand] {
            assert_eq!(
                first_free_in_the_first_set(WARLOCK, &[("6cs", taken)], "buc"),
                Err(EquipRefusal::OnlyAGrimoire),
                "a staff on {taken:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_refused_by_a_free_hand_gives_the_rule_of_the_hands_for_every_class() {
        for class_id in CLASSES.into_iter().filter(|&class| class != WARLOCK) {
            assert_eq!(
                first_free_in_the_first_set(class_id, &[("6cs", Slot::RightHand)], "buc"),
                Err(EquipRefusal::NeedsBothHands),
                "class {class_id}"
            );
        }
        assert_eq!(
            first_free_in_the_first_set(SORCERESS, &[("hax", Slot::RightHand)], "ssd"),
            Err(EquipRefusal::TwoWeaponsNotAllowed)
        );
        assert_eq!(
            first_free_in_the_first_set(AMAZON, &[("lxb", Slot::RightHand)], "aqv"),
            Err(EquipRefusal::QuiverMismatch)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_free_hand_of_the_second_set_gives_its_rule_when_the_first_set_is_full() {
        let armed = character(
            WARLOCK,
            &[
                ("6cs", Slot::RightHand),
                ("wa6", Slot::LeftHand),
                ("6cs", Slot::RightHandSwap),
            ],
        );
        assert_eq!(
            first_free(&armed, "buc", None, Wearer::Character),
            Err(EquipRefusal::OnlyAGrimoire)
        );
    }

    #[tag(unit)]
    #[test]
    fn of_two_free_hands_refused_by_a_rule_the_first_one_gives_the_refusal() {
        // a staff goes next to neither the arrows (quiver rule) nor the bow (two-handed rule)
        let armed = character(
            AMAZON,
            &[("aqv", Slot::RightHand), ("sbw", Slot::RightHandSwap)],
        );
        assert_eq!(
            first_free(&armed, "6cs", None, Wearer::Character),
            Err(EquipRefusal::QuiverMismatch)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_shield_finds_its_slot_taken_when_every_hand_is_taken() {
        let held = [("6cs", Slot::RightHand), ("wa6", Slot::LeftHand)];
        assert_eq!(
            first_free_in_the_first_set(WARLOCK, &held, "buc"),
            Err(EquipRefusal::SlotTaken)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_shield_refused_by_the_first_weapon_set_goes_to_the_second_one() {
        for class_id in CLASSES {
            let wielding = character(class_id, &[("6cs", Slot::RightHand)]);
            assert_eq!(
                first_free(&wielding, "buc", None, Wearer::Character),
                Ok((Slot::RightHandSwap, vec![])),
                "class {class_id}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_free_hand_of_a_barbarian_mercenary_gives_the_rule_of_the_hands() {
        // 2hs (Two-Handed Sword) takes both hands of a mercenary
        let wielding = mercenary(BARBARIAN_MERCENARY, &[("2hs", Slot::RightHand)]);
        assert_eq!(
            first_free(&wielding, "ssd", None, Wearer::Mercenary),
            Err(EquipRefusal::NeedsBothHands)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_two_handed_weapon_goes_to_the_first_set_whose_other_hand_is_free() {
        // the right hand is free, but the shield holds the other one
        let shielded = character(BARBARIAN, &[("buc", Slot::LeftHand)]);
        assert_eq!(
            first_free(&shielded, "lax", None, Wearer::Character),
            Ok((Slot::RightHandSwap, vec![]))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_no_slot_takes_is_refused_by_every_slot() {
        let naked = character(SORCERESS, &[]);
        assert_eq!(
            first_free(&naked, "r01", None, Wearer::Character),
            Err(EquipRefusal::NotEquippable)
        );
        assert_eq!(
            first_free(&naked, "rin", None, Wearer::Mercenary),
            Err(EquipRefusal::NoMercenary)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_mercenary_gets_the_first_free_slot_its_own_rules_allow() {
        let naked = mercenary(DESERT, &[]);
        assert_eq!(
            first_free(&naked, "cap", None, Wearer::Mercenary),
            Ok((Slot::Head, vec![]))
        );
        assert_eq!(
            first_free(&naked, "qui", None, Wearer::Mercenary),
            Ok((Slot::Torso, vec![]))
        );
        assert_eq!(
            first_free(&naked, "spr", None, Wearer::Mercenary),
            Ok((Slot::RightHand, vec![]))
        );
        // the neck, which the mercenary does not use, does not hide the taken torso
        let armoured = mercenary(DESERT, &[("qui", Slot::Torso)]);
        assert_eq!(
            first_free(&armoured, "qui", None, Wearer::Mercenary),
            Err(EquipRefusal::SlotTaken)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_mercenary_refuses_what_its_rules_refuse_on_every_slot() {
        let naked = mercenary(DESERT, &[]);
        // a ring and a sword go on no slot of a desert mercenary
        for code in ["rin", "ssd"] {
            assert_eq!(
                first_free(&naked, code, None, Wearer::Mercenary),
                Err(EquipRefusal::MercenaryCannotUse),
                "{code}"
            );
        }
        assert_eq!(
            first_free(&naked, "am3", None, Wearer::Mercenary),
            Err(EquipRefusal::ClassRestricted {
                required_class_id: AMAZON
            })
        );
    }
}
