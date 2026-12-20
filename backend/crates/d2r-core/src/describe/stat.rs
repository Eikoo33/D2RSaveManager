//! Text of a stat, with the choice of the key and of the value of a stat described alone.

use super::badges::{Badge, BadgeStat};
use super::item_describer::ItemDescriber;
use super::text_format::{Arg, format, plain};
use crate::language::Language;
use crate::translations;

impl ItemDescriber<'_> {
    /// Text of stat `id` described alone, with its parameter `layer` and its `value`, for a
    /// character of `character_level`; `None` if the stat is unknown or has no description.
    pub(super) fn stat_text(
        &self,
        id: i32,
        layer: i32,
        value: i32,
        character_level: i32,
        language: Language,
    ) -> Option<String> {
        let def = self.codec.stat(id).filter(|def| def.desc_func != 0)?;
        // every stat described "per level" has an operation parameter
        let value = if def.name.contains("perlevel") {
            per_level(value, character_level, def.op_param)
        } else {
            value
        };
        // every described stat has a negative text
        let key = if value < 0 {
            &def.desc_str_neg
        } else {
            &def.desc_str_pos
        };
        self.describe(def.desc_func, key, &def.desc_str2, layer, value, language)
    }

    /// Text of description function `func` with the text of `key`, the second text `str2`, the
    /// parameter `layer` and the `value`; `None` if the function has nothing to show.
    pub(super) fn describe(
        &self,
        func: i32,
        key: &str,
        str2: &str,
        layer: i32,
        value: i32,
        language: Language,
    ) -> Option<String> {
        let text = self.text(key, language);
        let number = |value: i32| Arg::Int(i64::from(value));
        let text = match func {
            5 | 10 => format(text, &[number(value * 100 / 128)]),
            11 => self.repair_text(value, language),
            // texts without value to insert ("Freezes target"): the value follows over 1
            12 => {
                if value > 1 {
                    format!("{text} +{value}")
                } else {
                    text.to_owned()
                }
            }
            13 => {
                if value == 0 {
                    return None;
                }
                // the parameter (3 bits) always names one of the 8 classes
                let class = self
                    .skills_and_classes
                    .class_def(layer)
                    .expect("class of the parameter");
                format(self.text(&class.all_skills, language), &[number(value)])
            }
            14 => return self.skill_tab_text(layer, value, language),
            15 => {
                let skill = self.skill_name(layer >> 6, language);
                format(
                    text,
                    &[number(value), number(layer & 63), Arg::Text(&skill)],
                )
            }
            16 | 28 => {
                let skill = self.skill_name(layer, language);
                format(text, &[number(value), Arg::Text(&skill)])
            }
            17 | 18 => format(text, &[number(((value >> 12) & 0x3FF) - 256)]),
            22 | 23 => {
                let monster = monster_name(layer, language);
                format(text, &[number(value), Arg::Text(&monster)])
            }
            24 => {
                let skill = self.skill_name(layer >> 6, language);
                let charges = [number(value & 0xFF), number(value >> 8)];
                let level = number(layer & 63);
                format(text, &[level, Arg::Text(&skill), charges[0], charges[1]])
            }
            27 => self.class_skill_text(text, layer, value, language),
            29 => self.with_str2(&format(text, &[number(value.abs())]), str2, language),
            // function 19, the only other one of the tables: a text without % stays as is
            _ => self.with_str2(&format(text, &[number(value)]), str2, language),
        };
        Some(text)
    }

    /// Badge of stat `id`, known, described alone on its line with its parameter `layer` and
    /// its `value`: the skill tab of description function 14, else the stat of `id`, if any.
    pub(super) fn stat_badge(
        &self,
        id: i32,
        layer: i32,
        value: i32,
        language: Language,
    ) -> Option<Badge> {
        let def = self.codec.stat(id).expect("described stat");
        if def.desc_func == 14 {
            self.skill_tab_badge(layer, value, language)
        } else {
            BadgeStat::of_stat(id).map(|stat| Badge::new(stat, i64::from(value)))
        }
    }

    /// Text of function 14: skill levels of a tab (`layer & 7`) of a class (`layer >> 3`),
    /// followed by the class; `None` if the class or the tab is unknown.
    fn skill_tab_text(&self, layer: i32, value: i32, language: Language) -> Option<String> {
        let (only, levels) = self.skill_tab_levels(layer, value, language)?;
        Some(format!("{levels} {}", plain(self.text(only, language))))
    }

    /// Badge of function 14: the class (`layer >> 3`) and the skill levels of its tab, without
    /// the class; `None` if the class or the tab is unknown.
    fn skill_tab_badge(&self, layer: i32, value: i32, language: Language) -> Option<Badge> {
        let (_, levels) = self.skill_tab_levels(layer, value, language)?;
        let class_id = u8::try_from(layer >> 3).expect("identifier of a known class");
        Some(Badge {
            class_id: Some(class_id),
            text: Some(levels),
            ..Badge::new(BadgeStat::SkillTab, i64::from(value))
        })
    }

    /// Key of the "(class Only)" text of the class (`layer >> 3`) and the skill levels of its
    /// tab (`layer & 7`); `None` if the class or the tab is unknown.
    fn skill_tab_levels(
        &self,
        layer: i32,
        value: i32,
        language: Language,
    ) -> Option<(&str, String)> {
        let class = self.skills_and_classes.class_def(layer >> 3)?;
        let tab = class.skill_tabs.get((layer & 7) as usize)?;
        let levels = format(self.text(tab, language), &[Arg::Int(i64::from(value))]);
        Some((&class.class_only, levels))
    }

    /// Text of function 27: a skill followed by its class, if known.
    fn class_skill_text(&self, text: &str, skill: i32, value: i32, language: Language) -> String {
        let only = self
            .skills_and_classes
            .skill(skill)
            .and_then(|skill| self.skills_and_classes.class_def(skill.class_id))
            .map_or_else(String::new, |class| {
                plain(self.text(&class.class_only, language))
            });
        let name = self.skill_name(skill, language);
        let args = [
            Arg::Int(i64::from(value)),
            Arg::Text(&name),
            Arg::Text(&only),
        ];
        format(text, &args)
    }

    /// Name of skill `id`: its string, else its key; `#id` if the skill is unknown.
    fn skill_name(&self, id: i32, language: Language) -> String {
        match self.skills_and_classes.skill(id) {
            Some(skill) => plain(
                self.strings
                    .find(&skill.name_key, language)
                    .unwrap_or(&skill.name_key),
            ),
            None => format!("#{id}"),
        }
    }

    /// Text of function 11: one durability point repaired per second, or in some seconds over
    /// 30 seconds.
    fn repair_text(&self, value: i32, language: Language) -> String {
        let seconds = if value > 0 { 2500 / value } else { 0 };
        if seconds > 30 {
            let args = [Arg::Int(1), Arg::Int(i64::from((seconds + 12) / 25))];
            format(self.text("ModStre9u", language), &args)
        } else {
            format(self.text("ModStre9t", language), &[Arg::Int(1)])
        }
    }

    /// `text` followed by the second text `str2` with a space, if any.
    fn with_str2(&self, text: &str, str2: &str, language: Language) -> String {
        if str2.is_empty() {
            text.to_owned()
        } else {
            format!("{text} {}", plain(self.text(str2, language)))
        }
    }
}

/// Name of monster `index` of `monstats.txt` (table not embedded), limited to those carried by
/// the items of the game: the parameter of stat 155 `item_reanimate` (Tomb Reaver, Faith);
/// stats 179 and 180 (against a monster type) are carried by no item. `#index` otherwise.
fn monster_name(index: i32, language: Language) -> String {
    match index {
        1 => translations::text(language, "monster.returned").to_owned(),
        _ => format!("#{index}"),
    }
}

/// Value of a stat "per level": `value * character_level / 2^op_param`, rounded down (toward
/// negative infinity).
fn per_level(value: i32, character_level: i32, op_param: i32) -> i32 {
    let scaled = (i64::from(value) * i64::from(character_level)).div_euclid(1 << op_param);
    i32::try_from(scaled).expect("value per level within int")
}

#[cfg(test)]
mod tests {
    use crate::describe::item_describer::ItemDescriber;
    use crate::game_mode::GameKind;
    use crate::language::Language::{En, Fr};

    /// Texts of stat `id` alone, without parameter, in English and in French, for a character
    /// of level 50.
    fn texts(id: i32, value: i32) -> (Option<String>, Option<String>) {
        texts_at_level(id, value, 50)
    }

    fn texts_at_level(id: i32, value: i32, level: i32) -> (Option<String>, Option<String>) {
        let describer = ItemDescriber::game(GameKind::Warlock);
        (
            describer.stat_text(id, 0, value, level, En),
            describer.stat_text(id, 0, value, level, Fr),
        )
    }

    fn pair(en: &str, fr: &str) -> (Option<String>, Option<String>) {
        (Some(en.to_owned()), Some(fr.to_owned()))
    }

    // itemstatcost.txt
    const STRENGTH: i32 = 0;
    const HITPOINTS: i32 = 6;
    const DAMAGERESIST: i32 = 36;
    const HPREGEN: i32 = 74;
    const ITEM_HOWL: i32 = 112;
    const ITEM_STUPIDITY: i32 = 113;
    const ITEM_FREEZE: i32 = 134;
    const ITEM_ARMOR_PERLEVEL: i32 = 214;
    const ITEM_TOHIT_PERLEVEL: i32 = 224;
    const ITEM_REPLENISH_DURABILITY: i32 = 252;
    const ITEM_ARMOR_BYTIME: i32 = 268;
    const ITEM_ARMORPERCENT_BYTIME: i32 = 269;

    #[test]
    fn function_19_formats_the_value() {
        assert_eq!(
            texts(STRENGTH, 15),
            pair("+15 to Strength", "+15 à la Force")
        );
    }

    #[test]
    fn a_negative_value_takes_the_negative_text() {
        assert_eq!(texts(HPREGEN, 5), pair("Replenish Life +5", "Rend +5 PV"));
        assert_eq!(texts(HPREGEN, 0), pair("Replenish Life +0", "Rend +0 PV"));
        assert_eq!(texts(HPREGEN, -3), pair("Drain Life -3", "Drain de vie -3"));
    }

    #[test]
    fn an_unknown_stat_or_a_stat_without_function_has_no_text() {
        assert_eq!(texts(HITPOINTS, 10), (None, None));
        assert_eq!(texts(9999, 10), (None, None));
        assert_eq!(texts(-1, 10), (None, None));
    }

    #[test]
    fn function_5_takes_the_value_in_128ths() {
        assert_eq!(
            texts(ITEM_HOWL, 64),
            pair(
                "Hit Causes Monster to Flee +50%",
                "Le monstre touché s’enfuit à +50%"
            )
        );
        // integer division toward zero
        assert_eq!(
            texts(ITEM_HOWL, 25),
            pair(
                "Hit Causes Monster to Flee +19%",
                "Le monstre touché s’enfuit à +19%"
            )
        );
        assert_eq!(
            texts(ITEM_HOWL, -25),
            pair(
                "Hit Causes Monster to Flee -19%",
                "Le monstre touché s’enfuit à -19%"
            )
        );
    }

    #[test]
    fn function_10_takes_the_value_in_128ths_like_function_5() {
        // no stat of the game uses function 10
        let describer = ItemDescriber::game(GameKind::Warlock);
        assert_eq!(
            describer.describe(10, "ModStr3u", "", 0, 32, En),
            Some("Hit Causes Monster to Flee +25%".to_owned())
        );
    }

    #[test]
    fn function_11_repairs_one_point_per_second_or_in_some_seconds() {
        assert_eq!(
            texts(ITEM_REPLENISH_DURABILITY, 5),
            pair(
                "Repairs 1 durability in 20 seconds",
                "Répare 1 pts de durabilité en 20 s"
            )
        );
        assert_eq!(
            texts(ITEM_REPLENISH_DURABILITY, 20),
            pair(
                "Repairs 1 durability in 5 seconds",
                "Répare 1 pts de durabilité en 5 s"
            )
        );
        // 2500 / 80 = 31 seconds, over the threshold of 30: (31 + 12) / 25 = 1
        assert_eq!(
            texts(ITEM_REPLENISH_DURABILITY, 80).0,
            Some("Repairs 1 durability in 1 seconds".to_owned())
        );
    }

    #[test]
    fn function_11_repairs_one_point_per_second_up_to_30_seconds() {
        let per_second = pair(
            "Repairs 1 durability per second",
            "Répare 1\u{a0}pts de durabilité par seconde",
        );
        // 2500 / 83 = 30 seconds
        assert_eq!(texts(ITEM_REPLENISH_DURABILITY, 83), per_second);
        assert_eq!(texts(ITEM_REPLENISH_DURABILITY, 0), per_second);
        assert_eq!(texts(ITEM_REPLENISH_DURABILITY, -4), per_second);
    }

    #[test]
    fn function_12_is_a_text_followed_by_the_value_over_1() {
        assert_eq!(
            texts(ITEM_STUPIDITY, 1),
            pair("Hit Blinds Target", "Toucher la cible l’aveugle")
        );
        assert_eq!(
            texts(ITEM_FREEZE, 2),
            pair("Freezes target +2", "Immobilise l’adversaire +2")
        );
    }

    #[test]
    fn functions_17_and_18_take_bits_12_to_21_minus_256() {
        // (300 & 0x3FF) - 256 = 44; the 12 low bits are ignored
        let value = (300 << 12) | 0xFFF;
        assert_eq!(
            texts(ITEM_ARMOR_BYTIME, value),
            pair("+44 Defense", "+44 à la défense")
        );
        assert_eq!(
            texts(ITEM_ARMORPERCENT_BYTIME, value),
            pair("+44% Enhanced Defense", "Défense augmentée de +44%")
        );
        // (1124 & 0x3FF) - 256 = -156
        assert_eq!(
            texts(ITEM_ARMOR_BYTIME, 1124 << 12).0,
            Some("-156 Defense".to_owned())
        );
    }

    #[test]
    fn function_29_takes_the_absolute_value() {
        assert_eq!(
            texts(DAMAGERESIST, 10),
            pair(
                "Physical Damage Received Reduced by 10%",
                "Dégâts physiques subis réduits de 10\u{a0}%"
            )
        );
        assert_eq!(
            texts(DAMAGERESIST, -10),
            pair(
                "Physical Damage Received Increased by 10%",
                "Dégâts physiques subis augmentés de 10\u{a0}%"
            )
        );
    }

    #[test]
    fn a_stat_per_level_grows_with_the_character_level_and_has_a_second_text() {
        // 12 * 50 / 2^3 = 75
        assert_eq!(
            texts(ITEM_ARMOR_PERLEVEL, 12),
            pair(
                "+75 Defense (Based on Character Level)",
                "+75 à la défense (Selon niv. du perso.)"
            )
        );
        // 5 * 10 / 2^1 = 25
        assert_eq!(
            texts_at_level(ITEM_TOHIT_PERLEVEL, 5, 10),
            pair(
                "+25 to Attack Rating (Based on Character Level)",
                "+25 au score d’attaque (Selon niv. du perso.)"
            )
        );
    }

    #[test]
    fn a_stat_per_level_is_rounded_down() {
        // 13 * 5 / 8 = 8.125 → 8
        assert_eq!(
            texts_at_level(ITEM_ARMOR_PERLEVEL, 13, 5).0,
            Some("+8 Defense (Based on Character Level)".to_owned())
        );
        // -3 * 5 / 8 = -1.875 → -2 (toward negative infinity), not -1
        assert_eq!(
            texts_at_level(ITEM_ARMOR_PERLEVEL, -3, 5).0,
            Some("-2 Defense (Based on Character Level)".to_owned())
        );
    }

    /// Texts of stat `id` with its parameter `layer`, in English and in French.
    fn texts_with(id: i32, layer: i32, value: i32) -> (Option<String>, Option<String>) {
        let describer = ItemDescriber::game(GameKind::Warlock);
        (
            describer.stat_text(id, layer, value, 50, En),
            describer.stat_text(id, layer, value, 50, Fr),
        )
    }

    // itemstatcost.txt, stats with a parameter
    const ITEM_ADDCLASSSKILLS: i32 = 83;
    const ITEM_NONCLASSSKILL: i32 = 97;
    const ITEM_SINGLESKILL: i32 = 107;
    const ITEM_AURA: i32 = 151;
    const ITEM_REANIMATE: i32 = 155;
    const ATTACK_VS_MONTYPE: i32 = 179;
    const ITEM_ADDSKILL_TAB: i32 = 188;
    const ITEM_SKILLONHIT: i32 = 198;
    const ITEM_CHARGED_SKILL: i32 = 204;

    // skills.txt; skill 156 (Fire Hit) has no class and its name key is not in the strings
    const ICE_BLAST: i32 = 45;
    const TELEPORT: i32 = 54;
    const BLIZZARD: i32 = 59;
    const MEDITATION: i32 = 120;
    const FIRE_HIT: i32 = 156;
    const BIND_DEMON: i32 = 382;
    const CRITICAL_STRIKE: i32 = 9;

    // charstats.txt, without the Expansion row
    const AMAZON: i32 = 0;
    const PALADIN: i32 = 3;
    const BARBARIAN: i32 = 4;

    #[test]
    fn function_13_adds_the_skill_levels_of_the_class_of_the_parameter() {
        assert_eq!(
            texts_with(ITEM_ADDCLASSSKILLS, PALADIN, 3),
            pair(
                "+3 to Paladin Skill Levels",
                "+3 aux niv. de compétence du Paladin"
            )
        );
    }

    #[test]
    fn function_13_has_no_text_for_0() {
        assert_eq!(texts_with(ITEM_ADDCLASSSKILLS, PALADIN, 0), (None, None));
    }

    #[test]
    fn function_14_adds_the_skill_levels_of_a_tab_of_the_class() {
        assert_eq!(
            texts_with(ITEM_ADDSKILL_TAB, BARBARIAN << 3, 2),
            pair(
                "+2 to Combat Skills (Barbarian Only)",
                "+2 aux compétences de combat (Barbare uniquement)"
            )
        );
        assert_eq!(
            texts_with(ITEM_ADDSKILL_TAB, BARBARIAN << 3 | 2, 1),
            pair(
                "+1 to Warcries (Barbarian Only)",
                "+1 aux cris de guerre (Barbare uniquement)"
            )
        );
        assert_eq!(
            texts_with(ITEM_ADDSKILL_TAB, AMAZON << 3, 1),
            pair(
                "+1 to Bow and Crossbow Skills (Amazon Only)",
                "+1 à l’arc et à l’arbalète (Amazone uniquement)"
            )
        );
    }

    #[test]
    fn function_14_has_no_text_for_an_unknown_class_or_tab() {
        assert_eq!(
            texts_with(ITEM_ADDSKILL_TAB, BARBARIAN << 3 | 3, 1),
            (None, None)
        );
        assert_eq!(texts_with(ITEM_ADDSKILL_TAB, 8 << 3, 1), (None, None));
    }

    #[test]
    fn function_15_casts_a_skill_of_a_level() {
        assert_eq!(
            texts_with(ITEM_SKILLONHIT, ICE_BLAST << 6 | 10, 10),
            pair(
                "10% Chance to cast level 10 Ice Blast on striking",
                "10% de chances de lancer Décharge de glace - niv.\u{a0}10 en touchant"
            )
        );
    }

    #[test]
    fn function_16_names_the_skill_of_the_parameter() {
        assert_eq!(
            texts_with(ITEM_AURA, MEDITATION, 13),
            pair(
                "Level 13 Meditation Aura When Equipped",
                "Aura de niveau 13 pour Méditation quand équipé"
            )
        );
    }

    #[test]
    fn function_28_names_the_skill_of_the_parameter() {
        assert_eq!(
            texts_with(ITEM_NONCLASSSKILL, CRITICAL_STRIKE, 3),
            pair("+3 to Critical Strike", "+3 à Coup critique")
        );
    }

    #[test]
    fn an_unknown_skill_is_named_by_its_identifier() {
        assert_eq!(
            texts_with(ITEM_NONCLASSSKILL, 9999, 1),
            pair("+1 to #9999", "+1 à #9999")
        );
    }

    #[test]
    fn a_skill_without_string_is_named_by_its_key() {
        assert_eq!(
            texts_with(ITEM_NONCLASSSKILL, FIRE_HIT, 1),
            pair("+1 to Fire Hit", "+1 à Fire Hit")
        );
    }

    #[test]
    fn function_24_gives_the_charges_of_a_skill_of_a_level() {
        // 18 charges out of 20
        assert_eq!(
            texts_with(ITEM_CHARGED_SKILL, TELEPORT << 6 | 1, 20 << 8 | 18),
            pair(
                "Level 1 Teleport (18/20 Charges)",
                "Niveau 1 Téléportation (18/20 charges)"
            )
        );
    }

    #[test]
    fn function_27_adds_the_class_of_the_skill() {
        assert_eq!(
            texts_with(ITEM_SINGLESKILL, BLIZZARD, 1),
            pair(
                "+1 to Blizzard (Sorceress Only)",
                "+1 à Blizzard (Sorcière uniquement)"
            )
        );
        assert_eq!(
            texts_with(ITEM_SINGLESKILL, BIND_DEMON, 1),
            pair(
                "+1 to Bind Demon (Warlock Only)",
                "+1 à Lier un démon (Démoniste uniquement)"
            )
        );
    }

    #[test]
    fn function_27_without_class_adds_nothing() {
        assert_eq!(
            texts_with(ITEM_SINGLESKILL, FIRE_HIT, 2),
            pair("+2 to Fire Hit", "+2 à Fire Hit")
        );
        assert_eq!(
            texts_with(ITEM_SINGLESKILL, 9999, 2),
            pair("+2 to #9999", "+2 à #9999")
        );
    }

    #[test]
    fn functions_22_and_23_name_the_monster_of_the_parameter() {
        assert_eq!(
            texts_with(ITEM_REANIMATE, 1, 10),
            pair(
                "10% Reanimate as: Returned",
                "10% ranimé(s) sous forme de\u{a0}: Ranimé"
            )
        );
        // the text of function 22 has no place for the monster
        assert_eq!(
            texts_with(ATTACK_VS_MONTYPE, 1, 50),
            pair(
                "50% to Attack Rating versus",
                "50% au score d’attaque contre"
            )
        );
    }

    #[test]
    fn an_unknown_monster_is_named_by_its_index() {
        assert_eq!(
            texts_with(ITEM_REANIMATE, 5, 10),
            pair(
                "10% Reanimate as: #5",
                "10% ranimé(s) sous forme de\u{a0}: #5"
            )
        );
    }
}
