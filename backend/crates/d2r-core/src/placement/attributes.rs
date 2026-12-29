//! Effective strength and dexterity of a wearer: its base values raised by the stats of the
//! items that are active on it, as the game counts them for the requirements of an item.
//!
//! - the character: the items it wears on slots 1 to 3 and 6 to 10, those of the hands of the
//!   weapon set asked for (slots 4 and 5 for the set I, 11 and 12 for the set II) and the charms
//!   of its inventory (not those of its personal stash or of its cube); its mercenary's items do
//!   not count;
//! - the mercenary: its base values from `hireling.txt` at its level, and the items it wears.
//!
//! An active item gives its own stats, its runeword stats, the stats of the items in its
//! sockets and the properties of the runes and gems there (`gems.txt`, by the kind of the
//! item); a set item, the lists of its own set bonuses that the active pieces of its set make
//! active, and the whole set its bonuses (`sets.txt`) by the number of active pieces: strength
//! and dexterity, and their "per character level" variants (in eighths of the level of the
//! wearer, rounded down).
//!
//! An item counts only when its wearer meets its requirements, as in the game: its complete
//! required level, its class, and its complete required strength and dexterity, compared with
//! the base values of the wearer raised by the other items that count, never by the item
//! itself. Every active item counts at first; the items whose requirements are not met are
//! dropped together, then the others are checked again without them, until none drops. A
//! dropped item gives nothing: neither its stats nor its sockets, and it is not a worn piece
//! of its set.

use std::collections::{BTreeMap, HashSet};

use d2r_save::character::Character;
use d2r_save::item::{Item, ItemStat, Mode, QualityData};
pub use d2r_save::weapon_set::WeaponSet;

use crate::codec_tables::{Category, CodecTables, StatDef};
use crate::describe::item_describer::ItemDescriber;
use crate::describe::required_attributes::{RequiredAttributes, required_attributes};
use crate::describe::stats::poison_lengths;
use crate::game_mode::GameKind;
use crate::gems::Socketed;
use crate::mercenaries::Mercenaries;
use crate::placement::equipment::required_class_id;
use crate::properties::Property;
use crate::uniques_and_sets::{SetItemDef, UniquesAndSets};

/// A strength or a dexterity: the base value and the value the active items make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attribute {
    /// Value without the bonuses of the items.
    pub base: u32,
    /// Value with the bonuses of the active items, never below zero.
    pub effective: u32,
}

/// Strength and dexterity of a wearer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attributes {
    /// Strength.
    pub strength: Attribute,
    /// Dexterity.
    pub dexterity: Attribute,
}

/// The bonuses of the active items of a wearer, summed by stat identifier
/// (`itemstatcost.txt`) and by layer (the parameter of the stat: the skill of an aura, the
/// skill and the level of a chance to cast; 0 for a stat without layer), the "per character level" stats already resolved into the stat
/// they change (`item_stamina_perlevel` excepted: the game does not add it to the maximum
/// stamina).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatTotals {
    /// The sums, by stat and layer.
    sums: BTreeMap<(i32, i32), i64>,
    /// The part of the sum of a stat and layer that a "per character level" stat gives, before it is
    /// rounded down, in eighths of a point ([`EIGHTHS`]).
    per_level: BTreeMap<(i32, i32), i64>,
}

impl StatTotals {
    /// Summed value of the stat `id`, all its layers together, 0 when no active item gives it.
    pub fn get(&self, id: i32) -> i64 {
        self.by_layer(id).map(|(_, value)| value).sum()
    }

    /// The value of the stat `id` without what a "per character level" stat gives to it.
    pub(crate) fn without_per_level(&self, id: i32) -> i64 {
        let per_level = self.per_level.range((id, i32::MIN)..=(id, i32::MAX));
        let points = per_level.map(|(_, eighths)| eighths.div_euclid(EIGHTHS));
        self.get(id) - points.sum::<i64>()
    }

    /// The stats that a "per character level" stat gives, each with its layer.
    pub(crate) fn given_per_level(&self) -> impl Iterator<Item = (i32, i32)> {
        self.per_level.keys().copied()
    }

    /// The value of `stat`, a stat and its layer, before what a "per character level" stat gives to
    /// it is rounded down, in eighths of a point ([`EIGHTHS`]).
    pub(crate) fn in_eighths(&self, stat: (i32, i32)) -> i64 {
        let [points, per_level] =
            [&self.sums, &self.per_level].map(|values| values.get(&stat).copied().unwrap_or(0));
        points * EIGHTHS + per_level.rem_euclid(EIGHTHS)
    }

    /// These totals before what the "per character level" stats give is rounded down, every value in
    /// eighths of a point ([`EIGHTHS`]).
    pub(crate) fn all_in_eighths(&self) -> StatTotals {
        let sums = self.sums.keys().map(|&stat| (stat, self.in_eighths(stat)));
        let per_level = self.per_level.iter();
        StatTotals {
            sums: sums.collect(),
            per_level: per_level
                .map(|(&stat, eighths)| (stat, eighths * EIGHTHS))
                .collect(),
        }
    }

    /// Replaces the value of `stat`, a stat and its layer, by `value`.
    pub(crate) fn set(&mut self, stat: (i32, i32), value: i64) {
        self.sums.insert(stat, value);
    }

    /// The layers of the stat `id` that the active items give, each with its summed value,
    /// sorted by layer; the layer 0 alone for a stat without layer.
    pub fn layers(&self, id: i32) -> Vec<(i32, i64)> {
        self.by_layer(id).collect()
    }

    /// Adds the bonuses `more` to these.
    pub(crate) fn add(&mut self, more: &StatTotals) {
        for (&key, value) in &more.sums {
            *self.sums.entry(key).or_default() += value;
        }
        for (&key, value) in &more.per_level {
            *self.per_level.entry(key).or_default() += value;
        }
    }

    /// The layers of the stat `id` with their value, in their order.
    fn by_layer(&self, id: i32) -> impl Iterator<Item = (i32, i64)> {
        self.sums
            .range((id, i32::MIN)..=(id, i32::MAX))
            .map(|(&(_, layer), &value)| (layer, value))
    }
}

impl FromIterator<(i32, i64)> for StatTotals {
    /// The sums of statistics without layer, given by identifier.
    fn from_iter<T: IntoIterator<Item = (i32, i64)>>(stats: T) -> Self {
        let mut totals = StatTotals::default();
        for (id, value) in stats {
            *totals.sums.entry((id, 0)).or_default() += value;
        }
        totals
    }
}

/// Where a part of the bonuses of the active items of a wearer comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ItemSource {
    /// The item at `index` in the items of its owner (`Character.items`, or `merc_items`
    /// for the mercenary): its own stats, those of its runeword and of the items in its
    /// sockets, and the properties of the runes and gems there.
    Item { index: usize },
    /// The own set bonuses of the set item at `index` that are active.
    OwnSetBonus { index: usize },
    /// The bonuses of the whole set `set_key` (`sets.txt`) with its `pieces` active pieces.
    SetBonus { set_key: String, pieces: usize },
}

/// The bonuses of one source, the "per character level" stats resolved on its own values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceTotals {
    /// The source.
    pub(crate) source: ItemSource,
    /// Its bonuses.
    pub(crate) totals: StatTotals,
    /// The length of each of its poisons, in frames ([`poison_lengths`]).
    pub(crate) poison_lengths: Vec<i64>,
}

/// The bonuses of the active items of a wearer, in total and by source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DetailedTotals {
    /// The total: the stats of every source summed, then the per level stats resolved.
    pub(crate) total: StatTotals,
    /// The sources: the active items (the worn items by their slot, then the charms of the
    /// inventory), each followed by its own set bonuses, then the whole sets.
    pub(crate) sources: Vec<SourceTotals>,
}

/// The bonuses of the items active on `character` with the weapon set `weapon_set`, in total
/// and by source.
pub(crate) fn character_detailed_totals(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> DetailedTotals {
    let counted = character_counted_items(kind, character, weapon_set);
    detailed_totals(kind, counted, character.level)
}

/// The items active on `character` with the weapon set `weapon_set` (worn in use, charms of
/// the inventory), then those of them that count for it, with their index in
/// `Character.items`. An item whose base, or that of an item in its sockets, the tables of
/// `kind` do not know is never active.
fn character_counted(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> (Vec<usize>, Vec<(usize, &Item)>) {
    let active: Vec<(usize, &Item)> = known(kind, &character.items)
        .filter(|(_, item)| worn_in_use(item, weapon_set) || charm_of_the_inventory(kind, item))
        .collect();
    let wearer = WearerProfile {
        level: character.level,
        class_id: Some(character.class_id),
        base: (character.strength, character.dexterity),
    };
    let indexes = active.iter().map(|&(index, _)| index).collect();
    (indexes, counted(kind, wearer, active.into_iter()))
}

/// The items active on `character` with the weapon set `weapon_set` that count for it, with
/// their index in `Character.items` (for its mercenary: [`mercenary_counted`]).
pub(crate) fn character_counted_items(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> Vec<(usize, &Item)> {
    character_counted(kind, character, weapon_set).1
}

/// The indexes of `active` that are not among the items of `counted`.
fn not_counted(active: impl IntoIterator<Item = usize>, counted: &[(usize, &Item)]) -> Vec<usize> {
    active
        .into_iter()
        .filter(|index| counted.iter().all(|&(kept, _)| kept != *index))
        .collect()
}

/// The bonuses of the items active on `character` when it uses the weapon set `weapon_set`.
pub fn character_totals(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> StatTotals {
    character_detailed_totals(kind, character, weapon_set).total
}

/// The bonuses of the items the mercenary of `character` wears; `None` without a mercenary,
/// or when its type or its experience is unknown.
pub fn mercenary_totals(kind: GameKind, character: &Character) -> Option<StatTotals> {
    let mercenary = mercenary_level(kind, character)?;
    Some(mercenary_items_totals(kind, character, mercenary))
}

/// Strength and dexterity of `character`, with the bonuses of the items active on it when it uses
/// the weapon set `weapon_set`.
pub fn character_attributes(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> Attributes {
    let totals = character_totals(kind, character, weapon_set);
    raise((character.strength, character.dexterity), &totals)
}

/// Strength and dexterity of the mercenary of `character`, with the bonuses of the items it
/// wears; `None` without a mercenary, or when its type or its experience is unknown.
pub fn mercenary_attributes(kind: GameKind, character: &Character) -> Option<Attributes> {
    let mercenary = mercenary_level(kind, character)?;
    let totals = mercenary_items_totals(kind, character, mercenary);
    Some(raise(
        WearerProfile::mercenary(kind, mercenary).base,
        &totals,
    ))
}

/// Type and level of the mercenary of `character`, `None` without a mercenary, or when its
/// type or its experience is unknown.
pub(crate) fn mercenary_level(kind: GameKind, character: &Character) -> Option<(u16, u8)> {
    let mercenary_type = character.mercenary_type?;
    let level = Mercenaries::game(kind).level(mercenary_type, character.mercenary_experience?)?;
    Some((mercenary_type, level))
}

/// The bonuses of the items the mercenary of `character`, of type and level `mercenary` (see
/// [`mercenary_level`]), wears: the mercenary only has these items.
pub(crate) fn mercenary_items_totals(
    kind: GameKind,
    character: &Character,
    mercenary: (u16, u8),
) -> StatTotals {
    mercenary_items_detailed_totals(kind, character, mercenary).total
}

/// The bonuses of the items the mercenary of `character`, of type and level `mercenary`,
/// wears, in total and by source.
pub(crate) fn mercenary_items_detailed_totals(
    kind: GameKind,
    character: &Character,
    mercenary: (u16, u8),
) -> DetailedTotals {
    let (_, level) = mercenary;
    detailed_totals(kind, mercenary_counted(kind, character, mercenary), level)
}

/// The items the mercenary of `character`, of type and level `mercenary`, wears and that
/// count for it, with their index in `Character.merc_items`.
pub(crate) fn mercenary_counted(
    kind: GameKind,
    character: &Character,
    mercenary: (u16, u8),
) -> Vec<(usize, &Item)> {
    counted(
        kind,
        WearerProfile::mercenary(kind, mercenary),
        known(kind, &character.merc_items),
    )
}

/// The items of `items` whose base, and that of the items in their sockets, the tables of
/// `kind` know, with their index in `items`.
fn known(kind: GameKind, items: &[Item]) -> impl Iterator<Item = (usize, &Item)> {
    let tables = CodecTables::game(kind);
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| tables.knows(item))
}

/// The indexes in `Character.items` of the items active on `character` with the weapon set
/// `weapon_set` that do not count for it, their requirements not met.
pub fn character_unusable(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> Vec<usize> {
    let (active, counted) = character_counted(kind, character, weapon_set);
    not_counted(active, &counted)
}

/// The indexes in `Character.merc_items` of the items the mercenary of `character` wears that
/// do not count for it, their base known to the tables of `kind`; none without a mercenary,
/// or when its type or its experience is unknown.
pub fn mercenary_unusable(kind: GameKind, character: &Character) -> Vec<usize> {
    let Some(mercenary) = mercenary_level(kind, character) else {
        return Vec::new();
    };
    let counted = mercenary_counted(kind, character, mercenary);
    let worn = known(kind, &character.merc_items).map(|(index, _)| index);
    not_counted(worn, &counted)
}

/// What decides whether a wearer can use an item: its level, its class and its base strength
/// and dexterity.
#[derive(Clone, Copy)]
struct WearerProfile {
    /// Level of the wearer.
    level: u8,
    /// Class of the wearer (`Character.class_id`): that of the character, the equivalent
    /// class of a mercenary (`hireling.txt`), `None` for a mercenary without one.
    class_id: Option<u8>,
    /// Base strength and dexterity of the wearer, without its items.
    base: (u32, u32),
}

impl WearerProfile {
    /// The mercenary of type and level `mercenary`: its values of `hireling.txt`. Like the
    /// move, which refuses it such an item, it can use no item restricted to another class
    /// than its equivalent one (the rogue: the amazon; the barbarian: the barbarian).
    fn mercenary(kind: GameKind, (mercenary_type, level): (u16, u8)) -> WearerProfile {
        let mercenaries = Mercenaries::game(kind);
        let attributes = mercenaries
            .attributes(mercenary_type, level)
            .expect("a type with a level has attributes");
        WearerProfile {
            level,
            class_id: mercenaries
                .mercenary(mercenary_type)
                .and_then(|mercenary| mercenary.class_id),
            base: (attributes.strength, attributes.dexterity),
        }
    }

    /// Whether the wearer has the complete level `item` requires and the class it is
    /// restricted to, its base and its rows read in `describer`, which knows the base of an
    /// active item.
    fn has_level_and_class(&self, describer: &ItemDescriber<'_>, item: &Item) -> bool {
        let base = describer
            .codec
            .item(&item.code)
            .expect("the base of an active item");
        describer
            .item_required_level(item)
            .is_none_or(|required| required <= i32::from(self.level))
            && required_class_id(&base.type_code).is_none_or(|class| Some(class) == self.class_id)
    }

    /// Whether the wearer, its base values raised by the items `others`, has the complete
    /// strength and dexterity `candidate` requires, the set bonuses read in the tables of `kind`.
    fn is_strong_enough<'a>(
        &self,
        kind: GameKind,
        candidate: &Candidate,
        others: impl Iterator<Item = &'a Candidate<'a>>,
    ) -> bool {
        let required = &candidate.required;
        if required.strength.or(required.dexterity).is_none() {
            return true;
        }
        let others: Vec<&Candidate> = others.collect();
        let items: Vec<&Item> = others.iter().map(|other| other.item).collect();
        let worn_pieces = set_pieces(&items);
        let of_the_items = others.iter().flat_map(|other| &other.raises);
        let of_the_pieces = items
            .iter()
            .flat_map(|item| own_set_bonuses(kind, item, &worn_pieces));
        let of_the_sets = whole_set_bonuses(kind, &items, &worn_pieces).into_iter();
        let of_the_sets: Vec<ItemStat> = of_the_sets
            .flat_map(|(_, _, properties)| property_stats(ItemDescriber::game(kind), properties))
            .collect();
        let stats = of_the_items.chain(of_the_pieces).chain(&of_the_sets);
        let totals = resolve(kind, stats, self.level);
        let Attributes {
            strength,
            dexterity,
        } = raise(self.base, &totals);
        let meets = |required: Option<i32>, actual: u32| {
            required.is_none_or(|r| r.unsigned_abs() <= actual)
        };
        meets(required.strength, strength.effective)
            && meets(required.dexterity, dexterity.effective)
    }
}

/// An active item whose requirements are checked against what the other ones give.
struct Candidate<'a> {
    /// Its index in the items of its owner.
    index: usize,
    item: &'a Item,
    /// The strength and the dexterity it requires.
    required: RequiredAttributes,
    /// Those of its stats that raise the strength or the dexterity, set bonuses excepted.
    raises: Vec<ItemStat>,
}

impl<'a> Candidate<'a> {
    /// The item `item` at `index`, read with `describer`.
    fn new(describer: ItemDescriber<'_>, index: usize, item: &'a Item) -> Candidate<'a> {
        let is_one = |id: i32| id == STRENGTH || id == DEXTERITY;
        let raises_one_by_level = |stat: &ItemStat| {
            let definition = describer.codec.stat(stat.id);
            definition
                .filter(|definition| definition.op == PER_LEVEL_OP)
                .and_then(|definition| describer.codec.stat_id(&definition.op_stat1))
                .is_some_and(is_one)
        };
        Candidate {
            index,
            item,
            required: required_attributes(describer, item),
            raises: given_stats(describer, item)
                .filter(|stat| is_one(stat.id) || raises_one_by_level(stat))
                .collect(),
        }
    }
}

/// The items of `active` (with their index in the items of their owner) that count for
/// `wearer`: those of its level and class, then, until none drops, those whose strength and
/// dexterity it has with the other items still counted, read in the tables of `kind`.
fn counted<'a>(
    kind: GameKind,
    wearer: WearerProfile,
    active: impl Iterator<Item = (usize, &'a Item)>,
) -> Vec<(usize, &'a Item)> {
    // the required level is read in the tables of the kind of game, as the move reads it
    let describer = ItemDescriber::game(kind);
    let mut counted: Vec<Candidate> = active
        .filter(|(_, item)| wearer.has_level_and_class(&describer, item))
        .map(|(index, item)| Candidate::new(describer, index, item))
        .collect();
    // each round but the last drops an item: as many rounds as items reach the fixed point
    for _ in 0..counted.len() {
        let kept: Vec<bool> = counted
            .iter()
            .map(|candidate| {
                let others = counted.iter();
                let others = others.filter(|other| other.index != candidate.index);
                wearer.is_strong_enough(kind, candidate, others)
            })
            .collect();
        if kept.iter().all(|&kept| kept) {
            break;
        }
        let mut kept = kept.into_iter();
        counted.retain(|_| kept.next().unwrap_or_default());
    }
    let counted = counted.into_iter();
    counted
        .map(|candidate| (candidate.index, candidate.item))
        .collect()
}

/// Identifier of the strength stat (`itemstatcost.txt`).
const STRENGTH: i32 = 0;
/// Identifier of the dexterity stat.
const DEXTERITY: i32 = 2;
/// Identifier of `item_nonclassskill`, "+N to <skill>" of any class, the skill in its layer.
const NON_CLASS_SKILL: i32 = 97;
/// Identifier of `item_allskills`, "+N to all skills".
const ALL_SKILLS: i32 = 127;
/// The unit of a stat per character level before it is rounded down: an eighth of a point, the
/// smallest `op param` of the game being 1 and the largest 3.
pub(crate) const EIGHTHS: i64 = 8;
/// `op` of `itemstatcost.txt` of a stat that gives another one per character level: the
/// value × the level / 2^`op param`, added to the stat named by `op stat1` (`item_hp_perlevel`,
/// `item_strength_perlevel`, `item_resist_fire_perlevel`, `item_find_magic_perlevel`...).
const PER_LEVEL_OP: i32 = 2;
/// Identifier of `item_stamina_perlevel`: a per level stat the game does not add to the
/// maximum stamina (deduced from the game: Ilda's Sandstorm Trek, "+91 Maximum Stamina
/// (Based on Character Level)", leaves her maximum stamina at its value without it), so it
/// stays unresolved.
const STAMINA_PER_LEVEL: i32 = 242;

/// The base strength and dexterity `(strength, dexterity)` of a wearer raised by the bonuses
/// `totals` of its active items, never below zero.
fn raise((strength, dexterity): (u32, u32), totals: &StatTotals) -> Attributes {
    let attribute = |base: u32, id: i32| {
        let effective = i64::from(base) + totals.get(id);
        Attribute {
            base,
            effective: u32::try_from(effective.max(0)).unwrap_or(u32::MAX),
        }
    };
    Attributes {
        strength: attribute(strength, STRENGTH),
        dexterity: attribute(dexterity, DEXTERITY),
    }
}

/// The bonuses of the `active` items that count (with their index in the items of their
/// owner) for a wearer of `level`, in total and by source (see [`source_stats`]), their stats
/// read in the tables of `kind`.
fn detailed_totals(kind: GameKind, active: Vec<(usize, &Item)>, level: u8) -> DetailedTotals {
    totals_of(kind, &source_stats(kind, active.into_iter()), level)
}

/// The totals and the sources of the stats `raw` by source, for a wearer of `level`, read in
/// the tables of `kind`.
fn totals_of(kind: GameKind, raw: &[(ItemSource, Vec<ItemStat>)], level: u8) -> DetailedTotals {
    DetailedTotals {
        total: resolve(kind, raw.iter().flat_map(|(_, stats)| stats), level),
        sources: raw
            .iter()
            .map(|(source, stats)| SourceTotals {
                source: source.clone(),
                totals: resolve(kind, stats.iter(), level),
                poison_lengths: poison_lengths(stats),
            })
            .collect(),
    }
}

/// The bonuses of the items active on `character` with `weapon_set` that count for it when it
/// hits with one of its two weapons, the other one being the item `other` ([`hit_totals`]).
pub(crate) fn character_hit_totals(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    other: usize,
) -> DetailedTotals {
    let raw = character_source_stats(kind, character, weapon_set);
    hit_totals(kind, raw, &[other], character.level)
}

/// The bonuses of the items active on `character` with `weapon_set` that count for what its sheet
/// gives once, the weapon of its left hand being the item `left` ([`sheet_totals`]).
pub(crate) fn character_sheet_totals(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    left: usize,
) -> DetailedTotals {
    let raw = character_source_stats(kind, character, weapon_set);
    sheet_totals(kind, raw, left, character.level)
}

/// The bonuses of the items active on `character` with `weapon_set` that count for it when it
/// hits without its weapons, the items `weapons`: with its shield or with its boots
/// ([`hit_totals`]).
pub(crate) fn character_totals_without_weapons(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
    weapons: &[usize],
) -> DetailedTotals {
    let raw = character_source_stats(kind, character, weapon_set);
    hit_totals(kind, raw, weapons, character.level)
}

/// The bonuses of the items that count for the mercenary of `character`, of type and level
/// `mercenary`, when it hits with one of its two weapons, the other one being the item `other`
/// ([`hit_totals`]).
pub(crate) fn mercenary_hit_totals(
    kind: GameKind,
    character: &Character,
    mercenary: (u16, u8),
    other: usize,
) -> DetailedTotals {
    let raw = mercenary_source_stats(kind, character, mercenary);
    hit_totals(kind, raw, &[other], mercenary.1)
}

/// The bonuses of the items that count for what the sheet of the mercenary of `character`, of type
/// and level `mercenary`, gives once, the weapon of its left hand being the item `left`
/// ([`sheet_totals`]).
pub(crate) fn mercenary_sheet_totals(
    kind: GameKind,
    character: &Character,
    mercenary: (u16, u8),
    left: usize,
) -> DetailedTotals {
    let raw = mercenary_source_stats(kind, character, mercenary);
    sheet_totals(kind, raw, left, mercenary.1)
}

/// The bonuses of the stats `raw` by source that count for a hit of a wearer of `level`, its
/// weapons that do not hit being the items `others`: their stats that act on the hits
/// (`damagerelated`, read in the tables of `kind`) are left out.
fn hit_totals(
    kind: GameKind,
    raw: Vec<(ItemSource, Vec<ItemStat>)>,
    others: &[usize],
    level: u8,
) -> DetailedTotals {
    totals_without(kind, raw, others, level, |stat| stat.damage_related)
}

/// The bonuses of the stats `raw` by source that count for what the sheet of a wearer of `level`
/// gives once, the weapon of its left hand being the item `left`: like [`hit_totals`] for the right
/// hand, but the left weapon keeps what it does by itself ([`StatDef::acts_by_itself`]).
fn sheet_totals(
    kind: GameKind,
    raw: Vec<(ItemSource, Vec<ItemStat>)>,
    left: usize,
    level: u8,
) -> DetailedTotals {
    totals_without(kind, raw, &[left], level, |stat| {
        stat.damage_related && !stat.acts_by_itself()
    })
}

/// The bonuses of the stats `raw` by source of a wearer of `level`, without the stats of the items
/// `items` that `is_left_out` finds, read in the tables of `kind`.
fn totals_without(
    kind: GameKind,
    mut raw: Vec<(ItemSource, Vec<ItemStat>)>,
    items: &[usize],
    level: u8,
    is_left_out: impl Fn(&StatDef) -> bool,
) -> DetailedTotals {
    let tables = CodecTables::game(kind);
    for (source, stats) in &mut raw {
        if matches!(source, ItemSource::Item { index } | ItemSource::OwnSetBonus { index } if items.contains(index))
        {
            stats.retain(|stat| !tables.stat(stat.id).is_some_and(&is_left_out));
        }
    }
    totals_of(kind, &raw, level)
}

/// The stats of `active` items (with their index in the items of their owner) by source:
/// their stats, the properties of the runes and gems in their sockets, their own set bonuses
/// and the bonuses of the whole sets they make, the properties read in the tables of `kind`.
fn source_stats<'a>(
    kind: GameKind,
    active: impl Iterator<Item = (usize, &'a Item)>,
) -> Vec<(ItemSource, Vec<ItemStat>)> {
    let mut active: Vec<(usize, &Item)> = active.collect();
    active.sort_by_key(|(_, item)| match item.mode {
        Mode::Equipped => item.body_location,
        _ => u8::MAX,
    });
    let items: Vec<&Item> = active.iter().map(|&(_, item)| item).collect();
    let worn_pieces = set_pieces(&items);
    let mut raw: Vec<(ItemSource, Vec<ItemStat>)> = Vec::new();
    let describer = ItemDescriber::game(kind);
    for &(index, item) in &active {
        raw.push((
            ItemSource::Item { index },
            given_stats(describer, item).collect(),
        ));
        let bonuses: Vec<ItemStat> = own_set_bonuses(kind, item, &worn_pieces).cloned().collect();
        if !bonuses.is_empty() {
            raw.push((ItemSource::OwnSetBonus { index }, bonuses));
        }
    }
    for (set_key, pieces, properties) in whole_set_bonuses(kind, &items, &worn_pieces) {
        let bonuses = property_stats(describer, properties).collect();
        raw.push((ItemSource::SetBonus { set_key, pieces }, bonuses));
    }
    raw
}

/// The stats of the items active on `character` with the weapon set `weapon_set` that count
/// for it, by source (see [`source_stats`]).
pub(crate) fn character_source_stats(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> Vec<(ItemSource, Vec<ItemStat>)> {
    let counted = character_counted_items(kind, character, weapon_set);
    source_stats(kind, counted.into_iter())
}

/// The stats of the items that count for the mercenary of `character`, of type and level
/// `mercenary`, by source (see [`source_stats`]).
pub(crate) fn mercenary_source_stats(
    kind: GameKind,
    character: &Character,
    mercenary: (u16, u8),
) -> Vec<(ItemSource, Vec<ItemStat>)> {
    source_stats(
        kind,
        mercenary_counted(kind, character, mercenary).into_iter(),
    )
}

/// The levels each source of the items that count for the mercenary of `character`, of type
/// and level `mercenary`, adds to its skill
/// `skill_id` (`skills.txt`): `item_allskills` and `item_nonclassskill` of that skill; the
/// bonuses of a class (`item_addclassskills`), of a skill tree (`item_addskill_tab`) and of
/// a skill of a class (`item_singleskill`) give nothing to a mercenary, which has no class
/// (deduced from the game).
pub(crate) fn mercenary_skill_bonuses(
    kind: GameKind,
    character: &Character,
    mercenary: (u16, u8),
    skill_id: i32,
) -> Vec<(ItemSource, i64)> {
    mercenary_source_stats(kind, character, mercenary)
        .into_iter()
        .map(|(source, stats)| {
            let levels = stats
                .iter()
                .filter(|stat| {
                    stat.id == ALL_SKILLS || (stat.id == NON_CLASS_SKILL && stat.layer == skill_id)
                })
                .map(|stat| i64::from(stat.value))
                .sum();
            (source, levels)
        })
        .collect()
}

/// The stats `properties` give, read in the tables of `describer`.
fn property_stats<'a>(
    describer: ItemDescriber<'a>,
    properties: impl IntoIterator<Item = &'a Property> + 'a,
) -> impl Iterator<Item = ItemStat> + 'a {
    properties
        .into_iter()
        .flat_map(move |property| describer.properties.stats(describer.codec, property))
}

/// The sum of `stats` by stat and by layer for a wearer of `level`, their stats read in the
/// tables of `kind`. A stat per character level (`op` 2) is summed over the stats, then
/// resolved into its stat, rounded down, except `item_stamina_perlevel`, kept as it is.
fn resolve<'a>(kind: GameKind, stats: impl Iterator<Item = &'a ItemStat>, level: u8) -> StatTotals {
    let tables = CodecTables::game(kind);
    let mut sums: BTreeMap<(i32, i32), i64> = BTreeMap::new();
    for stat in stats {
        *sums.entry((stat.id, stat.layer)).or_default() += i64::from(stat.value);
    }
    let mut totals = StatTotals::default();
    for ((id, layer), value) in sums {
        let (id, value) = match tables.stat(id) {
            Some(definition) if definition.op == PER_LEVEL_OP && id != STAMINA_PER_LEVEL => {
                let raised = tables
                    .stat_id(&definition.op_stat1)
                    .expect("the game names the stat of a per level stat");
                let eighths = value * i64::from(level) * EIGHTHS / (1 << definition.op_param);
                *totals.per_level.entry((raised, layer)).or_default() += eighths;
                (raised, eighths.div_euclid(EIGHTHS))
            }
            _ => (id, value),
        };
        *totals.sums.entry((id, layer)).or_default() += value;
    }
    totals
}

/// The properties the runes and gems in the sockets of `item` give it (`gems.txt` of
/// `describer`), by what `item` is: a weapon, a shield, otherwise an armour.
fn socketed_properties<'a>(
    describer: ItemDescriber<'a>,
    item: &'a Item,
) -> impl Iterator<Item = &'a Property> + 'a {
    let kind = match describer.codec.item(&item.code).map(|base| base.category) {
        Some(Category::Weapon) => Socketed::InWeapon,
        Some(Category::Shield) => Socketed::InShield,
        _ => Socketed::InArmor,
    };
    item.socketed
        .iter()
        .flat_map(move |child| describer.gems.properties(&child.code, kind))
}

/// The bonuses of the whole sets of the set items of `active` (`sets.txt`) that the pieces
/// `worn_pieces` make active, each set by its first piece in `active`, with its key and its
/// number of pieces worn: a partial bonus with its number of pieces worn, the full set
/// bonuses with every piece of the set.
fn whole_set_bonuses(
    kind: GameKind,
    active: &[&Item],
    worn_pieces: &HashSet<i32>,
) -> Vec<(String, usize, Vec<&'static Property>)> {
    let tables = UniquesAndSets::game(kind);
    let mut sets: Vec<&str> = Vec::new();
    for definition in active
        .iter()
        .filter_map(|item| set_row(item).and_then(|row| tables.set_item(row)))
    {
        if !sets.contains(&definition.set_key.as_str()) {
            sets.push(&definition.set_key);
        }
    }
    sets.into_iter()
        .map(|set_key| {
            let members = tables.set_members(set_key);
            let count = members
                .iter()
                .filter(|member| worn_pieces.contains(&member.id))
                .count();
            let bonuses = tables.set_bonuses(set_key);
            let partial = bonuses
                .into_iter()
                .flat_map(|bonuses| &bonuses.partial)
                .filter(|(pieces, _)| count >= *pieces)
                .map(|(_, property)| property);
            let full = bonuses
                .into_iter()
                .filter(|_| count == members.len())
                .flat_map(|bonuses| &bonuses.full);
            (set_key.to_owned(), count, partial.chain(full).collect())
        })
        .collect()
}

/// The set items of `active`, each piece once (identifiers of `setitems.txt`).
fn set_pieces(active: &[&Item]) -> HashSet<i32> {
    active
        .iter()
        .filter_map(|item| set_row(item))
        .map(i32::from)
        .collect()
}

/// Row of `setitems.txt` of `item`, if it is a set item.
fn set_row(item: &Item) -> Option<u16> {
    match item.quality {
        QualityData::Set { row } => Some(row),
        _ => None,
    }
}

/// The own set bonuses of `item` (the lists of `aprop1a` to `aprop5b` it carries) that the
/// pieces `worn_pieces` make active: by `add func` 2, the list `n` with `n + 1` pieces of its
/// set worn; by `add func` 1, the list `n` with the `n`-th other piece of its set worn (in the
/// order of their identifiers); none otherwise.
fn own_set_bonuses<'a>(
    kind: GameKind,
    item: &'a Item,
    worn_pieces: &HashSet<i32>,
) -> impl Iterator<Item = &'a ItemStat> {
    let tables = UniquesAndSets::game(kind);
    let definition = set_row(item).and_then(|row| tables.set_item(row));
    let active_lists: Vec<u8> = definition
        .map(|definition| {
            let members = tables.set_members(&definition.set_key);
            let worn = |member: &SetItemDef| worn_pieces.contains(&member.id);
            let count = members.iter().filter(|member| worn(member)).count();
            let others: Vec<&SetItemDef> = members
                .into_iter()
                .filter(|member| member.id != definition.id)
                .collect();
            (1..=5)
                .filter(|&number| match definition.add_func {
                    1 => others
                        .get(usize::from(number) - 1)
                        .is_some_and(|other| worn(other)),
                    2 => count > usize::from(number),
                    _ => false,
                })
                .collect()
        })
        .unwrap_or_default();
    let numbers = (1..=5u8).filter(move |number| item.set_bonus_mask & (1 << (number - 1)) != 0);
    numbers
        .zip(&item.set_bonus_stats)
        .filter(move |(number, _)| active_lists.contains(number))
        .flat_map(|(_, stats)| stats)
}

/// Every stat `item` gives, set bonuses excepted: its own, those of its runeword, those of the jewels in its
/// sockets, then those of the gems and runes in its sockets, read in the tables of
/// `describer`.
pub(crate) fn given_stats<'a>(
    describer: ItemDescriber<'a>,
    item: &'a Item,
) -> impl Iterator<Item = ItemStat> + 'a {
    let gems_and_runes = property_stats(describer, socketed_properties(describer, item));
    saved_stats(item).cloned().chain(gems_and_runes)
}

/// The stats saved with `item`: its own, those of its runeword and those of the items in its
/// sockets (a gem or a rune saves none).
fn saved_stats(item: &Item) -> impl Iterator<Item = &ItemStat> {
    item.stats
        .iter()
        .chain(&item.runeword_stats)
        .chain(item.socketed.iter().flat_map(|socketed| &socketed.stats))
}

/// Whether `item` is worn on a slot whose item is in use with `weapon_set`: 1 to 3 and 6 to
/// 10, and the hands of the set (4 and 5, or 11 and 12).
fn worn_in_use(item: &Item, weapon_set: WeaponSet) -> bool {
    let hands = match weapon_set {
        WeaponSet::First => [4, 5],
        WeaponSet::Second => [11, 12],
    };
    item.mode == Mode::Equipped
        && match item.body_location {
            1..=3 | 6..=10 => true,
            slot => hands.contains(&slot),
        }
}

/// Whether `item` is a charm stored in the inventory (page 0).
fn charm_of_the_inventory(kind: GameKind, item: &Item) -> bool {
    item.mode == Mode::Stored
        && item.page == Some(0)
        && CodecTables::game(kind)
            .item(&item.code)
            .is_some_and(|base| base.category == Category::Charm)
}

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_save::item::{Item, ItemStat, Mode, QualityData};
    use d2r_test_tag::tag;

    use super::{
        Attribute, Attributes, ItemSource, StatTotals, WeaponSet, character_attributes,
        character_counted_items, character_detailed_totals, character_totals, character_unusable,
        mercenary_attributes, mercenary_totals, mercenary_unusable, resolve, socketed_properties,
    };
    use crate::describe::item_describer::ItemDescriber;
    use crate::game_mode::GameKind;

    const STRENGTH: i32 = 0;
    const ENERGY: i32 = 1;
    const DEXTERITY: i32 = 2;
    const VITALITY: i32 = 3;
    const STRENGTH_PER_LEVEL: i32 = 220;
    const DEXTERITY_PER_LEVEL: i32 = 221;
    const REQUIREMENT_PERCENT: i32 = 91;
    const LEVEL_REQUIREMENT: i32 = 92;
    const LIFE: i32 = 7;
    const ATTACK_RATING: i32 = 19;
    const FIRE_RESISTANCE: i32 = 39;
    const MAGIC_FIND: i32 = 80;
    const LIFE_PER_LEVEL: i32 = 216;
    const ATTACK_RATING_PER_LEVEL: i32 = 224;
    const FIRE_RESISTANCE_PER_LEVEL: i32 = 231;
    const MAGIC_FIND_PER_LEVEL: i32 = 240;
    const GOLD_FIND: i32 = 79;
    /// `item_aura`: the skill of the aura in the layer, its level in the value.
    const AURA: i32 = 151;
    /// `item_reanimate`: the monster in the layer.
    const REANIMATE: i32 = 155;
    /// `item_skillonhit`: `skill << 6 | level` in the layer, the chance in the value.
    const CAST_ON_HIT: i32 = 198;

    #[tag(unit)]
    #[test]
    fn a_total_tells_what_the_stats_per_character_level_give() {
        // at level 80: 7 points, and 12 / 8 per level
        let stats = [stat(LIFE, 7), stat(LIFE_PER_LEVEL, 12)];
        let mut totals = resolve(GameKind::Warlock, stats.iter(), 80);
        let both = |totals: &StatTotals| (totals.get(LIFE), totals.without_per_level(LIFE));
        assert_eq!(both(&totals), (127, 7));
        totals.add(&totals.clone());
        assert_eq!(both(&totals), (254, 14));
        assert_eq!(totals.without_per_level(ENERGY), 0);
        assert_eq!(totals.given_per_level().collect::<Vec<_>>(), [(LIFE, 0)]);
    }

    #[tag(unit)]
    #[test]
    fn a_total_keeps_the_eighths_of_a_stat_per_level() {
        // at level 81: 7 points and 12 / 8 per level, 121.5; 3 / 2 per level, 121.5
        let stats = [
            stat(LIFE, 7),
            stat(LIFE_PER_LEVEL, 12),
            stat(ATTACK_RATING_PER_LEVEL, 3),
            stat(ENERGY, 5),
        ];
        let totals = resolve(GameKind::Warlock, stats.iter(), 81);
        let of = |id| (totals.get(id), totals.in_eighths((id, 0)));
        assert_eq!(of(LIFE), (128, 128 * 8 + 4));
        assert_eq!(of(ATTACK_RATING), (121, 121 * 8 + 4));
        assert_eq!(of(ENERGY), (5, 40));
        // −1.125 is −2 and 0.875
        let lost = resolve(GameKind::Warlock, [stat(LIFE_PER_LEVEL, -1)].iter(), 9);
        assert_eq!((lost.get(LIFE), lost.in_eighths((LIFE, 0))), (-2, -9));
    }

    /// At level 81: 7 points and 121.5 of life, in eighths. The 7 points alone are the part that is
    /// not per level.
    #[tag(unit)]
    #[test]
    fn all_the_values_in_eighths_keep_apart_what_the_level_gives() {
        let stats = [stat(LIFE, 7), stat(LIFE_PER_LEVEL, 12), stat(ENERGY, 5)];
        let totals = resolve(GameKind::Warlock, stats.iter(), 81).all_in_eighths();
        let both = |id| (totals.get(id), totals.without_per_level(id));
        assert_eq!(both(LIFE), (7 * 8 + 972, 7 * 8));
        assert_eq!(both(ENERGY), (40, 40));
    }

    /// Stat `id` of `value`.
    fn stat(id: i32, value: i32) -> ItemStat {
        ItemStat {
            id,
            layer: 0,
            value,
        }
    }

    /// Item of base `code` with `stats`, not yet placed.
    fn item(code: &str, stats: &[(i32, i32)]) -> Item {
        Item {
            code: code.to_owned(),
            stats: stats.iter().map(|&(id, value)| stat(id, value)).collect(),
            ..Item::new(0)
        }
    }

    /// Item of base `code` with `stats`, worn on the slot `slot`.
    fn worn(code: &str, slot: u8, stats: &[(i32, i32)]) -> Item {
        Item {
            mode: Mode::Equipped,
            body_location: slot,
            ..item(code, stats)
        }
    }

    /// Item of base `code` with `stats`, stored on the page `page` (0 inventory, 3 cube, 4
    /// personal stash).
    fn stored(code: &str, page: u8, stats: &[(i32, i32)]) -> Item {
        Item {
            page: Some(page),
            ..item(code, stats)
        }
    }

    /// Character of level 50 with a base strength of 82 and a base dexterity of 40, who has
    /// `items`.
    fn character(items: Vec<Item>) -> Character {
        Character {
            level: 50,
            strength: 82,
            dexterity: 40,
            items,
            ..Character::default()
        }
    }

    /// Strength and dexterity of `character`.
    fn of(character: &Character) -> Attributes {
        character_attributes(GameKind::Warlock, character, WeaponSet::First)
    }

    /// Strength and dexterity of these base and effective values.
    fn attributes(strength: (u32, u32), dexterity: (u32, u32)) -> Attributes {
        Attributes {
            strength: Attribute {
                base: strength.0,
                effective: strength.1,
            },
            dexterity: Attribute {
                base: dexterity.0,
                effective: dexterity.1,
            },
        }
    }

    #[tag(unit)]
    #[test]
    fn a_naked_character_has_its_base_values() {
        assert_eq!(of(&character(vec![])), attributes((82, 82), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn the_items_worn_on_the_slots_1_to_10_raise_strength_and_dexterity() {
        let items = (1..=10)
            .map(|slot| worn("cap", slot, &[(STRENGTH, 1), (DEXTERITY, 2)]))
            .collect();
        assert_eq!(of(&character(items)), attributes((82, 92), (40, 60)));
    }

    #[tag(unit)]
    #[test]
    fn the_other_weapon_set_does_not_count() {
        let items = vec![
            worn("hax", 11, &[(STRENGTH, 5)]),
            worn("buc", 12, &[(DEXTERITY, 5)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn the_charms_of_the_inventory_count_not_those_of_the_stash_or_of_the_cube() {
        let items = vec![
            // Hellfire Torch: +10 to all attributes; a small charm of +4 strength
            stored(
                "cm3",
                0,
                &[
                    (STRENGTH, 10),
                    (ENERGY, 10),
                    (DEXTERITY, 10),
                    (VITALITY, 10),
                ],
            ),
            stored("cm1", 0, &[(STRENGTH, 4)]),
            stored("cm2", 3, &[(STRENGTH, 7)]),
            stored("cm1", 4, &[(DEXTERITY, 7)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 96), (40, 50)));
    }

    #[tag(unit)]
    #[test]
    fn an_item_of_the_inventory_that_is_not_a_charm_does_not_count() {
        let items = vec![
            stored("rin", 0, &[(STRENGTH, 5)]),
            stored("jew", 0, &[(DEXTERITY, 5)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn a_charm_out_of_a_grid_does_not_count() {
        let belt = Item {
            mode: Mode::Belt,
            page: Some(0),
            ..item("cm1", &[(STRENGTH, 5)])
        };
        let cursor = Item {
            mode: Mode::Cursor,
            page: Some(0),
            ..item("cm1", &[(STRENGTH, 5)])
        };
        let unplaced = item("cm1", &[(STRENGTH, 5)]);
        assert_eq!(
            of(&character(vec![belt, cursor, unplaced])),
            attributes((82, 82), (40, 40))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_item_stored_elsewhere_or_unknown_does_not_count() {
        let items = vec![
            stored("zzz", 0, &[(STRENGTH, 5)]),
            Item {
                mode: Mode::Stored,
                body_location: 3,
                ..item("cap", &[(STRENGTH, 5)])
            },
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn the_runeword_and_the_socketed_items_of_an_active_item_count() {
        let helm = Item {
            runeword_stats: vec![stat(STRENGTH, 3)],
            socketed: vec![item("jew", &[(DEXTERITY, 9)]), item("r01", &[])],
            ..worn("cap", 1, &[(STRENGTH, 2)])
        };
        assert_eq!(of(&character(vec![helm])), attributes((82, 87), (40, 49)));
    }

    /// Set item of row `row` of `setitems.txt` and of base `code`, worn on `slot`, carrying
    /// the bonus lists `lists`: (number of the list, from 1, and its stats).
    fn set_piece(code: &str, row: u16, slot: u8, lists: &[(u8, &[(i32, i32)])]) -> Item {
        Item {
            quality: QualityData::Set { row },
            set_bonus_mask: lists
                .iter()
                .fold(0, |mask, &(number, _)| mask | 1 << (number - 1)),
            set_bonus_stats: lists
                .iter()
                .map(|&(_, stats)| stats.iter().map(|&(id, value)| stat(id, value)).collect())
                .collect(),
            ..worn(code, slot, &[])
        }
    }

    /// Cathan's Seal (row 29, a ring of Cathan's Traps, whose own bonuses come by the number
    /// of pieces worn), worn on the right ring with +10 strength in its list 1 (2 pieces) and
    /// +7 dexterity in its list 2 (3 pieces).
    fn cathans_seal() -> Item {
        set_piece(
            "rin",
            29,
            6,
            &[(1, &[(STRENGTH, 10)]), (2, &[(DEXTERITY, 7)])],
        )
    }

    #[tag(unit)]
    #[test]
    fn the_own_bonuses_of_a_set_item_come_with_the_number_of_pieces_worn() {
        let alone = vec![cathans_seal()];
        assert_eq!(of(&character(alone)), attributes((82, 82), (40, 40)));
        // with Cathan's Sigil (28): 2 pieces
        let two = vec![cathans_seal(), set_piece("amu", 28, 2, &[])];
        assert_eq!(of(&character(two)), attributes((82, 92), (40, 40)));
        // and Cathan's Mesh (26): 3 pieces
        let three = vec![
            cathans_seal(),
            set_piece("amu", 28, 2, &[]),
            set_piece("chn", 26, 3, &[]),
        ];
        assert_eq!(of(&character(three)), attributes((82, 92), (40, 47)));
    }

    #[tag(unit)]
    #[test]
    fn a_set_bonus_list_counts_by_its_number_not_by_its_rank() {
        // only the list 2 (3 pieces): with 2 pieces, nothing
        let seal = set_piece("rin", 29, 6, &[(2, &[(DEXTERITY, 7)])]);
        let two = vec![seal, set_piece("amu", 28, 2, &[])];
        assert_eq!(of(&character(two)), attributes((82, 82), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn only_the_active_pieces_of_a_set_count_and_each_piece_once() {
        let items = vec![
            cathans_seal(),
            // the same piece twice, a piece in the other weapon set, a piece in the stash,
            // a piece of another set
            set_piece("rin", 29, 7, &[]),
            set_piece("bst", 25, 11, &[]),
            Item {
                mode: Mode::Stored,
                page: Some(4),
                ..set_piece("msk", 27, 0, &[])
            },
            set_piece("bsd", 13, 4, &[]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn the_own_bonuses_of_civerbs_ward_come_with_each_other_piece_worn() {
        // Civerb's Ward (row 0, add func 1): its list 1 with the first other piece of
        // Civerb's Vestments (Civerb's Icon, row 1), its list 2 with the second one (Civerb's
        // Cudgel, row 2)
        let ward = || {
            set_piece(
                "lrg",
                0,
                5,
                &[(1, &[(STRENGTH, 3)]), (2, &[(DEXTERITY, 4)])],
            )
        };
        let with_cudgel = vec![ward(), set_piece("gsc", 2, 4, &[])];
        assert_eq!(of(&character(with_cudgel)), attributes((82, 82), (40, 44)));
        let with_icon = vec![ward(), set_piece("amu", 1, 2, &[])];
        assert_eq!(of(&character(with_icon)), attributes((82, 85), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn a_set_item_without_add_func_gives_no_own_bonus() {
        // Civerb's Cudgel (row 2): no add func, even with the whole set (whose full set
        // bonus, +15 strength, counts: not the +3 of the Cudgel's own list)
        let items = vec![
            set_piece("gsc", 2, 4, &[(1, &[(STRENGTH, 3)])]),
            set_piece("lrg", 0, 5, &[]),
            set_piece("amu", 1, 2, &[]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 97), (40, 40)));
    }

    /// Item of base `code` worn on `slot`, its sockets filled with `socketed` (codes).
    fn socketed(code: &str, slot: u8, socketed: &[&str]) -> Item {
        Item {
            socketed: socketed.iter().map(|code| item(code, &[])).collect(),
            ..worn(code, slot, &[])
        }
    }

    #[tag(unit)]
    #[test]
    fn the_runes_in_sockets_give_their_bonuses_in_every_kind_of_item() {
        // Fal: +10 strength, Ko: +10 dexterity, in a weapon, a helm, a body armour and a shield
        let items = vec![
            socketed("hax", 4, &["r19"]),
            socketed("cap", 1, &["r18", "r19"]),
            socketed("qui", 3, &["r18"]),
            socketed("buc", 5, &["r19"]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 112), (40, 60)));
    }

    #[tag(unit)]
    #[test]
    fn a_gem_in_a_socket_gives_no_strength_nor_dexterity() {
        let items = vec![socketed("cap", 1, &["gpy", "gpw"])];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn a_gem_gives_the_properties_of_the_kind_of_its_item() {
        // a perfect topaz: lightning damage in a weapon, magic find in an armour, lightning
        // resistance in a shield
        let codes = |code, slot| -> Vec<String> {
            socketed_properties(
                ItemDescriber::game(GameKind::Warlock),
                &socketed(code, slot, &["gpy"]),
            )
            .map(|property| property.code.clone())
            .collect()
        };
        assert_eq!(codes("hax", 4), ["ltng-min", "ltng-max"]);
        assert_eq!(codes("cap", 1), ["mag%"]);
        assert_eq!(codes("qui", 3), ["mag%"]);
        assert_eq!(codes("buc", 5), ["res-ltng"]);
    }

    #[tag(unit)]
    #[test]
    fn the_runes_of_the_other_weapon_set_do_not_count() {
        let items = vec![socketed("hax", 11, &["r19"])];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn the_bonuses_of_a_whole_set_come_with_the_number_of_pieces_worn() {
        // Isenhart's Armory: +10 strength with 2 pieces, +10 dexterity with 3
        let helm = || set_piece("fhl", 16, 1, &[]);
        let armor = || set_piece("brs", 15, 3, &[]);
        let shield = || set_piece("gts", 14, 5, &[]);
        assert_eq!(of(&character(vec![helm()])), attributes((82, 82), (40, 40)));
        assert_eq!(
            of(&character(vec![helm(), armor()])),
            attributes((82, 92), (40, 40))
        );
        assert_eq!(
            of(&character(vec![helm(), armor(), shield()])),
            attributes((82, 92), (40, 50))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_full_set_bonuses_come_with_every_piece() {
        // Civerb's Vestments: +15 strength with its three pieces
        let ward = || set_piece("lrg", 0, 5, &[]);
        let icon = || set_piece("amu", 1, 2, &[]);
        let cudgel = || set_piece("gsc", 2, 4, &[]);
        assert_eq!(
            of(&character(vec![ward(), icon()])),
            attributes((82, 82), (40, 40))
        );
        assert_eq!(
            of(&character(vec![ward(), icon(), cudgel()])),
            attributes((82, 97), (40, 40))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_set_item_gives_no_own_bonus() {
        let items = vec![
            set_piece("rin", 9999, 6, &[(1, &[(STRENGTH, 3)])]),
            set_piece("amu", 9999, 2, &[]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn the_per_level_stats_count_in_eighths_of_the_level_of_the_character() {
        // 3/8 + 2/8 per level at level 50: 31.25, rounded down; 1/8 per level: 6.25
        let items = vec![
            worn(
                "cap",
                1,
                &[(STRENGTH_PER_LEVEL, 3), (DEXTERITY_PER_LEVEL, 1)],
            ),
            worn("amu", 2, &[(STRENGTH_PER_LEVEL, 2)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 113), (40, 46)));
    }

    #[tag(unit)]
    #[test]
    fn a_negative_bonus_lowers_the_value_but_not_below_zero() {
        let items = vec![
            worn("cap", 1, &[(STRENGTH, -2)]),
            worn("amu", 2, &[(DEXTERITY, -100)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 80), (40, 0)));
    }

    #[tag(unit)]
    #[test]
    fn the_items_of_the_mercenary_do_not_count_for_the_character() {
        let hired = Character {
            merc_items: vec![worn("cap", 1, &[(STRENGTH, 5)])],
            ..character(vec![])
        };
        assert_eq!(of(&hired), attributes((82, 82), (40, 40)));
    }

    /// Character with an act 2 mercenary of Hell (type 34) of level 94 (its experience
    /// 110 609 912, like Eikar's: base strength 206, dexterity 167), who wears `merc_items`
    /// and has `items`.
    fn hiring(merc_items: Vec<Item>, items: Vec<Item>) -> Character {
        Character {
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            merc_items,
            ..character(items)
        }
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_has_the_base_values_of_its_type_and_level() {
        assert_eq!(
            mercenary_attributes(GameKind::Warlock, &hiring(vec![], vec![])),
            Some(attributes((206, 206), (167, 167)))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_items_the_mercenary_wears_raise_its_values_not_the_charms_of_the_character() {
        let merc_items = vec![
            worn("cap", 1, &[(STRENGTH, 5)]),
            // 4/8 per level of the mercenary (94): 47
            worn("tbl", 3, &[(DEXTERITY_PER_LEVEL, 4)]),
        ];
        let items = vec![
            stored("cm1", 0, &[(STRENGTH, 4)]),
            worn("amu", 2, &[(DEXTERITY, 3)]),
        ];
        assert_eq!(
            mercenary_attributes(GameKind::Warlock, &hiring(merc_items, items)),
            Some(attributes((206, 211), (167, 214)))
        );
    }

    /// The reference character `bytes` (`backend/testdata/saves/`).
    fn reference(bytes: &[u8]) -> Character {
        d2r_save::character::read_d2s(bytes).expect("a reference save")
    }

    #[tag(integration)]
    #[test]
    fn attributes_of_the_reference_characters() {
        // Lydia: two small charms of the inventory (+1 and +2 strength, +2 dexterity), a ring
        // (+19 dexterity) and a belt (+15 dexterity) worn; the items of her stash do not count
        let lydia = reference(include_bytes!("../../../../testdata/saves/Lydia.d2s"));
        assert_eq!(of(&lydia), attributes((29, 32), (123, 159)));
        // Eikar: a helm (+2, +2) and an amulet (+5, +5) count; Ondal's Wisdom (dexterity 37)
        // and Sandstorm Trek (+14 strength, strength 81) are worn but beyond him
        let eikar = reference(include_bytes!("../../../../testdata/saves/Eikar.d2s"));
        assert_eq!(of(&eikar), attributes((47, 54), (20, 27)));
        // his mercenary of level 94 wears nothing that raises them
        assert_eq!(
            mercenary_attributes(GameKind::Warlock, &eikar),
            Some(attributes((206, 206), (167, 167)))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_runes_and_the_set_of_the_mercenary_count_for_it_alone() {
        // the mercenary: Isenhart's helm (with Fal) and armour, +10 and +10 strength; the
        // character: Isenhart's shield, which does not make a third piece for it
        let merc_items = vec![
            Item {
                socketed: vec![item("r19", &[])],
                ..set_piece("fhl", 16, 1, &[])
            },
            set_piece("brs", 15, 3, &[]),
        ];
        let items = vec![set_piece("gts", 14, 5, &[])];
        assert_eq!(
            mercenary_attributes(GameKind::Warlock, &hiring(merc_items, items)),
            Some(attributes((206, 226), (167, 167)))
        );
    }

    #[tag(unit)]
    #[test]
    fn no_mercenary_or_an_unknown_one_has_no_values() {
        let unknown_type = Character {
            mercenary_type: Some(999),
            ..hiring(vec![], vec![])
        };
        let unknown_experience = Character {
            mercenary_experience: None,
            ..hiring(vec![], vec![])
        };
        for character in [character(vec![]), unknown_type, unknown_experience] {
            assert_eq!(mercenary_attributes(GameKind::Warlock, &character), None);
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_above_the_level_of_the_wearer_does_not_count() {
        // the character is of level 50: a helm and a grand charm that require the level 51
        let items = vec![
            worn("cap", 1, &[(LEVEL_REQUIREMENT, 51), (STRENGTH, 5)]),
            stored("cm3", 0, &[(LEVEL_REQUIREMENT, 51), (DEXTERITY, 5)]),
            stored("cm1", 0, &[(LEVEL_REQUIREMENT, 50), (DEXTERITY, 1)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 41)));
    }

    #[tag(unit)]
    #[test]
    fn an_item_the_wearer_is_not_strong_or_dexterous_enough_for_does_not_count() {
        // War Boots require 125 strength, a Kriss 45 dexterity
        let items = vec![
            worn("xhb", 9, &[(DEXTERITY, 5)]),
            worn("kri", 4, &[(STRENGTH, 5)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn a_hel_rune_makes_its_holder_count_for_a_wearer_its_base_is_too_demanding_for() {
        // a Kriss requires 45 dexterity, 36 with the -20 % of a Hel: its Fal gives 10 strength
        let items = vec![socketed("kri", 4, &["r15", "r19"])];
        assert_eq!(of(&character(items)), attributes((82, 92), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn the_own_bonus_of_an_item_never_counts_for_its_own_requirement() {
        let boots = || worn("xhb", 9, &[(STRENGTH, 50)]);
        assert_eq!(
            of(&character(vec![boots()])),
            attributes((82, 82), (40, 40))
        );
        // the other items make the 125 strength the boots require
        let items = vec![boots(), worn("amu", 2, &[(STRENGTH, 43)])];
        assert_eq!(of(&character(items)), attributes((82, 175), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn a_bonus_per_level_counts_for_the_requirements_of_the_other_items() {
        // 7/8 per level at level 50: 43, which make the 125 strength of the War Boots
        let boots = || worn("xhb", 9, &[(DEXTERITY, 5)]);
        let items = |eighths| vec![boots(), worn("amu", 2, &[(STRENGTH_PER_LEVEL, eighths)])];
        let of_items = |eighths| of(&character(items(eighths)));
        assert_eq!(of_items(7), attributes((82, 125), (40, 45)));
        // 37 with 6/8
        assert_eq!(of_items(6), attributes((82, 119), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn an_item_of_another_class_does_not_count() {
        // a barbarian helm on an amazon
        let items = vec![worn("ba1", 1, &[(STRENGTH, 5)])];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
        let barbarian = Character {
            class_id: 4,
            ..character(vec![worn("ba1", 1, &[(STRENGTH, 5)])])
        };
        assert_eq!(of(&barbarian), attributes((82, 87), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn an_item_of_an_unknown_base_does_not_count() {
        let items = vec![worn("zzz", 1, &[(STRENGTH, 5)])];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn dropping_an_item_can_make_another_one_drop() {
        // the helm requires 83 strength (41 + 103 %): without it, the boots miss the 125
        // strength, then the kriss the 45 dexterity
        let items = vec![
            worn("fhl", 1, &[(REQUIREMENT_PERCENT, 103), (STRENGTH, 43)]),
            worn("xhb", 9, &[(DEXTERITY, 5)]),
            worn("kri", 4, &[(ENERGY, 1)]),
        ];
        assert_eq!(of(&character(items)), attributes((82, 82), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn a_dropped_set_piece_is_not_a_worn_piece() {
        // Civerb's Cudgel beyond the level of the character: no full set bonus, and the Ward
        // only has its list of the Icon
        let items = vec![
            set_piece(
                "lrg",
                0,
                5,
                &[(1, &[(STRENGTH, 3)]), (2, &[(DEXTERITY, 4)])],
            ),
            set_piece("amu", 1, 2, &[]),
            Item {
                stats: vec![stat(LEVEL_REQUIREMENT, 51)],
                ..set_piece("gsc", 2, 4, &[])
            },
        ];
        assert_eq!(of(&character(items)), attributes((82, 85), (40, 40)));
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_counts_only_the_items_it_can_use() {
        // the desert mercenary of level 94 (strength 206): no class item, nothing above its
        // level; the War Boots' 125 strength are within its reach
        let merc_items = vec![
            worn("ba1", 1, &[(STRENGTH, 5)]),
            worn("qui", 3, &[(LEVEL_REQUIREMENT, 95), (STRENGTH, 7)]),
            worn("xhb", 9, &[(DEXTERITY, 3)]),
        ];
        assert_eq!(
            mercenary_attributes(GameKind::Warlock, &hiring(merc_items, vec![])),
            Some(attributes((206, 206), (167, 170)))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_unusable_items_are_the_active_items_that_do_not_count() {
        // the character is of level 50, with a dexterity of 40: a Kriss requires 45
        let items = vec![
            worn("cap", 1, &[(LEVEL_REQUIREMENT, 51)]),
            worn("amu", 2, &[]),
            stored("cm3", 0, &[(LEVEL_REQUIREMENT, 51)]),
            stored("cm3", 4, &[(LEVEL_REQUIREMENT, 51)]),
            worn("kri", 11, &[]),
        ];
        let character = character(items);
        let unusable = |weapon_set| character_unusable(GameKind::Warlock, &character, weapon_set);
        assert_eq!(unusable(WeaponSet::First), vec![0, 2]);
        assert_eq!(unusable(WeaponSet::Second), vec![0, 2, 4]);
    }

    #[tag(unit)]
    #[test]
    fn the_unusable_items_of_the_mercenary_are_those_it_wears_that_do_not_count() {
        let merc_items = vec![
            worn("ba1", 1, &[]),
            worn("qui", 3, &[(LEVEL_REQUIREMENT, 95)]),
            worn("xhb", 9, &[]),
        ];
        let items = vec![worn("cap", 1, &[(LEVEL_REQUIREMENT, 51)])];
        assert_eq!(
            mercenary_unusable(GameKind::Warlock, &hiring(merc_items, items)),
            vec![0, 1]
        );
        let no_mercenary = character(vec![worn("cap", 1, &[(LEVEL_REQUIREMENT, 51)])]);
        assert!(mercenary_unusable(GameKind::Warlock, &no_mercenary).is_empty());
    }

    #[tag(unit)]
    #[test]
    fn an_item_of_a_base_unknown_to_the_tables_is_never_active() {
        // the Crafted Sunder Charm (`cs2`) is unknown to the tables of the Expansion: worn, or
        // in the socket of a Hand Axe, it neither counts nor is unusable
        let axe = || Item {
            socketed: vec![item("cs2", &[])],
            ..worn("hax", 4, &[(STRENGTH, 10)])
        };
        let items = vec![worn("cs2", 1, &[(STRENGTH, 5)]), axe()];
        let character = hiring(items.clone(), items);
        let expansion = GameKind::Expansion;
        assert!(character_unusable(expansion, &character, WeaponSet::First).is_empty());
        assert!(mercenary_unusable(expansion, &character).is_empty());
        assert_eq!(
            character_attributes(expansion, &character, WeaponSet::First),
            attributes((82, 82), (40, 40))
        );
        assert_eq!(
            mercenary_totals(expansion, &character),
            mercenary_totals(expansion, &hiring(vec![], vec![]))
        );
        // the tables of Reign of the Warlock know it: it counts for a character of level 99
        let level_99 = Character {
            level: 99,
            ..character
        };
        assert_eq!(
            character_attributes(GameKind::Warlock, &level_99, WeaponSet::First),
            attributes((82, 97), (40, 40))
        );
    }

    /// Bonus totals of `character` with the weapon set `weapon_set`.
    fn totals(character: &Character, weapon_set: WeaponSet) -> super::StatTotals {
        character_totals(GameKind::Warlock, character, weapon_set)
    }

    #[tag(unit)]
    #[test]
    fn the_totals_sum_every_stat_of_the_active_items() {
        let items = vec![
            worn(
                "cap",
                1,
                &[(VITALITY, 5), (LIFE, 20), (FIRE_RESISTANCE, 15)],
            ),
            worn("amu", 2, &[(LIFE, 30), (MAGIC_FIND, 25)]),
            stored("cm1", 0, &[(FIRE_RESISTANCE, 5), (MAGIC_FIND, 7)]),
            // not active: the stash
            stored("cm1", 4, &[(LIFE, 100)]),
        ];
        let totals = totals(&character(items), WeaponSet::First);
        assert_eq!(totals.get(VITALITY), 5);
        assert_eq!(totals.get(LIFE), 50);
        assert_eq!(totals.get(FIRE_RESISTANCE), 20);
        assert_eq!(totals.get(MAGIC_FIND), 32);
        assert_eq!(totals.get(ENERGY), 0);
    }

    #[tag(unit)]
    #[test]
    fn the_totals_count_the_properties_of_the_runes_and_of_the_whole_sets() {
        // a perfect ruby in a helm: +38 life; Civerb's Vestments: full set bonuses
        let items = vec![
            socketed("cap", 1, &["gpr"]),
            set_piece("lrg", 0, 5, &[]),
            set_piece("amu", 1, 2, &[]),
            set_piece("gsc", 2, 4, &[]),
        ];
        let totals = totals(&character(items), WeaponSet::First);
        assert_eq!(totals.get(LIFE), 38);
        assert_eq!(totals.get(STRENGTH), 15);
    }

    #[tag(unit)]
    #[test]
    fn the_per_level_stats_of_the_totals_go_to_their_stat_by_the_level() {
        // at level 50: life 3/8 + 2/8 per level (31.25), attack rating 3/2 per level (75),
        // fire resistance 1/8 per level (6.25), magic find 4/8 per level (25)
        let items = vec![
            worn(
                "cap",
                1,
                &[
                    (LIFE_PER_LEVEL, 3),
                    (ATTACK_RATING_PER_LEVEL, 3),
                    (FIRE_RESISTANCE_PER_LEVEL, 1),
                ],
            ),
            worn("amu", 2, &[(LIFE_PER_LEVEL, 2), (LIFE, 10)]),
            stored("cm1", 0, &[(MAGIC_FIND_PER_LEVEL, 4)]),
        ];
        let totals = totals(&character(items), WeaponSet::First);
        assert_eq!(totals.get(LIFE), 41);
        assert_eq!(totals.get(ATTACK_RATING), 75);
        assert_eq!(totals.get(FIRE_RESISTANCE), 6);
        assert_eq!(totals.get(MAGIC_FIND), 25);
        // the per level stats themselves are resolved
        assert_eq!(totals.get(LIFE_PER_LEVEL), 0);
        assert_eq!(totals.get(MAGIC_FIND_PER_LEVEL), 0);
    }

    #[tag(unit)]
    #[test]
    fn the_second_weapon_set_uses_the_hands_of_the_slots_11_and_12() {
        let items = vec![
            worn("cap", 1, &[(LIFE, 1)]),
            worn("hax", 4, &[(LIFE, 10)]),
            worn("buc", 5, &[(LIFE, 100)]),
            worn("hax", 11, &[(LIFE, 1000)]),
            worn("buc", 12, &[(LIFE, 10_000)]),
        ];
        let hired = character(items);
        assert_eq!(totals(&hired, WeaponSet::First).get(LIFE), 111);
        assert_eq!(totals(&hired, WeaponSet::Second).get(LIFE), 11_001);
    }

    #[tag(unit)]
    #[test]
    fn the_pieces_of_a_set_count_by_the_weapon_set_in_use() {
        // Civerb's Cudgel on the second weapon set: the whole set with the set II only
        let items = vec![
            set_piece("lrg", 0, 5, &[]),
            set_piece("amu", 1, 2, &[]),
            set_piece("gsc", 2, 11, &[]),
        ];
        let hired = character(items);
        assert_eq!(totals(&hired, WeaponSet::First).get(STRENGTH), 0);
        // the Ward on slot 5 is not in use with the set II: two pieces, no full set bonus
        assert_eq!(totals(&hired, WeaponSet::Second).get(STRENGTH), 0);
        let both_hands = vec![
            set_piece("lrg", 0, 12, &[]),
            set_piece("amu", 1, 2, &[]),
            set_piece("gsc", 2, 11, &[]),
        ];
        let hired = character(both_hands);
        assert_eq!(totals(&hired, WeaponSet::First).get(STRENGTH), 0);
        assert_eq!(totals(&hired, WeaponSet::Second).get(STRENGTH), 15);
    }

    #[tag(unit)]
    #[test]
    fn the_totals_of_the_mercenary_are_those_of_the_items_it_wears() {
        let merc_items = vec![
            worn("cap", 1, &[(LIFE, 20)]),
            // 4/8 per level of the mercenary (94): 47
            worn("tbl", 3, &[(MAGIC_FIND_PER_LEVEL, 4)]),
        ];
        let items = vec![stored("cm1", 0, &[(LIFE, 4)])];
        let totals = mercenary_totals(GameKind::Warlock, &hiring(merc_items, items))
            .expect("a known mercenary");
        assert_eq!(totals.get(LIFE), 20);
        assert_eq!(totals.get(MAGIC_FIND), 47);
        assert_eq!(
            mercenary_totals(GameKind::Warlock, &character(vec![])),
            None
        );
    }

    /// The strength each source of the active items of `character` (weapon set I) gives.
    fn strength_by_source(character: &Character) -> Vec<(ItemSource, i64)> {
        character_detailed_totals(GameKind::Warlock, character, WeaponSet::First)
            .sources
            .into_iter()
            .map(|source| (source.source, source.totals.get(STRENGTH)))
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn the_sources_are_the_worn_items_by_slot_then_the_charms_each_with_its_own_rounding() {
        // at level 50: 3/8 per level, 18.75 by source, 37.5 for the two
        let items = vec![
            stored("cm1", 0, &[(STRENGTH, 4)]),
            worn("amu", 2, &[(STRENGTH_PER_LEVEL, 3)]),
            Item {
                socketed: vec![item("r19", &[])],
                ..worn("cap", 1, &[(STRENGTH, 2), (STRENGTH_PER_LEVEL, 3)])
            },
            stored("cm1", 4, &[(STRENGTH, 7)]),
        ];
        let hired = character(items);
        assert_eq!(
            strength_by_source(&hired),
            [
                (ItemSource::Item { index: 2 }, 30),
                (ItemSource::Item { index: 1 }, 18),
                (ItemSource::Item { index: 0 }, 4),
            ]
        );
        let detailed = character_detailed_totals(GameKind::Warlock, &hired, WeaponSet::First);
        assert_eq!(detailed.total.get(STRENGTH), 53);
    }

    #[tag(unit)]
    #[test]
    fn the_own_set_bonuses_follow_their_item_and_the_whole_sets_come_last() {
        let items = vec![
            cathans_seal(),
            set_piece("amu", 28, 2, &[]),
            set_piece("fhl", 16, 1, &[]),
            set_piece("brs", 15, 3, &[]),
            stored("cm1", 0, &[(STRENGTH, 4)]),
        ];
        assert_eq!(
            strength_by_source(&character(items)),
            [
                (ItemSource::Item { index: 2 }, 0),
                (ItemSource::Item { index: 1 }, 0),
                (ItemSource::Item { index: 3 }, 0),
                (ItemSource::Item { index: 0 }, 0),
                (ItemSource::OwnSetBonus { index: 0 }, 10),
                (ItemSource::Item { index: 4 }, 4),
                (
                    ItemSource::SetBonus {
                        set_key: "Isenhart's Armory".to_owned(),
                        pieces: 2
                    },
                    10
                ),
                (
                    ItemSource::SetBonus {
                        set_key: "Cathan's Traps".to_owned(),
                        pieces: 2
                    },
                    0
                ),
            ]
        );
    }

    /// Item of base `code` worn on the slot `slot`, with stats given by identifier, layer and
    /// value.
    fn worn_with_layers(code: &str, slot: u8, stats: &[(i32, i32, i32)]) -> Item {
        Item {
            stats: stats
                .iter()
                .map(|&(id, layer, value)| ItemStat { id, layer, value })
                .collect(),
            ..worn(code, slot, &[])
        }
    }

    #[tag(unit)]
    #[test]
    fn the_totals_keep_one_value_by_layer_of_a_layered_stat() {
        // two auras of the skill 113, one of the skill 98, a monster to reanimate
        let items = vec![
            worn_with_layers("cap", 1, &[(AURA, 113, 5), (REANIMATE, 1, 10)]),
            worn_with_layers("amu", 2, &[(AURA, 98, 3)]),
            worn_with_layers("tbl", 3, &[(AURA, 113, 2)]),
        ];
        let totals = totals(&character(items), WeaponSet::First);
        assert_eq!(totals.layers(AURA), [(98, 3), (113, 7)]);
        assert_eq!(totals.layers(REANIMATE), [(1, 10)]);
        // the value of the stat is the sum of its layers
        assert_eq!(totals.get(AURA), 10);
    }

    #[tag(unit)]
    #[test]
    fn the_chances_to_cast_add_up_for_the_same_skill_and_level_only() {
        let layer = |skill: i32, level: i32| (skill << 6) | level;
        let items = vec![
            worn_with_layers("cap", 1, &[(CAST_ON_HIT, layer(48, 5), 10)]),
            worn_with_layers("amu", 2, &[(CAST_ON_HIT, layer(48, 5), 15)]),
            worn_with_layers("tbl", 3, &[(CAST_ON_HIT, layer(48, 4), 20)]),
        ];
        assert_eq!(
            totals(&character(items), WeaponSet::First).layers(CAST_ON_HIT),
            [(layer(48, 4), 20), (layer(48, 5), 25)]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_stat_without_layer_has_its_value_on_the_layer_0() {
        // at level 50: 20 + 3/8 per level (18.75)
        let items = vec![
            worn("cap", 1, &[(LIFE, 20)]),
            worn("amu", 2, &[(LIFE_PER_LEVEL, 3)]),
        ];
        let totals = totals(&character(items), WeaponSet::First);
        assert_eq!(totals.layers(LIFE), [(0, 38)]);
        assert_eq!(totals.get(LIFE), 38);
        assert!(totals.layers(LIFE_PER_LEVEL).is_empty());
        assert!(totals.layers(MAGIC_FIND).is_empty());
    }

    #[tag(unit)]
    #[test]
    fn each_source_keeps_its_own_layers() {
        let items = vec![
            worn_with_layers("cap", 1, &[(AURA, 113, 5), (AURA, 98, 1)]),
            worn_with_layers("amu", 2, &[(AURA, 113, 2)]),
        ];
        let sources: Vec<_> =
            character_detailed_totals(GameKind::Warlock, &character(items), WeaponSet::First)
                .sources
                .into_iter()
                .map(|source| (source.source, source.totals.layers(AURA)))
                .collect();
        assert_eq!(
            sources,
            [
                (ItemSource::Item { index: 0 }, vec![(98, 1), (113, 5)]),
                (ItemSource::Item { index: 1 }, vec![(113, 2)]),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_counted_items_are_the_active_items_whose_requirements_are_met() {
        let items = vec![
            worn("cap", 1, &[]),
            worn("amu", 2, &[(LEVEL_REQUIREMENT, 51)]),
            worn("hax", 4, &[]),
            worn("buc", 12, &[]),
            stored("cm1", 0, &[]),
            stored("cm1", 4, &[]),
        ];
        let character = character(items);
        let counted = |weapon_set| -> Vec<(usize, &str)> {
            character_counted_items(GameKind::Warlock, &character, weapon_set)
                .into_iter()
                .map(|(index, item)| (index, item.code.as_str()))
                .collect()
        };
        assert_eq!(
            counted(WeaponSet::First),
            [(0, "cap"), (2, "hax"), (4, "cm1")]
        );
        assert_eq!(
            counted(WeaponSet::Second),
            [(0, "cap"), (3, "buc"), (4, "cm1")]
        );
    }

    #[tag(integration)]
    #[test]
    fn the_totals_of_the_reference_warlock_with_the_second_weapon_set() {
        let eikar = reference(include_bytes!("../../../../testdata/saves/Eikar.d2s"));
        let totals = totals(&eikar, WeaponSet::Second);
        assert_eq!(totals.get(MAGIC_FIND), 111);
        assert_eq!(totals.get(GOLD_FIND), 156);
    }
}
