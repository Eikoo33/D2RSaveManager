//! The damage per second of the spells whose damage lasts, as the character screen of the game
//! counts it. The tests also hold Rabies and Blood Boil, whose damage is their own alone.

use super::damage::Damage;
use super::spell_damage::Caster;
use crate::skill_formulas::FormulaLevel;

/// The number of `descdam` of a flame that its caster channels, and the hits per second of its
/// description (`enms*12/256` in `skilldesc.txt`). `ddam calc1` and `ddam calc2` are empty.
const CHANNELLED: u32 = 8;
const CHANNELLED_HITS: i64 = 12;

/// The number of `descdam` of a fire on the ground, and the hits per second of its description
/// (`enms*25*3/256`): three at each frame.
const ON_THE_GROUND: u32 = 9;
const ON_THE_GROUND_HITS: i64 = 25 * 3;

/// The number of `descdam` of a missile that the spell leaves (`descmissile1`). `ddam calc1`
/// multiplies its damage and `ddam calc2` divides it, which gives the damage per second.
const OF_A_MISSILE: u32 = 27;

/// The values of a spell whose damage lasts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastingSpell {
    /// The average damage per second, not a total over the time that it lasts.
    pub per_second: Damage,
    /// The damage of its own that the skill also deals at once, `None` for a skill that only has
    /// the damage per second. It is another value: the two do not add up.
    pub hit: Option<Damage>,
}

/// How a spell deals a damage that lasts.
#[derive(Clone, Copy)]
pub(super) enum Lasting {
    /// Its own damage hits this number of times per second.
    Hits(i64),
    /// It leaves a missile, which has another damage than its own.
    Missile,
}

impl Lasting {
    /// What the calculation `calculation` (`descdam`) counts, `None` when it is not that of a
    /// damage that lasts.
    pub(super) fn of(calculation: u32) -> Option<Lasting> {
        match calculation {
            CHANNELLED => Some(Lasting::Hits(CHANNELLED_HITS)),
            ON_THE_GROUND => Some(Lasting::Hits(ON_THE_GROUND_HITS)),
            OF_A_MISSILE => Some(Lasting::Missile),
            _ => None,
        }
    }

    /// The values of the skill `skill_id` that `caster` has at `level`, `None` when they are
    /// not calculated.
    pub(super) fn spell(
        self,
        caster: &Caster,
        skill_id: i32,
        level: FormulaLevel,
    ) -> Option<LastingSpell> {
        let (per_second, hit) = match self {
            Lasting::Hits(hits) => (caster.per_second(skill_id, level, hits)?.into(), None),
            Lasting::Missile => {
                let [per_second, hit] = caster.missile_per_second(skill_id, level)?;
                (per_second.into(), Some(hit.into()))
            }
        };
        Some(LastingSpell { per_second, hit })
    }
}

#[cfg(test)]
mod tests {
    use d2r_save::character::Character;
    use d2r_save::item::{Item, ItemStat, Mode};
    use d2r_save::txt_table::TxtTable;
    use d2r_test_tag::tag;

    use super::LastingSpell;
    use crate::game_mode::GameKind;
    use crate::missiles::Missiles;
    use crate::placement::attributes::WeaponSet;
    use crate::skills_and_classes::{SkillElement, SkillsAndClasses};
    use crate::statistics::Source;
    use crate::statistics::auras::AuraChoice;
    use crate::statistics::damage::{Damage, DamageKind, DamagePart};
    use crate::statistics::selected_skill::{
        SelectedSkill, SkillHits, SkillOptions, character_selected_skill,
    };

    /// Identifiers of statistics (`itemstatcost.txt`): `mindamage`, `maxdamage`,
    /// `passive_fire_mastery`, `passive_cold_mastery`, `passive_pois_mastery` and
    /// `passive_mag_mastery`.
    const MIN_DAMAGE: i32 = 21;
    const MAX_DAMAGE: i32 = 22;
    const FIRE_SKILL_DAMAGE: i32 = 329;
    const COLD_SKILL_DAMAGE: i32 = 331;
    const POISON_SKILL_DAMAGE: i32 = 332;
    const MAGIC_SKILL_DAMAGE: i32 = 357;

    /// The identifier of the skill `name`.
    fn id(name: &str) -> i32 {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        skills.skill_named(name).expect(name).id
    }

    /// Item of base `code` on the slot `slot`, with `stats`: identifier and value.
    fn worn(code: &str, slot: u8, stats: &[(i32, i32)]) -> Item {
        let stats = stats.iter();
        Item {
            code: code.to_owned(),
            stats: stats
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

    /// A character of the class of the skill `points[0]`, of level 90, of 100 strength and 100
    /// dexterity, with the points `points` in its skills. It holds an axe (3–6) that adds 17 to
    /// 94 of damage, and its ring has the statistics `ring`: identifier and value.
    fn character(points: &[(&str, u8)], ring: &[(i32, i32)]) -> Character {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        let class_id = skills.skill_named(points[0].0).expect("a skill").class_id;
        let class_id = u8::try_from(class_id).expect("a skill of a class");
        let ids = skills.class_skill_ids(class_id);
        let invested = |skill_id| {
            let line = points.iter().find(|(name, _)| id(name) == skill_id);
            line.map_or(0, |&(_, points)| points)
        };
        let axe = worn("hax", 4, &[(MIN_DAMAGE, 17), (MAX_DAMAGE, 94)]);
        Character {
            class_id,
            level: 90,
            strength: 100,
            dexterity: 100,
            skills: std::array::from_fn(|index| invested(ids[index])),
            items: vec![axe, worn("rin", 6, ring)],
            ..Character::default()
        }
    }

    /// What the skill `points[0]` of `character(points, ring)` gives, the same in both kinds of
    /// game for the skills of the Expansion.
    fn selected(points: &[(&str, u8)], ring: &[(i32, i32)]) -> Option<SelectedSkill> {
        let of_a_kind = |kind| {
            let (character, choice) = (character(points, ring), AuraChoice::default());
            character_selected_skill(
                kind,
                &character,
                WeaponSet::First,
                &choice,
                id(points[0].0),
                SkillOptions::default(),
            )
        };
        let selected = of_a_kind(GameKind::Warlock);
        let expansion = SkillsAndClasses::game(GameKind::Expansion);
        if expansion.skill_named(points[0].0).is_some() {
            assert_eq!(of_a_kind(GameKind::Expansion), selected, "{points:?}");
        }
        selected
    }

    /// The damages of the skill `points[0]`, `None` when it is not a spell.
    fn spell(points: &[(&str, u8)], ring: &[(i32, i32)]) -> Option<Vec<Damage>> {
        match selected(points, ring) {
            Some(SelectedSkill::Spell(damages)) => Some(damages),
            _ => None,
        }
    }

    /// The hits of the skill `points[0]`, `None` when it does not hit.
    fn hits(points: &[(&str, u8)], ring: &[(i32, i32)]) -> Option<SkillHits> {
        match selected(points, ring) {
            Some(SelectedSkill::Hits(hits)) => Some(hits),
            _ => None,
        }
    }

    /// The values of the skill `points[0]`, `None` when it is not a spell that lasts.
    fn lasting_spell(points: &[(&str, u8)], ring: &[(i32, i32)]) -> Option<LastingSpell> {
        match selected(points, ring) {
            Some(SelectedSkill::Lasting(spell)) => Some(spell),
            _ => None,
        }
    }

    /// The kind of `damage`, its minimum and its maximum. Its parts add up to it.
    fn bounds(damage: &Damage) -> (DamageKind, i64, i64) {
        let parts = damage.detail.iter();
        let sums = parts.fold((0, 0), |(min, max), part| (min + part.min, max + part.max));
        assert_eq!(sums, (damage.min, damage.max), "{damage:?}");
        (damage.kind, damage.min, damage.max)
    }

    /// Blood Boil 20, physical and fire: 10 + 7 × 8 + 8 × 10 + 4 × 12 = 194 and
    /// 20 + 7 × 10 + 8 × 12 + 4 × 18 = 258 of each.
    #[tag(unit)]
    #[test]
    fn blood_boil_deals_a_physical_damage_and_a_fire_damage_that_take_nothing_from_the_weapon() {
        // Engorge 5 and Blood Oath 10, 20 % per point: 100 % of the physical damage and 200 %
        // of the fire, then 10 % of the ring: 640.2 and 851.4
        let points = [("Blood Boil", 20), ("Engorge", 5), ("Blood Oath", 10)];
        let damages = spell(&points, &[(FIRE_SKILL_DAMAGE, 10)]).expect("a spell");
        assert_eq!(
            damages.iter().map(bounds).collect::<Vec<_>>(),
            [
                (DamageKind::Physical, 388, 516),
                (DamageKind::Fire, 640, 851)
            ]
        );
    }

    /// Rabies 20: 6 + 7 × 4 + 8 × 5 + 4 × 7 = 102 and 14 + 7 × 4 + 8 × 5 + 4 × 7 = 110,
    /// HitShift 3: 816 and 880 256ths per frame, over 100 + 19 × 10 = 290 frames.
    #[tag(unit)]
    #[test]
    fn rabies_has_an_attack_rating_and_its_poison_alone() {
        let rabies = |points: &[(&str, u8)], ring: &[(i32, i32)]| {
            let points = [&[("Rabies", 20), ("Wearwolf", 4)], points].concat();
            let mut hits = hits(&points, ring).expect("a skill that hits");
            assert_eq!((hits.weapons.len(), hits.own_damage), (1, None));
            assert_eq!(hits.converted, None);
            let hit = hits.weapons.remove(0);
            assert_eq!(hit.index, Some(0));
            let poison = hit.damage.expect("a damage");
            assert_eq!((poison.len(), poison[0].seconds()), (1, Some(11)));
            (
                hit.attack_rating.expect("a rating").value,
                bounds(&poison[0]),
            )
        };
        // 470 × (100 + 50 + 19 × 10 + 50 + 3 × 15) % = 2044.5, 924.4 and 996.9
        let alone = (2044, (DamageKind::Poison, 924, 996));
        assert_eq!(rabies(&[], &[]), alone);
        // the damage of the items does not count, nor does their poison: 100 over 50 frames
        let poison = [(57, 100), (58, 100), (59, 50), (MIN_DAMAGE, 5)];
        assert_eq!(rabies(&[], &poison), alone);
        // Plague Poppy 10, 20 % per point: 200 %, then 25 % of the ring: 3060 and 3300,
        // 3466.4 and 3738.3
        let raised = rabies(&[("Plague Poppy", 10)], &[(POISON_SKILL_DAMAGE, 25)]);
        assert_eq!(raised, (2044, (DamageKind::Poison, 3466, 3738)));
    }

    #[tag(unit)]
    #[test]
    fn rabies_asks_for_the_shape_of_the_werewolf() {
        assert_eq!(hits(&[("Rabies", 20)], &[]), None);
    }

    /// Each family of skills has its own values.
    #[tag(unit)]
    #[test]
    fn a_skill_that_hits_is_not_a_spell_and_a_spell_with_two_damages_does_not_last() {
        let rabies = [("Rabies", 20), ("Wearwolf", 4)];
        assert_eq!(spell(&rabies, &[]), None);
        assert_eq!(lasting_spell(&[("Blood Boil", 20)], &[]), None);
    }

    /// The kind of a damage, its minimum and its maximum.
    type Bounds = (DamageKind, i64, i64);

    /// The damage per second of the spell `points[0]`, and the damage that it deals at once.
    fn lasting(points: &[(&str, u8)], ring: &[(i32, i32)]) -> (Bounds, Option<Bounds>) {
        let spell = lasting_spell(points, ring).expect("a spell that lasts");
        assert_eq!(spell.per_second.seconds(), None);
        (bounds(&spell.per_second), spell.hit.as_ref().map(bounds))
    }

    /// The damage per second of the spell `points[0]`, which deals no other one.
    fn per_second(points: &[(&str, u8)], ring: &[(i32, i32)]) -> Bounds {
        let (per_second, hit) = lasting(points, ring);
        assert_eq!(hit, None, "{points:?}");
        per_second
    }

    /// The two damages of a spell of the Warlock that leaves a missile, both of the kind `kind`:
    /// per second, then at once.
    fn both(kind: DamageKind, points: &[(&str, u8)], ring: &[(i32, i32)]) -> [(i64, i64); 2] {
        let (per_second, hit) = lasting(points, ring);
        [per_second, hit.expect("a damage at once")].map(|(of, min, max)| {
            assert_eq!(of, kind);
            (min, max)
        })
    }

    /// The cloud of Miasma Bolt, in whole points: 3 then 1, 2, 3, 6 and 10 per level, 5 then 2,
    /// 3, 4, 6 and 10. The bolt, in half points: 2 then 2, 2, 3, 3 and 4, 4 then 2, 2, 4, 4 and 6.
    #[tag(unit)]
    #[test]
    fn the_missile_that_a_spell_leaves_has_its_own_damage_per_second() {
        for (level, cloud, bolt) in [
            (1, (3, 5), (1, 2)),
            // 3 + 7 and 5 + 14, then 2 + 14 = 16 and 18
            (8, (10, 19), (8, 9)),
            // 10 + 8 × 2 + 4 × 3 and 19 + 8 × 3 + 4 × 4, then 16 + 16 + 12 = 44 and 50
            (20, (38, 59), (22, 25)),
            // 26 + 18 + 36 + 20 and 43 + 24 + 36 + 20, then 32 + 18 + 18 + 8 = 76 and
            // 34 + 24 + 24 + 12 = 94
            (30, (100, 123), (38, 47)),
        ] {
            let of_level = both(DamageKind::Magic, &[("Miasma Bolt", level)], &[]);
            assert_eq!(of_level, [cloud, bolt], "{level}");
        }
    }

    /// The other skills add 20 % per point to the cloud (`par9` of Miasma Bolt) and 10 % to the
    /// bolt (`par8`).
    #[tag(unit)]
    #[test]
    fn the_missile_has_its_own_synergy_and_the_percent_of_its_element() {
        let points = [("Miasma Bolt", 20), ("Miasma Chains", 1), ("Abyss", 1)];
        // 38 and 59 × 140 % = 53.2 and 82.6, 22 and 25 × 120 % = 26.4 and 30
        assert_eq!(both(DamageKind::Magic, &points, &[]), [(53, 82), (26, 30)]);
        // 10 % of the ring: 58.5 and 90.9, 29.04 and 33
        assert_eq!(
            both(DamageKind::Magic, &points, &[(MAGIC_SKILL_DAMAGE, 10)]),
            [(58, 90), (29, 33)]
        );
        // Miasma Chains 20: 5 + 7 × 4 + 8 × 8 + 4 × 11 = 141 and 146, and 6 + 7 × 2 + 8 × 3 +
        // 4 × 3 = 56 and 59. 40 % and 20 %: 197.4 and 204.4, 67.2 and 70.8
        let points = [("Miasma Chains", 20), ("Miasma Bolt", 1), ("Abyss", 1)];
        assert_eq!(
            both(DamageKind::Magic, &points, &[]),
            [(197, 204), (67, 70)]
        );
    }

    /// Flame Wave 20: 7 + 7 × 3 + 8 × 6 + 4 × 9 = 112 and 10 + 28 + 64 + 48 = 150, and
    /// 13 + 56 + 96 + 68 = 233 and 17 + 63 + 112 + 72 = 264.
    #[tag(unit)]
    #[test]
    fn the_fire_of_flame_wave_is_shown_without_the_percent_of_the_fire() {
        let points = [("Flame Wave", 20), ("Ring of Fire", 5), ("Apocalypse", 10)];
        let ring = [(FIRE_SKILL_DAMAGE, 10)];
        assert_eq!(
            both(DamageKind::Fire, &points[..1], &[]),
            [(112, 150), (233, 264)]
        );
        // 10 % and 15 % per point: 280 and 375, 757.25 and 858, then 10 % of the ring for the
        // damage at once alone: 832.97 and 943.8
        assert_eq!(
            both(DamageKind::Fire, &points, &ring),
            [(280, 375), (832, 943)]
        );
    }

    /// Abyss 20: 20 + 7 × 3 + 8 × 6 + 4 × 9 = 125 and 40 + 28 + 64 + 48 = 180, for the missile
    /// and for the skill. The missile hits every 12 frames: × 25 / 12, from whole points.
    #[tag(unit)]
    #[test]
    fn the_formulas_of_the_screen_turn_the_hits_of_abyss_into_a_damage_per_second() {
        let points = [("Abyss", 20), ("Miasma Bolt", 2), ("Miasma Chains", 1)];
        // 260.4 and 375
        assert_eq!(
            both(DamageKind::Magic, &points[..1], &[]),
            [(260, 375), (125, 180)]
        );
        // 10 % per point: 162.5 and 234, so 162 × 25 / 12 = 337.5 and 487.5
        assert_eq!(
            both(DamageKind::Magic, &points, &[]),
            [(337, 487), (162, 234)]
        );
        // 10 % of the ring: 178.75 and 257.4, so 178 × 25 / 12 = 370.8 and 535.4
        assert_eq!(
            both(DamageKind::Magic, &points, &[(MAGIC_SKILL_DAMAGE, 10)]),
            [(370, 535), (178, 257)]
        );
    }

    /// The application gives to the missile the element of its skill.
    #[tag(unit)]
    #[test]
    fn the_missile_that_a_skill_leaves_has_the_element_of_the_skill() {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        for (name, element, code) in [
            ("Miasma Bolt", SkillElement::Magic, "mag"),
            ("Flame Wave", SkillElement::Fire, "fire"),
            ("Miasma Chains", SkillElement::Magic, "mag"),
            ("Abyss", SkillElement::Magic, "mag"),
        ] {
            let screen = skills.skill_screen(id(name)).expect(name);
            assert_eq!(screen.damage, Some(27), "{name}");
            let missile = Missiles::game(GameKind::Warlock).missile(&screen.missile);
            assert_eq!(missile.expect(name).element, code, "{name}");
            assert_eq!(skills.skill_element(id(name)), Some(element), "{name}");
        }
    }

    /// Blaze, HitShift 4: 16 of the table are a point. 75 hits per second, and the whole points
    /// last.
    #[tag(unit)]
    #[test]
    fn the_fire_on_the_ground_hits_seventy_five_times_per_second() {
        for (level, min, max) in [
            // 64 × 75 / 256 = 18.75 and 128 × 75 / 256 = 37.5
            (1, 18, 37),
            // 4 + 7 × 3 = 25 and 8 + 7 × 3 = 29: 117.2 and 135.9
            (8, 117, 135),
            // 25 + 8 × 5 + 4 × 7 = 93 and 29 + 8 × 6 + 4 × 8 = 109: 435.9 and 510.9
            (20, 435, 510),
            // 25 + 40 + 6 × 7 + 6 × 9 + 2 × 11 = 183 and 29 + 48 + 48 + 60 + 24 = 209:
            // 857.8 and 979.7
            (30, 857, 979),
        ] {
            let blaze = per_second(&[("Blaze", level)], &[]);
            assert_eq!(blaze, (DamageKind::Fire, min, max), "{level}");
        }
        // Firestorm 20, HitShift 2: 3 + 21 + 40 + 28 = 92 and 6 + 21 + 48 + 32 = 107, so 368
        // and 428. Molten Boulder 5 and Eruption 5, 23 % per point: 230 %, 1214 and 1412
        let points = [("Firestorm", 20), ("Molten Boulder", 5), ("Eruption", 5)];
        assert_eq!(per_second(&points[..1], &[]), (DamageKind::Fire, 107, 125));
        assert_eq!(per_second(&points, &[]), (DamageKind::Fire, 355, 413));
    }

    /// Fire Wall 20, HitShift 4: 15 + 7 × 9 + 8 × 14 + 4 × 21 = 274 and 279, so 4384 and 4464.
    /// Its synergy misses its last parenthesis in the table.
    #[tag(unit)]
    #[test]
    fn fire_wall_has_the_two_synergies_of_its_description() {
        let points = [("Fire Wall", 20), ("Warmth", 10), ("Inferno", 5)];
        // 1284.4 and 1307.8
        assert_eq!(
            per_second(&points[..1], &[]),
            (DamageKind::Fire, 1284, 1307)
        );
        // 10 × 4 + 5 × 1 = 45 %: 6356 and 6472, so 1862.1 and 1896.1
        assert_eq!(per_second(&points, &[]), (DamageKind::Fire, 1862, 1896));
    }

    /// The texts of a description that give an average damage per second.
    const PER_SECOND: [&str; 3] = [
        "StrSkillFireDamageAveragePerSecond",
        "StrSkillColdDamageAveragePerSecond",
        "StrSkillMagicDamageAveragePerSecond",
    ];

    /// The two formulas of the average damage per second in the description of each skill of the
    /// calculation `calculation`.
    fn descriptions(skilldesc: &str, calculation: &str) -> Vec<[String; 2]> {
        let table = TxtTable::parse(skilldesc);
        let rows = (0..table.size()).filter(|&row| table.get(row, "descdam") == calculation);
        rows.map(|row| {
            let mut lines = 1..=6;
            let line = lines
                .find(|line| PER_SECOND.contains(&table.get(row, &format!("desctexta{line}"))))
                .expect("an average damage per second");
            ["a", "b"].map(|bound| table.get(row, &format!("desccalc{bound}{line}")).to_owned())
        })
        .collect()
    }

    /// The hits per second come from there: a change of the game shows here.
    #[tag(unit)]
    #[test]
    fn the_descriptions_of_the_skills_give_the_hits_per_second() {
        for skilldesc in [
            include_str!("../../donnees/excel/expansion/skilldesc.txt"),
            include_str!("../../donnees/excel/reign-of-the-warlock/skilldesc.txt"),
        ] {
            let channelled = ["enms*12/256", "exms*12/256"];
            assert_eq!(descriptions(skilldesc, "8"), vec![channelled; 3]);
            let on_the_ground = ["enms*25*3/256", "exms*25*3/256"];
            assert_eq!(descriptions(skilldesc, "9"), vec![on_the_ground; 3]);
        }
    }

    /// Blaze 20: 1488–1744 256ths. Warmth 10, 6 % per point: 60 %, 2380–2790. Fire Mastery 5,
    /// 30 + 4 × 7 = 58 %, and the ring, 10 %: 68 %, 3998–4687.
    #[tag(unit)]
    #[test]
    fn the_synergies_then_the_percents_of_the_element_raise_a_damage_per_second() {
        let points = [("Blaze", 20), ("Warmth", 10), ("Fire Mastery", 5)];
        let spell = lasting_spell(&points, &[(FIRE_SKILL_DAMAGE, 10)]);
        let spell = spell.expect("a spell that lasts");
        let part = |source, min, max| DamagePart { source, min, max };
        let skill = |name, level| Source::Skill {
            skill_id: id(name),
            level,
        };
        let warmth = Source::Synergy {
            skill_id: id("Warmth"),
            points: 10,
        };
        // each part × 75 / 256: the two missing points go to the skill and to the items
        let expected = Damage {
            kind: DamageKind::Fire,
            min: 1171,
            max: 1373,
            frames: None,
            detail: vec![
                part(skill("Blaze", 20), 436, 511),
                // 60 % of 1488–1744: 892 and 1046
                part(warmth, 261, 306),
                // 10 % and 58 % of 2380–2790: 238 and 279, 1380 and 1618
                part(Source::Percent, 70, 82),
                part(skill("Fire Mastery", 5), 404, 474),
            ],
        };
        assert_eq!(spell.per_second, expected);
    }

    /// The flames that a channelled skill launches: 12 hits per second.
    #[tag(unit)]
    #[test]
    fn a_channelled_flame_hits_twelve_times_per_second() {
        // Inferno 20, HitShift 3: 36 + 7 × 24 + 8 × 30 + 4 × 34 = 580 and
        // 72 + 7 × 25 + 8 × 31 + 4 × 35 = 635, so 4640 and 5080: 217.5 and 238.1
        let points = [("Inferno", 20), ("Warmth", 10)];
        assert_eq!(per_second(&points[..1], &[]), (DamageKind::Fire, 217, 238));
        // Warmth, 16 % per point: 160 %, 12064 and 13208
        assert_eq!(per_second(&points, &[]), (DamageKind::Fire, 565, 619));
        // Inferno Sentry 20, HitShift 4: 20 + 119 + 168 + 104 = 411 and 50 + 133 + 184 + 112 =
        // 479, so 6576 and 7664: 308.25 and 359.25
        let points = [
            ("Inferno Sentry", 20),
            ("Fire Trauma", 5),
            ("Wake of Fire Sentry", 5),
        ];
        assert_eq!(per_second(&points[..1], &[]), (DamageKind::Fire, 308, 359));
        // 18 % per point: 180 %, 18412 and 21459
        assert_eq!(per_second(&points, &[]), (DamageKind::Fire, 863, 1005));
    }

    /// Arctic Blast 10, HitShift 3: 32 + 7 × 20 + 2 × 26 = 224 and 64 + 7 × 21 + 2 × 27 = 265,
    /// so 1792 and 2120. Its table gives the length of the cold: it is not that of the damage.
    #[tag(unit)]
    #[test]
    fn the_length_of_the_cold_does_not_count() {
        let points = [("Arctic Blast", 10), ("Cyclone Armor", 5)];
        // 84 and 99.4
        assert_eq!(per_second(&points[..1], &[]), (DamageKind::Cold, 84, 99));
        // 15 % per point: 75 %, 3136 and 3710, then 50 % of the ring: 4704 and 5565
        let ring = [(COLD_SKILL_DAMAGE, 50)];
        assert_eq!(per_second(&points, &ring), (DamageKind::Cold, 220, 260));
    }
}
