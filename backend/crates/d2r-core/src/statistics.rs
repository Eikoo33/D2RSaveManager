//! Statistics of a wearer, as the character sheet of the game shows them: the base values
//! (the save for the character, `hireling.txt` for its mercenary) and the values with the
//! bonuses of its active items (`placement::attributes`), and the detail of these values by
//! source (`Breakdown`): the base value, the scrolls of Anya's quest, each item, each set
//! bonus, the percent, the penalty and the cap, adding up to the value ([`shares`]). The
//! defense, the attack rating and the damages of a character and of a mercenary are in
//! [`defense`], [`attack`] and [`damage`], the levels of the skills in [`skills`] and the
//! lines of the advanced statistics in [`advanced`].

use d2r_save::character::{Character, FIXED_POINT};

use crate::codec_tables::CodecTables;
use crate::game_mode::GameKind;
use crate::mercenaries::Mercenaries;
use crate::placement::attributes::{
    DetailedTotals, EIGHTHS, ItemSource, StatTotals, WeaponSet, mercenary_level,
};
use crate::skills_and_classes::SkillsAndClasses;
use auras::AuraOrigin;
use damage::{sheet_totals, sheet_totals_of_the_mercenary};
use shares::{Steps, shared, shared_lines};

pub mod advanced;
pub mod attack;
mod attacker;
pub mod auras;
pub mod button_choice;
pub mod damage;
pub mod defense;
pub mod lasting_damage;
pub mod mercenary_skills;
pub mod passive_chances;
pub mod passive_lines;
mod passives;
pub mod selected_skill;
pub mod shapes;
mod shares;
mod shield_and_boots;
mod skill_bonuses;
pub mod skills;
mod spell_damage;
pub mod timed_skills;
pub mod two_weapons;
pub mod usable_skills;
pub mod with_skills;

/// A value for each element of the resistances.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Elements<T> {
    /// Fire.
    pub fire: T,
    /// Cold.
    pub cold: T,
    /// Lightning.
    pub lightning: T,
    /// Poison.
    pub poison: T,
}

impl<T> Elements<T> {
    /// The values `f` makes of each value.
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> Elements<U> {
        Elements {
            fire: f(self.fire),
            cold: f(self.cold),
            lightning: f(self.lightning),
            poison: f(self.poison),
        }
    }

    /// The pairs of the values of `self` and `other`, element by element.
    pub fn zip<U>(self, other: Elements<U>) -> Elements<(T, U)> {
        Elements {
            fire: (self.fire, other.fire),
            cold: (self.cold, other.cold),
            lightning: (self.lightning, other.lightning),
            poison: (self.poison, other.poison),
        }
    }
}

/// The statistics of a wearer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatValues {
    /// Strength.
    pub strength: i64,
    /// Dexterity.
    pub dexterity: i64,
    /// Vitality, `None` for a mercenary.
    pub vitality: Option<i64>,
    /// Energy, `None` for a mercenary.
    pub energy: Option<i64>,
    /// Maximum life.
    pub life: i64,
    /// Maximum mana, `None` for a mercenary.
    pub mana: Option<i64>,
    /// Maximum stamina, `None` for a mercenary.
    pub stamina: Option<i64>,
    /// Resistances in Normal, Nightmare and Hell: the penalty of the difficulty applied,
    /// between −100 and the maximum resistance.
    pub resistances: Elements<[i32; 3]>,
    /// Maximum resistances: 75 raised by the maximum resistance of the items, at most 95.
    pub max_resistances: Elements<i64>,
    /// Increased attack speed, in percent.
    pub attack_speed: i64,
    /// Faster cast rate, in percent.
    pub cast_rate: i64,
    /// Faster hit recovery, in percent.
    pub hit_recovery: i64,
    /// Faster run/walk, in percent.
    pub run_walk: i64,
    /// Faster block rate, in percent.
    pub block_rate: i64,
    /// Magic find, in percent.
    pub magic_find: i64,
    /// Gold find, in percent.
    pub gold_find: i64,
    /// Damage reduced, in points.
    pub damage_reduced: i64,
    /// Damage reduced, in percent.
    pub damage_reduced_percent: i64,
    /// Magic damage reduced, in points.
    pub magic_damage_reduced: i64,
}

/// The statistics of a character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharacterStatistics {
    /// Stat points not spent.
    pub unused_stat_points: u32,
    /// Skill points not spent.
    pub unused_skill_points: u32,
    /// Values of the save, without the items.
    pub base: StatValues,
    /// Values with the active items, with the weapon set I then the weapon set II.
    pub equipped: [StatValues; 2],
}

/// The statistics of a mercenary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MercenaryStatistics {
    /// Its level, from its experience (`hireling.txt`).
    pub level: u8,
    /// Values of its type at its level (`hireling.txt`), without the items.
    pub base: StatValues,
    /// Values with the items it wears.
    pub equipped: StatValues,
}

/// Where a part of a statistic comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// The base value, without the items. In a kick, the damage that the strength and the dexterity
    /// give before the percents ([`selected_skill`]).
    Base,
    /// The resistances the scrolls of Anya's quest read give to the character (never to its
    /// mercenary).
    Quest,
    /// The item at `index` in the items of its owner (`Character.items`, or `merc_items` for
    /// the mercenary): its own stats, those of its runeword and of the items in its sockets,
    /// and the properties of the runes and gems there.
    Item {
        /// Index in the items of the owner.
        index: usize,
    },
    /// The own set bonuses of the set item at `index` that are active.
    OwnSetBonus {
        /// Index in the items of the owner.
        index: usize,
    },
    /// The bonuses of the whole set `set_key` (`sets.txt`) with its `pieces` active pieces.
    SetBonus {
        /// Index of the set in `sets.txt`.
        set_key: String,
        /// Number of its pieces that are active.
        pieces: usize,
    },
    /// A passive skill of the character ([`with_skills`]), a skill with a duration that is active
    /// ([`timed_skills`]), or the skill selected and the shape it asks for ([`selected_skill`]).
    Skill {
        /// Identifier of the skill (`*Id` of `skills.txt`).
        skill_id: i32,
        /// Its level with the items.
        level: i64,
    },
    /// The passive bonus of an aura of the character that is not active
    /// ([`auras::permanent_bonuses`]).
    PassiveAura {
        /// Identifier of the skill (`*Id` of `skills.txt`).
        skill_id: i32,
        /// Its level with the items.
        level: i64,
        /// The points invested in it, the only ones that the bonus depends on.
        points: i64,
    },
    /// What the points invested in another skill add to the damage of a selected skill
    /// ([`spell_damage`]).
    Synergy {
        /// Identifier of the other skill (`*Id` of `skills.txt`).
        skill_id: i32,
        /// The points invested in it, the only ones that count.
        points: i64,
    },
    /// An aura that acts on the character ([`auras`]).
    Aura {
        /// Identifier of the skill (`*Id` of `skills.txt`).
        skill_id: i32,
        /// Its level with the items.
        level: i64,
        /// Where the aura comes from.
        origin: AuraOrigin,
    },
    /// The percent bonuses of the maximum life or mana or of the attack rating, or the
    /// enhanced damage of the items other than the weapon, or their percents of the damage of an
    /// element.
    Percent,
    /// The damage the strength gives with the weapon (`StrBonus` of `weapons.txt`), or with
    /// the bare hands.
    Strength,
    /// The damage the dexterity gives with the weapon (`DexBonus` of `weapons.txt`), or what
    /// the dexterity of the items adds to the defense or to the attack rating.
    Dexterity,
    /// The penalty of the difficulty of a resistance.
    Penalty,
    /// The bound of a resistance (its maximum, or −100) or of a maximum resistance (95).
    Cap,
}

impl Source {
    /// Whether it is a skill: a passive one, or an aura, active or not.
    fn is_skill(&self) -> bool {
        matches!(
            self,
            Source::Skill { .. } | Source::PassiveAura { .. } | Source::Aura { .. }
        )
    }
}

/// A part of a statistic: what `source` gives to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contribution {
    /// Where the part comes from.
    pub source: Source,
    /// The part, never 0.
    pub value: i64,
}

/// The parts of a statistic, adding up to its value.
pub type Detail = Vec<Contribution>;

/// The parts of each statistic of a wearer with its items (the fields of [`StatValues`]);
/// `None` where the statistic is `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breakdown {
    /// Strength.
    pub strength: Detail,
    /// Dexterity.
    pub dexterity: Detail,
    /// Vitality.
    pub vitality: Option<Detail>,
    /// Energy.
    pub energy: Option<Detail>,
    /// Maximum life.
    pub life: Detail,
    /// Maximum mana.
    pub mana: Option<Detail>,
    /// Maximum stamina.
    pub stamina: Option<Detail>,
    /// Resistances in Normal, Nightmare and Hell.
    pub resistances: Elements<[Detail; 3]>,
    /// Maximum resistances.
    pub max_resistances: Elements<Detail>,
    /// Increased attack speed.
    pub attack_speed: Detail,
    /// Faster cast rate.
    pub cast_rate: Detail,
    /// Faster hit recovery.
    pub hit_recovery: Detail,
    /// Faster run/walk.
    pub run_walk: Detail,
    /// Faster block rate.
    pub block_rate: Detail,
    /// Magic find.
    pub magic_find: Detail,
    /// Gold find.
    pub gold_find: Detail,
    /// Damage reduced.
    pub damage_reduced: Detail,
    /// Damage reduced, in percent.
    pub damage_reduced_percent: Detail,
    /// Magic damage reduced.
    pub magic_damage_reduced: Detail,
}

/// The bonuses of a wearer: their total, and what each source gives.
struct Bonuses {
    /// The sum of what the sources give.
    total: StatTotals,
    /// The sources, in the order of the detail.
    sources: Vec<(Source, StatTotals)>,
    /// What each source gives before anything is rounded ([`StatTotals::all_in_eighths`]).
    in_eighths: Vec<StatTotals>,
}

impl From<DetailedTotals> for Bonuses {
    /// The bonuses of the active items `detailed`. The game rounds down the sum of a stat per
    /// level once: the sources share it, so that each stat of the sources adds up to its total.
    fn from(detailed: DetailedTotals) -> Self {
        let in_eighths = detailed.sources.iter();
        let in_eighths = in_eighths.map(|source| source.totals.all_in_eighths());
        let in_eighths = in_eighths.collect();
        let sources = detailed.sources.into_iter();
        let mut sources: Vec<(Source, StatTotals)> = sources
            .map(|source| (source.source.into(), source.totals))
            .collect();
        for stat in detailed.total.given_per_level() {
            let exact = sources.iter().map(|(_, totals)| totals.in_eighths(stat));
            let shares = shared(&exact.collect::<Vec<_>>(), EIGHTHS);
            for ((_, totals), share) in sources.iter_mut().zip(shares) {
                totals.set(stat, share);
            }
        }
        Bonuses {
            total: detailed.total,
            sources,
            in_eighths,
        }
    }
}

impl Bonuses {
    /// These bonuses, then those of the skills `skills`, passive ones and auras.
    fn and_skills(mut self, skills: &[(Source, StatTotals)]) -> Self {
        for (_, totals) in skills {
            self.total.add(totals);
        }
        let in_eighths = skills.iter().map(|(_, totals)| totals.all_in_eighths());
        self.in_eighths.extend(in_eighths);
        self.sources.extend_from_slice(skills);
        self
    }

    /// The steps of the value whose lines are `lines` of these bonuses, over `unit`. The second
    /// argument of `lines` is a point in the unit of the bonuses, and `lines` multiplies two of
    /// their values: the exact lines come from the bonuses in eighths of a point.
    fn steps(&self, lines: impl Fn(&Bonuses, i64) -> Vec<(Source, i64)>, unit: i64) -> Steps<1> {
        let mut total = StatTotals::default();
        for totals in &self.in_eighths {
            total.add(totals);
        }
        let sources = self.sources.iter().map(|(source, _)| source.clone());
        let exact = Bonuses {
            total,
            sources: sources.zip(self.in_eighths.iter().cloned()).collect(),
            in_eighths: Vec::new(),
        };
        let exact = lines(&exact, EIGHTHS).into_iter().map(|(_, value)| [value]);
        let whole = shared_lines(lines(self, 1), unit);
        let (sources, whole): (Vec<Source>, Vec<i64>) = whole.into_iter().unzip();
        let values = exact.zip(whole.into_iter().map(|value| [value]));
        Steps::from_both(sources, values, unit * EIGHTHS * EIGHTHS)
    }
}

/// The parts of the statistics of `character` with its items, with the weapon set I then
/// the weapon set II.
pub fn character_breakdown(kind: GameKind, character: &Character) -> [Breakdown; 2] {
    let tables = CodecTables::game(kind);
    let base = character_base(kind, character);
    [WeaponSet::First, WeaponSet::Second]
        .map(|weapon_set| base.breakdown(tables, &sheet_totals(kind, character, weapon_set).into()))
}

/// The parts of the statistics of the mercenary of `character` with the items it wears;
/// `None` without a mercenary, or when its type or its experience is unknown.
pub fn mercenary_breakdown(kind: GameKind, character: &Character) -> Option<Breakdown> {
    let (mercenary, base) = mercenary_base(kind, character)?;
    let detailed = sheet_totals_of_the_mercenary(kind, character, mercenary);
    Some(base.breakdown(CodecTables::game(kind), &detailed.into()))
}

impl From<ItemSource> for Source {
    fn from(source: ItemSource) -> Self {
        match source {
            ItemSource::Item { index } => Source::Item { index },
            ItemSource::OwnSetBonus { index } => Source::OwnSetBonus { index },
            ItemSource::SetBonus { set_key, pieces } => Source::SetBonus { set_key, pieces },
        }
    }
}

/// The statistics of `character`.
pub fn character_statistics(kind: GameKind, character: &Character) -> CharacterStatistics {
    let tables = CodecTables::game(kind);
    let base = character_base(kind, character);
    let equipped = |weapon_set| base.with(tables, &sheet_totals(kind, character, weapon_set).total);
    CharacterStatistics {
        unused_stat_points: character.unused_stat_points,
        unused_skill_points: character.unused_skill_points,
        base: base.with(tables, &StatTotals::default()),
        equipped: [equipped(WeaponSet::First), equipped(WeaponSet::Second)],
    }
}

/// The base values of `character`: those of its save, the resistances of the scrolls of
/// Anya's quest it read, and the rates of its class in the tables of the kind of game `kind`.
fn character_base(kind: GameKind, character: &Character) -> Base {
    let class = SkillsAndClasses::game(kind).class_def(i32::from(character.class_id));
    Base {
        strength: i64::from(character.strength),
        dexterity: i64::from(character.dexterity),
        energy: Some(i64::from(character.energy)),
        vitality: Some(i64::from(character.vitality)),
        life: i64::from(character.max_life),
        mana: Some(i64::from(character.max_mana)),
        stamina: Some(i64::from(character.max_stamina)),
        resistances: Elements::default(),
        quest_resistance: anya_resistance(character.anya_scrolls),
        rates: class.map_or(Rates::default(), |class| Rates {
            life_per_vitality: i64::from(class.life_per_vitality),
            stamina_per_vitality: i64::from(class.stamina_per_vitality),
            mana_per_energy: i64::from(class.mana_per_energy),
        }),
    }
}

/// The statistics of the mercenary of `character`; `None` without a mercenary, or when its
/// type or its experience is unknown.
pub fn mercenary_statistics(kind: GameKind, character: &Character) -> Option<MercenaryStatistics> {
    let tables = CodecTables::game(kind);
    let (mercenary, base) = mercenary_base(kind, character)?;
    Some(MercenaryStatistics {
        level: mercenary.1,
        base: base.with(tables, &StatTotals::default()),
        equipped: base.with(
            tables,
            &sheet_totals_of_the_mercenary(kind, character, mercenary).total,
        ),
    })
}

/// What the scrolls of Anya's quest read (`scrolls`: Normal, Nightmare, Hell) add to every
/// resistance, in every difficulty.
fn anya_resistance(scrolls: [bool; 3]) -> i64 {
    let read = scrolls.map(|read| ANYA_SCROLL_RESISTANCE * i64::from(read));
    read.iter().sum()
}

/// The type and level of the mercenary of `character` and its base values: those of its type
/// at its level, in the tables of the kind of game `kind`; `None` without a mercenary, or when
/// its type or its experience is unknown.
fn mercenary_base(kind: GameKind, character: &Character) -> Option<((u16, u8), Base)> {
    let (mercenary_type, level) = mercenary_level(kind, character)?;
    let attributes = Mercenaries::game(kind)
        .attributes(mercenary_type, level)
        .expect("a type with a level has attributes");
    let base = Base {
        strength: i64::from(attributes.strength),
        dexterity: i64::from(attributes.dexterity),
        vitality: None,
        energy: None,
        life: i64::from(attributes.life) * POINT,
        mana: None,
        stamina: None,
        resistances: attributes.resistances.map(i64::from),
        quest_resistance: 0,
        // the vitality and the energy of its items give it nothing
        rates: Rates::default(),
    };
    Some(((mercenary_type, level), base))
}

/// The base values of a wearer, without its items.
struct Base {
    strength: i64,
    dexterity: i64,
    vitality: Option<i64>,
    energy: Option<i64>,
    /// Maximum life, in 256ths of a point ([`POINT`]).
    life: i64,
    /// Maximum mana, in 256ths of a point.
    mana: Option<i64>,
    /// Maximum stamina, in 256ths of a point.
    stamina: Option<i64>,
    /// Resistances, before the penalty of the difficulty.
    resistances: Elements<i64>,
    /// What the quests add to every resistance, in every difficulty.
    quest_resistance: i64,
    /// What a point of vitality and of energy of the items gives.
    rates: Rates,
}

/// The maximum life, stamina and mana a point of vitality or energy gives, in quarters
/// (`charstats.txt`).
#[derive(Clone, Copy, Default)]
struct Rates {
    /// `LifePerVitality`.
    life_per_vitality: i64,
    /// `StaminaPerVitality`.
    stamina_per_vitality: i64,
    /// `ManaPerMagic`.
    mana_per_energy: i64,
}

impl Base {
    /// How the maximum life is computed.
    fn maximum_life(&self) -> Maximum {
        Maximum {
            flat: "maxhp",
            attribute: "vitality",
            rate: self.rates.life_per_vitality,
            percent: MaximumPercent::BaseAndPoints("item_maxhp_percent"),
        }
    }

    /// How the maximum mana is computed.
    fn maximum_mana(&self) -> Maximum {
        Maximum {
            flat: "maxmana",
            attribute: "energy",
            rate: self.rates.mana_per_energy,
            percent: MaximumPercent::BaseAndPoints("item_maxmana_percent"),
        }
    }

    /// How the maximum stamina is computed.
    fn maximum_stamina(&self) -> Maximum {
        Maximum {
            flat: "maxstamina",
            attribute: "vitality",
            rate: self.rates.stamina_per_vitality,
            percent: MaximumPercent::Whole(&[
                "skill_passive_staminapercent",
                "skill_staminapercent",
            ]),
        }
    }

    /// The values of the wearer with the bonuses `totals` of its active items.
    fn with(&self, tables: &CodecTables, totals: &StatTotals) -> StatValues {
        let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
        let stat = |name: &str| totals.get(id(name));
        let points = |name: &str| totals.without_per_level(id(name));
        let max_resistances =
            MAX_RESISTANCES.map(|name| (BASE_MAX_RESISTANCE + stat(name)).min(HIGHEST_RESISTANCE));
        StatValues {
            strength: self.strength + stat("strength"),
            dexterity: self.dexterity + stat("dexterity"),
            vitality: self.vitality.map(|vitality| vitality + stat("vitality")),
            energy: self.energy.map(|energy| energy + stat("energy")),
            life: self.maximum_life().value(self.life, &stat, &points),
            mana: self
                .mana
                .map(|mana| self.maximum_mana().value(mana, &stat, &points)),
            stamina: self
                .stamina
                .map(|stamina| self.maximum_stamina().value(stamina, &stat, &points)),
            resistances: self
                .resistances
                .zip(RESISTANCES)
                .map(|(base, name)| base + stat(name))
                .zip(max_resistances)
                .map(|(resistance, max)| {
                    std::array::from_fn(|difficulty| {
                        let value = resistance + self.quest_resistance - PENALTIES[difficulty];
                        let value = value.min(max).max(LOWEST_RESISTANCE);
                        i32::try_from(value).expect("a resistance between -100 and 95")
                    })
                }),
            max_resistances,
            attack_speed: stat("item_fasterattackrate"),
            cast_rate: stat("item_fastercastrate"),
            hit_recovery: stat("item_fastergethitrate"),
            run_walk: stat("item_fastermovevelocity"),
            block_rate: stat("item_fasterblockrate"),
            magic_find: stat("item_magicbonus"),
            gold_find: stat("item_goldbonus"),
            damage_reduced: stat("normal_damage_reduction"),
            damage_reduced_percent: stat("damageresist"),
            magic_damage_reduced: stat("magic_damage_reduction"),
        }
    }
}

impl Base {
    /// The parts of the values of the wearer with the bonuses `bonuses` of its sources.
    fn breakdown(&self, tables: &CodecTables, bonuses: &Bonuses) -> Breakdown {
        let value = self.with(tables, &bonuses.total);
        let id = |name: &str| tables.stat_id(name).expect("a stat of the game");
        // the base value, then what each source gives to the stat `name`
        let simple = |base: i64, name: &str| {
            let id = id(name);
            detail(parts(bonuses, base, &|totals| totals.get(id)))
        };
        let bonus = |name: &str| simple(0, name);
        // a maximum: the base value, then for each source its flat bonus, its attribute turned
        // into points and its percent of the whole, then the percent line
        let maximum = |maximum: Maximum, base: i64| {
            let lines = |bonuses: &Bonuses, point: i64| {
                let total = |name: &str| bonuses.total.get(id(name));
                let points = |name: &str| bonuses.total.without_per_level(id(name));
                let base = base * point;
                let part = |totals: &StatTotals| {
                    maximum.part(base, point, &total, &|name| totals.get(id(name)))
                };
                let mut lines = parts(bonuses, 100 * base * point, &part);
                // each skill has its own percent in its own line, the items share a line
                let mut of_the_items = maximum.percent_line(base, &total, &points);
                for (line, (source, totals)) in lines[1..].iter_mut().zip(&bonuses.sources) {
                    if source.is_skill() {
                        let own = maximum.percent_line(base, &|name| totals.get(id(name)), &points);
                        line.1 += own;
                        of_the_items -= own;
                    }
                }
                let skills = bonuses
                    .sources
                    .iter()
                    .filter(|(source, _)| source.is_skill());
                lines.insert(
                    lines.len() - skills.count(),
                    (Source::Percent, of_the_items),
                );
                lines
            };
            in_detail(bonuses.steps(lines, 100 * POINT))
        };
        Breakdown {
            strength: simple(self.strength, "strength"),
            dexterity: simple(self.dexterity, "dexterity"),
            vitality: self.vitality.map(|base| simple(base, "vitality")),
            energy: self.energy.map(|base| simple(base, "energy")),
            life: maximum(self.maximum_life(), self.life),
            mana: self.mana.map(|base| maximum(self.maximum_mana(), base)),
            stamina: self
                .stamina
                .map(|base| maximum(self.maximum_stamina(), base)),
            resistances: self
                .resistances
                .zip(RESISTANCES)
                .zip(value.resistances)
                .map(|((base, name), values)| {
                    let id = id(name);
                    let quest = self.quest_resistance;
                    std::array::from_fn(|difficulty| {
                        let mut lines = parts(bonuses, base, &|totals| totals.get(id));
                        // the quests right after the base value, before the items
                        lines.insert(1, (Source::Quest, quest));
                        lines.push((Source::Penalty, -PENALTIES[difficulty]));
                        close(&mut lines, Source::Cap, i64::from(values[difficulty]));
                        detail(lines)
                    })
                }),
            max_resistances: MAX_RESISTANCES
                .zip(value.max_resistances)
                .map(|(name, value)| {
                    let id = id(name);
                    let mut lines = parts(bonuses, BASE_MAX_RESISTANCE, &|totals| totals.get(id));
                    close(&mut lines, Source::Cap, value);
                    detail(lines)
                }),
            attack_speed: bonus("item_fasterattackrate"),
            cast_rate: bonus("item_fastercastrate"),
            hit_recovery: bonus("item_fastergethitrate"),
            run_walk: bonus("item_fastermovevelocity"),
            block_rate: bonus("item_fasterblockrate"),
            magic_find: bonus("item_magicbonus"),
            gold_find: bonus("item_goldbonus"),
            damage_reduced: bonus("normal_damage_reduction"),
            damage_reduced_percent: bonus("damageresist"),
            magic_damage_reduced: bonus("magic_damage_reduction"),
        }
    }
}

/// Adds to `lines` the part of `source` that makes their sum `value`.
fn close(lines: &mut Vec<(Source, i64)>, source: Source, value: i64) {
    let sum: i64 = lines.iter().map(|(_, part)| part).sum();
    lines.push((source, value - sum));
}

/// The base value `base`, then what each source of `bonuses` gives by `part`.
fn parts(bonuses: &Bonuses, base: i64, part: &dyn Fn(&StatTotals) -> i64) -> Vec<(Source, i64)> {
    let sources = bonuses.sources.iter();
    let sources = sources.map(|(source, totals)| (source.clone(), part(totals)));
    std::iter::once((Source::Base, base))
        .chain(sources)
        .collect()
}

/// The lines of `steps` in whole points, those at 0 left out.
fn in_detail(steps: Steps<1>) -> Detail {
    let lines = steps.shared().into_iter();
    detail(lines.map(|(source, [value])| (source, value)).collect())
}

/// The parts `lines`, those at 0 left out.
fn detail(lines: Vec<(Source, i64)>) -> Detail {
    lines
        .into_iter()
        .filter(|(_, part)| *part != 0)
        .map(|(source, value)| Contribution { source, value })
        .collect()
}

/// A point of life, mana or stamina in the unit of the save.
const POINT: i64 = FIXED_POINT as i64;

/// How a maximum life, mana or stamina is computed: the stats that give it, by their name in
/// `itemstatcost.txt`.
struct Maximum {
    /// The stat that gives points.
    flat: &'static str,
    /// The attribute that gives points: the vitality or the energy.
    attribute: &'static str,
    /// The points a point of the attribute gives, in quarters.
    rate: i64,
    /// The percent.
    percent: MaximumPercent,
}

/// The stat of the percent of a maximum, and what it is a percent of: its `op`.
enum MaximumPercent {
    /// `op` 11: a percent of the base value and of the points of the items. Neither what the
    /// attribute gives nor the points per character level count. Verified in the game for the mana:
    /// Picsou, of mana 84 in his save, with 40 points and 18 of energy, has 154 with 10 % and 166 with
    /// 20 %. Eikar, with 142 points per level, has 325 with 5 % of the 161 of his save. Verified for
    /// the life: Eikrud, of life 1649 in his save, with 47 points, has 84 more with 5 %.
    BaseAndPoints(&'static str),
    /// `op` 1: percents, added up, of the base value and of the points of the sources, not of
    /// what the attribute gives. The passive skills have a stat of their own, and the auras
    /// another. Verified in the game: Picsou, of stamina 468 in his save, with 40
    /// points and 18 of vitality from his items, has 1059 with Increased Stamina at 105 %.
    Whole(&'static [&'static str]),
}

impl Maximum {
    /// The maximum of base value `base` (in 256ths, like the base of the functions below),
    /// with the totals `total` of the stats, in points, and `points`, these totals without what the
    /// stats per character level give: its parts are summed with their
    /// fractions, that of the base value included, then rounded down once.
    ///
    /// Verified in the game: Valhara, of mana 148.5 in her save, with 221 points and 25 of
    /// energy at 6 / 4 from her items, has 407.
    fn value(&self, base: i64, total: &dyn Fn(&str) -> i64, points: &dyn Fn(&str) -> i64) -> i64 {
        let flat = base + total(self.flat) * POINT;
        let percent = match self.percent {
            MaximumPercent::Whole(names) => flat * sum(names, total),
            _ => self.percent_line(base, total, points),
        };
        let attribute = total(self.attribute) * self.rate * POINT / 4;
        (100 * (flat + attribute) + percent).div_euclid(100 * POINT)
    }

    /// What a source of stats `given` adds to the maximum of base value `base`, with the
    /// totals `total` of all the sources, in hundredths of the unit of the save. When a point is
    /// `point` in the stats and in the base value, it is `point` × `point` in the result.
    fn part(
        &self,
        base: i64,
        point: i64,
        total: &dyn Fn(&str) -> i64,
        given: &dyn Fn(&str) -> i64,
    ) -> i64 {
        let percent = match self.percent {
            MaximumPercent::BaseAndPoints(_) => 0,
            MaximumPercent::Whole(names) => (base + total(self.flat) * POINT) * sum(names, given),
        };
        let points = given(self.flat) * POINT + given(self.attribute) * self.rate * POINT / 4;
        100 * point * points + percent
    }

    /// What the percent of the stats `given` adds to a maximum of base value `base`, in hundredths of
    /// the unit of the save, with `points` as for [`Maximum::value`]; 0 for a percent that
    /// [`Maximum::part`] counts.
    fn percent_line(
        &self,
        base: i64,
        given: &dyn Fn(&str) -> i64,
        points: &dyn Fn(&str) -> i64,
    ) -> i64 {
        match self.percent {
            MaximumPercent::BaseAndPoints(name) => (base + points(self.flat) * POINT) * given(name),
            MaximumPercent::Whole(_) => 0,
        }
    }
}

/// The sum of the stats `names`, given by `stat`.
fn sum(names: &[&str], stat: &dyn Fn(&str) -> i64) -> i64 {
    names.iter().map(|name| stat(name)).sum()
}

/// Stats of the resistances (`itemstatcost.txt`).
const RESISTANCES: Elements<&str> = Elements {
    fire: "fireresist",
    cold: "coldresist",
    lightning: "lightresist",
    poison: "poisonresist",
};

/// Stats of the maximum resistances.
const MAX_RESISTANCES: Elements<&str> = Elements {
    fire: "maxfireresist",
    cold: "maxcoldresist",
    lightning: "maxlightresist",
    poison: "maxpoisonresist",
};

/// Penalty of the resistances in Normal, Nightmare and Hell.
const PENALTIES: [i64; 3] = [0, 40, 100];

/// Resistance each scroll of Anya's quest read gives, in every difficulty: checked in the game.
const ANYA_SCROLL_RESISTANCE: i64 = 10;

/// Maximum resistance without the bonuses of the items.
const BASE_MAX_RESISTANCE: i64 = 75;

/// Highest maximum resistance, whatever the items.
const HIGHEST_RESISTANCE: i64 = 95;

/// Lowest resistance.
const LOWEST_RESISTANCE: i64 = -100;

/// The level of a skill: of the variant skill (`Skill2`) of a mercenary, or of a skill of a
/// character ([`skills`]): its base level and its level with the items, and the parts of the
/// latter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SkillLevel {
    /// The level without the items: for a mercenary, the level of its type at its level
    /// (`hireling.txt`); for a character, the points invested in the skill.
    pub base: i64,
    /// The level with the active items.
    pub with_items: i64,
    /// The parts of the level with the items: the base level, then each source that adds
    /// levels, adding up to it.
    pub detail: Detail,
}

/// The level of the variant skill of the mercenary of `character`, its skills named in
/// `skills`; `None` without a mercenary, when its type or its experience is unknown, or when
/// its type has no variant skill.
pub fn mercenary_variant_skill_level(
    kind: GameKind,
    skills: &SkillsAndClasses,
    character: &Character,
) -> Option<SkillLevel> {
    skills::mercenary_skill(kind, skills, character).map(|skill| skill.level)
}

#[cfg(test)]
mod tests {
    use d2r_save::character::{Character, FIXED_POINT};
    use d2r_save::item::{Item, ItemStat, Mode, QualityData};
    use d2r_test_tag::tag;

    use super::{
        Breakdown, CharacterStatistics, Contribution, Detail, Elements, SkillLevel, Source,
        StatValues, character_breakdown, character_statistics, mercenary_breakdown,
        mercenary_statistics, mercenary_variant_skill_level,
    };
    use crate::codec_tables::CodecTables;
    use crate::game_mode::GameKind;
    use crate::placement::attributes::{WeaponSet, character_totals};
    use crate::skills_and_classes::SkillsAndClasses;

    const STRENGTH: i32 = 0;
    const ENERGY: i32 = 1;
    const DEXTERITY: i32 = 2;
    const VITALITY: i32 = 3;
    const LIFE: i32 = 7;
    const MANA: i32 = 9;
    const STAMINA: i32 = 11;
    const DAMAGE_REDUCED: i32 = 34;
    const MAGIC_DAMAGE_REDUCED: i32 = 35;
    const DAMAGE_REDUCED_PERCENT: i32 = 36;
    const FIRE_RESISTANCE: i32 = 39;
    const MAX_FIRE_RESISTANCE: i32 = 40;
    const LIGHTNING_RESISTANCE: i32 = 41;
    const MAX_LIGHTNING_RESISTANCE: i32 = 42;
    const COLD_RESISTANCE: i32 = 43;
    const MAX_COLD_RESISTANCE: i32 = 44;
    const POISON_RESISTANCE: i32 = 45;
    const MAX_POISON_RESISTANCE: i32 = 46;
    const LIFE_PERCENT: i32 = 76;
    const MANA_PERCENT: i32 = 77;
    const GOLD_FIND: i32 = 79;
    const MAGIC_FIND: i32 = 80;
    const ATTACK_SPEED: i32 = 93;
    const RUN_WALK: i32 = 96;
    const HIT_RECOVERY: i32 = 99;
    const BLOCK_RATE: i32 = 102;
    const CAST_RATE: i32 = 105;
    const STRENGTH_PER_LEVEL: i32 = 220;
    const VITALITY_PER_LEVEL: i32 = 223;
    const FIRE_RESISTANCE_PER_LEVEL: i32 = 231;
    const STAMINA_PER_LEVEL: i32 = 242;
    const LIFE_PER_LEVEL: i32 = 216;
    const STAMINA_PERCENT: i32 = 162;
    const CLASS_SKILLS: i32 = 83;
    const SKILL: i32 = 97;
    const SINGLE_SKILL: i32 = 107;
    const ALL_SKILLS: i32 = 127;
    const SKILL_TREE: i32 = 188;
    /// Identifier of Holy Freeze (`skills.txt`), the variant skill of the mercenary of
    /// [`hiring`].
    const HOLY_FREEZE: i32 = 114;
    /// Identifier of Might.
    const MIGHT: i32 = 98;

    /// Identifiers of the stats of `itemstatcost.txt` the tests use, checked by their name.
    #[tag(unit)]
    #[test]
    fn the_stats_of_the_tests_are_those_of_the_game() {
        let tables = CodecTables::game(GameKind::Warlock);
        let names = [
            (STRENGTH, "strength"),
            (ENERGY, "energy"),
            (DEXTERITY, "dexterity"),
            (VITALITY, "vitality"),
            (LIFE, "maxhp"),
            (MANA, "maxmana"),
            (STAMINA, "maxstamina"),
            (DAMAGE_REDUCED, "normal_damage_reduction"),
            (MAGIC_DAMAGE_REDUCED, "magic_damage_reduction"),
            (DAMAGE_REDUCED_PERCENT, "damageresist"),
            (FIRE_RESISTANCE, "fireresist"),
            (MAX_FIRE_RESISTANCE, "maxfireresist"),
            (LIGHTNING_RESISTANCE, "lightresist"),
            (MAX_LIGHTNING_RESISTANCE, "maxlightresist"),
            (COLD_RESISTANCE, "coldresist"),
            (MAX_COLD_RESISTANCE, "maxcoldresist"),
            (POISON_RESISTANCE, "poisonresist"),
            (MAX_POISON_RESISTANCE, "maxpoisonresist"),
            (LIFE_PERCENT, "item_maxhp_percent"),
            (MANA_PERCENT, "item_maxmana_percent"),
            (GOLD_FIND, "item_goldbonus"),
            (MAGIC_FIND, "item_magicbonus"),
            (ATTACK_SPEED, "item_fasterattackrate"),
            (RUN_WALK, "item_fastermovevelocity"),
            (HIT_RECOVERY, "item_fastergethitrate"),
            (BLOCK_RATE, "item_fasterblockrate"),
            (CAST_RATE, "item_fastercastrate"),
            (STRENGTH_PER_LEVEL, "item_strength_perlevel"),
            (VITALITY_PER_LEVEL, "item_vitality_perlevel"),
            (FIRE_RESISTANCE_PER_LEVEL, "item_resist_fire_perlevel"),
            (STAMINA_PER_LEVEL, "item_stamina_perlevel"),
            (STAMINA_PERCENT, "skill_staminapercent"),
            (LIFE_PER_LEVEL, "item_hp_perlevel"),
            (CLASS_SKILLS, "item_addclassskills"),
            (SKILL, "item_nonclassskill"),
            (SINGLE_SKILL, "item_singleskill"),
            (ALL_SKILLS, "item_allskills"),
            (SKILL_TREE, "item_addskill_tab"),
        ];
        for (id, name) in names {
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

    /// Amazon of level 50, wearing `items`: strength 82, dexterity 40, energy 35, vitality 60,
    /// 5 stat and 2 skill points unspent, life 500, mana 120, stamina 300 in the save.
    fn amazon(items: Vec<Item>) -> Character {
        Character {
            class_id: 0,
            level: 50,
            strength: 82,
            dexterity: 40,
            energy: 35,
            vitality: 60,
            unused_stat_points: 5,
            unused_skill_points: 2,
            max_life: 500 * FIXED_POINT,
            max_mana: 120 * FIXED_POINT,
            max_stamina: 300 * FIXED_POINT,
            items,
            ..Character::default()
        }
    }

    /// Statistics of `character`.
    fn of(character: &Character) -> CharacterStatistics {
        character_statistics(GameKind::Warlock, character)
    }

    /// The statistics of the naked Amazon of [`amazon`].
    fn naked() -> StatValues {
        StatValues {
            strength: 82,
            dexterity: 40,
            vitality: Some(60),
            energy: Some(35),
            life: 500,
            mana: Some(120),
            stamina: Some(300),
            resistances: Elements {
                fire: [0, -40, -100],
                cold: [0, -40, -100],
                lightning: [0, -40, -100],
                poison: [0, -40, -100],
            },
            max_resistances: Elements {
                fire: 75,
                cold: 75,
                lightning: 75,
                poison: 75,
            },
            attack_speed: 0,
            cast_rate: 0,
            hit_recovery: 0,
            run_walk: 0,
            block_rate: 0,
            magic_find: 0,
            gold_find: 0,
            damage_reduced: 0,
            damage_reduced_percent: 0,
            magic_damage_reduced: 0,
        }
    }

    #[tag(unit)]
    #[test]
    fn a_naked_character_has_the_values_of_its_save() {
        assert_eq!(
            of(&amazon(vec![])),
            CharacterStatistics {
                unused_stat_points: 5,
                unused_skill_points: 2,
                base: naked(),
                equipped: [naked(), naked()],
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_items_add_their_attributes_speeds_find_and_reductions() {
        let items = vec![
            worn(
                "cap",
                1,
                &[
                    (STRENGTH, 10),
                    (DEXTERITY, 11),
                    (VITALITY, 0),
                    (ENERGY, 13),
                    (ATTACK_SPEED, 20),
                    (CAST_RATE, 21),
                    (HIT_RECOVERY, 22),
                    (RUN_WALK, 23),
                    (BLOCK_RATE, 24),
                ],
            ),
            worn(
                "amu",
                2,
                &[
                    (MAGIC_FIND, 30),
                    (GOLD_FIND, 31),
                    (DAMAGE_REDUCED, 7),
                    (DAMAGE_REDUCED_PERCENT, 8),
                    (MAGIC_DAMAGE_REDUCED, 9),
                ],
            ),
        ];
        let statistics = of(&amazon(items));
        assert_eq!(statistics.base, naked());
        let [first, second] = statistics.equipped;
        assert_eq!(first, second);
        assert_eq!(
            first,
            StatValues {
                strength: 92,
                dexterity: 51,
                energy: Some(48),
                // 13 energy × 6 / 4 for an Amazon: 19.5
                mana: Some(139),
                attack_speed: 20,
                cast_rate: 21,
                hit_recovery: 22,
                run_walk: 23,
                block_rate: 24,
                magic_find: 30,
                gold_find: 31,
                damage_reduced: 7,
                damage_reduced_percent: 8,
                magic_damage_reduced: 9,
                ..naked()
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn vitality_energy_flat_and_percent_bonuses_raise_life_mana_and_stamina() {
        let items = vec![
            worn("cap", 1, &[(VITALITY, 10), (LIFE, 25), (LIFE_PERCENT, 10)]),
            worn("amu", 2, &[(MANA, 20), (MANA_PERCENT, 10), (STAMINA, 15)]),
        ];
        let [first, _] = of(&amazon(items)).equipped;
        assert_eq!(
            first,
            StatValues {
                vitality: Some(70),
                // 500 + 25 + 10 vitality × 12 / 4 + 10 % of these 500 + 25: 607.5
                life: 607,
                // 120 + 20 + 10 % of these 140
                mana: Some(154),
                // 300 + 15 + 10 vitality × 4 / 4
                stamina: Some(325),
                ..naked()
            }
        );
    }

    /// The percent of the stamina does not raise what the vitality gives. No item of the game has
    /// this statistic.
    #[tag(unit)]
    #[test]
    fn the_percent_of_the_stamina_raises_the_base_and_the_points() {
        let stats = [(STAMINA, 15), (VITALITY, 10), (STAMINA_PERCENT, 20)];
        let [first, _] = of(&amazon(vec![worn("amu", 2, &stats)])).equipped;
        // 300 + 15 + 20 % of these 315, and 10 of the vitality
        assert_eq!(first.stamina, Some(388));
    }

    #[tag(unit)]
    #[test]
    fn the_quarters_and_the_percents_are_summed_before_rounding_down() {
        // an Assassin: 5 / 4 stamina per vitality, 7 / 4 mana per energy
        let assassin = Character {
            class_id: 6,
            max_mana: 125 * FIXED_POINT,
            ..amazon(vec![worn(
                "cap",
                1,
                &[(VITALITY, 3), (ENERGY, 1), (MANA_PERCENT, 2)],
            )])
        };
        let [first, _] = of(&assassin).equipped;
        // 300 + 3.75
        assert_eq!(first.stamina, Some(303));
        // 125 + 1.75 + 2.5: 129.25, not 125 + 1 + 2
        assert_eq!(first.mana, Some(129));
        // 500 + 3 × 12 / 4
        assert_eq!(first.life, 509);
    }

    #[tag(unit)]
    #[test]
    fn a_class_unknown_to_the_game_gets_nothing_from_vitality_and_energy() {
        let unknown = Character {
            class_id: 9,
            ..amazon(vec![worn("cap", 1, &[(VITALITY, 10), (ENERGY, 10)])])
        };
        let [first, _] = of(&unknown).equipped;
        assert_eq!(
            (first.life, first.mana, first.stamina),
            (500, Some(120), Some(300))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_resistances_get_the_penalty_of_each_difficulty_within_their_bounds() {
        let items = vec![
            worn(
                "cap",
                1,
                &[
                    (FIRE_RESISTANCE, 30),
                    (COLD_RESISTANCE, 100),
                    (MAX_COLD_RESISTANCE, 10),
                ],
            ),
            worn(
                "amu",
                2,
                &[
                    (COLD_RESISTANCE, 20),
                    (LIGHTNING_RESISTANCE, 200),
                    (MAX_LIGHTNING_RESISTANCE, 30),
                    (POISON_RESISTANCE, -50),
                    (MAX_POISON_RESISTANCE, 3),
                ],
            ),
        ];
        let [first, _] = of(&amazon(items)).equipped;
        assert_eq!(
            first.resistances,
            Elements {
                fire: [30, -10, -70],
                // capped at 75 + 10
                cold: [85, 80, 20],
                // capped at 95, never more
                lightning: [95, 95, 95],
                // never below −100
                poison: [-50, -90, -100],
            }
        );
        assert_eq!(
            first.max_resistances,
            Elements {
                fire: 75,
                cold: 85,
                lightning: 95,
                poison: 78,
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn each_weapon_set_counts_its_own_hands() {
        let items = vec![
            worn("hax", 4, &[(ATTACK_SPEED, 20)]),
            worn("hax", 11, &[(CAST_RATE, 30)]),
        ];
        let [first, second] = of(&amazon(items)).equipped;
        assert_eq!((first.attack_speed, first.cast_rate), (20, 0));
        assert_eq!((second.attack_speed, second.cast_rate), (0, 30));
    }

    /// The Amazon of [`amazon`] with a desert mercenary of act 2 in Hell (type 34) of level 94
    /// wearing `merc_items`, and herself `items`.
    fn hiring(merc_items: Vec<Item>, items: Vec<Item>) -> Character {
        Character {
            has_mercenary: true,
            mercenary_type: Some(34),
            mercenary_experience: Some(110_609_912),
            merc_items,
            ..amazon(items)
        }
    }

    /// The statistics of the naked mercenary of [`hiring`]: `hireling.txt` at level 94.
    fn naked_mercenary() -> StatValues {
        StatValues {
            strength: 206,
            dexterity: 167,
            vitality: None,
            energy: None,
            life: 2190,
            mana: None,
            stamina: None,
            // 161, capped at 75
            resistances: Elements {
                fire: [75, 75, 61],
                cold: [75, 75, 61],
                lightning: [75, 75, 61],
                poison: [75, 75, 61],
            },
            ..naked()
        }
    }

    #[tag(unit)]
    #[test]
    fn a_mercenary_has_the_values_of_its_type_and_level_then_those_of_its_items() {
        let merc_items = vec![worn(
            "cap",
            1,
            &[
                (STRENGTH, 5),
                (VITALITY, 10),
                (ENERGY, 10),
                (LIFE, 20),
                (LIFE_PERCENT, 10),
                (MANA, 10),
                (FIRE_RESISTANCE, 10),
                (MAGIC_FIND, 25),
            ],
        )];
        let items = vec![worn("amu", 2, &[(STRENGTH, 50)])];
        let statistics = mercenary_statistics(GameKind::Warlock, &hiring(merc_items, items))
            .expect("a known mercenary");
        assert_eq!(statistics.level, 94);
        assert_eq!(statistics.base, naked_mercenary());
        assert_eq!(
            statistics.equipped,
            StatValues {
                strength: 211,
                // 2190 + 20 + 10 % of these 2210; the vitality gives no life to a mercenary
                life: 2431,
                resistances: Elements {
                    fire: [75, 75, 71],
                    ..naked_mercenary().resistances
                },
                magic_find: 25,
                ..naked_mercenary()
            }
        );
    }

    /// The reference character `bytes` (`backend/testdata/saves/`).
    fn reference(bytes: &[u8]) -> Character {
        d2r_save::character::read_d2s(bytes).expect("a reference save")
    }

    /// Resistances fire, cold, lightning and poison of the three difficulties.
    fn resistances(
        fire: [i32; 3],
        cold: [i32; 3],
        lightning: [i32; 3],
        poison: [i32; 3],
    ) -> Elements<[i32; 3]> {
        Elements {
            fire,
            cold,
            lightning,
            poison,
        }
    }

    /// The base resistances of a character who read the three scrolls of Anya's quest: +30
    /// in every difficulty.
    fn three_scrolls() -> Elements<[i32; 3]> {
        resistances(
            [30, -10, -70],
            [30, -10, -70],
            [30, -10, -70],
            [30, -10, -70],
        )
    }

    #[tag(unit)]
    #[test]
    fn each_anya_scroll_read_raises_the_resistances_by_10_in_every_difficulty() {
        let character = Character {
            anya_scrolls: [true, false, true],
            ..amazon(vec![worn(
                "cap",
                1,
                &[(FIRE_RESISTANCE, 30), (COLD_RESISTANCE, 100)],
            )])
        };
        let statistics = of(&character);
        // the scrolls of Normal and of Hell: +20 in every difficulty
        let two_scrolls = resistances(
            [20, -20, -80],
            [20, -20, -80],
            [20, -20, -80],
            [20, -20, -80],
        );
        assert_eq!(
            statistics.base,
            StatValues {
                resistances: two_scrolls,
                ..naked()
            }
        );
        let [first, _] = statistics.equipped;
        assert_eq!(
            first,
            StatValues {
                // still capped at 75: the scrolls do not raise the maximum
                resistances: Elements {
                    fire: [50, 10, -50],
                    cold: [75, 75, 20],
                    ..two_scrolls
                },
                ..naked()
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_anya_scrolls_of_the_character_give_nothing_to_its_mercenary() {
        let character = Character {
            anya_scrolls: [true; 3],
            ..hiring(vec![], vec![])
        };
        let statistics =
            mercenary_statistics(GameKind::Warlock, &character).expect("a known mercenary");
        assert_eq!(statistics.base, naked_mercenary());
        let breakdown =
            mercenary_breakdown(GameKind::Warlock, &character).expect("a known mercenary");
        assert_eq!(
            breakdown.resistances.fire[2],
            detail(&[(Source::Base, 161), (Source::Penalty, -100)])
        );
    }

    /// Ilda, Sorceress of level 91 with the three scrolls of Anya's quest read: the
    /// resistances the game shows in Hell.
    #[tag(integration)]
    #[test]
    fn resistances_of_the_reference_sorceress() {
        let ilda = reference(include_bytes!("../../../testdata/saves/Ilda.d2s"));
        let statistics = of(&ilda);
        assert_eq!(statistics.base.resistances, three_scrolls());
        let [first, _] = statistics.equipped;
        assert_eq!(
            first.resistances.map(|values| values[2]),
            Elements {
                fire: 64,
                cold: 75,
                lightning: 75,
                poison: 75,
            }
        );
    }

    /// Checked in the game, in the three difficulties: Baltazar, who read the three scrolls of
    /// resistance, with 15 to the fire and to the lightning from his items. Clood read them too.
    /// No item gives him cold nor poison resistance.
    #[tag(integration)]
    #[test]
    fn the_resistances_of_the_reference_paladins_are_those_of_the_game() {
        let baltazar = reference(include_bytes!("../../../testdata/saves/Baltazar.d2s"));
        let [first, _] = of(&baltazar).equipped;
        assert_eq!(
            first.resistances,
            resistances([45, 5, -55], [30, -10, -70], [45, 5, -55], [30, -10, -70])
        );
        let clood = reference(include_bytes!("../../../testdata/saves/Clood.d2s"));
        let [first, _] = of(&clood).equipped;
        assert_eq!(first.resistances.lightning[1], 1);
        assert_eq!(first.resistances.cold[..2], [30, -10]);
        assert_eq!(first.resistances.poison[..2], [30, -10]);
    }

    /// Checked in the game: Picsou has 142 of mana with the weapon set I. Each Suicide Branch of the
    /// set II gives 10 % of his base mana and of the 40 points of his Raven Frost, not of what the
    /// energy of his items gives: 154 with one, 166 with two.
    #[tag(integration)]
    #[test]
    fn the_percent_of_the_mana_counts_the_points_of_the_items() {
        let mut picsou = reference(include_bytes!("../../../testdata/saves/Picsou.d2s"));
        let mana = |character: &Character| of(character).equipped.map(|values| values.mana);
        assert_eq!(mana(&picsou), [Some(142), Some(166)]);
        let [_, second] = character_breakdown(GameKind::Warlock, &picsou);
        let percent = second.mana.expect("a mana").into_iter();
        let percent: Vec<i64> = percent
            .filter(|part| part.source == Source::Percent)
            .map(|part| part.value)
            .collect();
        assert_eq!(percent, [24]);
        picsou.items.retain(|item| item.body_location != 12);
        assert_eq!(mana(&picsou), [Some(142), Some(154)]);
    }

    /// Checked in the game: Eikrud, Warlock of level 96 (3 life per vitality), of life 1649 in his
    /// save. His 5 % raise the 47 points of a ring and of a charm too, not what the vitality nor
    /// the level gives: 2188 with the weapon set I and 2110 with the weapon set II.
    #[tag(unit)]
    #[test]
    fn the_percent_of_the_life_counts_the_points_of_the_items() {
        let items = vec![
            worn("cap", 1, &[(VITALITY, 2), (LIFE_PER_LEVEL, 12)]),
            worn("amu", 2, &[(VITALITY, 5 + 18 + 15)]),
            worn("qui", 3, &[(LIFE_PERCENT, 5)]),
            worn("rin", 7, &[(LIFE, 5 + 42)]),
            worn("buc", 5, &[(LIFE_PER_LEVEL, 12)]),
            worn("buc", 12, &[(VITALITY, 22)]),
        ];
        let eikrud = Character {
            class_id: 7,
            level: 96,
            max_life: 1649 * FIXED_POINT,
            ..amazon(items)
        };
        assert_eq!(of(&eikrud).equipped.map(|values| values.life), [2188, 2110]);
        let percents = character_breakdown(GameKind::Warlock, &eikrud).map(|breakdown| {
            let lines = breakdown.life.into_iter();
            let percent = lines.filter(|part| part.source == Source::Percent);
            percent.map(|part| part.value).collect::<Vec<_>>()
        });
        assert_eq!(percents, [[84], [84]]);
    }

    /// Eikar, Warlock of level 95 (`charstats.txt`: 3 life, 1 stamina and 2 mana per point).
    #[tag(integration)]
    #[test]
    fn statistics_of_the_reference_warlock() {
        let eikar = reference(include_bytes!("../../../testdata/saves/Eikar.d2s"));
        let statistics = of(&eikar);
        assert_eq!(
            (
                statistics.unused_stat_points,
                statistics.unused_skill_points
            ),
            (0, 0)
        );
        let base = StatValues {
            strength: 47,
            dexterity: 20,
            vitality: Some(478),
            energy: Some(20),
            life: 1662,
            mana: Some(161),
            stamina: Some(633),
            resistances: three_scrolls(),
            ..naked()
        };
        assert_eq!(statistics.base, base);
        let [first, second] = statistics.equipped;
        // as the game shows them in Hell with the weapon set I: Ondal's Wisdom (dexterity 37)
        // and Sandstorm Trek (strength 81) are worn but beyond him, so they give nothing
        assert_eq!(
            first,
            StatValues {
                strength: 54,
                dexterity: 27,
                vitality: Some(503),
                energy: Some(27),
                life: 1897,
                mana: Some(325),
                // 633 + 25 vitality
                stamina: Some(658),
                resistances: resistances([75, 42, -18], [75, 75, 46], [75, 75, 32], [75, 70, 10]),
                cast_rate: 85,
                magic_find: 111,
                gold_find: 156,
                damage_reduced_percent: 10,
                magic_damage_reduced: 2,
                ..base.clone()
            }
        );
        assert_eq!(
            second,
            StatValues {
                strength: 54,
                dexterity: 27,
                vitality: Some(485),
                energy: Some(27),
                life: 1843,
                mana: Some(325),
                stamina: Some(640),
                resistances: resistances([41, 1, -59], [75, 65, 5], [75, 51, -9], [69, 29, -31]),
                cast_rate: 60,
                magic_find: 111,
                gold_find: 156,
                damage_reduced_percent: 10,
                magic_damage_reduced: 2,
                ..base
            }
        );
    }

    /// Lydia, Amazon of level 94 (`charstats.txt`: 3 life, 1 stamina and 1.5 mana per point).
    #[tag(integration)]
    #[test]
    fn statistics_of_the_reference_amazon() {
        let lydia = reference(include_bytes!("../../../testdata/saves/Lydia.d2s"));
        let statistics = of(&lydia);
        assert_eq!(
            (
                statistics.unused_stat_points,
                statistics.unused_skill_points
            ),
            (0, 0)
        );
        let base = StatValues {
            strength: 29,
            dexterity: 123,
            vitality: Some(393),
            energy: Some(15),
            life: 1415,
            mana: Some(154),
            stamina: Some(550),
            resistances: three_scrolls(),
            ..naked()
        };
        assert_eq!(statistics.base, base);
        let [first, second] = statistics.equipped;
        assert_eq!(
            first,
            StatValues {
                strength: 32,
                dexterity: 159,
                life: 1450,
                mana: Some(194),
                stamina: Some(555),
                resistances: resistances([51, 11, -49], [38, -2, -62], [75, 52, -8], [68, 28, -32]),
                // Ice (strength 87, dexterity 187) and the War Gauntlets (strength 110) are
                // worn but beyond her: neither their attack speed nor the gold find of Ice
                attack_speed: 20,
                run_walk: 20,
                magic_find: 36,
                gold_find: 92,
                ..base.clone()
            }
        );
        // Wizardspike (strength 38) and the Lidless Wall (strength 58) are beyond her too:
        // the weapon set II gives what the set I does
        assert_eq!(second, first);
    }

    /// Ilda, Sorceress of level 91, as the game shows her in Hell with the weapon set I
    /// (`charstats.txt`: 2 life, 1 stamina and 2 mana per point). Her Sandstorm Trek gives
    /// "+91 Maximum Stamina (Based on Character Level)" (`item_stamina_perlevel`), which the
    /// game does not add: 515 is her 483 of the save and her 32 points of vitality of items.
    #[tag(integration)]
    #[test]
    fn statistics_of_the_reference_sorceress_as_the_game_shows_them() {
        let ilda = reference(include_bytes!("../../../testdata/saves/Ilda.d2s"));
        let [first, _] = of(&ilda).equipped;
        let shown = |values: &StatValues| {
            (
                (
                    values.strength,
                    values.dexterity,
                    values.vitality,
                    values.energy,
                ),
                (values.life, values.mana, values.stamina),
                (values.cast_rate, values.hit_recovery, values.run_walk),
                (values.magic_find, values.magic_damage_reduced),
            )
        };
        assert_eq!(
            shown(&first),
            (
                (167, 45, Some(361), Some(45)),
                (1229, Some(525), Some(515)),
                (106, 105, 20),
                (220, 15),
            )
        );
    }

    /// The mercenaries of Eikar and Lydia: desert mercenaries of act 2 of level 94 (types 34
    /// and 11), who wear nothing in the reference saves.
    #[tag(integration)]
    #[test]
    fn statistics_of_the_reference_mercenaries() {
        for bytes in [
            &include_bytes!("../../../testdata/saves/Eikar.d2s")[..],
            &include_bytes!("../../../testdata/saves/Lydia.d2s")[..],
        ] {
            let statistics = mercenary_statistics(GameKind::Warlock, &reference(bytes))
                .expect("a known mercenary");
            assert_eq!(statistics.base, naked_mercenary());
            assert_eq!(statistics.equipped, naked_mercenary());
        }
    }

    #[tag(unit)]
    #[test]
    fn a_character_without_a_mercenary_has_no_mercenary_statistics() {
        assert_eq!(
            mercenary_statistics(GameKind::Warlock, &amazon(vec![])),
            None
        );
    }

    /// The parts `lines` of a statistic.
    fn detail(lines: &[(Source, i64)]) -> Detail {
        lines
            .iter()
            .map(|(source, value)| Contribution {
                source: source.clone(),
                value: *value,
            })
            .collect()
    }

    /// The parts of the statistics of `character` with the weapon set I.
    fn first_breakdown(character: &Character) -> Breakdown {
        let [first, _] = character_breakdown(GameKind::Warlock, character);
        first
    }

    #[tag(unit)]
    #[test]
    fn an_attribute_or_a_bonus_is_its_base_then_each_item_that_shares_the_missing_point() {
        // at level 50: 3/8 strength per level, 18.75 by item, 37.5 for the two
        let items = vec![
            worn("amu", 2, &[(STRENGTH_PER_LEVEL, 3), (MAGIC_FIND, 30)]),
            worn("cap", 1, &[(STRENGTH, 10), (STRENGTH_PER_LEVEL, 3)]),
        ];
        let breakdown = first_breakdown(&amazon(items));
        assert_eq!(
            breakdown.strength,
            detail(&[
                (Source::Base, 82),
                (Source::Item { index: 1 }, 29),
                (Source::Item { index: 0 }, 18),
            ])
        );
        assert_eq!(breakdown.dexterity, detail(&[(Source::Base, 40)]));
        assert_eq!(breakdown.vitality, Some(detail(&[(Source::Base, 60)])));
        assert_eq!(
            breakdown.magic_find,
            detail(&[(Source::Item { index: 0 }, 30)])
        );
        assert_eq!(breakdown.attack_speed, detail(&[]));
    }

    #[tag(unit)]
    #[test]
    fn life_mana_and_stamina_are_the_base_then_each_item_with_its_attribute_then_the_percent() {
        // an Amazon: 12 / 4 life and 4 / 4 stamina per vitality, 6 / 4 mana per energy
        let items = vec![
            worn("cap", 1, &[(VITALITY, 10), (LIFE, 25), (LIFE_PERCENT, 10)]),
            worn("amu", 2, &[(MANA, 20), (MANA_PERCENT, 10), (STAMINA, 15)]),
        ];
        let breakdown = first_breakdown(&amazon(items));
        assert_eq!(
            breakdown.life,
            detail(&[
                (Source::Base, 500),
                (Source::Item { index: 0 }, 55),
                (Source::Percent, 52),
            ])
        );
        assert_eq!(
            breakdown.mana,
            Some(detail(&[
                (Source::Base, 120),
                (Source::Item { index: 1 }, 20),
                (Source::Percent, 14),
            ]))
        );
        assert_eq!(
            breakdown.stamina,
            Some(detail(&[
                (Source::Base, 300),
                (Source::Item { index: 0 }, 10),
                (Source::Item { index: 1 }, 15),
            ]))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_stamina_per_level_raises_neither_the_stamina_nor_its_parts() {
        // at level 50, 8/8 stamina per level would be 50
        let character = amazon(vec![worn(
            "lbt",
            9,
            &[(VITALITY, 10), (STAMINA_PER_LEVEL, 8)],
        )]);
        let [first, _] = of(&character).equipped;
        assert_eq!(first.stamina, Some(310));
        assert_eq!(
            first_breakdown(&character).stamina,
            Some(detail(&[
                (Source::Base, 300),
                (Source::Item { index: 0 }, 10)
            ]))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_quarters_the_percent_and_the_fraction_of_the_base_share_the_missing_point() {
        // an Assassin: 7 / 4 mana per energy, 5 / 4 stamina per vitality
        let assassin = Character {
            class_id: 6,
            max_mana: 125 * FIXED_POINT,
            ..amazon(vec![worn(
                "cap",
                1,
                &[(VITALITY, 3), (ENERGY, 1), (MANA_PERCENT, 2)],
            )])
        };
        let breakdown = first_breakdown(&assassin);
        // 125 + 1.75 + 2.5: 129.25. The largest decimals are those of the item
        assert_eq!(
            breakdown.mana,
            Some(detail(&[
                (Source::Base, 125),
                (Source::Item { index: 0 }, 2),
                (Source::Percent, 2),
            ]))
        );
        // 125.875 + 1.75 + 2.51: 130.13
        let fraction = Character {
            max_mana: 125 * FIXED_POINT + 224,
            ..assassin
        };
        assert_eq!(
            first_breakdown(&fraction).mana,
            Some(detail(&[
                (Source::Base, 126),
                (Source::Item { index: 0 }, 2),
                (Source::Percent, 2),
            ]))
        );
        // 300 + 3.75
        assert_eq!(
            breakdown.stamina,
            Some(detail(&[
                (Source::Base, 300),
                (Source::Item { index: 0 }, 3)
            ]))
        );
    }

    /// At level 50: 2/8 vitality per level, 12.5 by item, 25 for the two. At 3 life per point, each
    /// item gives 37.5 and not the 39 and 36 of 13 and 12 points.
    #[tag(unit)]
    #[test]
    fn the_life_of_a_vitality_per_level_is_shared_once_when_it_gives_the_life() {
        let character = amazon(vec![
            worn("cap", 1, &[(VITALITY_PER_LEVEL, 2)]),
            worn("amu", 2, &[(VITALITY_PER_LEVEL, 2)]),
        ]);
        assert_eq!(
            first_breakdown(&character).life,
            detail(&[
                (Source::Base, 500),
                (Source::Item { index: 0 }, 38),
                (Source::Item { index: 1 }, 37),
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_life_of_a_vitality_per_level_follows_the_points_of_the_vitality() {
        // at level 50: 3/8 vitality per level, 18.75 by item, 37 for the two; 3 life per point
        let items = vec![
            worn("cap", 1, &[(VITALITY_PER_LEVEL, 3)]),
            worn("amu", 2, &[(VITALITY_PER_LEVEL, 3)]),
        ];
        let character = amazon(items);
        let breakdown = first_breakdown(&character);
        let lines = |base, first, second| {
            detail(&[
                (Source::Base, base),
                (Source::Item { index: 0 }, first),
                (Source::Item { index: 1 }, second),
            ])
        };
        assert_eq!(breakdown.vitality, Some(lines(60, 19, 18)));
        assert_eq!(breakdown.life, lines(500, 57, 54));
        assert_eq!(of(&character).equipped[0].life, 611);
    }

    #[tag(unit)]
    #[test]
    fn a_resistance_is_each_item_then_the_penalty_then_the_cap() {
        let items = vec![
            worn(
                "cap",
                1,
                &[
                    (FIRE_RESISTANCE, 30),
                    (COLD_RESISTANCE, 100),
                    (MAX_COLD_RESISTANCE, 10),
                ],
            ),
            worn(
                "amu",
                2,
                &[
                    (COLD_RESISTANCE, 20),
                    (LIGHTNING_RESISTANCE, 200),
                    (MAX_LIGHTNING_RESISTANCE, 30),
                    (POISON_RESISTANCE, -50),
                    (MAX_POISON_RESISTANCE, 3),
                ],
            ),
        ];
        let breakdown = first_breakdown(&amazon(items));
        let (cap, amulet) = (Source::Item { index: 0 }, Source::Item { index: 1 });
        assert_eq!(
            breakdown.resistances,
            Elements {
                fire: [
                    detail(&[(cap.clone(), 30)]),
                    detail(&[(cap.clone(), 30), (Source::Penalty, -40)]),
                    detail(&[(cap.clone(), 30), (Source::Penalty, -100)]),
                ],
                // capped at 75 + 10
                cold: [
                    detail(&[(cap.clone(), 100), (amulet.clone(), 20), (Source::Cap, -35)]),
                    detail(&[
                        (cap.clone(), 100),
                        (amulet.clone(), 20),
                        (Source::Penalty, -40)
                    ]),
                    detail(&[
                        (cap.clone(), 100),
                        (amulet.clone(), 20),
                        (Source::Penalty, -100)
                    ]),
                ],
                // capped at 95
                lightning: [
                    detail(&[(amulet.clone(), 200), (Source::Cap, -105)]),
                    detail(&[
                        (amulet.clone(), 200),
                        (Source::Penalty, -40),
                        (Source::Cap, -65),
                    ]),
                    detail(&[
                        (amulet.clone(), 200),
                        (Source::Penalty, -100),
                        (Source::Cap, -5),
                    ]),
                ],
                // never below −100
                poison: [
                    detail(&[(amulet.clone(), -50)]),
                    detail(&[(amulet.clone(), -50), (Source::Penalty, -40)]),
                    detail(&[
                        (amulet.clone(), -50),
                        (Source::Penalty, -100),
                        (Source::Cap, 50),
                    ]),
                ],
            }
        );
        assert_eq!(
            breakdown.max_resistances,
            Elements {
                fire: detail(&[(Source::Base, 75)]),
                cold: detail(&[(Source::Base, 75), (cap, 10)]),
                lightning: detail(&[(Source::Base, 75), (amulet.clone(), 30), (Source::Cap, -10)]),
                poison: detail(&[(Source::Base, 75), (amulet, 3)]),
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_missing_point_of_a_resistance_is_shared_before_its_penalty() {
        // at level 50: 3/8 fire resistance per level, 18.75 by item, 37.5 for the two
        let items = vec![
            worn("cap", 1, &[(FIRE_RESISTANCE_PER_LEVEL, 3)]),
            worn("amu", 2, &[(FIRE_RESISTANCE_PER_LEVEL, 3)]),
        ];
        let breakdown = first_breakdown(&amazon(items));
        let items = [
            (Source::Item { index: 0 }, 19),
            (Source::Item { index: 1 }, 18),
        ];
        assert_eq!(
            breakdown.resistances.fire[1],
            detail(&[items[0].clone(), items[1].clone(), (Source::Penalty, -40),])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_anya_scrolls_are_a_quest_part_after_the_base_and_before_the_items() {
        let character = Character {
            anya_scrolls: [false, true, true],
            ..amazon(vec![worn(
                "cap",
                1,
                &[(FIRE_RESISTANCE, 30), (MAX_FIRE_RESISTANCE, 5)],
            )])
        };
        let breakdown = first_breakdown(&character);
        let cap = Source::Item { index: 0 };
        assert_eq!(
            breakdown.resistances.fire,
            [
                // the scrolls of Nightmare and of Hell count in Normal too
                detail(&[(Source::Quest, 20), (cap.clone(), 30)]),
                detail(&[
                    (Source::Quest, 20),
                    (cap.clone(), 30),
                    (Source::Penalty, -40)
                ]),
                detail(&[
                    (Source::Quest, 20),
                    (cap.clone(), 30),
                    (Source::Penalty, -100)
                ]),
            ]
        );
        assert_eq!(
            breakdown.resistances.cold[2],
            detail(&[(Source::Quest, 20), (Source::Penalty, -100)])
        );
        // the scrolls do not raise the maximum resistances
        assert_eq!(
            breakdown.max_resistances.fire,
            detail(&[(Source::Base, 75), (cap, 5)])
        );
    }

    #[tag(unit)]
    #[test]
    fn without_a_scroll_read_there_is_no_quest_part() {
        assert_eq!(
            first_breakdown(&amazon(vec![])).resistances.fire[2],
            detail(&[(Source::Penalty, -100)])
        );
    }

    #[tag(unit)]
    #[test]
    fn the_parts_of_a_mercenary_are_its_base_then_its_items() {
        let merc_items = vec![worn(
            "cap",
            1,
            &[
                (STRENGTH, 5),
                (VITALITY, 10),
                (ENERGY, 10),
                (LIFE, 20),
                (LIFE_PERCENT, 10),
                (MANA, 10),
                (FIRE_RESISTANCE, 10),
                (MAGIC_FIND, 25),
            ],
        )];
        let items = vec![worn("amu", 2, &[(STRENGTH, 50)])];
        let breakdown = mercenary_breakdown(GameKind::Warlock, &hiring(merc_items, items))
            .expect("a known mercenary");
        let cap = Source::Item { index: 0 };
        assert_eq!(
            breakdown.strength,
            detail(&[(Source::Base, 206), (cap.clone(), 5)])
        );
        assert_eq!(
            (
                breakdown.vitality,
                breakdown.energy,
                breakdown.mana,
                breakdown.stamina
            ),
            (None, None, None, None)
        );
        // the vitality gives no life to a mercenary
        assert_eq!(
            breakdown.life,
            detail(&[
                (Source::Base, 2190),
                (cap.clone(), 20),
                (Source::Percent, 221)
            ])
        );
        assert_eq!(
            breakdown.resistances.fire,
            [
                detail(&[(Source::Base, 161), (cap.clone(), 10), (Source::Cap, -96)]),
                detail(&[
                    (Source::Base, 161),
                    (cap.clone(), 10),
                    (Source::Penalty, -40),
                    (Source::Cap, -56),
                ]),
                detail(&[
                    (Source::Base, 161),
                    (cap.clone(), 10),
                    (Source::Penalty, -100)
                ]),
            ]
        );
        assert_eq!(breakdown.magic_find, detail(&[(cap, 25)]));
    }

    #[tag(unit)]
    #[test]
    fn a_character_without_a_mercenary_has_no_mercenary_parts() {
        assert_eq!(
            mercenary_breakdown(GameKind::Warlock, &amazon(vec![])),
            None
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
    fn the_full_set_bonuses_are_those_of_the_tables_of_the_kind_of_game() {
        // Isenhart's Armory: 20% faster run and walk in the Expansion; 30% and 25% faster hit
        // recovery in Reign of the Warlock (patch 3.4)
        let isenhart = amazon(vec![
            set_piece("bsd", 13, 4, &[]),
            set_piece("gts", 14, 5, &[]),
            set_piece("brs", 15, 3, &[]),
            set_piece("fhl", 16, 1, &[]),
        ]);
        let values = |kind| {
            let equipped = &character_statistics(kind, &isenhart).equipped[0];
            (equipped.run_walk, equipped.hit_recovery)
        };
        assert_eq!(values(GameKind::Expansion), (20, 0));
        assert_eq!(values(GameKind::Warlock), (30, 25));
        // Angelical Raiment: +1 to all skills in Reign of the Warlock only (patch 3.3)
        let angelic = amazon(vec![
            set_piece("sbr", 50, 4, &[]),
            set_piece("rng", 51, 3, &[]),
            set_piece("rin", 52, 6, &[]),
            set_piece("amu", 53, 2, &[]),
        ]);
        let all_skills = |kind| character_totals(kind, &angelic, WeaponSet::First).get(ALL_SKILLS);
        assert_eq!(all_skills(GameKind::Expansion), 0);
        assert_eq!(all_skills(GameKind::Warlock), 1);
    }

    #[tag(unit)]
    #[test]
    fn the_own_set_bonuses_and_the_whole_sets_have_their_parts() {
        let items = vec![
            // Cathan's Seal, +10 strength with 2 pieces of Cathan's Traps
            set_piece("rin", 29, 6, &[(STRENGTH, 10)]),
            set_piece("amu", 28, 2, &[]),
            // Isenhart's Armory: +10 strength with 2 pieces
            set_piece("fhl", 16, 1, &[]),
            set_piece("brs", 15, 3, &[]),
        ];
        assert_eq!(
            first_breakdown(&amazon(items)).strength,
            detail(&[
                (Source::Base, 82),
                (Source::OwnSetBonus { index: 0 }, 10),
                (
                    Source::SetBonus {
                        set_key: "Isenhart's Armory".to_owned(),
                        pieces: 2
                    },
                    10
                ),
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn each_weapon_set_has_its_own_parts() {
        let items = vec![
            worn("hax", 4, &[(ATTACK_SPEED, 20)]),
            worn("hax", 11, &[(ATTACK_SPEED, 30)]),
        ];
        let [first, second] = character_breakdown(GameKind::Warlock, &amazon(items));
        assert_eq!(
            first.attack_speed,
            detail(&[(Source::Item { index: 0 }, 20)])
        );
        assert_eq!(
            second.attack_speed,
            detail(&[(Source::Item { index: 1 }, 30)])
        );
    }

    /// The attack speed of a weapon only acts on its hits (`damagerelated`), the cast rate does not.
    #[tag(unit)]
    #[test]
    fn with_two_weapons_the_attack_speed_counts_that_of_the_right_hand() {
        let items = vec![
            worn("hax", 5, &[(ATTACK_SPEED, 30), (CAST_RATE, 5)]),
            worn("hax", 4, &[(ATTACK_SPEED, 20), (CAST_RATE, 10)]),
            worn("lgl", 10, &[(ATTACK_SPEED, 7)]),
        ];
        let character = amazon(items);
        let [first, _] = of(&character).equipped;
        assert_eq!((first.attack_speed, first.cast_rate), (27, 15));
        let [first, _] = character_breakdown(GameKind::Warlock, &character);
        let part = |index, value| (Source::Item { index }, value);
        assert_eq!(first.attack_speed, detail(&[part(1, 20), part(2, 7)]));
        assert_eq!(first.cast_rate, detail(&[part(1, 10), part(0, 5)]));
    }

    /// The same for the two swords of a barbarian mercenary (type 38).
    #[tag(unit)]
    #[test]
    fn with_two_swords_the_attack_speed_of_a_mercenary_counts_that_of_the_right_hand() {
        let items = vec![
            worn("flc", 5, &[(ATTACK_SPEED, 30), (CAST_RATE, 5)]),
            worn("flc", 4, &[(ATTACK_SPEED, 20), (CAST_RATE, 10)]),
        ];
        let character = Character {
            mercenary_type: Some(38),
            ..hiring(items, vec![])
        };
        let statistics = mercenary_statistics(GameKind::Warlock, &character);
        let equipped = statistics.expect("a known mercenary").equipped;
        assert_eq!((equipped.attack_speed, equipped.cast_rate), (20, 15));
        let parts = mercenary_breakdown(GameKind::Warlock, &character).expect("a known mercenary");
        let part = |index, value| (Source::Item { index }, value);
        assert_eq!(parts.attack_speed, detail(&[part(1, 20)]));
        assert_eq!(parts.cast_rate, detail(&[part(1, 10), part(0, 5)]));
    }

    /// The sum of the parts `detail`, after checking that none is 0.
    fn sum(detail: &Detail) -> i64 {
        assert!(detail.iter().all(|part| part.value != 0), "{detail:?}");
        detail.iter().map(|part| part.value).sum()
    }

    /// Each statistic of `values` with the sum of its parts in `breakdown`, by name.
    fn sums_and_values(breakdown: &Breakdown, values: &StatValues) -> Vec<(String, i64, i64)> {
        let optional = |detail: &Option<Detail>| detail.as_ref().map(sum);
        let mut pairs = vec![
            (
                "strength",
                Some(sum(&breakdown.strength)),
                Some(values.strength),
            ),
            (
                "dexterity",
                Some(sum(&breakdown.dexterity)),
                Some(values.dexterity),
            ),
            ("vitality", optional(&breakdown.vitality), values.vitality),
            ("energy", optional(&breakdown.energy), values.energy),
            ("life", Some(sum(&breakdown.life)), Some(values.life)),
            ("mana", optional(&breakdown.mana), values.mana),
            ("stamina", optional(&breakdown.stamina), values.stamina),
        ]
        .into_iter()
        .map(|(name, sum, value)| (name.to_owned(), sum.unwrap_or(-1), value.unwrap_or(-1)))
        .collect::<Vec<_>>();
        let elements = |name: &str, detail: Elements<i64>, value: Elements<i64>| {
            let pairs = detail.zip(value);
            [
                (format!("{name} fire"), pairs.fire),
                (format!("{name} cold"), pairs.cold),
                (format!("{name} lightning"), pairs.lightning),
                (format!("{name} poison"), pairs.poison),
            ]
            .map(|(name, (sum, value))| (name, sum, value))
        };
        for difficulty in 0..3 {
            pairs.extend(elements(
                &format!("resistance {difficulty}"),
                breakdown
                    .resistances
                    .clone()
                    .map(|details| sum(&details[difficulty])),
                values
                    .resistances
                    .map(|values| i64::from(values[difficulty])),
            ));
        }
        pairs.extend(elements(
            "maximum resistance",
            breakdown.max_resistances.clone().map(|detail| sum(&detail)),
            values.max_resistances,
        ));
        let bonuses = [
            ("attack speed", &breakdown.attack_speed, values.attack_speed),
            ("cast rate", &breakdown.cast_rate, values.cast_rate),
            ("hit recovery", &breakdown.hit_recovery, values.hit_recovery),
            ("run/walk", &breakdown.run_walk, values.run_walk),
            ("block rate", &breakdown.block_rate, values.block_rate),
            ("magic find", &breakdown.magic_find, values.magic_find),
            ("gold find", &breakdown.gold_find, values.gold_find),
            (
                "damage reduced",
                &breakdown.damage_reduced,
                values.damage_reduced,
            ),
            (
                "damage reduced percent",
                &breakdown.damage_reduced_percent,
                values.damage_reduced_percent,
            ),
            (
                "magic damage reduced",
                &breakdown.magic_damage_reduced,
                values.magic_damage_reduced,
            ),
        ];
        pairs.extend(bonuses.map(|(name, detail, value)| (name.to_owned(), sum(detail), value)));
        pairs
    }

    #[tag(integration)]
    #[test]
    fn the_parts_add_up_to_every_statistic_of_the_reference_saves() {
        let saves: [&[u8]; 12] = [
            include_bytes!("../../../testdata/saves/Baltazar.d2s"),
            include_bytes!("../../../testdata/saves/Clood.d2s"),
            include_bytes!("../../../testdata/saves/Eikar.d2s"),
            include_bytes!("../../../testdata/saves/Ilda.d2s"),
            include_bytes!("../../../testdata/saves/Lydia.d2s"),
            include_bytes!("../../../testdata/saves/Mule-OneHand.d2s"),
            include_bytes!("../../../testdata/saves/MuleItemIII.d2s"),
            include_bytes!("../../../testdata/saves/MuleItemV.d2s"),
            include_bytes!("../../../testdata/saves/MuleItemVI.d2s"),
            include_bytes!("../../../testdata/saves/Picsou.d2s"),
            include_bytes!("../../../testdata/saves/Qarom.d2s"),
            include_bytes!("../../../testdata/saves/TotoI.d2s"),
        ];
        let kind = GameKind::Warlock;
        for bytes in saves {
            let character = reference(bytes);
            let statistics = character_statistics(kind, &character);
            let breakdowns = character_breakdown(kind, &character);
            for (breakdown, values) in breakdowns.iter().zip(&statistics.equipped) {
                for (name, sum, value) in sums_and_values(breakdown, values) {
                    assert_eq!(sum, value, "{} {name}", character.name);
                }
            }
            let mercenary = mercenary_statistics(kind, &character).map(|stats| stats.equipped);
            let breakdown = mercenary_breakdown(kind, &character);
            assert_eq!(
                mercenary.is_some(),
                breakdown.is_some(),
                "{}",
                character.name
            );
            for (breakdown, values) in breakdown.iter().zip(&mercenary) {
                for (name, sum, value) in sums_and_values(breakdown, values) {
                    assert_eq!(sum, value, "mercenary of {} {name}", character.name);
                }
            }
        }
    }

    /// Item of base `code` worn on the slot `slot`, with `stats`: identifier, parameter
    /// (layer) and value.
    fn worn_with_parameters(code: &str, slot: u8, stats: &[(i32, i32, i32)]) -> Item {
        Item {
            stats: stats
                .iter()
                .map(|&(id, layer, value)| ItemStat { id, layer, value })
                .collect(),
            ..worn(code, slot, &[])
        }
    }

    /// The level of the variant skill of the mercenary of `character`.
    fn variant_skill_level(character: &Character) -> Option<SkillLevel> {
        mercenary_variant_skill_level(
            GameKind::Warlock,
            SkillsAndClasses::game(GameKind::Warlock),
            character,
        )
    }

    #[tag(unit)]
    #[test]
    fn the_skills_of_the_game_are_those_of_the_tests() {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        let id = |name| skills.skill_named(name).map(|skill| skill.id);
        assert_eq!(id("Holy Freeze"), Some(HOLY_FREEZE));
        assert_eq!(id("Might"), Some(MIGHT));
    }

    #[tag(unit)]
    #[test]
    fn a_naked_mercenary_has_the_base_level_of_its_variant_skill() {
        assert_eq!(
            variant_skill_level(&hiring(vec![], vec![])),
            Some(SkillLevel {
                base: 16,
                with_items: 16,
                detail: detail(&[(Source::Base, 16)]),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn all_skills_and_its_own_skill_raise_the_variant_skill_level_by_source() {
        let merc_items = vec![
            // +2 to all skills, +3 to Holy Freeze
            worn_with_parameters("cap", 1, &[(ALL_SKILLS, 0, 2), (SKILL, HOLY_FREEZE, 3)]),
            // +4 to Might, another skill: nothing
            worn_with_parameters("brs", 3, &[(SKILL, MIGHT, 4)]),
            // the bonuses of a class, of a tree and of a single class skill do not count for
            // a mercenary
            worn_with_parameters(
                "spr",
                4,
                &[
                    (CLASS_SKILLS, 3, 2),
                    (SKILL_TREE, 25, 3),
                    (SINGLE_SKILL, HOLY_FREEZE, 1),
                ],
            ),
            // +1 to Holy Freeze
            worn_with_parameters("lbt", 9, &[(SKILL, HOLY_FREEZE, 1)]),
        ];
        // the skills of the character do not count
        let items = vec![worn_with_parameters("amu", 2, &[(ALL_SKILLS, 0, 2)])];
        assert_eq!(
            variant_skill_level(&hiring(merc_items, items)),
            Some(SkillLevel {
                base: 16,
                with_items: 22,
                detail: detail(&[
                    (Source::Base, 16),
                    (Source::Item { index: 0 }, 5),
                    (Source::Item { index: 3 }, 1),
                ]),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_set_bonuses_raise_the_variant_skill_level() {
        let merc_items = vec![
            // Cathan's Seal, +1 to all skills with 2 pieces of Cathan's Traps
            set_piece("rin", 29, 6, &[(ALL_SKILLS, 1)]),
            set_piece("amu", 28, 2, &[]),
            // Hwanin's Majesty, +2 to all skills with its four pieces
            set_piece("xrn", 108, 1, &[]),
            set_piece("xcl", 109, 3, &[]),
            set_piece("mbl", 110, 8, &[]),
            set_piece("9vo", 111, 4, &[]),
        ];
        let level = variant_skill_level(&hiring(merc_items, vec![])).expect("a known mercenary");
        assert_eq!(level.with_items, 19);
        assert_eq!(
            level.detail,
            detail(&[
                (Source::Base, 16),
                (Source::OwnSetBonus { index: 0 }, 1),
                (
                    Source::SetBonus {
                        set_key: "Hwanin's Majesty".to_owned(),
                        pieces: 4
                    },
                    2
                ),
            ])
        );
        assert_eq!(sum(&level.detail), level.with_items);
    }

    #[tag(unit)]
    #[test]
    fn without_a_mercenary_or_a_variant_skill_there_is_no_variant_skill_level() {
        assert_eq!(variant_skill_level(&amazon(vec![])), None);
        // skills that do not know Holy Freeze
        let skills = SkillsAndClasses::parse("skill\t*Id\tcharclass\nMight\t98\tpal\n", "", "");
        assert_eq!(
            mercenary_variant_skill_level(GameKind::Warlock, &skills, &hiring(vec![], vec![])),
            None
        );
    }

    /// Eikar's mercenary (Holy Freeze in Hell, level 94: 16) and Lydia's (Might, level 94:
    /// 15 + 19 × 8 / 32) wear nothing that raises it; Ilda's (Prayer in Hell, level 90: 18)
    /// wears a helm with +2 to all skills.
    #[tag(integration)]
    #[test]
    fn variant_skill_levels_of_the_reference_mercenaries() {
        let level = |bytes: &[u8]| {
            variant_skill_level(&reference(bytes))
                .map(|level| (level.base, level.with_items, level.detail))
        };
        assert_eq!(
            level(include_bytes!("../../../testdata/saves/Eikar.d2s")),
            Some((16, 16, detail(&[(Source::Base, 16)])))
        );
        assert_eq!(
            level(include_bytes!("../../../testdata/saves/Lydia.d2s")),
            Some((19, 19, detail(&[(Source::Base, 19)])))
        );
        assert_eq!(
            level(include_bytes!("../../../testdata/saves/Ilda.d2s")),
            Some((
                18,
                20,
                detail(&[(Source::Base, 18), (Source::Item { index: 0 }, 2)])
            ))
        );
    }

    /// Valhara, an Amazon of level 90: 148.5 of mana in her save, 221 points of her items and
    /// 25 of energy at 6 / 4. The game shows 407 (capture of the user).
    #[tag(integration)]
    #[test]
    fn the_mana_of_the_reference_amazon_keeps_the_fraction_of_her_save() {
        let valhara = reference(include_bytes!("../../../testdata/saves/Valhara.d2s"));
        // 148.5 and 128 in 256ths
        assert_eq!(valhara.max_mana, 148 * FIXED_POINT + 128);
        let statistics = of(&valhara);
        assert_eq!(statistics.base.mana, Some(148));
        assert_eq!(statistics.equipped[0].mana, Some(407));
    }
}
