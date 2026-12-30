//! Status badges of an item: the stats shown as icons in the item lists, each one tied to the
//! property line it comes from.
//!
//! The rules are those the front end applied to the texts of the lines before: the stats of
//! charms, jewels, rings and amulets only, the skill tab of grand charms only, a line with a
//! negative number shows nothing, the first line of a stat wins. The badges follow the skill
//! tab, then the stats in the order of `BadgeStat`, then the resistances in the order of the
//! lines.

use serde::Serialize;

/// Stat shown as a badge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BadgeStat {
    /// Skill levels of a tab of a class (grand charms), description function 14 only: a single
    /// skill followed by its class (function 27) is left out, no grand charm of the game has
    /// one.
    SkillTab,
    /// Minimum damage.
    MinDamage,
    /// Maximum damage.
    MaxDamage,
    /// Enhanced damage.
    EnhancedDamage,
    /// Increased attack speed.
    AttackSpeed,
    /// Faster cast rate.
    CastRate,
    /// Life.
    Life,
    /// Mana.
    Mana,
    /// Mana after each kill.
    ManaPerKill,
    /// Life stolen per hit.
    LifeLeech,
    /// Mana stolen per hit.
    ManaLeech,
    /// Faster run / walk.
    RunSpeed,
    /// Poison damage.
    PoisonDamage,
    /// Faster hit recovery.
    HitRecovery,
    /// Extra gold from monsters.
    GoldFind,
    /// Better chance of getting magic items.
    MagicFind,
    /// Fire resistance.
    FireResist,
    /// Cold resistance.
    ColdResist,
    /// Lightning resistance.
    LightningResist,
    /// Poison resistance.
    PoisonResist,
    /// All resistances.
    AllResist,
}

/// A badge: a stat, the property line it comes from and the number shown there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Badge {
    /// Stat of the badge.
    pub stat: BadgeStat,
    /// Index of its line in `DescribedItem.properties`.
    pub property: usize,
    /// Number shown in the line, the minimum of a range.
    pub value: i64,
    /// Maximum of a range, absent for a single value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    /// Class of a skill tab, as `Character.class_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_id: Option<u8>,
    /// Line of a skill tab without its class, in the language of the description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Bases whose stats are shown as badges: small, large and grand charms, jewels, colossal
/// jewels, rings and amulets.
const STAT_CODES: [&str; 7] = ["cm1", "cm2", "cm3", "jew", "cjw", "rin", "amu"];

/// Base whose skill tab is shown as a badge: the grand charm.
const SKILL_TAB_CODE: &str = "cm3";

impl BadgeStat {
    /// Badge of stat `id` of `itemstatcost.txt` described alone on its line, if any.
    pub(crate) fn of_stat(id: i32) -> Option<BadgeStat> {
        let stat = match id {
            7 => BadgeStat::Life,
            9 => BadgeStat::Mana,
            21 | 23 => BadgeStat::MinDamage,
            22 | 24 => BadgeStat::MaxDamage,
            39 => BadgeStat::FireResist,
            41 => BadgeStat::LightningResist,
            43 => BadgeStat::ColdResist,
            45 => BadgeStat::PoisonResist,
            60 => BadgeStat::LifeLeech,
            62 => BadgeStat::ManaLeech,
            79 => BadgeStat::GoldFind,
            80 => BadgeStat::MagicFind,
            93 => BadgeStat::AttackSpeed,
            96 => BadgeStat::RunSpeed,
            99 => BadgeStat::HitRecovery,
            105 => BadgeStat::CastRate,
            138 => BadgeStat::ManaPerKill,
            _ => return None,
        };
        Some(stat)
    }

    /// A resistance, shown after the other stats.
    fn is_resistance(self) -> bool {
        matches!(
            self,
            BadgeStat::FireResist
                | BadgeStat::ColdResist
                | BadgeStat::LightningResist
                | BadgeStat::PoisonResist
                | BadgeStat::AllResist
        )
    }
}

impl Badge {
    /// Badge of `stat` with a single `value`, its line still to be set.
    pub(crate) fn new(stat: BadgeStat, value: i64) -> Badge {
        Badge {
            stat,
            property: 0,
            value,
            max: None,
            class_id: None,
            text: None,
        }
    }

    /// Shown on an item of base `code`: a stat of the bases of `STAT_CODES` or the skill tab of a
    /// grand charm, without negative number.
    fn shown_on(&self, code: &str) -> bool {
        let base = if self.stat == BadgeStat::SkillTab {
            code == SKILL_TAB_CODE
        } else {
            STAT_CODES.contains(&code)
        };
        base && self.value >= 0 && self.max.is_none_or(|max| max >= 0)
    }

    /// Place in the list: the skill tab and the stats in the order of `BadgeStat`, then the
    /// resistances in the order of their lines.
    fn order(&self) -> (bool, usize) {
        if self.stat.is_resistance() {
            (true, self.property)
        } else {
            (false, self.stat as usize)
        }
    }
}

/// Badges of an item of base `code` among the `candidates` of its lines, in the order of the
/// lines: those shown on the base, the first of each stat, in the order of the list.
pub(crate) fn item_badges(code: &str, candidates: Vec<Badge>) -> Vec<Badge> {
    let mut badges: Vec<Badge> = Vec::new();
    for badge in candidates {
        if badge.shown_on(code) && badges.iter().all(|kept| kept.stat != badge.stat) {
            badges.push(badge);
        }
    }
    badges.sort_by_key(Badge::order);
    badges
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_save::item::{FLAG_IDENTIFIED, Item, QualityData};
    use d2r_test_tag::tag;

    use super::{Badge, BadgeStat};
    use crate::describe::item_describer::ItemDescriber;

    // itemstatcost.txt
    const MAXHP: i32 = 7;
    const MAXMANA: i32 = 9;
    const ITEM_MAXDAMAGE_PERCENT: i32 = 17;
    const ITEM_MINDAMAGE_PERCENT: i32 = 18;
    const MINDAMAGE: i32 = 21;
    const MAXDAMAGE: i32 = 22;
    const SECONDARY_MINDAMAGE: i32 = 23;
    const SECONDARY_MAXDAMAGE: i32 = 24;
    const FIRERESIST: i32 = 39;
    const LIGHTRESIST: i32 = 41;
    const COLDRESIST: i32 = 43;
    const POISONRESIST: i32 = 45;
    const POISONMINDAM: i32 = 57;
    const POISONMAXDAM: i32 = 58;
    const POISONLENGTH: i32 = 59;
    const LIFEDRAINMINDAM: i32 = 60;
    const MANADRAINMINDAM: i32 = 62;
    const ITEM_GOLDBONUS: i32 = 79;
    const ITEM_MAGICBONUS: i32 = 80;
    const ITEM_FASTERATTACKRATE: i32 = 93;
    const ITEM_FASTERMOVEVELOCITY: i32 = 96;
    const ITEM_FASTERGETHITRATE: i32 = 99;
    const ITEM_FASTERCASTRATE: i32 = 105;
    const ITEM_MANAAFTERKILL: i32 = 138;
    const ITEM_ADDCLASSSKILLS: i32 = 83;
    const ITEM_SINGLESKILL: i32 = 107;
    const ITEM_ADDSKILL_TAB: i32 = 188;
    const ITEM_HP_PERLEVEL: i32 = 216;

    // skills.txt
    const BLIZZARD: i32 = 59;

    // charstats.txt, without the Expansion row
    const AMAZON: i32 = 0;
    const PALADIN: i32 = 3;
    const BARBARIAN: i32 = 4;

    /// Bases whose stats are shown as badges: charms, jewels, rings and amulets.
    const STAT_CODES: [&str; 7] = ["cm1", "cm2", "cm3", "jew", "cjw", "rin", "amu"];

    fn stat(id: i32, value: i32) -> ItemStat {
        ItemStat {
            id,
            layer: 0,
            value,
        }
    }

    /// Skill levels of tab `tab` of class `class`.
    fn skill_tab(class: i32, tab: i32, value: i32) -> ItemStat {
        ItemStat {
            id: ITEM_ADDSKILL_TAB,
            layer: class << 3 | tab,
            value,
        }
    }

    /// Magic item of base `code` carrying `stats`.
    fn item(code: &str, stats: Vec<ItemStat>) -> Item {
        Item {
            code: code.to_owned(),
            quality: QualityData::Magic {
                prefix: 0,
                suffix: 0,
            },
            stats,
            ..Item::new(FLAG_IDENTIFIED)
        }
    }

    /// Properties and badges of `item` in `language`, for a character of level 50.
    fn described(item: &Item, language: Language) -> (Vec<String>, Vec<Badge>) {
        let described = ItemDescriber::game(GameKind::Warlock).describe_item(item, 50, language);
        (described.properties, described.badges)
    }

    fn badges(item: &Item) -> Vec<Badge> {
        described(item, En).1
    }

    /// Stats of the badges of `item`, in their order.
    fn badge_stats(item: &Item) -> Vec<BadgeStat> {
        badges(item).into_iter().map(|badge| badge.stat).collect()
    }

    /// Badge of a single value.
    fn single(stat: BadgeStat, property: usize, value: i64) -> Badge {
        Badge {
            stat,
            property,
            value,
            max: None,
            class_id: None,
            text: None,
        }
    }

    /// Stats `ids` all at `value`.
    fn all(ids: &[i32], value: i32) -> Vec<ItemStat> {
        ids.iter().map(|&id| stat(id, value)).collect()
    }

    #[tag(unit)]
    #[test]
    fn each_stat_of_a_charm_gives_its_badge_with_the_value_of_its_line_in_both_languages() {
        let resists = [FIRERESIST, LIGHTRESIST, COLDRESIST, POISONRESIST];
        let enhanced = [ITEM_MAXDAMAGE_PERCENT, ITEM_MINDAMAGE_PERCENT];
        let cases = [
            (
                all(&[FIRERESIST], 11),
                BadgeStat::FireResist,
                "Fire Resist +11%",
                "Résistance au Feu\u{a0}: +11%",
            ),
            (
                all(&[COLDRESIST], 11),
                BadgeStat::ColdResist,
                "Cold Resist +11%",
                "Résistance au Froid\u{a0}: +11%",
            ),
            (
                all(&[LIGHTRESIST], 11),
                BadgeStat::LightningResist,
                "Lightning Resist +11%",
                "Résistance à la Foudre\u{a0}: +11%",
            ),
            (
                all(&[POISONRESIST], 11),
                BadgeStat::PoisonResist,
                "Poison Resist +11%",
                "Résistance au Poison\u{a0}: +11%",
            ),
            (
                all(&resists, 11),
                BadgeStat::AllResist,
                "All Resistances +11",
                "+11 à toutes les résistances",
            ),
            (
                all(&[MINDAMAGE], 11),
                BadgeStat::MinDamage,
                "+11 to Minimum Damage",
                "+11 aux dégâts min.",
            ),
            (
                all(&[MAXDAMAGE], 11),
                BadgeStat::MaxDamage,
                "+11 to Maximum Damage",
                "+11 aux dégâts max.",
            ),
            (
                all(&[SECONDARY_MINDAMAGE], 11),
                BadgeStat::MinDamage,
                "+11 to Minimum Damage",
                "+11 aux dégâts min.",
            ),
            (
                all(&[SECONDARY_MAXDAMAGE], 11),
                BadgeStat::MaxDamage,
                "+11 to Maximum Damage",
                "+11 aux dégâts max.",
            ),
            (
                all(&enhanced, 11),
                BadgeStat::EnhancedDamage,
                "+11% Enhanced Damage",
                "+11% de dégâts supplémentaires",
            ),
            (
                all(&[ITEM_FASTERATTACKRATE], 11),
                BadgeStat::AttackSpeed,
                "+11% Increased Attack Speed",
                "+11% à la vitesse d’attaque",
            ),
            (
                all(&[ITEM_FASTERCASTRATE], 11),
                BadgeStat::CastRate,
                "+11% Faster Cast Rate",
                "Vitesse de sort très rapide\u{a0}: +11%",
            ),
            (
                all(&[MAXHP], 11),
                BadgeStat::Life,
                "+11 to Life",
                "+11 aux points de vie",
            ),
            (
                all(&[MAXMANA], 11),
                BadgeStat::Mana,
                "+11 to Mana",
                "+11 au Mana",
            ),
            (
                all(&[ITEM_MANAAFTERKILL], 11),
                BadgeStat::ManaPerKill,
                "+11 to Mana after each Kill",
                "+11 de mana après chaque victime",
            ),
            (
                all(&[LIFEDRAINMINDAM], 11),
                BadgeStat::LifeLeech,
                "11% Life stolen per hit",
                "11% de vie volée à chaque coup",
            ),
            (
                all(&[MANADRAINMINDAM], 11),
                BadgeStat::ManaLeech,
                "11% Mana stolen per hit",
                "11% de mana volé à chaque coup",
            ),
            (
                all(&[ITEM_FASTERMOVEVELOCITY], 11),
                BadgeStat::RunSpeed,
                "+11% Faster Run/Walk",
                "+11% à la Marche/Course",
            ),
            // 22 * 128 / 256 = 11, over 128 / 25 = 5 seconds
            (
                vec![
                    stat(POISONMINDAM, 22),
                    stat(POISONMAXDAM, 22),
                    stat(POISONLENGTH, 128),
                ],
                BadgeStat::PoisonDamage,
                "+11 poison damage over 5 seconds",
                "+11 pts de dégâts de Poison en 5 s",
            ),
            (
                all(&[ITEM_FASTERGETHITRATE], 11),
                BadgeStat::HitRecovery,
                "+11% Faster Hit Recovery",
                "Récupération très rapide après un coup\u{a0}: +11%",
            ),
            (
                all(&[ITEM_GOLDBONUS], 11),
                BadgeStat::GoldFind,
                "11% Extra Gold from Monsters",
                "11% d’or suppl. sur les monstres",
            ),
            (
                all(&[ITEM_MAGICBONUS], 11),
                BadgeStat::MagicFind,
                "11% Better Chance of Getting Magic Items",
                "11% de chances suppl. d’obtenir des objets magiques",
            ),
        ];
        for (stats, badge_stat, english, french) in cases {
            let charm = item("cm1", stats);
            let expected = |line: &str| (vec![line.to_owned()], vec![single(badge_stat, 0, 11)]);
            assert_eq!(
                (described(&charm, En), described(&charm, Fr)),
                (expected(english), expected(french)),
                "{badge_stat:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_badge_points_to_its_line_among_the_properties() {
        // priorities: strength 67, life 59, fire resist 36
        let charm = item(
            "cm2",
            vec![stat(FIRERESIST, 5), stat(0, 3), stat(MAXHP, 20)],
        );
        let (properties, badges) = described(&charm, En);
        assert_eq!(
            properties,
            ["+3 to Strength", "+20 to Life", "Fire Resist +5%"]
        );
        assert_eq!(
            badges,
            [
                single(BadgeStat::Life, 1, 20),
                single(BadgeStat::FireResist, 2, 5)
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_value_of_0_gives_a_badge_and_a_negative_value_none() {
        let charm = item(
            "cm1",
            vec![stat(FIRERESIST, 0), stat(COLDRESIST, -10), stat(MAXHP, -5)],
        );
        // "-5 to Life", "Cold Resist -10%", "Fire Resist +0%"
        assert_eq!(badges(&charm), [single(BadgeStat::FireResist, 2, 0)]);
    }

    #[tag(unit)]
    #[test]
    fn a_stat_per_level_gives_no_badge() {
        let charm = item("cm1", vec![stat(ITEM_HP_PERLEVEL, 8), stat(MAXMANA, 4)]);
        assert_eq!(badge_stats(&charm), [BadgeStat::Mana]);
    }

    #[tag(unit)]
    #[test]
    fn equal_enhanced_damages_give_a_badge_and_different_ones_none() {
        let equal = item(
            "jew",
            vec![
                stat(ITEM_MAXDAMAGE_PERCENT, 15),
                stat(ITEM_MINDAMAGE_PERCENT, 15),
            ],
        );
        assert_eq!(badges(&equal), [single(BadgeStat::EnhancedDamage, 0, 15)]);
        let different = item(
            "jew",
            vec![
                stat(ITEM_MAXDAMAGE_PERCENT, 15),
                stat(ITEM_MINDAMAGE_PERCENT, 10),
                stat(MAXMANA, 4),
            ],
        );
        assert_eq!(badge_stats(&different), [BadgeStat::Mana]);
        let negative = item(
            "jew",
            vec![
                stat(ITEM_MAXDAMAGE_PERCENT, -15),
                stat(ITEM_MINDAMAGE_PERCENT, -15),
                stat(MAXMANA, 4),
            ],
        );
        assert_eq!(badge_stats(&negative), [BadgeStat::Mana]);
    }

    #[tag(unit)]
    #[test]
    fn minimum_and_maximum_damages_described_together_give_no_badge() {
        // "+5 damage" and "Adds 3-7 damage"
        for (min, max) in [(5, 5), (3, 7)] {
            let charm = item(
                "cm1",
                vec![stat(MINDAMAGE, min), stat(MAXDAMAGE, max), stat(MAXMANA, 4)],
            );
            assert_eq!(badge_stats(&charm), [BadgeStat::Mana], "{min}-{max}");
        }
    }

    #[tag(unit)]
    #[test]
    fn poison_damage_gives_its_total_and_a_range_its_maximum() {
        // 51 * 125 / 256 rounds to 25, over 5 seconds
        let single_value = item(
            "cm1",
            vec![
                stat(POISONMINDAM, 51),
                stat(POISONMAXDAM, 51),
                stat(POISONLENGTH, 125),
            ],
        );
        assert_eq!(
            badges(&single_value),
            [single(BadgeStat::PoisonDamage, 0, 25)]
        );
        // 1 * 128 / 256 rounds to 1, 3 * 128 / 256 to 2
        let range = item(
            "cm1",
            vec![
                stat(POISONMINDAM, 1),
                stat(POISONMAXDAM, 3),
                stat(POISONLENGTH, 128),
            ],
        );
        let badge = vec![Badge {
            max: Some(2),
            ..single(BadgeStat::PoisonDamage, 0, 1)
        }];
        assert_eq!(
            (described(&range, En), described(&range, Fr)),
            (
                (
                    vec!["Adds 1-2 poison damage over 5 seconds".to_owned()],
                    badge.clone()
                ),
                (
                    vec!["Ajoute 1 à 2 pts de dégâts de Poison en 5 s".to_owned()],
                    badge
                )
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_poison_range_with_a_negative_number_gives_no_badge() {
        // 1 * 128 / 256 rounds to 1, -3 * 128 / 256 to -1: "Adds 1--1 poison damage …"
        let charm = item(
            "cm1",
            vec![
                stat(POISONMINDAM, 1),
                stat(POISONMAXDAM, -3),
                stat(POISONLENGTH, 128),
                stat(MAXMANA, 4),
            ],
        );
        let (properties, badges) = described(&charm, En);
        assert_eq!(properties[0], "Adds 1--1 poison damage over 5 seconds");
        assert_eq!(
            badges
                .into_iter()
                .map(|badge| badge.stat)
                .collect::<Vec<_>>(),
            [BadgeStat::Mana]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_poison_damage_alone_gives_no_badge() {
        let charm = item(
            "cm1",
            vec![
                stat(POISONMINDAM, 51),
                stat(POISONLENGTH, 125),
                stat(MAXMANA, 4),
            ],
        );
        assert_eq!(badge_stats(&charm), [BadgeStat::Mana]);
    }

    #[tag(unit)]
    #[test]
    fn equal_resistances_give_one_all_resistances_badge() {
        let resists = |poison| {
            item(
                "amu",
                vec![
                    stat(FIRERESIST, 10),
                    stat(LIGHTRESIST, 10),
                    stat(COLDRESIST, 10),
                    stat(POISONRESIST, poison),
                ],
            )
        };
        assert_eq!(badges(&resists(10)), [single(BadgeStat::AllResist, 0, 10)]);
        let negative = item(
            "amu",
            vec![
                stat(FIRERESIST, -10),
                stat(LIGHTRESIST, -10),
                stat(COLDRESIST, -10),
                stat(POISONRESIST, -10),
                stat(MAXMANA, 4),
            ],
        );
        assert_eq!(badge_stats(&negative), [BadgeStat::Mana]);
    }

    #[tag(unit)]
    #[test]
    fn the_resistances_follow_the_order_of_the_properties() {
        // cold 40, lightning 38, fire 36, poison 34
        let charm = item(
            "rin",
            vec![
                stat(FIRERESIST, 10),
                stat(LIGHTRESIST, 11),
                stat(COLDRESIST, 12),
                stat(POISONRESIST, 13),
            ],
        );
        assert_eq!(
            badge_stats(&charm),
            [
                BadgeStat::ColdResist,
                BadgeStat::LightningResist,
                BadgeStat::FireResist,
                BadgeStat::PoisonResist
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_grand_charm_skill_tab_gives_its_class_and_its_line_without_the_class() {
        let charm = item("cm3", vec![skill_tab(BARBARIAN, 0, 2)]);
        let badge = |text: &str| Badge {
            class_id: Some(4),
            text: Some(text.to_owned()),
            ..single(BadgeStat::SkillTab, 0, 2)
        };
        assert_eq!(
            (described(&charm, En), described(&charm, Fr)),
            (
                (
                    vec!["+2 to Combat Skills (Barbarian Only)".to_owned()],
                    vec![badge("+2 to Combat Skills")]
                ),
                (
                    vec!["+2 aux compétences de combat (Barbare uniquement)".to_owned()],
                    vec![badge("+2 aux compétences de combat")]
                )
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn only_the_first_skill_tab_gives_a_badge() {
        let charm = item(
            "cm3",
            vec![skill_tab(BARBARIAN, 0, 1), skill_tab(AMAZON, 0, 1)],
        );
        let (properties, badges) = described(&charm, En);
        assert_eq!(
            properties,
            [
                "+1 to Combat Skills (Barbarian Only)",
                "+1 to Bow and Crossbow Skills (Amazon Only)"
            ]
        );
        assert_eq!(
            badges,
            [Badge {
                class_id: Some(4),
                text: Some("+1 to Combat Skills".to_owned()),
                ..single(BadgeStat::SkillTab, 0, 1)
            }]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_negative_skill_tab_or_an_unknown_tab_gives_no_badge() {
        let charm = item(
            "cm3",
            vec![
                skill_tab(BARBARIAN, 0, -1),
                skill_tab(BARBARIAN, 3, 1),
                stat(MAXMANA, 4),
            ],
        );
        assert_eq!(badge_stats(&charm), [BadgeStat::Mana]);
    }

    #[tag(unit)]
    #[test]
    fn only_a_grand_charm_gives_a_skill_tab_badge() {
        let charm = item("cm2", vec![skill_tab(BARBARIAN, 0, 1), stat(MAXMANA, 4)]);
        assert_eq!(badge_stats(&charm), [BadgeStat::Mana]);
    }

    #[tag(unit)]
    #[test]
    fn only_charms_jewels_rings_and_amulets_give_badges() {
        let stats = || vec![stat(MAXHP, 10), stat(FIRERESIST, 10)];
        for code in STAT_CODES {
            assert_eq!(
                badge_stats(&item(code, stats())),
                [BadgeStat::Life, BadgeStat::FireResist],
                "{code}"
            );
        }
        for code in ["cap", "xtg", "amb", "gpy"] {
            assert_eq!(badges(&item(code, stats())), [], "{code}");
        }
        let axe = item(
            "axe",
            vec![
                stat(ITEM_MAXDAMAGE_PERCENT, 50),
                stat(ITEM_MINDAMAGE_PERCENT, 50),
            ],
        );
        assert_eq!(badges(&axe), []);
    }

    #[tag(unit)]
    #[test]
    fn only_a_skill_tab_line_gives_a_skill_tab_badge() {
        // "+1 to Paladin Skill Levels" and "+1 to Blizzard (Sorceress Only)"
        let charm = item(
            "cm3",
            vec![
                ItemStat {
                    id: ITEM_ADDCLASSSKILLS,
                    layer: PALADIN,
                    value: 1,
                },
                ItemStat {
                    id: ITEM_SINGLESKILL,
                    layer: BLIZZARD,
                    value: 1,
                },
                stat(MAXMANA, 4),
            ],
        );
        assert_eq!(badge_stats(&charm), [BadgeStat::Mana]);
    }

    #[tag(unit)]
    #[test]
    fn the_skill_tab_comes_first_then_the_stats_then_the_resistances() {
        // in the order of the front end: skill tab, then minimum damage … magic find, then the
        // resistances, whatever the order of the properties
        let charm = item(
            "cm3",
            vec![
                stat(COLDRESIST, 5),
                stat(ITEM_MAGICBONUS, 7),
                stat(MAXHP, 20),
                stat(MINDAMAGE, 3),
                skill_tab(BARBARIAN, 0, 1),
                stat(ITEM_GOLDBONUS, 9),
                stat(FIRERESIST, 6),
            ],
        );
        assert_eq!(
            badge_stats(&charm),
            [
                BadgeStat::SkillTab,
                BadgeStat::MinDamage,
                BadgeStat::Life,
                BadgeStat::GoldFind,
                BadgeStat::MagicFind,
                BadgeStat::ColdResist,
                BadgeStat::FireResist
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_badges_are_written_with_the_names_of_the_api_and_left_out_when_empty() {
        let charm = item(
            "cm3",
            vec![
                skill_tab(BARBARIAN, 0, 1),
                stat(POISONMINDAM, 1),
                stat(POISONMAXDAM, 3),
                stat(POISONLENGTH, 128),
            ],
        );
        let json = serde_json::to_value(
            ItemDescriber::game(GameKind::Warlock).describe_item(&charm, 50, En),
        )
        .expect("serializable");
        assert_eq!(
            json["badges"],
            serde_json::json!([
                {"stat": "skillTab", "property": 0, "value": 1, "classId": 4, "text": "+1 to Combat Skills"},
                {"stat": "poisonDamage", "property": 1, "value": 1, "max": 2}
            ])
        );
        let without = serde_json::to_value(ItemDescriber::game(GameKind::Warlock).describe_item(
            &item("cap", vec![stat(MAXHP, 1)]),
            50,
            En,
        ))
        .expect("serializable");
        assert_eq!(without.get("badges"), None);
    }
}
