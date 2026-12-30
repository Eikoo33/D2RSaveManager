//! Damage of a wearer: its physical damage and the elemental damages of its items, each with
//! the detail of its sources. The mercenary's is the one the mercenary panel of the game shows.
//! The character's depends on its weapon set; the masteries of its weapon and the auras switched
//! on only count in the values with the skills ([`with_skills`](super::with_skills),
//! [`two_weapons`](super::two_weapons)).

use d2r_game_data::codec_tables::{Category, CodecTables, ItemBase, ethereal_value};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::mercenaries::Mercenaries;
use d2r_save::character::Character;
use d2r_save::item::{Item, Mode};

use super::Source;
use super::shares::Steps;
use crate::describe::stats::mean_length;
use crate::placement::attributes::{
    DetailedTotals, ItemSource, SourceTotals, StatTotals, WeaponSet, character_counted_items,
    character_detailed_totals, character_sheet_totals, mercenary_counted,
    mercenary_items_detailed_totals, mercenary_level, mercenary_sheet_totals,
};

/// The kind of a damage, in the order of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DamageKind {
    /// Physical damage.
    Physical,
    /// Fire damage.
    Fire,
    /// Cold damage.
    Cold,
    /// Lightning damage.
    Lightning,
    /// Poison damage, in total over its length.
    Poison,
    /// Magic damage, of a skill only ([`selected_skill`](super::selected_skill)).
    Magic,
}

/// A part of a damage: what `source` gives to its minimum and its maximum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DamagePart {
    /// Where the part comes from.
    pub source: Source,
    /// The part of the minimum.
    pub min: i64,
    /// The part of the maximum.
    pub max: i64,
}

/// A damage of a kind, and its parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Damage {
    /// The kind of the damage.
    pub kind: DamageKind,
    /// The minimum.
    pub min: i64,
    /// The maximum.
    pub max: i64,
    /// The length of a poison damage, in frames; `None` for the other kinds.
    pub frames: Option<i64>,
    /// The parts, adding up to the minimum and to the maximum; none at 0 on both.
    pub detail: Vec<DamagePart>,
}

impl Damage {
    /// The length of a poison damage, in whole seconds; `None` for the other kinds.
    pub fn seconds(&self) -> Option<i64> {
        self.frames
            .map(|frames| frames.div_euclid(FRAMES_PER_SECOND))
    }

    /// The length of a poison damage of less than a second, in tenths of a second; `None` for a
    /// longer one, whose length is read in whole seconds ([`Damage::seconds`]).
    pub fn tenths(&self) -> Option<i64> {
        let frames = self.frames.filter(|&frames| frames < FRAMES_PER_SECOND);
        frames.map(|frames| frames * 10 / FRAMES_PER_SECOND)
    }
}

/// A damage in steps: its lines keep their exact values until they are shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct DamageSteps {
    pub(super) kind: DamageKind,
    /// The length of a poison damage ([`Damage::frames`]).
    pub(super) frames: Option<i64>,
    /// The lines, of the minimum then of the maximum.
    pub(super) steps: Steps<2>,
}

impl DamageSteps {
    /// The damage of `kind` whose parts are `lines`, of exact minimum and maximum over `unit`.
    pub(super) fn of(kind: DamageKind, lines: Vec<(Source, i64, i64)>, unit: i64) -> DamageSteps {
        let lines = lines.into_iter();
        let lines = lines.map(|(source, min, max)| (source, [min, max]));
        DamageSteps {
            kind,
            frames: None,
            steps: Steps::of(lines.collect(), unit),
        }
    }

    /// Whether its minimum and its maximum are 0.
    pub(super) fn is_empty(&self) -> bool {
        self.steps.bounds() == [0, 0]
    }
}

impl From<DamageSteps> for Damage {
    /// The damage in whole points, the parts at 0 on both bounds left out.
    fn from(damage: DamageSteps) -> Damage {
        let [min, max] = damage.steps.bounds();
        let lines = damage.steps.shared().into_iter();
        Damage {
            kind: damage.kind,
            min,
            max,
            frames: damage.frames,
            detail: lines
                .filter(|(_, bounds)| *bounds != [0, 0])
                .map(|(source, [min, max])| DamagePart { source, min, max })
                .collect(),
        }
    }
}

/// The damages `damages` in whole points.
pub(super) fn in_whole_points(damages: Vec<DamageSteps>) -> Vec<Damage> {
    damages.into_iter().map(Damage::from).collect()
}

/// The damages of the mercenary of `character`; `None` with a weapon it can use in each hand,
/// which has the damages of each weapon ([`two_weapons`](super::two_weapons)), without a
/// mercenary, or when its type or its experience is unknown.
pub fn mercenary_damage(kind: GameKind, character: &Character) -> Option<Vec<Damage>> {
    let mercenary = mercenary_level(kind, character)?;
    mercenary_damage_with(kind, character, mercenary, &[])
}

/// The damages of the mercenary of `character`, of type and level `mercenary`, with what the
/// auras switched on give, `auras`; `None` with a weapon it can use in each hand.
pub(super) fn mercenary_damage_with(
    kind: GameKind,
    character: &Character,
    mercenary: (u16, u8),
    auras: &[(Source, StatTotals)],
) -> Option<Vec<Damage>> {
    let weapon = match mercenary_held_weapons(kind, character, mercenary) {
        [Some(_), Some(_)] => return None,
        [right, left] => right.or(left),
    };
    let detailed = mercenary_items_detailed_totals(kind, character, mercenary);
    Some(in_whole_points(mercenary_weapon_damage(
        kind,
        mercenary,
        weapon.as_ref(),
        &detailed,
        auras,
    )))
}

/// The damages of a mercenary of type and level `mercenary` with `weapon`, its only weapon or
/// one of the two it holds, `None` for bare hands, the bonuses that count for its hits being
/// `detailed` and what the auras switched on give `auras`.
pub(super) fn mercenary_weapon_damage(
    kind: GameKind,
    mercenary: (u16, u8),
    weapon: Option<&Weapon>,
    detailed: &DetailedTotals,
    auras: &[(Source, StatTotals)],
) -> Vec<DamageSteps> {
    let wearer = mercenary_wearer(kind, mercenary, weapon, auras);
    damages(CodecTables::game(kind), &wearer, detailed)
}

/// The mercenary of type and level `mercenary` that hits with `weapon`, `None` for bare hands, with
/// what the auras switched on give `auras`.
pub(super) fn mercenary_wearer<'a>(
    kind: GameKind,
    (mercenary_type, level): (u16, u8),
    weapon: Option<&Weapon>,
    auras: &'a [(Source, StatTotals)],
) -> Wearer<'a> {
    let attributes = Mercenaries::game(kind)
        .attributes(mercenary_type, level)
        .expect("a type with a level has attributes");
    let (hands_min, hands_max) = weapon.map_or(BARE_HANDS_DAMAGE, |_| (0, 0));
    let (min, max) = attributes.damage;
    Wearer {
        level,
        strength: attributes.strength,
        dexterity: attributes.dexterity,
        damage: (min + hands_min, max + hands_max),
        attribute_bonuses: weapon.map_or(BARE_HANDS_BONUSES, Weapon::attribute_bonuses),
        // the barbarian is the only mercenary that can hold a sword of both hands: in one hand,
        // even with the other one empty
        weapon: weapon.map(|weapon| (weapon.index, weapon.damage(true))),
        skills: auras,
        skill_damage: false,
        flat_damage: true,
    }
}

/// The damages of `character` with the weapon set `weapon_set`, without its skills; `None`
/// with a weapon it can use in each hand, which has the damages of each weapon
/// ([`two_weapons`](super::two_weapons)).
pub fn character_damage(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> Option<Vec<Damage>> {
    let weapon = match held_weapons(kind, character, weapon_set) {
        [Some(_), Some(_)] => return None,
        [right, left] => right.or(left),
    };
    let detailed = character_detailed_totals(kind, character, weapon_set);
    Some(in_whole_points(weapon_damage(
        kind,
        character,
        weapon.as_ref(),
        &detailed,
        &[],
    )))
}

/// The damages of `character` with `weapon`, its only weapon or one of the two it holds, `None`
/// for bare hands, the bonuses that count for its hits being `detailed` and what its passive
/// skills, its masteries and the auras switched on give `skills`.
pub(super) fn weapon_damage(
    kind: GameKind,
    character: &Character,
    weapon: Option<&Weapon>,
    detailed: &DetailedTotals,
    skills: &[(Source, StatTotals)],
) -> Vec<DamageSteps> {
    let wearer = character_wearer(character, weapon, skills);
    damages(CodecTables::game(kind), &wearer, detailed)
}

/// The physical damage of `character` that hits with its shield `shield`, the bonuses that count for
/// it being `detailed` and what its skills and the auras switched on give `skills`.
///
/// The flat damage of the items does not count. Verified in the game on Qarom: a charm of 2 of
/// maximum damage changes nothing to the 3–15 of his Smite. Whether their normal damage counts is to
/// check in the game.
pub(super) fn shield_damage(
    kind: GameKind,
    character: &Character,
    shield: &Weapon,
    detailed: &DetailedTotals,
    skills: &[(Source, StatTotals)],
) -> DamageSteps {
    let wearer = Wearer {
        flat_damage: false,
        ..character_wearer(character, Some(shield), skills)
    };
    physical(CodecTables::game(kind), &wearer, detailed)
}

/// The damages of a kick of `character` with `boots`, `None` without boots that count, the bonuses
/// that count for it being `detailed` and what its skills and the auras switched on give `skills`.
///
/// The attributes give a base damage ([`kick_base`]). The percents of the skills and of the items
/// raise it, that of the strength does not. It is rounded down apart from the damage of the boots,
/// that is calculated like that of a weapon. Verified in the game on Anjali: 40–53 with 117 % and
/// 4–10 with 215 % count for 86–115 and 12–31.
///
/// Without boots, the flat damage of the items counts without the percent of the strength, which
/// `armor.txt` gives with the boots: to check in the game.
pub(super) fn kick_damage(
    kind: GameKind,
    character: &Character,
    boots: Option<&Weapon>,
    detailed: &DetailedTotals,
    skills: &[(Source, StatTotals)],
) -> Vec<DamageSteps> {
    let tables = CodecTables::game(kind);
    let wearer = Wearer {
        damage: (0, 0),
        attribute_bonuses: boots.map_or((0, 0), Weapon::attribute_bonuses),
        ..character_wearer(character, boots, skills)
    };
    let of_the_boots = physical(tables, &wearer, detailed);
    let kick = DamageSteps {
        steps: of_the_boots.steps.and(kick_base(tables, &wearer, detailed)),
        ..of_the_boots
    };
    with_elements(tables, &wearer, detailed, kick)
}

/// The damage that the attributes of `wearer` give to a kick, raised by the percents of its items
/// and of its skills, the stats read in `tables`: the strength and the dexterity less 20, divided
/// by 4 for the minimum and by 3 for the maximum. No table of the game gives it: deduced from
/// captures of the game.
fn kick_base(tables: &CodecTables, wearer: &Wearer, detailed: &DetailedTotals) -> Steps<2> {
    let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
    let with_items = |base: u32, name: &str| i64::from(base) + detailed.total.get(id(name));
    let attributes =
        with_items(wearer.strength, "strength") + with_items(wearer.dexterity, "dexterity");
    let points = (attributes - 20).max(0);
    let (min, max) = (points / 4, points / 3);
    let percent = percent_of_the_items(tables, wearer, detailed);
    let of_the_items = (Source::Percent, [min * percent.0, max * percent.1]);
    let skill_percent = id(SKILL_PERCENT);
    let of_the_skills = wearer.skills.iter().map(|(source, totals)| {
        let percent = totals.get(skill_percent);
        (source.clone(), [min * percent, max * percent])
    });
    // the lines in hundredths of a point
    let lines = [(Source::Base, [100 * min, 100 * max]), of_the_items];
    Steps::of(lines.into_iter().chain(of_the_skills).collect(), 100)
}

/// `character` that hits with `weapon`, `None` for bare hands, with what its skills give `skills`.
pub(super) fn character_wearer<'a>(
    character: &Character,
    weapon: Option<&Weapon>,
    skills: &'a [(Source, StatTotals)],
) -> Wearer<'a> {
    let is_barbarian = character.class_id == BARBARIAN;
    // a barbarian holds a `1or2handed` sword in both hands when the other one is empty
    let base_damage = |weapon: &Weapon| weapon.damage(is_barbarian && !weapon.alone);
    Wearer {
        level: character.level,
        strength: character.strength,
        dexterity: character.dexterity,
        damage: weapon.map_or(BARE_HANDS_DAMAGE, |_| (0, 0)),
        attribute_bonuses: weapon.map_or(BARE_HANDS_BONUSES, Weapon::attribute_bonuses),
        weapon: weapon.map(|weapon| (weapon.index, base_damage(weapon))),
        skills,
        skill_damage: true,
        flat_damage: true,
    }
}

/// The class of the barbarian (`Character.class_id`).
const BARBARIAN: u8 = 4;

/// The minimum and maximum damage of a character without a weapon it can use, that a mercenary
/// adds to the damage of its type: game knowledge (no table of the game gives it), checked in the
/// game on a naked mercenary.
const BARE_HANDS_DAMAGE: (u32, u32) = (1, 2);

/// The percents of damage 100 points of strength and of dexterity give to a character or to a
/// mercenary without a weapon it can use, as `StrBonus` and `DexBonus` of `weapons.txt` do: game
/// knowledge (no table of the game gives them), checked in the game on a naked mercenary.
const BARE_HANDS_BONUSES: (u32, u32) = (100, 0);

/// What the damages of a wearer come from, besides the bonuses of its items.
pub(super) struct Wearer<'a> {
    level: u8,
    /// Strength without the items.
    strength: u32,
    /// Dexterity without the items.
    dexterity: u32,
    /// Its own minimum and maximum damage, added to those of its weapon.
    damage: (u32, u32),
    /// The percents of damage 100 points of strength and of dexterity give.
    attribute_bonuses: (u32, u32),
    /// The weapon in its hands: its index in the items of the wearer, and its base damage.
    weapon: Option<(usize, (i64, i64))>,
    /// What its passive skills, its masteries and the auras switched on give: a percent of the
    /// physical damage ([`SKILL_PERCENT`]), elemental damages and their percents ([`ELEMENTS`]).
    skills: &'a [(Source, StatTotals)],
    /// Whether the percents of its items ("+N% to Fire Skill Damage") raise the damage of their
    /// element: for a character, not for a mercenary. Verified in the game on a desert mercenary:
    /// 232–323 of fire and 23–333 of lightning count without the 10 % and 15 % of its armour. For
    /// the cold and the poison, deduced from them.
    skill_damage: bool,
    /// Whether the flat physical damage of its items counts: not when it hits with a shield.
    flat_damage: bool,
}

impl Wearer<'_> {
    /// Its weapon, when `source` is this weapon.
    fn weapon_of(&self, source: &SourceTotals) -> Option<(usize, (i64, i64))> {
        self.weapon
            .filter(|&(index, _)| source.source == ItemSource::Item { index })
    }

    /// The percent that the items of bonuses `detailed` give to the damage of an element by the
    /// stat `id`.
    fn percent_of_items(&self, detailed: &DetailedTotals, id: i32) -> i64 {
        if self.skill_damage {
            detailed.total.get(id)
        } else {
            0
        }
    }
}

/// The damages of `wearer` with the bonuses `detailed` of its items, the stats read in
/// `tables`: those that are not 0, in the order of the game. The magic damage of the items is left
/// out: it only counts for a skill that deals magic damage (knowledge of the game, not measured).
pub(super) fn damages(
    tables: &CodecTables,
    wearer: &Wearer,
    detailed: &DetailedTotals,
) -> Vec<DamageSteps> {
    with_elements(tables, wearer, detailed, physical(tables, wearer, detailed))
}

/// The physical damage `physical` of `wearer`, then the elemental damages that the bonuses
/// `detailed` of its items and its skills give, as [`damages`] gives them.
fn with_elements(
    tables: &CodecTables,
    wearer: &Wearer,
    detailed: &DetailedTotals,
    physical: DamageSteps,
) -> Vec<DamageSteps> {
    let mut damages = vec![physical];
    let [fire, cold, lightning] = ELEMENTS.map(|(kind, min, max, percent)| {
        elemental(tables, wearer, detailed, kind, (min, max, percent))
    });
    damages.extend([fire, cold, lightning, poison(tables, wearer, detailed)]);
    damages.retain(|damage| !damage.is_empty());
    damages
}

/// The percent of the physical damage that a mastery or an aura gives (`itemstatcost.txt`).
const SKILL_PERCENT: &str = "damagepercent";

/// The elemental damages without length, in the order of the game (the poison comes after them),
/// their minimum and maximum stats and their percent ("+N% to Fire Skill Damage"), all of
/// `itemstatcost.txt`.
const ELEMENTS: [(DamageKind, &str, &str, &str); 3] = [
    (
        DamageKind::Fire,
        "firemindam",
        "firemaxdam",
        "passive_fire_mastery",
    ),
    (
        DamageKind::Cold,
        "coldmindam",
        "coldmaxdam",
        "passive_cold_mastery",
    ),
    (
        DamageKind::Lightning,
        "lightmindam",
        "lightmaxdam",
        "passive_ltng_mastery",
    ),
];

/// The damage of `kind` the sources of `detailed` then the skills of `wearer` give by their
/// stats `(min, max, percent)`, read in `tables`. The sum of the sources is raised once by the sum
/// of their percents and of those of the skills (the elemental masteries), each bound rounded down
/// once. The damage that a skill gives, an aura or Enchant, is raised with that of the items,
/// although the percents already count in it.
///
/// Verified in the game on a character with two weapons: 15–45 of cold and 2–18 of lightning, with
/// 20 % and 29 % that the two weapons give together, count for 18–54 and 2–23 with each one. Verified
/// for the masteries on Ilda: 1–6 of fire and 5–67 of lightning, with 100 % and 386 %, count for
/// 2–12 and 24–325. Verified for the fire of the items on Eikrud: 22–68 with 8 % count for 23–73.
/// Verified for the two kinds of percent and an aura together on a Sorceress who throws: 1–75 of
/// lightning, 6 % of the items, 422 % of the mastery and Holy Shock 30 count for 10–46896. Her
/// 140–270 of fire and the 54–79 of Enchant, with 72 % of the mastery, count for 333 at least.
fn elemental(
    tables: &CodecTables,
    wearer: &Wearer,
    detailed: &DetailedTotals,
    kind: DamageKind,
    (min, max, percent): (&str, &str, &str),
) -> DamageSteps {
    let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
    let (min_id, max_id) = (id(min), id(max));
    let line = |source, totals: &StatTotals| (source, totals.get(min_id), totals.get(max_id));
    let items = detailed.sources.iter();
    let items: Vec<(Source, i64, i64)> = items
        .map(|source| line(Source::from(source.source.clone()), &source.totals))
        .collect();
    let of_the_skills = wearer.skills.iter();
    let of_the_skills = of_the_skills.map(|(source, totals)| line(source.clone(), totals));
    let raised: Vec<(Source, i64, i64)> = items.iter().cloned().chain(of_the_skills).collect();
    let (sum_min, sum_max) = sums(&raised);
    let percent_id = id(percent);
    // the lines in hundredths of a point
    let mut lines = times(items, 100);
    let percent = wearer.percent_of_items(detailed, percent_id);
    lines.push((Source::Percent, sum_min * percent, sum_max * percent));
    for (source, totals) in wearer.skills {
        let (source, own_min, own_max) = line(source.clone(), totals);
        let percent = totals.get(percent_id);
        lines.push((
            source,
            100 * own_min + sum_min * percent,
            100 * own_max + sum_max * percent,
        ));
    }
    DamageSteps::of(kind, lines, 100)
}

/// The weapons that `character` can use in its right hand then in its left hand with
/// `weapon_set`; `None` without one in each.
pub(super) fn character_weapons(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> Option<[Weapon; 2]> {
    let [right, left] = held_weapons(kind, character, weapon_set);
    right.zip(left).map(|(right, left)| [right, left])
}

/// The bonuses of the items active on `character` with `weapon_set` that count for the values that
/// its sheet gives once, whatever the weapon: with a weapon that it can use in each hand, the stats
/// of the left one that act on the hits (`damagerelated`) are left out, but its chances to cast and
/// its reanimations.
///
/// Verified in the game on Anjali, whose two claws give the attack speed and the life stolen of one,
/// and on Picsou, whose sword only steals life and mana from the right hand. The game does not show
/// the chances to cast nor the reanimations: that both weapons give them is a choice.
pub(super) fn sheet_totals(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> DetailedTotals {
    match character_weapons(kind, character, weapon_set) {
        Some([_, left]) => character_sheet_totals(kind, character, weapon_set, left.index),
        None => character_detailed_totals(kind, character, weapon_set),
    }
}

/// The same for the items that the mercenary of `character`, of type and level `mercenary`, wears.
/// Deduced from the character: to check on a mercenary with two swords.
pub(super) fn sheet_totals_of_the_mercenary(
    kind: GameKind,
    character: &Character,
    mercenary: (u16, u8),
) -> DetailedTotals {
    match mercenary_weapons(kind, character, mercenary) {
        Some([_, left]) => mercenary_sheet_totals(kind, character, mercenary, left.index),
        None => mercenary_items_detailed_totals(kind, character, mercenary),
    }
}

/// The weapon that `character` can use in its right hand and the one in its left hand with
/// `weapon_set`.
pub(super) fn held_weapons(
    kind: GameKind,
    character: &Character,
    weapon_set: WeaponSet,
) -> [Option<Weapon>; 2] {
    let counted = character_counted_items(kind, character, weapon_set);
    let tables = CodecTables::game(kind);
    in_hands(tables, &character.items, &counted, hands(weapon_set))
}

/// The weapons that the mercenary of `character`, of type and level `mercenary`, can use in its
/// right hand then in its left hand; `None` without one in each.
pub(super) fn mercenary_weapons(
    kind: GameKind,
    character: &Character,
    mercenary: (u16, u8),
) -> Option<[Weapon; 2]> {
    let [right, left] = mercenary_held_weapons(kind, character, mercenary);
    right.zip(left).map(|(right, left)| [right, left])
}

/// The weapon that the mercenary of `character`, of type and level `mercenary`, can use in its
/// right hand and the one in its left hand.
pub(super) fn mercenary_held_weapons(
    kind: GameKind,
    character: &Character,
    mercenary: (u16, u8),
) -> [Option<Weapon>; 2] {
    let counted = mercenary_counted(kind, character, mercenary);
    let tables = CodecTables::game(kind);
    let hands = hands(WeaponSet::First);
    in_hands(tables, &character.merc_items, &counted, hands)
}

/// A weapon in a hand of a wearer: its index in the items of the wearer, its base and what the
/// other hand holds. Also a shield or boots that hit in the place of a weapon.
pub(super) struct Weapon {
    pub(super) index: usize,
    pub(super) base: &'static ItemBase,
    ethereal: bool,
    /// The other hand holds nothing: neither a weapon nor a shield, a grimoire or a quiver, even
    /// one the wearer cannot use.
    alone: bool,
    /// The weapon is thrown, not used in the hand.
    pub(super) thrown: bool,
}

impl Weapon {
    /// The shield or the boots of base `base`, at `index` in the items of the wearer, that are not
    /// ethereal, as what hits.
    pub(super) fn shield_or_boots(index: usize, base: &'static ItemBase) -> Weapon {
        Weapon {
            index,
            base,
            ethereal: false,
            alone: false,
            thrown: false,
        }
    }

    /// The base damage of the weapon as its wearer uses it: its damage when it is thrown for a
    /// thrown weapon; in both hands for a weapon of both hands (`2handed`) but a `1or2handed`
    /// sword its wearer holds in one hand (`sword_in_one_hand`); otherwise in one hand. Half more
    /// for an ethereal weapon, rounded down.
    fn damage(&self, sword_in_one_hand: bool) -> (i64, i64) {
        let in_one_hand = sword_in_one_hand && self.base.one_or_two_handed;
        let (min, max) = if self.thrown {
            self.base.throw_damage.unwrap_or_default()
        } else if self.base.two_handed && !in_one_hand {
            self.base.two_hand_damage
        } else {
            self.base.one_hand_damage
        };
        let held = |damage: u32| {
            i64::from(if self.ethereal {
                ethereal_value(damage)
            } else {
                damage
            })
        };
        (held(min), held(max))
    }

    /// The percents of damage 100 points of strength and of dexterity give with the weapon
    /// (`StrBonus` and `DexBonus` of `weapons.txt`).
    fn attribute_bonuses(&self) -> (u32, u32) {
        (self.base.strength_bonus, self.base.dexterity_bonus)
    }
}

/// The weapon on each of the slots `hands` among the items `counted` of a wearer (those it can
/// use, with their index), its base read in `tables`. All its items, `items`, tell whether the
/// other hand is empty.
fn in_hands(
    tables: &'static CodecTables,
    items: &[Item],
    counted: &[(usize, &Item)],
    hands: [u8; 2],
) -> [Option<Weapon>; 2] {
    hands.map(|hand| {
        let alone = !items.iter().any(|item| {
            item.mode == Mode::Equipped
                && item.body_location != hand
                && hands.contains(&item.body_location)
        });
        counted
            .iter()
            .filter(|(_, item)| item.body_location == hand)
            .find_map(|&(index, item)| {
                tables
                    .item(&item.code)
                    .filter(|base| base.category == Category::Weapon)
                    .map(|base| Weapon {
                        index,
                        base,
                        ethereal: item.flags.is_ethereal(),
                        alone,
                        thrown: false,
                    })
            })
    })
}

/// What raises the sum of the flat physical damages.
struct Raise {
    source: Source,
    /// The percent of this sum that it adds, for the minimum and for the maximum.
    percent: (i64, i64),
    /// The flat damage that a skill gives with its percent: it is in the sum, raised like that of
    /// the items. In the tables, no passive skill and no aura gives one: only a selected skill does.
    flat: (i64, i64),
}

/// The physical damage of `wearer` with the bonuses `detailed` of its items, the stats read
/// in `tables`: its own damage, then each source with its flat damage when it counts (its maximum
/// damage per level resolved; the weapon with its base damage raised by its own enhanced damage), all
/// raised by the strength and dexterity bonuses, by the enhanced damage of the sources other
/// than the weapon that add no damage of their own and by its skills, rounded down once. The flat
/// damage of a selected skill is in the sum too, in the line of its percent (to check). The
/// normal damage of the sources (`item_normaldamage`) is then added: seen in the game on a
/// character with two weapons, to check with one weapon and for a mercenary.
fn physical(tables: &CodecTables, wearer: &Wearer, detailed: &DetailedTotals) -> DamageSteps {
    let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
    let (min_id, max_id) = (id("mindamage"), id("maxdamage"));
    let lines = raised_lines(tables, wearer, detailed);
    // the damage that no percent raises, by line
    let normal_id = id(NORMAL_DAMAGE);
    let of_the_items = detailed.sources.iter();
    let of_the_items = of_the_items.map(|source| source.totals.get(normal_id));
    let normal: Vec<i64> = std::iter::once(0).chain(of_the_items).collect();
    // the percent an attribute gives: its bonus × the attribute with the items / 100
    let percent_of = |bonus: u32, base: u32, name: &str| {
        let attribute = i64::from(base) + detailed.total.get(id(name));
        (i64::from(bonus) * attribute).div_euclid(100)
    };
    let (strength_bonus, dexterity_bonus) = wearer.attribute_bonuses;
    let strength = percent_of(strength_bonus, wearer.strength, "strength");
    let dexterity = percent_of(dexterity_bonus, wearer.dexterity, "dexterity");
    let percent = percent_of_the_items(tables, wearer, detailed);
    let skill_percent = id(SKILL_PERCENT);
    let skills = wearer.skills.iter().map(|(source, totals)| {
        let percent = totals.get(skill_percent);
        Raise {
            source: source.clone(),
            percent: (percent, percent),
            flat: (totals.get(min_id), totals.get(max_id)),
        }
    });
    let without_flat = |source, percent| Raise {
        source,
        percent,
        flat: (0, 0),
    };
    let raises: Vec<Raise> = [
        without_flat(Source::Strength, (strength, strength)),
        without_flat(Source::Dexterity, (dexterity, dexterity)),
        without_flat(Source::Percent, percent),
    ]
    .into_iter()
    .chain(skills)
    .collect();
    let (mut sum_min, mut sum_max) = sums(&lines);
    for Raise { flat, .. } in &raises {
        (sum_min, sum_max) = (sum_min + flat.0, sum_max + flat.1);
    }
    // the lines in hundredths of a point
    let mut lines = times(lines, 100);
    lines.extend(raises.into_iter().map(|raise| {
        let min = 100 * raise.flat.0 + sum_min * raise.percent.0;
        let max = 100 * raise.flat.1 + sum_max * raise.percent.1;
        (raise.source, min, max)
    }));
    for (line, normal) in lines.iter_mut().zip(&normal) {
        line.1 += 100 * normal;
        line.2 += 100 * normal;
    }
    DamageSteps::of(DamageKind::Physical, lines, 100)
}

/// The statistic of the damage that no percent raises ("+400 Damage" of Grief).
const NORMAL_DAMAGE: &str = "item_normaldamage";

/// The normal damage of the bonuses `detailed`, that no percent raises, read in `tables`.
pub(super) fn normal_damage(tables: &CodecTables, detailed: &DetailedTotals) -> i64 {
    let id = tables.stat_id(NORMAL_DAMAGE).expect("a stat of the game");
    detailed.total.get(id)
}

/// The physical damage of `wearer` that the percents raise, but the flat damage of its skills: its
/// own damage, then the one of each source of `detailed`, read in `tables`.
pub(super) fn raised_lines(
    tables: &CodecTables,
    wearer: &Wearer,
    detailed: &DetailedTotals,
) -> Vec<(Source, i64, i64)> {
    let (own_min, own_max) = wearer.damage;
    let own = (Source::Base, i64::from(own_min), i64::from(own_max));
    let of_the_items = detailed.sources.iter().map(|source| {
        let totals = &source.totals;
        let (mut min, mut max) = if wearer.flat_damage {
            flat_damage(tables, wearer, totals)
        } else {
            (0, 0)
        };
        if let Some((_, (base_min, base_max))) = wearer.weapon_of(source) {
            let enhanced = enhanced_damage(tables, totals);
            min += enhance(base_min, enhanced.0);
            max += enhance(base_max, enhanced.1);
        }
        (Source::from(source.source.clone()), min, max)
    });
    std::iter::once(own).chain(of_the_items).collect()
}

/// The flat physical damage that `totals` give to `wearer`, its maximum damage per level resolved.
fn flat_damage(tables: &CodecTables, wearer: &Wearer, totals: &StatTotals) -> (i64, i64) {
    let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
    // `op` 4: the value × the level / 2^`op param`, added to the maximum damage
    let per_level = tables
        .stat(id("item_maxdamage_perlevel"))
        .expect("a stat of the game");
    let of_the_level =
        (totals.get(per_level.id) * i64::from(wearer.level)).div_euclid(1 << per_level.op_param);
    (
        totals.get(id("mindamage")),
        totals.get(id("maxdamage")) + of_the_level,
    )
}

/// The enhanced damage of `totals`, on the minimum and on the maximum.
fn enhanced_damage(tables: &CodecTables, totals: &StatTotals) -> (i64, i64) {
    let percent = |name: &str| totals.get(tables.stat_id(name).expect("a stat of the game"));
    (
        percent("item_mindamage_percent"),
        percent("item_maxdamage_percent"),
    )
}

/// The enhanced damage of the sources of `detailed` other than the weapon of `wearer`, on the
/// minimum and on the maximum.
fn percent_of_the_items(
    tables: &CodecTables,
    wearer: &Wearer,
    detailed: &DetailedTotals,
) -> (i64, i64) {
    let sources = detailed.sources.iter();
    let others = sources.filter(|source| wearer.weapon_of(source).is_none());
    others.fold((0, 0), |(min, max), source| {
        let flat = flat_damage(tables, wearer, &source.totals);
        let enhanced = enhanced_damage(tables, &source.totals);
        (
            min + enhanced_of_the_wearer(enhanced.0, flat.0),
            max + enhanced_of_the_wearer(enhanced.1, flat.1),
        )
    })
}

/// What the enhanced damage `percent` of a source other than the weapon gives to the wearer
/// on a bound of its damage, the source adding `flat` damage to this bound: nothing when it
/// adds some. The percent is lost: the flat damage of the source is not raised either.
///
/// Deduced from one capture of the game, on Valhara: the 49 % of the jewel of her helm, which
/// also adds 10-30 damage, are not in her 919-6302, the 300 % of her armour are. A possible
/// reason is the `op` 13 of the two stats (`itemstatcost.txt`): a percent of the `mindamage`
/// or of the `maxdamage` of the item that carries it. That each bound is apart comes from
/// there, and is to check.
fn enhanced_of_the_wearer(percent: i64, flat: i64) -> i64 {
    if flat == 0 { percent } else { 0 }
}

/// `value` raised by `percent` %, rounded down.
fn enhance(value: i64, percent: i64) -> i64 {
    (value * (100 + percent)).div_euclid(100)
}

/// The sums of the minimum and of the maximum parts of `lines`.
pub(super) fn sums(lines: &[(Source, i64, i64)]) -> (i64, i64) {
    lines
        .iter()
        .fold((0, 0), |(min, max), (_, part_min, part_max)| {
            (min + part_min, max + part_max)
        })
}

/// The parts `lines`, each bound multiplied by `factor`.
pub(super) fn times(lines: Vec<(Source, i64, i64)>, factor: i64) -> Vec<(Source, i64, i64)> {
    let lines = lines.into_iter();
    lines
        .map(|(source, min, max)| (source, min * factor, max * factor))
        .collect()
}

/// The poison damage the sources of `detailed` give to `wearer`, read in `tables`: their damages per frame
/// (in 256ths) added up, over the average of their lengths in whole frames, rounded down once. An
/// item with several poisons, its own and those of its sockets, has the length of each one in this
/// average. The part of a source is its own damage per frame over this average. The sum of the
/// percents of the sources of a character ("+N% to Poison Skill Damage") raises the damage before
/// the rounding.
///
/// Verified in the game on a character with two weapons: two charms of Picsou, 21 over 75
/// frames and 86 over 150, give 46 to each weapon. Their cards, 6 and 50, would give 56. Verified
/// with one weapon too: a charm of 52 over 125 frames gives 25. Verified with bare hands and for
/// a mercenary: 39 over 100 frames, 102 over 200 and 86 over 150 give 133, 24 over 75 and 102 over
/// 200 give 67. Verified with two poisons in the sockets of one weapon: 154 over 125 frames and 143
/// over 179 give 176. Verified with a percent, with bare hands: 175 over 6 seconds and 25 % give
/// 218.
///
/// A skill (Venom) adds its own damage per frame to that of the items: the percents raise the sum,
/// although they already count in it. This is the rule of the other elements, to check in the game
/// for the poison. The skill gives its length to every poison in the place of the average: this
/// rule comes from the name of its statistic, to check in the game.
fn poison(tables: &CodecTables, wearer: &Wearer, detailed: &DetailedTotals) -> DamageSteps {
    let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
    let (min_id, max_id) = (id("poisonmindam"), id("poisonmaxdam"));
    let sources = || detailed.sources.iter();
    let lengths: Vec<i64> = sources()
        .flat_map(|source| source.poison_lengths.iter().copied())
        .collect();
    let override_id = id("skill_poison_override_length");
    let mut of_the_skills = wearer.skills.iter();
    let of_a_skill = of_the_skills
        .find_map(|(_, totals)| Some(totals.get(override_id)).filter(|&frames| frames != 0));
    let average = of_a_skill.or_else(|| mean_length(&lengths));
    let frames = average.unwrap_or(0);
    let items: Vec<(Source, i64, i64)> = sources()
        .map(|source| {
            (
                Source::from(source.source.clone()),
                source.totals.get(min_id) * frames,
                source.totals.get(max_id) * frames,
            )
        })
        .collect();
    let of_the_skills = wearer.skills.iter().map(|(source, totals)| {
        let bound = |id| totals.get(id) * frames;
        (source.clone(), bound(min_id), bound(max_id))
    });
    let of_the_skills: Vec<(Source, i64, i64)> = of_the_skills.collect();
    let raised: Vec<(Source, i64, i64)> = items.iter().chain(&of_the_skills).cloned().collect();
    let (min, max) = sums(&raised);
    let percent = wearer.percent_of_items(detailed, id("passive_pois_mastery"));
    // the lines in hundredths of a 256th of a point
    let mut lines = times(items, 100);
    lines.push((Source::Percent, min * percent, max * percent));
    lines.extend(times(of_the_skills, 100));
    DamageSteps {
        frames: average,
        ..DamageSteps::of(DamageKind::Poison, lines, 256 * 100)
    }
}

/// Frames of the game in a second.
const FRAMES_PER_SECOND: i64 = 25;

/// The slots of the hands of the weapon set `weapon_set`; a mercenary only has the set I.
pub(super) fn hands(weapon_set: WeaponSet) -> [u8; 2] {
    match weapon_set {
        WeaponSet::First => [4, 5],
        WeaponSet::Second => [11, 12],
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::codec_tables::CodecTables;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_save::character::Character;
    use d2r_save::item::{FLAG_ETHEREAL, Item, ItemFlags, Mode, QualityData};
    use d2r_test_tag::tag;

    use super::{BARBARIAN, Damage, DamageKind, DamagePart, character_damage, mercenary_damage};
    use crate::placement::attributes::WeaponSet;
    use crate::statistics::Source;
    use crate::statistics::attack::character_attack_rating;

    /// A desert mercenary of act 2 in Hell (type 34) of level 94, strength 206 and dexterity
    /// 167, damage 67–74 (`hireling.txt`: 48–55 + 8 × 19 / 8 from level 75), wearing `items`.
    fn hiring(items: Vec<Item>) -> Character {
        Character {
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            merc_items: items,
            ..Character::default()
        }
    }

    /// The damages of the mercenary of `character`.
    fn damages(character: &Character) -> Vec<Damage> {
        mercenary_damage(GameKind::Warlock, character).expect("a known mercenary")
    }

    /// `itemstatcost.txt`
    const STRENGTH: i32 = 0;
    const LEVEL_REQUIREMENT: i32 = 92;
    const ENHANCED_MAX_DAMAGE: i32 = 17;
    const ENHANCED_MIN_DAMAGE: i32 = 18;
    const ATTACK_RATING: i32 = 19;
    const MAX_DAMAGE: i32 = 22;
    const SECONDARY_MAX_DAMAGE: i32 = 24;
    const NORMAL_DAMAGE: i32 = 111;
    const THROW_MAX_DAMAGE: i32 = 160;
    const MAX_DAMAGE_PER_LEVEL: i32 = 218;
    const FIRE_MIN: i32 = 48;
    const FIRE_MAX: i32 = 49;
    const LIGHTNING_MIN: i32 = 50;
    const LIGHTNING_MAX: i32 = 51;
    const MAGIC_MIN: i32 = 52;
    const MAGIC_MAX: i32 = 53;
    const COLD_MIN: i32 = 54;
    const COLD_MAX: i32 = 55;
    const POISON_MIN: i32 = 57;
    const POISON_MAX: i32 = 58;
    const POISON_LENGTH: i32 = 59;
    const FIRE_SKILL_DAMAGE: i32 = 329;
    const LIGHTNING_SKILL_DAMAGE: i32 = 330;
    const COLD_SKILL_DAMAGE: i32 = 331;
    const POISON_SKILL_DAMAGE: i32 = 332;

    /// Identifiers of the stats of the tests, checked by their name.
    #[tag(unit)]
    #[test]
    fn the_stats_of_the_tests_are_those_of_the_game() {
        let tables = CodecTables::game(GameKind::Warlock);
        for (id, name) in [
            (STRENGTH, "strength"),
            (LEVEL_REQUIREMENT, "item_levelreq"),
            (ENHANCED_MAX_DAMAGE, "item_maxdamage_percent"),
            (ENHANCED_MIN_DAMAGE, "item_mindamage_percent"),
            (ATTACK_RATING, "tohit"),
            (MAX_DAMAGE, "maxdamage"),
            (SECONDARY_MAX_DAMAGE, "secondary_maxdamage"),
            (NORMAL_DAMAGE, "item_normaldamage"),
            (THROW_MAX_DAMAGE, "item_throw_maxdamage"),
            (MAX_DAMAGE_PER_LEVEL, "item_maxdamage_perlevel"),
            (FIRE_MIN, "firemindam"),
            (FIRE_MAX, "firemaxdam"),
            (LIGHTNING_MIN, "lightmindam"),
            (LIGHTNING_MAX, "lightmaxdam"),
            (MAGIC_MIN, "magicmindam"),
            (MAGIC_MAX, "magicmaxdam"),
            (COLD_MIN, "coldmindam"),
            (COLD_MAX, "coldmaxdam"),
            (POISON_MIN, "poisonmindam"),
            (POISON_MAX, "poisonmaxdam"),
            (POISON_LENGTH, "poisonlength"),
            (FIRE_SKILL_DAMAGE, "passive_fire_mastery"),
            (LIGHTNING_SKILL_DAMAGE, "passive_ltng_mastery"),
            (COLD_SKILL_DAMAGE, "passive_cold_mastery"),
            (POISON_SKILL_DAMAGE, "passive_pois_mastery"),
        ] {
            assert_eq!(tables.stat_id(name), Some(id), "{name}");
        }
    }

    /// Item of base `code` with `stats`, worn on the slot `slot`.
    fn worn(code: &str, slot: u8, stats: &[(i32, i32)]) -> Item {
        Item {
            code: code.to_owned(),
            stats: stats
                .iter()
                .map(|&(id, value)| ItemStat {
                    id,
                    layer: 0,
                    value,
                })
                .collect(),
            mode: Mode::Equipped,
            body_location: slot,
            ..Item::new(0)
        }
    }

    /// The stats of "+`percent`% Enhanced Damage" and "+`max` to Maximum Damage", as the game
    /// saves them in a weapon.
    fn enhanced(percent: i32, max: i32) -> [(i32, i32); 5] {
        [
            (ENHANCED_MAX_DAMAGE, percent),
            (ENHANCED_MIN_DAMAGE, percent),
            (MAX_DAMAGE, max),
            (SECONDARY_MAX_DAMAGE, max),
            (THROW_MAX_DAMAGE, max),
        ]
    }

    /// The physical damage of `character`, its minimum, its maximum and its parts.
    fn physical(character: &Character) -> (i64, i64, Vec<DamagePart>) {
        let damage = damages(character).swap_remove(0);
        assert_eq!(damage.kind, DamageKind::Physical);
        (damage.min, damage.max, damage.detail)
    }

    /// A part of `source`.
    fn part(source: Source, min: i64, max: i64) -> DamagePart {
        DamagePart { source, min, max }
    }

    /// Checked in the game: this mercenary, naked, has 208–232.
    #[tag(unit)]
    #[test]
    fn a_mercenary_without_a_weapon_adds_its_type_to_the_bare_hands_raised_by_its_strength() {
        // (67 + 1) × 306 % = 208.08, (74 + 2) × 306 % = 232.56
        assert_eq!(
            damages(&hiring(Vec::new())),
            [Damage {
                kind: DamageKind::Physical,
                min: 208,
                max: 232,
                frames: None,
                detail: vec![part(Source::Base, 68, 76), part(Source::Strength, 140, 156),],
            }]
        );
    }

    /// Checked in the game: a naked desert mercenary of level 86, with 192 strength, has 175–198.
    #[tag(unit)]
    #[test]
    fn a_mercenary_without_a_weapon_follows_its_level() {
        let naked = Character {
            mercenary_experience: Some(83_669_480),
            ..hiring(Vec::new())
        };
        // (59 + 1) × 292 % = 175.2, (66 + 2) × 292 % = 198.56
        assert_eq!(
            physical(&naked),
            (
                175,
                198,
                vec![part(Source::Base, 60, 68), part(Source::Strength, 115, 130)]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_weapon_the_mercenary_cannot_use_gives_no_damage() {
        // a spear that requires the level 95, beyond the mercenary of level 94
        let spear = worn("spr", 4, &[(LEVEL_REQUIREMENT, 95)]);
        assert_eq!(damages(&hiring(vec![spear])), damages(&hiring(Vec::new())));
    }

    #[tag(unit)]
    #[test]
    fn a_weapon_adds_its_enhanced_damage_and_the_strength_bonus_of_its_type() {
        // Thresher: 12–141 in both hands, 1 % per point of strength; +200 % and +10 maximum
        let thresher = worn("7s8", 4, &enhanced(200, 10));
        // 12 × 300 % = 36, 141 × 300 % + 10 = 433; (67 + 36) × 206 % = 212.18, (74 + 433) ×
        // 206 % = 1044.42; (67 + 36) × 306 % = 315.18, (74 + 433) × 306 % = 1551.42
        assert_eq!(
            physical(&hiring(vec![thresher])),
            (
                315,
                1551,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 0 }, 36, 433),
                    part(Source::Strength, 212, 1044),
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_one_handed_weapon_and_a_sword_of_both_hands_give_their_damage_in_one_hand() {
        let physical_with = |code: &str| physical(&hiring(vec![worn(code, 4, &[])]));
        // Berserker Axe: 24–71; (67 + 24) × 306 % = 278.46, (74 + 71) × 306 % = 443.7
        assert_eq!(
            physical_with("7wa"),
            (
                278,
                443,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 0 }, 24, 71),
                    part(Source::Strength, 187, 298),
                ]
            )
        );
        // Colossal Sword: 26–70 in one hand (61–121 in both): (67 + 26) × 306 % = 284.58,
        // (74 + 70) × 306 % = 440.64
        assert_eq!(
            physical_with("7fb"),
            (
                284,
                440,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 0 }, 26, 70),
                    part(Source::Strength, 191, 296),
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_ethereal_weapon_has_half_more_base_damage_before_its_enhanced_damage() {
        let thresher = Item {
            flags: ItemFlags::new(FLAG_ETHEREAL),
            ..worn("7s8", 4, &enhanced(100, 0))
        };
        // 12 × 3 / 2 = 18 and 141 × 3 / 2 = 211.5, rounded down, then raised by 100 %: 36–422;
        // (67 + 36) × 306 % = 315.18, (74 + 422) × 306 % = 1517.76
        assert_eq!(
            physical(&hiring(vec![thresher])),
            (
                315,
                1517,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 0 }, 36, 422),
                    part(Source::Strength, 212, 1021),
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn the_other_items_add_their_damage_and_their_enhanced_damage_to_the_attribute_bonuses() {
        // Dagger: 1–4, 0.75 % per point of strength and of dexterity
        let dagger = worn("dgr", 4, &[]);
        // a cap of +49 % enhanced damage and +10 strength, a ring of +3 maximum damage
        let mut stats = enhanced(49, 0).to_vec();
        stats.push((STRENGTH, 10));
        let cap = worn("cap", 1, &stats);
        let ring = worn("rin", 6, &enhanced(0, 3));
        // (67 + 0 + 1, 74 + 3 + 4) = (68, 81); strength 216: 162 %; dexterity 167: 125.25 %,
        // rounded down; 68 × 162 % = 110.16, 81 × 162 % = 131.22; 68 × 125 % = 85,
        // 81 × 125 % = 101.25; 68 × 49 % = 33.32, 81 × 49 % = 39.69; in total
        // 68 × 436 % = 296.48 and 81 × 436 % = 353.16: the point that the maximums miss goes to
        // the 0.69 of the enhanced damage
        assert_eq!(
            physical(&hiring(vec![dagger, cap, ring])),
            (
                296,
                353,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 0 }, 1, 4),
                    part(Source::Item { index: 2 }, 0, 3),
                    part(Source::Strength, 110, 131),
                    part(Source::Dexterity, 85, 101),
                    part(Source::Percent, 33, 40),
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn the_enhanced_damage_of_an_item_that_adds_damage_gives_nothing_on_the_same_bound() {
        // the dagger and the strength of the test above, and a cap of +49 % enhanced damage:
        // it counts on the minimum, not on the maximum that the cap raises itself
        let of_the_cap = |stats: &[(i32, i32)]| {
            let stats = [&enhanced(49, 0)[..2], stats].concat();
            let items = vec![worn("dgr", 4, &[]), worn("cap", 1, &stats)];
            let (_, _, detail) = physical(&hiring(items));
            let is_percent = |part: &&DamagePart| part.source == Source::Percent;
            detail.iter().find(is_percent).cloned()
        };
        // 68 × 49 % = 33.32
        let expected = Some(part(Source::Percent, 33, 0));
        assert_eq!(of_the_cap(&[(MAX_DAMAGE, 3)]), expected);
        // its maximum damage per level counts too: 8 eighths
        assert_eq!(of_the_cap(&[(MAX_DAMAGE_PER_LEVEL, 8)]), expected);
    }

    /// The barbarian of act 5 that holds two swords (type 38, `1hs-Hell` of `hireling.txt`),
    /// wearing `items`.
    fn hiring_a_barbarian(items: Vec<Item>) -> Character {
        Character {
            mercenary_type: Some(38),
            ..hiring(items)
        }
    }

    /// The damages of each sword are in `two_weapons`.
    #[tag(unit)]
    #[test]
    fn a_mercenary_with_two_weapons_has_no_single_damage() {
        let swords = |left| hiring_a_barbarian(vec![left, worn("ssd", 4, &[])]);
        assert_eq!(
            mercenary_damage(GameKind::Warlock, &swords(worn("ssd", 5, &[]))),
            None
        );
        // a sword that requires the level 95, beyond the mercenary of level 92, is not held
        let beyond = worn("ssd", 5, &[(LEVEL_REQUIREMENT, 95)]);
        assert_eq!(
            damages(&swords(beyond)),
            damages(&swords(worn("rin", 6, &[])))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_shield_is_not_a_weapon() {
        // Buckler on the left hand, Berserker Axe on the right one: as in the test above
        let items = vec![worn("buc", 5, &[]), worn("7wa", 4, &[])];
        assert_eq!(
            physical(&hiring(items)),
            (
                278,
                443,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 1 }, 24, 71),
                    part(Source::Strength, 187, 298),
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_maximum_damage_per_level_follows_the_level_of_the_mercenary() {
        // +4/8 maximum damage per level, at level 94: 47; 68 × 306 % and (76 + 47) × 306 %
        let cap = worn("cap", 1, &[(MAX_DAMAGE_PER_LEVEL, 4)]);
        assert_eq!(
            physical(&hiring(vec![cap])),
            (
                208,
                376,
                vec![
                    part(Source::Base, 68, 76),
                    part(Source::Item { index: 0 }, 0, 47),
                    part(Source::Strength, 140, 253),
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn the_normal_damage_of_every_item_is_added_after_the_percents_of_the_mercenary() {
        // Berserker Axe: (67 + 24) × 306 % = 278.46, (74 + 71) × 306 % = 443.7, then 400 and 7
        let axe = worn("7wa", 4, &[(NORMAL_DAMAGE, 400)]);
        let cap = worn("cap", 1, &[(NORMAL_DAMAGE, 7)]);
        assert_eq!(
            physical(&hiring(vec![axe, cap])),
            (
                278 + 407,
                443 + 407,
                vec![
                    part(Source::Base, 67, 74),
                    part(Source::Item { index: 1 }, 7, 7),
                    part(Source::Item { index: 0 }, 424, 471),
                    part(Source::Strength, 187, 298),
                ]
            )
        );
    }

    /// A damage of `kind` without length, from `detail`.
    fn elemental(kind: DamageKind, min: i64, max: i64, detail: Vec<DamagePart>) -> Damage {
        Damage {
            kind,
            min,
            max,
            frames: None,
            detail,
        }
    }

    /// The magic damage of the items is left out: it does not count for a normal attack.
    #[tag(unit)]
    #[test]
    fn the_elemental_damages_of_every_item_add_up_by_element_in_the_order_of_the_game() {
        let axe = worn(
            "7wa",
            4,
            &[
                (FIRE_MIN, 2),
                (FIRE_MAX, 3),
                (LIGHTNING_MIN, 1),
                (LIGHTNING_MAX, 40),
                (COLD_MIN, 5),
                (COLD_MAX, 9),
            ],
        );
        // a jewel of fire and magic damage in the sockets of a cap
        let jewel = Item {
            mode: Mode::Other(6),
            ..worn(
                "jew",
                0,
                &[
                    (FIRE_MIN, 10),
                    (FIRE_MAX, 20),
                    (MAGIC_MIN, 3),
                    (MAGIC_MAX, 5),
                ],
            )
        };
        let cap = Item {
            socketed: vec![jewel],
            ..worn("cap", 1, &[])
        };
        // the sources by slot: the cap (index 1), then the axe (index 0)
        let (axe_source, cap_source) = (Source::Item { index: 0 }, Source::Item { index: 1 });
        let damages = damages(&hiring(vec![axe, cap]));
        assert_eq!(damages[0].kind, DamageKind::Physical);
        assert_eq!(
            damages[1..],
            [
                elemental(
                    DamageKind::Fire,
                    12,
                    23,
                    vec![
                        part(cap_source.clone(), 10, 20),
                        part(axe_source.clone(), 2, 3)
                    ]
                ),
                elemental(DamageKind::Cold, 5, 9, vec![part(axe_source.clone(), 5, 9)]),
                elemental(DamageKind::Lightning, 1, 40, vec![part(axe_source, 1, 40)]),
            ]
        );
    }

    /// The numbers of Anjali, checked in the game with two weapons (`two_weapons`): a ring gives
    /// 15–45 cold damage and two small charms give 1–6 and 1–12 lightning damage.
    #[tag(unit)]
    #[test]
    fn the_skill_damage_of_an_element_raises_the_damage_of_this_element_once() {
        let axe = worn(
            "hax",
            4,
            &[
                (FIRE_MIN, 10),
                (FIRE_MAX, 20),
                (COLD_SKILL_DAMAGE, 12),
                (LIGHTNING_SKILL_DAMAGE, 15),
            ],
        );
        let cap = worn(
            "cap",
            1,
            &[
                (COLD_MIN, 15),
                (COLD_MAX, 45),
                (COLD_SKILL_DAMAGE, 8),
                (LIGHTNING_MIN, 1),
                (LIGHTNING_MAX, 6),
                (LIGHTNING_SKILL_DAMAGE, 14),
            ],
        );
        let belt = worn("lbl", 8, &[(LIGHTNING_MIN, 1), (LIGHTNING_MAX, 12)]);
        // it gives nothing with the weapon set I
        let other_set = worn("hax", 11, &[(COLD_SKILL_DAMAGE, 50)]);
        let character = barbarian(vec![axe, cap, belt, other_set]);
        let damages = character_damage(GameKind::Warlock, &character, WeaponSet::First)
            .expect("a single weapon");
        let item = |index, min, max| part(Source::Item { index }, min, max);
        assert_eq!(
            damages[1..],
            [
                elemental(DamageKind::Fire, 10, 20, vec![item(0, 10, 20)]),
                // 15–45 × 120 %
                elemental(
                    DamageKind::Cold,
                    18,
                    54,
                    vec![item(1, 15, 45), part(Source::Percent, 3, 9)]
                ),
                // 2–18 × 129 % = 2.58–23.22
                elemental(
                    DamageKind::Lightning,
                    2,
                    23,
                    vec![item(1, 1, 6), item(2, 1, 12), part(Source::Percent, 0, 5)]
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_damage_of_a_maximum_alone_is_kept() {
        // +7 maximum fire damage, as a fire damage per level gives
        let cap = worn("cap", 1, &[(FIRE_MAX, 7)]);
        assert_eq!(
            damages(&hiring(vec![cap]))[1..],
            [elemental(
                DamageKind::Fire,
                0,
                7,
                vec![part(Source::Item { index: 0 }, 0, 7)]
            )]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_poison_damages_per_frame_add_up_over_the_average_of_their_lengths() {
        // 256–512 per frame in 256ths over 75 frames
        let axe = worn(
            "7wa",
            4,
            &[(POISON_MIN, 256), (POISON_MAX, 512), (POISON_LENGTH, 75)],
        );
        // 100 per frame over 125 frames
        let cap = worn(
            "cap",
            1,
            &[
                (POISON_MIN, 100),
                (POISON_MAX, 100),
                (POISON_LENGTH, 125),
                (MAGIC_MIN, 1),
                (MAGIC_MAX, 2),
            ],
        );
        // a belt whose length is 0: no length to average
        let belt = worn("lbl", 8, &[(POISON_LENGTH, 0)]);
        let damages = damages(&hiring(vec![axe, cap, belt]));
        assert_eq!(
            damages[1..],
            [Damage {
                kind: DamageKind::Poison,
                // over (75 + 125) / 2 = 100 frames, 25 per second: 356 × 100 / 256 =
                // 139.1, 612 × 100 / 256 = 239.1
                min: 139,
                max: 239,
                frames: Some(100),
                detail: vec![
                    part(Source::Item { index: 1 }, 39, 39),
                    part(Source::Item { index: 0 }, 100, 200),
                ],
            },]
        );
    }

    /// Checked in the game on Durga, the desert mercenary of Urdyl: 232–323 of fire and 23–333 of
    /// lightning from his weapon, with 10 % and 15 % on his armour, count without the percents.
    /// For the cold and the poison, deduced from them.
    #[tag(unit)]
    #[test]
    fn the_skill_damage_of_an_element_does_not_raise_the_damage_of_a_mercenary() {
        let weapon = worn(
            "7wa",
            4,
            &[
                (FIRE_MIN, 232),
                (FIRE_MAX, 323),
                (LIGHTNING_MIN, 23),
                (LIGHTNING_MAX, 333),
                (COLD_MIN, 100),
                (COLD_MAX, 200),
                (POISON_MIN, 256),
                (POISON_MAX, 512),
                (POISON_LENGTH, 100),
            ],
        );
        let armour = worn(
            "qui",
            3,
            &[
                (FIRE_SKILL_DAMAGE, 10),
                (LIGHTNING_SKILL_DAMAGE, 15),
                (COLD_SKILL_DAMAGE, 11),
                (POISON_SKILL_DAMAGE, 25),
            ],
        );
        let of_the_weapon = |kind, min, max| {
            elemental(
                kind,
                min,
                max,
                vec![part(Source::Item { index: 0 }, min, max)],
            )
        };
        assert_eq!(
            damages(&hiring(vec![weapon, armour]))[1..],
            [
                of_the_weapon(DamageKind::Fire, 232, 323),
                of_the_weapon(DamageKind::Cold, 100, 200),
                of_the_weapon(DamageKind::Lightning, 23, 333),
                Damage {
                    frames: Some(100),
                    ..of_the_weapon(DamageKind::Poison, 100, 200)
                },
            ]
        );
    }

    /// 25 frames in a second. The tenths are only there under a second.
    #[tag(unit)]
    #[test]
    fn a_length_is_in_whole_seconds_then_in_tenths_under_a_second() {
        let lengths = |frames| {
            let poison = Damage {
                frames,
                ..elemental(DamageKind::Poison, 1, 2, Vec::new())
            };
            (poison.seconds(), poison.tenths())
        };
        assert_eq!(lengths(None), (None, None));
        assert_eq!(lengths(Some(10)), (Some(0), Some(4)));
        assert_eq!(lengths(Some(24)), (Some(0), Some(9)));
        assert_eq!(lengths(Some(25)), (Some(1), None));
        assert_eq!(lengths(Some(90)), (Some(3), None));
    }

    /// Checked in the game on Urdyl with bare hands: a charm of 175 poison damage over 6 seconds
    /// and the 25 % of Trang-Oul's Claws give 218.
    #[tag(unit)]
    #[test]
    fn the_poison_skill_damage_raises_the_poison_damage_as_the_game_shows_it() {
        let charm = [(POISON_MIN, 299), (POISON_MAX, 299), (POISON_LENGTH, 150)];
        let gloves = worn("lgl", 10, &[(POISON_SKILL_DAMAGE, 25)]);
        let character = barbarian(vec![worn("rin", 6, &charm), gloves]);
        let damages =
            character_damage(GameKind::Warlock, &character, WeaponSet::First).expect("bare hands");
        assert_eq!(
            damages[1..],
            [Damage {
                kind: DamageKind::Poison,
                min: 218,
                max: 218,
                frames: Some(150),
                detail: vec![
                    part(Source::Item { index: 0 }, 175, 175),
                    part(Source::Percent, 43, 43),
                ],
            }]
        );
    }

    /// Checked in the game on Eikrud: 22–68 of fire count for 23–73. The application lists +8 % to
    /// Fire Skill Damage on his helm, what is socketed in it included.
    #[tag(unit)]
    #[test]
    fn the_fire_skill_damage_of_an_item_raises_the_fire_damage_as_the_game_shows_it() {
        let ring = worn("rin", 6, &[(FIRE_MIN, 22), (FIRE_MAX, 68)]);
        let helm = worn("cap", 1, &[(FIRE_SKILL_DAMAGE, 8)]);
        let damages = character_damage(
            GameKind::Warlock,
            &barbarian(vec![ring, helm]),
            WeaponSet::First,
        )
        .expect("bare hands");
        // 23.76–73.44
        assert_eq!(
            damages[1..],
            [elemental(
                DamageKind::Fire,
                23,
                73,
                vec![
                    part(Source::Item { index: 0 }, 22, 68),
                    part(Source::Percent, 1, 5)
                ]
            )]
        );
    }

    /// The damage of several poisons is raised before the rounding.
    #[tag(unit)]
    #[test]
    fn the_poison_skill_damage_raises_the_poison_damage() {
        let ring = |slot, length| {
            let stats = [
                (POISON_MIN, 100),
                (POISON_MAX, 200),
                (POISON_LENGTH, length),
                (POISON_SKILL_DAMAGE, 5),
            ];
            worn("rin", slot, &stats)
        };
        let character = barbarian(vec![ring(6, 50), ring(7, 101)]);
        let damages =
            character_damage(GameKind::Warlock, &character, WeaponSet::First).expect("bare hands");
        assert_eq!(
            damages[1..],
            [Damage {
                kind: DamageKind::Poison,
                // over 75 frames: 200 and 400 × 75 / 256 × 110 % = 64.45 and 128.9
                min: 64,
                max: 128,
                frames: Some(75),
                detail: vec![
                    part(Source::Item { index: 0 }, 29, 58),
                    part(Source::Item { index: 1 }, 29, 58),
                    // 5.9 and 11.7
                    part(Source::Percent, 6, 12),
                ],
            }]
        );
    }

    /// Set item of row `row` of `setitems.txt` and of base `code`, worn on `slot`, with
    /// `stats` in its own set bonus list 1.
    fn set_piece(code: &str, row: u16, slot: u8, stats: &[(i32, i32)]) -> Item {
        let own = worn(code, slot, stats).stats;
        Item {
            quality: QualityData::Set { row },
            set_bonus_mask: u8::from(!own.is_empty()),
            set_bonus_stats: vec![own],
            ..worn(code, slot, &[])
        }
    }

    #[tag(unit)]
    #[test]
    fn the_set_bonuses_add_their_damage() {
        // Hsarus' Defense, whole: +5 maximum damage (`dmg-max`); the own bonus list 1 of the
        // boots, active with 2 pieces worn: +4 maximum damage; bare hands: 68 × 306 % and
        // (76 + 9) × 306 %
        let items = vec![
            set_piece("mbt", 3, 9, &[(MAX_DAMAGE, 4)]),
            set_piece("buc", 4, 5, &[]),
            set_piece("mbl", 5, 8, &[]),
        ];
        assert_eq!(
            physical(&hiring(items)),
            (
                208,
                260,
                vec![
                    part(Source::Base, 68, 76),
                    part(Source::OwnSetBonus { index: 0 }, 0, 4),
                    part(
                        Source::SetBonus {
                            set_key: "Hsarus' Defense".to_owned(),
                            pieces: 3
                        },
                        0,
                        5
                    ),
                    part(Source::Strength, 140, 175),
                ]
            )
        );
    }

    /// The reference character `bytes` (`backend/testdata/saves/`).
    fn reference(bytes: &[u8]) -> Character {
        d2r_save::character::read_d2s(bytes).expect("a reference save")
    }

    /// Ilda's mercenary, a desert mercenary of act 2 in Hell (type 12) of level 90: damage
    /// 63–70 (48–55 + 8 × 15 / 8), strength 199 + 26 (Andariel's Visage) + 5 (Insight);
    /// its weapon, an ethereal Colossus Voulge (17–165 in both hands, 1 % per point of
    /// strength) of Insight (+233 % enhanced damage; Ral: 5–30 fire damage; Tal: 75 poison
    /// damage in 5 seconds; Sol: +9 minimum damage): 25 × 333 % + 9 = 92, 247 × 333 % = 822.
    /// Eikar's mercenary wears nothing.
    #[tag(integration)]
    #[test]
    fn damages_of_the_reference_mercenaries() {
        let ilda = reference(include_bytes!("../../../../testdata/saves/Ilda.d2s"));
        let insight = Source::Item { index: 2 };
        assert_eq!(
            damages(&ilda),
            [
                Damage {
                    kind: DamageKind::Physical,
                    // (63 + 92) × 330 % = 511.5, (70 + 822) × 330 % = 2943.6
                    min: 511,
                    max: 2943,
                    frames: None,
                    detail: vec![
                        part(Source::Base, 63, 70),
                        part(insight.clone(), 92, 822),
                        part(Source::Strength, 356, 2051),
                    ],
                },
                elemental(DamageKind::Fire, 5, 30, vec![part(insight.clone(), 5, 30)]),
                Damage {
                    kind: DamageKind::Poison,
                    min: 75,
                    max: 75,
                    frames: Some(125),
                    detail: vec![part(insight, 75, 75)],
                },
            ]
        );
        let eikar = reference(include_bytes!("../../../../testdata/saves/Eikar.d2s"));
        assert_eq!(
            damages(&eikar),
            damages(&hiring(Vec::new())),
            "a naked mercenary of type 34 and level 94"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_character_without_a_known_mercenary_has_no_mercenary_damage() {
        assert_eq!(
            mercenary_damage(GameKind::Warlock, &Character::default()),
            None
        );
    }

    /// The class of the paladin (`Character.class_id`).
    const PALADIN: u8 = 3;
    /// The class of the warlock (`Character.class_id`).
    const WARLOCK: u8 = 7;

    /// A barbarian of level 90, strength 200 and dexterity 60, wearing `items`.
    fn barbarian(items: Vec<Item>) -> Character {
        Character {
            class_id: BARBARIAN,
            level: 90,
            strength: 200,
            dexterity: 60,
            items,
            ..Character::default()
        }
    }

    /// The physical damage of `character` with the weapon set I, its minimum, its maximum and
    /// its parts, its only damage.
    fn physical_of(character: &Character) -> (i64, i64, Vec<DamagePart>) {
        let mut damages = character_damage(GameKind::Warlock, character, WeaponSet::First)
            .expect("no weapon in each hand");
        assert_eq!(damages.len(), 1, "a physical damage alone");
        let damage = damages.remove(0);
        assert_eq!(
            (damage.kind, damage.seconds()),
            (DamageKind::Physical, None)
        );
        (damage.min, damage.max, damage.detail)
    }

    #[tag(unit)]
    #[test]
    fn a_character_with_bare_hands_hits_for_1_to_2_raised_by_its_strength() {
        // 1 × 300 % = 3, 2 × 300 % = 6
        assert_eq!(
            physical_of(&barbarian(Vec::new())),
            (
                3,
                6,
                vec![part(Source::Base, 1, 2), part(Source::Strength, 2, 4)]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_weapon_replaces_the_damage_of_the_bare_hands() {
        // Hand Axe: 3–6, 1 % per point of strength; +100 % and +5 maximum: 6–17; × 300 %
        let axe = worn("hax", 4, &enhanced(100, 5));
        assert_eq!(
            physical_of(&barbarian(vec![axe])),
            (
                18,
                51,
                vec![
                    part(Source::Item { index: 0 }, 6, 17),
                    part(Source::Strength, 12, 34),
                ]
            )
        );
    }

    /// `character` with the class `class_id`.
    fn of_class(class_id: u8, character: Character) -> Character {
        Character {
            class_id,
            ..character
        }
    }

    #[tag(unit)]
    #[test]
    fn a_two_handed_sword_has_its_damage_in_both_hands_unless_a_barbarian_holds_an_item_in_the_other()
     {
        let classes = SkillsAndClasses::game(GameKind::Warlock);
        let only = |class_id: u8| {
            classes
                .class_def(i32::from(class_id))
                .map(|class| &class.class_only[..])
        };
        assert_eq!(
            (only(BARBARIAN), only(PALADIN)),
            (Some("BarOnly"), Some("PalOnly"))
        );
        // Two-Handed Sword: 2–9 in one hand, 8–17 in both, 1 % per point of strength
        let in_one_hand = (
            6,
            27,
            vec![
                part(Source::Item { index: 0 }, 2, 9),
                part(Source::Strength, 4, 18),
            ],
        );
        let in_both_hands = (
            24,
            51,
            vec![
                part(Source::Item { index: 0 }, 8, 17),
                part(Source::Strength, 16, 34),
            ],
        );
        for (class_id, slot, other, expected) in [
            (BARBARIAN, 4, None, &in_both_hands),
            (BARBARIAN, 5, None, &in_both_hands),
            (BARBARIAN, 4, Some(worn("buc", 5, &[])), &in_one_hand),
            (BARBARIAN, 5, Some(worn("buc", 4, &[])), &in_one_hand),
            // a shield of the other weapon set, a cap
            (BARBARIAN, 4, Some(worn("buc", 12, &[])), &in_both_hands),
            (BARBARIAN, 4, Some(worn("cap", 1, &[])), &in_both_hands),
            (PALADIN, 4, None, &in_both_hands),
            (WARLOCK, 4, Some(worn("wa1", 5, &[])), &in_both_hands),
        ] {
            let mut items = vec![worn("2hs", slot, &[])];
            items.extend(other);
            let wearer = of_class(class_id, barbarian(items));
            assert_eq!(
                &physical_of(&wearer),
                expected,
                "{class_id} {:?}",
                wearer.items
            );
        }
    }

    /// The game shows it with a shield (`with_skills`). Deduced from it for a weapon and for a
    /// grimoire.
    #[tag(unit)]
    #[test]
    fn an_item_a_barbarian_cannot_use_keeps_his_two_handed_sword_in_one_hand() {
        // beyond the level 90 of the character; its maximum damage would show if it counted
        let beyond = |code, slot| worn(code, slot, &[(LEVEL_REQUIREMENT, 95), (MAX_DAMAGE, 5)]);
        // a grimoire is for a Warlock
        let grimoire = |slot| worn("wa1", slot, &[(MAX_DAMAGE, 5)]);
        // Two-Handed Sword: 2–9 in one hand, 8–17 in both, × 300 %
        let (in_one_hand, in_both_hands) = ((6, 27), (24, 51));
        let cases = [
            ("shield", BARBARIAN, 4, beyond("buc", 5), in_one_hand),
            ("shield, right", BARBARIAN, 5, beyond("buc", 4), in_one_hand),
            ("weapon", BARBARIAN, 4, beyond("hax", 5), in_one_hand),
            ("weapon, right", BARBARIAN, 5, beyond("hax", 4), in_one_hand),
            ("grimoire", BARBARIAN, 4, grimoire(5), in_one_hand),
            ("other set", BARBARIAN, 4, beyond("buc", 12), in_both_hands),
            ("other class", PALADIN, 4, beyond("buc", 5), in_both_hands),
        ];
        let expected = cases.each_ref().map(|case| (case.0, case.4));
        let bounds = cases.map(|(name, class_id, slot, other, _)| {
            let items = vec![worn("2hs", slot, &[]), other];
            let (min, max, _) = physical_of(&of_class(class_id, barbarian(items)));
            (name, (min, max))
        });
        assert_eq!(bounds, expected);
    }

    /// A choice of the application, that no capture of the game shows: the item can come from a
    /// later version of the game.
    #[tag(unit)]
    #[test]
    fn an_item_of_unknown_base_keeps_the_two_handed_sword_of_a_barbarian_in_one_hand() {
        assert!(CodecTables::game(GameKind::Warlock).item("zzz").is_none());
        // Two-Handed Sword: 2–9 in one hand, × 300 %; the maximum damage of the item does not count
        for (sword, other) in [(4, 5), (5, 4)] {
            let unknown = worn("zzz", other, &[(MAX_DAMAGE, 5)]);
            let (min, max, _) = physical_of(&barbarian(vec![worn("2hs", sword, &[]), unknown]));
            assert_eq!((min, max), (6, 27), "sword in the slot {sword}");
        }
    }

    #[tag(unit)]
    #[test]
    fn an_item_that_is_not_worn_leaves_the_other_hand_of_a_barbarian_empty() {
        // the save can keep the number of a slot on a stored item
        let stored = Item {
            mode: Mode::Stored,
            ..worn("buc", 5, &[])
        };
        let (min, max, _) = physical_of(&barbarian(vec![worn("2hs", 4, &[]), stored]));
        assert_eq!((min, max), (24, 51));
    }

    #[tag(unit)]
    #[test]
    fn a_two_handed_sword_of_a_barbarian_follows_the_other_hand_of_its_weapon_set() {
        // the sword alone in the set II: 8–17 × 300 %; beside a shield in the set I: 2–9 × 300 %
        let swords = barbarian(vec![
            worn("2hs", 4, &[]),
            worn("buc", 5, &[]),
            worn("2hs", 11, &[]),
        ]);
        let bounds = |weapon_set| {
            let damages = character_damage(GameKind::Warlock, &swords, weapon_set);
            damages.map(|damages| (damages[0].min, damages[0].max))
        };
        assert_eq!(bounds(WeaponSet::First), Some((6, 27)));
        assert_eq!(bounds(WeaponSet::Second), Some((24, 51)));
    }

    #[tag(unit)]
    #[test]
    fn a_two_handed_sword_of_a_barbarian_mercenary_keeps_its_damage_in_one_hand() {
        let with = |code| {
            let (min, max, detail) = physical(&hiring_a_barbarian(vec![worn(code, 4, &[])]));
            let sword = detail
                .into_iter()
                .find(|part| part.source == Source::Item { index: 0 });
            (min, max, sword)
        };
        // Colossus Blade: 25–65 in one hand, 58–115 in both; strength 222, damage 73–77:
        // (73 + 25) and (77 + 65) × 322 %
        let sword = part(Source::Item { index: 0 }, 25, 65);
        assert_eq!(with("7gd"), (315, 457, Some(sword)));
    }

    /// The rule comes from the capture of a character with two weapons
    /// ([`two_weapons`](super::super::two_weapons)). To check in the game with one weapon.
    #[tag(unit)]
    #[test]
    fn the_normal_damage_of_a_single_weapon_is_added_after_the_percents() {
        // Hand Axe: 3–6 × 300 %, then 400
        let axe = worn("hax", 4, &[(NORMAL_DAMAGE, 400)]);
        assert_eq!(
            physical_of(&barbarian(vec![axe])),
            (
                409,
                418,
                vec![
                    part(Source::Item { index: 0 }, 403, 406),
                    part(Source::Strength, 6, 12),
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_weapon_in_each_hand_gives_no_damage() {
        let axes = barbarian(vec![worn("hax", 4, &[]), worn("hax", 5, &[])]);
        assert_eq!(
            character_damage(GameKind::Warlock, &axes, WeaponSet::First),
            None
        );
    }

    #[tag(unit)]
    #[test]
    fn each_weapon_set_has_its_own_weapon() {
        // Hand Axe in the set I: 3–6; Short Sword in the set II: 2–7; × 300 %
        let armed = barbarian(vec![worn("hax", 4, &[]), worn("ssd", 11, &[])]);
        let bounds = |weapon_set| {
            let damages = character_damage(GameKind::Warlock, &armed, weapon_set);
            damages.map(|damages| (damages[0].min, damages[0].max))
        };
        assert_eq!(bounds(WeaponSet::First), Some((9, 18)));
        assert_eq!(bounds(WeaponSet::Second), Some((6, 21)));
        // the left hand of the set II counts too
        let twice = barbarian(vec![worn("ssd", 11, &[]), worn("ssd", 12, &[])]);
        assert_eq!(
            character_damage(GameKind::Warlock, &twice, WeaponSet::Second),
            None
        );
    }

    #[tag(unit)]
    #[test]
    fn a_weapon_the_character_cannot_use_leaves_the_other_hand_or_the_bare_hands() {
        let bare_hands = physical_of(&barbarian(Vec::new()));
        // an axe that requires the level 95, beyond the character of level 90
        let beyond = |slot| worn("hax", slot, &[(LEVEL_REQUIREMENT, 95)]);
        assert_eq!(physical_of(&barbarian(vec![beyond(4)])), bare_hands);
        // Short Sword on the left hand: 2–7 × 300 %
        let armed = barbarian(vec![beyond(4), worn("ssd", 5, &[])]);
        let (min, max, _) = physical_of(&armed);
        assert_eq!((min, max), (6, 21));
    }

    #[tag(unit)]
    #[test]
    fn a_shield_leaves_the_weapon_of_the_other_hand_or_the_bare_hands() {
        let shield = || worn("buc", 5, &[]);
        let axe = || worn("hax", 4, &[]);
        assert_eq!(
            physical_of(&barbarian(vec![shield()])),
            physical_of(&barbarian(Vec::new()))
        );
        assert_eq!(
            physical_of(&barbarian(vec![axe(), shield()])),
            physical_of(&barbarian(vec![axe()]))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_two_handed_weapon_of_a_warlock_keeps_its_damage_beside_a_grimoire() {
        let class = SkillsAndClasses::game(GameKind::Warlock)
            .class_def(i32::from(WARLOCK))
            .map(|class| &class.class_only[..]);
        assert_eq!(class, Some("WarOnly"));
        // War Staff: 12–28 in both hands, 1 % per point of strength; the grimoire counts, its
        // +5 maximum damage shows it, but not as a weapon: 12 × 300 %, (28 + 5) × 300 %
        let items = vec![worn("wst", 4, &[]), worn("wa1", 5, &[(MAX_DAMAGE, 5)])];
        assert_eq!(
            physical_of(&of_class(WARLOCK, barbarian(items))),
            (
                36,
                99,
                vec![
                    part(Source::Item { index: 0 }, 12, 28),
                    part(Source::Item { index: 1 }, 0, 5),
                    part(Source::Strength, 24, 66),
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_bow_is_raised_by_the_dexterity_and_not_by_the_strength() {
        // Short Bow: 1–4 in both hands, 1 % per point of dexterity: × 160 %
        let archer = barbarian(vec![worn("sbw", 4, &[]), worn("aqv", 5, &[])]);
        assert_eq!(
            physical_of(&archer),
            (
                1,
                6,
                vec![
                    part(Source::Item { index: 0 }, 1, 4),
                    part(Source::Dexterity, 0, 2),
                ]
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn an_ethereal_weapon_of_a_character_has_half_more_base_damage() {
        // Hand Axe: 3 × 3 / 2 = 4.5, rounded down, and 6 × 3 / 2 = 9; × 300 %
        let axe = Item {
            flags: ItemFlags::new(FLAG_ETHEREAL),
            ..worn("hax", 4, &[])
        };
        let (min, max, _) = physical_of(&barbarian(vec![axe]));
        assert_eq!((min, max), (12, 27));
    }

    #[tag(unit)]
    #[test]
    fn the_items_of_a_character_raise_the_damage_of_its_bare_hands() {
        // a cap of +50 % enhanced damage and +20 strength; a ring of +3 maximum damage and 8/8
        // maximum damage per level, at level 90: 90
        let mut cap = enhanced(50, 0).to_vec();
        cap.push((STRENGTH, 20));
        let mut ring = enhanced(0, 3).to_vec();
        ring.push((MAX_DAMAGE_PER_LEVEL, 8));
        let items = vec![worn("cap", 1, &cap), worn("rin", 6, &ring)];
        // 1 × (100 + 220 + 50) % = 3.7, (2 + 93) × 370 % = 351.5
        assert_eq!(
            physical_of(&barbarian(items)),
            (
                3,
                351,
                vec![
                    part(Source::Base, 1, 2),
                    part(Source::Item { index: 1 }, 0, 93),
                    part(Source::Strength, 2, 209),
                    part(Source::Percent, 0, 47),
                ]
            )
        );
    }

    /// Checked in the game: a druid of level 90, strength 170 and dexterity 56 wears Civerb's
    /// Cudgel alone (base `gsc`, 8–18). Its bonus `aprop1a`, +1 maximum damage per level,
    /// counts without any other piece of the set. The test puts it among the ordinary stats,
    /// where the application reads it on an owned Cudgel; no reference save holds one.
    #[tag(unit)]
    #[test]
    fn civerbs_cudgel_alone_gives_its_maximum_damage_per_level() {
        let mut stats = enhanced(0, 21).to_vec();
        stats.extend([(ATTACK_RATING, 75), (MAX_DAMAGE_PER_LEVEL, 8)]);
        let cudgel = Item {
            quality: QualityData::Set { row: 2 },
            ..worn("gsc", 4, &stats)
        };
        let druid = Character {
            class_id: 5,
            level: 90,
            strength: 170,
            dexterity: 56,
            items: vec![cudgel],
            ..Character::default()
        };
        // 8 × 270 % = 21.6, (18 + 21 + 90) × 270 % = 348.3
        let (min, max, _) = physical_of(&druid);
        assert_eq!((min, max), (21, 348));
        let rating = character_attack_rating(GameKind::Warlock, &druid, WeaponSet::First);
        assert_eq!((rating.base, rating.with_items), (250, 325));
    }

    /// Eikar, a warlock of strength 47 + 7. The game shows "2-10" with the weapon set II, whose
    /// hands are empty: the physical and the fire damages together. In the set I, he cannot use
    /// his staff, and his grimoire is no weapon.
    #[tag(integration)]
    #[test]
    fn damages_of_the_reference_warlock_as_the_game_shows_them() {
        let eikar = reference(include_bytes!("../../../../testdata/saves/Eikar.d2s"));
        // a ring of +1 maximum damage, gloves of 1–6 fire damage (Magefist)
        let (ring, gloves) = (Source::Item { index: 21 }, Source::Item { index: 9 });
        for weapon_set in [WeaponSet::First, WeaponSet::Second] {
            let damages = character_damage(GameKind::Warlock, &eikar, weapon_set)
                .expect("no weapon in each hand");
            assert_eq!(
                damages,
                [
                    Damage {
                        kind: DamageKind::Physical,
                        // 1 × 154 % = 1.54, (2 + 1) × 154 % = 4.62
                        min: 1,
                        max: 4,
                        frames: None,
                        detail: vec![
                            part(Source::Base, 1, 2),
                            part(ring.clone(), 0, 1),
                            part(Source::Strength, 0, 1),
                        ],
                    },
                    elemental(DamageKind::Fire, 1, 6, vec![part(gloves.clone(), 1, 6)]),
                ],
                "{weapon_set:?}"
            );
            let shown = damages.iter().fold((0, 0), |(min, max), damage| {
                (min + damage.min, max + damage.max)
            });
            assert_eq!(shown, (2, 10));
        }
    }

    /// Valhara, an Amazon of level 90 and dexterity 436 with her items (weapon set I), and her
    /// bow Eternity (base `amc`), of 14–72 in both hands, 1 % per point of dexterity. The
    /// values are those of the cards of her items. The game shows 919-6302 (capture of the
    /// user): the sum of the four damages.
    #[tag(integration)]
    #[test]
    fn damages_of_the_reference_amazon_with_her_bow() {
        let valhara = reference(include_bytes!("../../../../testdata/saves/Valhara.d2s"));
        let item = |index: usize, min: i64, max: i64| part(Source::Item { index }, min, max);
        assert_eq!(
            character_damage(GameKind::Warlock, &valhara, WeaponSet::First),
            Some(vec![
                Damage {
                    kind: DamageKind::Physical,
                    // off the bow, +300 % enhanced damage (Fortitude); the 49 % of the jewel
                    // of Harlequin Crest give nothing, as it also adds 10-30 damage:
                    // 108 × 836 % = 902.88, 744 × 836 % = 6219.84
                    min: 902,
                    max: 6219,
                    frames: None,
                    detail: vec![
                        // Harlequin Crest: "Adds 10-30 damage"
                        item(31, 10, 30),
                        // Eternity: +386 % enhanced damage, +9 minimum damage, +3 maximum
                        // damage per level: 14 × 486 % + 9, 72 × 486 % + 270
                        item(42, 77, 619),
                        // Death Turn, Razortail, War Traveler
                        item(34, 6, 0),
                        item(36, 0, 10),
                        item(37, 15, 25),
                        // the charms of her inventory
                        item(3, 0, 10),
                        item(4, 0, 9),
                        item(5, 0, 10),
                        item(6, 0, 12),
                        item(7, 0, 8),
                        item(17, 0, 9),
                        item(20, 0, 2),
                        part(Source::Dexterity, 470, 3243),
                        part(Source::Percent, 324, 2232),
                    ],
                },
                // Lava Gout, a charm, Highlord's Wrath
                elemental(DamageKind::Fire, 13, 46, vec![item(38, 13, 46)]),
                elemental(DamageKind::Cold, 3, 7, vec![item(3, 3, 7)]),
                elemental(DamageKind::Lightning, 1, 30, vec![item(32, 1, 30)]),
            ])
        );
    }
}
