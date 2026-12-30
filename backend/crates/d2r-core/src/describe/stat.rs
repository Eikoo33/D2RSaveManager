//! Text of a stat, with the choice of the key and of the value of a stat described alone.

use d2r_game_data::codec_tables::StatDef;
use d2r_game_data::language::Language;

use super::badges::{Badge, BadgeStat};
use super::item_describer::ItemDescriber;
use super::span::Span;
use super::stats::PerLevel;
use super::text_format::{Arg, format, plain};
use crate::translations;

/// Text of a statistic summed over several items.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummedStatText {
    /// The text of the game, with the sum when the text has a place for it.
    pub text: String,
    /// Whether the text shows a number: false for "Knockback" or "Cannot Be Frozen".
    pub numbered: bool,
}

/// The number the text of description function `func` shows for the value `value` of the save:
/// a percentage for the functions 5 and 10, whose value is in 128ths, rounded toward 0.
pub(crate) const fn shown_value(func: i32, value: i64) -> i64 {
    let (exact, unit) = shown_fraction(func, value);
    exact / unit
}

/// The same number before it is rounded, as a numerator and its denominator.
pub(crate) const fn shown_fraction(func: i32, value: i64) -> (i64, i64) {
    match func {
        5 | 10 => (value * 100, 128),
        _ => (value, 1),
    }
}

/// The numbers the text of description function `func` shows for the values `value`: those of
/// [`shown_value`], without their minus for the function 29, whose texts say "Reduced by" and
/// "Increased by".
fn shown(func: i32, value: Span) -> Span {
    match func {
        29 => value.map(i64::abs),
        _ => value.map(|value| shown_value(func, value)),
    }
}

impl ItemDescriber<'_> {
    /// The factor, 1 or -1, that gives the sign the text of the sum `sum` of `def` shows to
    /// `shown_value` of that sum and of its parts: -1 when the string of the game writes the
    /// minus itself ("-%d%% to Enemy Fire Resistance"), or when function 29 drops the minus of
    /// a negative sum ("Physical Damage Received Increased by 10%").
    pub(crate) fn shown_sign(&self, def: &StatDef, sum: i64) -> i64 {
        // the strings of every language agree on the sign
        let text = self.text(text_key(def, Span::fixed(sum)), Language::En);
        if text.contains("-%d") || (def.desc_func == 29 && sum < 0) {
            -1
        } else {
            1
        }
    }

    /// Text of the sum `value` of stat `id` over several items, with its parameter `layer`. The
    /// sum of a stat "per level" is already resolved: it is shown as it is. `None` if the stat is
    /// unknown, has no description or varies with the time of the game.
    pub fn summed_stat_text(
        &self,
        id: i32,
        layer: i32,
        value: i64,
        language: Language,
    ) -> Option<SummedStatText> {
        // a value by time packs several numbers: its sum has no meaning
        let def = self
            .codec
            .stat(id)
            .filter(|def| !matches!(def.desc_func, 0 | 17 | 18))?;
        let text = self.resolved_stat_text(def, layer, Span::fixed(value), language)?;
        // only the texts of function 11 hold a digit of their own, "Repairs 1 durability": they
        // count as numbered, even "per second", which does not show the value
        let numbered = text.contains(|c: char| c.is_ascii_digit());
        Some(SummedStatText { text, numbered })
    }

    /// Text of stat `id` described alone, with its parameter `layer` and its values `value`, a
    /// value per character level written as `per_level` says; `None` if the stat is unknown or
    /// has no description.
    pub(super) fn stat_text(
        &self,
        id: i32,
        layer: i32,
        value: Span,
        per_level: PerLevel,
        language: Language,
    ) -> Option<String> {
        let def = self.codec.stat(id).filter(|def| def.desc_func != 0)?;
        let value = match per_level {
            _ if !def.name.contains("perlevel") => value,
            // every stat described "per level" has an operation parameter
            PerLevel::At(level) => value.map(|value| self::per_level(value, level, def.op_param)),
            PerLevel::Rule => return Some(self.per_level_rule(def, value, language)),
        };
        self.resolved_stat_text(def, layer, value, language)
    }

    /// The rule of `def`, a stat per character level of description function 19, of the single
    /// value `value`: its text with the number each level adds, all its decimals written, then
    /// "Per Level" in place of "(Based on Character Level)".
    fn per_level_rule(&self, def: &StatDef, value: Span, language: Language) -> String {
        let number = Arg::Fraction {
            numerator: value.min,
            bits: u32::try_from(def.op_param).expect("a power of two"),
            language,
        };
        let text = format(self.text(text_key(def, value), language), &[number]);
        self.with_str2(&text, "ModStre10c", language)
    }

    /// The numbers the text of stat `id`, known, described alone, shows for its values `value`.
    pub(super) fn shown_values(&self, id: i32, value: Span) -> Span {
        shown(
            self.codec.stat(id).expect("described stat").desc_func,
            value,
        )
    }

    /// Text of the stat `def`, which has a description function, with its parameter `layer` and
    /// its values `value`, any level of the character already applied.
    fn resolved_stat_text(
        &self,
        def: &StatDef,
        layer: i32,
        value: Span,
        language: Language,
    ) -> Option<String> {
        let key = text_key(def, value);
        self.describe(def.desc_func, key, &def.desc_str2, layer, value, language)
    }

    /// Text of description function `func` with the text of `key`, the second text `str2`, the
    /// parameter `layer` and the values `value`; `None` if the function has nothing to show. The
    /// functions whose value packs or converts several numbers (11, 17, 18, 24) read a single one.
    pub(super) fn describe(
        &self,
        func: i32,
        key: &str,
        str2: &str,
        layer: i32,
        value: Span,
        language: Language,
    ) -> Option<String> {
        let shown = shown(func, value).arg();
        let text = self.text(key, language);
        let text = match func {
            11 => self.repair_text(value.min, language),
            // texts without value to insert ("Freezes target"): the value follows over 1
            12 => {
                if value.max > 1 {
                    format!("{text} {}", format("%+d", &[shown]))
                } else {
                    text.to_owned()
                }
            }
            13 => {
                if value == Span::fixed(0) {
                    return None;
                }
                // the parameter (3 bits) always names one of the 8 classes
                let class = self
                    .skills_and_classes
                    .class_def(layer)
                    .expect("class of the parameter");
                format(self.text(&class.all_skills, language), &[shown])
            }
            14 => return self.skill_tab_text(layer, value, language),
            15 => {
                let skill = self.skill_name(layer >> 6, language);
                format(
                    text,
                    &[shown, Arg::Int(i64::from(layer & 63)), Arg::Text(&skill)],
                )
            }
            16 | 28 => {
                let skill = self.skill_name(layer, language);
                format(text, &[shown, Arg::Text(&skill)])
            }
            17 | 18 => format(text, &[Arg::Int(((value.min >> 12) & 0x3FF) - 256)]),
            22 | 23 => {
                let monster = monster_name(layer, language);
                format(text, &[shown, Arg::Text(&monster)])
            }
            24 => {
                let skill = self.skill_name(layer >> 6, language);
                let charges = [Arg::Int(value.min & 0xFF), Arg::Int(value.min >> 8)];
                let level = Arg::Int(i64::from(layer & 63));
                format(text, &[level, Arg::Text(&skill), charges[0], charges[1]])
            }
            27 => self.class_skill_text(text, layer, shown, language),
            // functions 5, 10, 19 and 29, the only other ones of the tables: a text without % stays
            // as is
            _ => self.with_str2(&format(text, &[shown]), str2, language),
        };
        Some(text)
    }

    /// Badge of stat `id`, known, described alone on its line with its parameter `layer` and
    /// its values `value`, the lowest one being the number of the badge: the skill tab of description function 14, else the stat of `id`, if any.
    pub(super) fn stat_badge(
        &self,
        id: i32,
        layer: i32,
        value: Span,
        language: Language,
    ) -> Option<Badge> {
        let def = self.codec.stat(id).expect("described stat");
        if def.desc_func == 14 {
            self.skill_tab_badge(layer, value, language)
        } else {
            BadgeStat::of_stat(id).map(|stat| Badge::new(stat, value.min))
        }
    }

    /// Text of function 14: skill levels of a tab (`layer & 7`) of a class (`layer >> 3`),
    /// followed by the class; `None` if the class or the tab is unknown.
    fn skill_tab_text(&self, layer: i32, value: Span, language: Language) -> Option<String> {
        let (only, levels) = self.skill_tab_levels(layer, value, language)?;
        Some(format!("{levels} {}", plain(self.text(only, language))))
    }

    /// Badge of function 14: the class (`layer >> 3`) and the skill levels of its tab, without
    /// the class; `None` if the class or the tab is unknown.
    fn skill_tab_badge(&self, layer: i32, value: Span, language: Language) -> Option<Badge> {
        let (_, levels) = self.skill_tab_levels(layer, value, language)?;
        let class_id = u8::try_from(layer >> 3).expect("identifier of a known class");
        Some(Badge {
            class_id: Some(class_id),
            text: Some(levels),
            ..Badge::new(BadgeStat::SkillTab, value.min)
        })
    }

    /// Key of the "(class Only)" text of the class (`layer >> 3`) and the skill levels of its
    /// tab (`layer & 7`); `None` if the class or the tab is unknown.
    fn skill_tab_levels(
        &self,
        layer: i32,
        value: Span,
        language: Language,
    ) -> Option<(&str, String)> {
        let class = self.skills_and_classes.class_def(layer >> 3)?;
        let tab = class.skill_tabs.get((layer & 7) as usize)?;
        let levels = format(self.text(tab, language), &[value.arg()]);
        Some((&class.class_only, levels))
    }

    /// Text of function 27: a skill with its levels `shown`, followed by its class, if known.
    fn class_skill_text(&self, text: &str, skill: i32, shown: Arg, language: Language) -> String {
        let only = self
            .skills_and_classes
            .skill(skill)
            .and_then(|skill| self.skills_and_classes.class_def(skill.class_id))
            .map_or_else(String::new, |class| {
                plain(self.text(&class.class_only, language))
            });
        let name = self.skill_name(skill, language);
        let args = [shown, Arg::Text(&name), Arg::Text(&only)];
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
    fn repair_text(&self, value: i64, language: Language) -> String {
        let seconds = if value > 0 { 2500 / value } else { 0 };
        if seconds > 30 {
            let args = [Arg::Int(1), Arg::Int((seconds + 12) / 25)];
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

/// Key of the text of `def` for the values `value`, which have one sign; every described stat
/// has a negative text.
fn text_key(def: &StatDef, value: Span) -> &str {
    if value.min < 0 {
        &def.desc_str_neg
    } else {
        &def.desc_str_pos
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
fn per_level(value: i64, character_level: i32, op_param: i32) -> i64 {
    (value * i64::from(character_level)).div_euclid(1 << op_param)
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_test_tag::tag;

    use super::{PerLevel, Span, SummedStatText};
    use crate::describe::item_describer::ItemDescriber;

    /// Texts of stat `id` alone, without parameter, in English and in French, for a character
    /// of level 50.
    fn texts(id: i32, value: i32) -> (Option<String>, Option<String>) {
        texts_at_level(id, value, 50)
    }

    fn texts_at_level(id: i32, value: i32, level: i32) -> (Option<String>, Option<String>) {
        let describer = ItemDescriber::game(GameKind::Warlock);
        (
            describer.stat_text(id, 0, Span::fixed(value), PerLevel::At(level), En),
            describer.stat_text(id, 0, Span::fixed(value), PerLevel::At(level), Fr),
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

    #[tag(unit)]
    #[test]
    fn function_19_formats_the_value() {
        assert_eq!(
            texts(STRENGTH, 15),
            pair("+15 to Strength", "+15 à la Force")
        );
    }

    #[tag(unit)]
    #[test]
    fn a_negative_value_takes_the_negative_text() {
        assert_eq!(texts(HPREGEN, 5), pair("Replenish Life +5", "Rend +5 PV"));
        assert_eq!(texts(HPREGEN, 0), pair("Replenish Life +0", "Rend +0 PV"));
        assert_eq!(texts(HPREGEN, -3), pair("Drain Life -3", "Drain de vie -3"));
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_stat_or_a_stat_without_function_has_no_text() {
        assert_eq!(texts(HITPOINTS, 10), (None, None));
        assert_eq!(texts(9999, 10), (None, None));
        assert_eq!(texts(-1, 10), (None, None));
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn function_10_takes_the_value_in_128ths_like_function_5() {
        // no stat of the game uses function 10
        let describer = ItemDescriber::game(GameKind::Warlock);
        assert_eq!(
            describer.describe(10, "ModStr3u", "", 0, Span::fixed(32), En),
            Some("Hit Causes Monster to Flee +25%".to_owned())
        );
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn the_shown_sign_of_function_29_is_opposite_under_0_only() {
        let describer = ItemDescriber::game(GameKind::Warlock);
        let def = describer.codec.stat(DAMAGERESIST).expect("a stat");
        let signs = [-1, 0, 1].map(|sum| describer.shown_sign(def, sum));
        assert_eq!(signs, [-1, 1, 1]);
    }

    #[tag(unit)]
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

    #[tag(unit)]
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
            describer.stat_text(id, layer, Span::fixed(value), PerLevel::At(50), En),
            describer.stat_text(id, layer, Span::fixed(value), PerLevel::At(50), Fr),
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn function_13_has_no_text_for_0() {
        assert_eq!(texts_with(ITEM_ADDCLASSSKILLS, PALADIN, 0), (None, None));
    }

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn function_14_has_no_text_for_an_unknown_class_or_tab() {
        assert_eq!(
            texts_with(ITEM_ADDSKILL_TAB, BARBARIAN << 3 | 3, 1),
            (None, None)
        );
        assert_eq!(texts_with(ITEM_ADDSKILL_TAB, 8 << 3, 1), (None, None));
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn function_28_names_the_skill_of_the_parameter() {
        assert_eq!(
            texts_with(ITEM_NONCLASSSKILL, CRITICAL_STRIKE, 3),
            pair("+3 to Critical Strike", "+3 à Coup critique")
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_skill_is_named_by_its_identifier() {
        assert_eq!(
            texts_with(ITEM_NONCLASSSKILL, 9999, 1),
            pair("+1 to #9999", "+1 à #9999")
        );
    }

    #[tag(unit)]
    #[test]
    fn a_skill_without_string_is_named_by_its_key() {
        assert_eq!(
            texts_with(ITEM_NONCLASSSKILL, FIRE_HIT, 1),
            pair("+1 to Fire Hit", "+1 à Fire Hit")
        );
    }

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    #[tag(unit)]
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

    // itemstatcost.txt, stats summed over the items of a wearer
    const MANARECOVERYBONUS: i32 = 27;
    const MAGIC_DAMAGE_REDUCTION: i32 = 35;
    const LIFEDRAINMINDAM: i32 = 60;
    const ITEM_GOLDBONUS: i32 = 79;
    const ITEM_MAGICBONUS: i32 = 80;
    const ITEM_KNOCKBACK: i32 = 81;
    const ITEM_REDUCEDPRICES: i32 = 87;
    const ITEM_FASTERCASTRATE: i32 = 105;
    const ITEM_POISONLENGTHRESIST: i32 = 110;
    const ITEM_PREVENTHEAL: i32 = 117;
    const ITEM_MANAAFTERKILL: i32 = 138;
    const ITEM_SLOW: i32 = 150;
    const ITEM_CANNOTBEFROZEN: i32 = 153;
    const ITEM_PIERCE_FIRE_IMMUNITY: i32 = 189;

    /// The summed text of stat `id`, the same in both kinds of game.
    fn summed(id: i32, layer: i32, value: i64, language: Language) -> Option<SummedStatText> {
        let [expansion, warlock] = [GameKind::Expansion, GameKind::Warlock]
            .map(|kind| ItemDescriber::game(kind).summed_stat_text(id, layer, value, language));
        assert_eq!(expansion, warlock);
        warlock
    }

    /// Checks the summed text of stat `id` in English and in French, and whether it shows a
    /// number.
    #[track_caller]
    fn assert_summed(id: i32, layer: i32, value: i64, numbered: bool, en: &str, fr: &str) {
        for (language, text) in [(En, en), (Fr, fr)] {
            let expected = SummedStatText {
                text: text.to_owned(),
                numbered,
            };
            assert_eq!(summed(id, layer, value, language), Some(expected));
        }
    }

    #[tag(unit)]
    #[test]
    fn a_summed_stat_takes_the_text_of_the_game_with_its_number() {
        for (id, value, en, fr) in [
            (
                MANARECOVERYBONUS,
                25,
                "Regenerate Mana 25%",
                "Rend 25% de mana",
            ),
            (
                MAGIC_DAMAGE_REDUCTION,
                2,
                "Magic Damage Reduced by 2",
                "Dégâts magiques réduits de 2",
            ),
            (
                DAMAGERESIST,
                10,
                "Physical Damage Received Reduced by 10%",
                "Dégâts physiques subis réduits de 10\u{a0}%",
            ),
            (
                LIFEDRAINMINDAM,
                7,
                "7% Life stolen per hit",
                "7% de vie volée à chaque coup",
            ),
            (
                ITEM_GOLDBONUS,
                156,
                "156% Extra Gold from Monsters",
                "156% d’or suppl. sur les monstres",
            ),
            (
                ITEM_MAGICBONUS,
                111,
                "111% Better Chance of Getting Magic Items",
                "111% de chances suppl. d’obtenir des objets magiques",
            ),
            (
                ITEM_REDUCEDPRICES,
                11,
                "Reduces all Vendor Prices 11%",
                "Réduit les prix des marchands de 11%",
            ),
            (
                ITEM_FASTERCASTRATE,
                60,
                "+60% Faster Cast Rate",
                "Vitesse de sort très rapide\u{a0}: +60%",
            ),
            (
                ITEM_POISONLENGTHRESIST,
                25,
                "Poison Length Reduced by 25%",
                "Effet du poison réduit de 25%",
            ),
            (
                ITEM_MANAAFTERKILL,
                1,
                "+1 to Mana after each Kill",
                "+1 de mana après chaque victime",
            ),
            (
                ITEM_SLOW,
                10,
                "Slows Target by 10%",
                "Ralentit l’adversaire de 10%",
            ),
        ] {
            assert_summed(id, 0, value, true, en, fr);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_summed_stat_whose_text_has_no_place_for_the_number_is_not_numbered() {
        for (id, value, en, fr) in [
            (
                ITEM_PIERCE_FIRE_IMMUNITY,
                300,
                "Monster Fire Immunity is Sundered",
                "L’immunité au feu des monstres est brisée.",
            ),
            (ITEM_KNOCKBACK, 2, "Knockback", "Renversement"),
            (
                ITEM_CANNOTBEFROZEN,
                1,
                "Cannot Be Frozen",
                "Ne peut pas être gelé",
            ),
            (
                ITEM_PREVENTHEAL,
                1,
                "Prevent Monster Heal",
                "Empêche les monstres de guérir",
            ),
        ] {
            assert_summed(id, 0, value, false, en, fr);
        }
    }

    #[tag(unit)]
    #[test]
    fn a_summed_stat_with_a_parameter_names_its_skill() {
        assert_summed(
            ITEM_AURA,
            MEDITATION,
            13,
            true,
            "Level 13 Meditation Aura When Equipped",
            "Aura de niveau 13 pour Méditation quand équipé",
        );
        assert_summed(
            ITEM_SKILLONHIT,
            ICE_BLAST << 6 | 10,
            15,
            true,
            "15% Chance to cast level 10 Ice Blast on striking",
            "15% de chances de lancer Décharge de glace - niv.\u{a0}10 en touchant",
        );
    }

    #[tag(unit)]
    #[test]
    fn a_summed_stat_per_level_is_not_resolved_again() {
        assert_summed(
            ITEM_ARMOR_PERLEVEL,
            0,
            12,
            true,
            "+12 Defense (Based on Character Level)",
            "+12 à la défense (Selon niv. du perso.)",
        );
    }

    #[tag(unit)]
    #[test]
    fn a_summed_stat_by_time_unknown_or_without_function_has_no_text() {
        for id in [ITEM_ARMOR_BYTIME, ITEM_ARMORPERCENT_BYTIME, HITPOINTS, 9999] {
            assert_eq!(summed(id, 0, 300 << 12, En), None, "stat {id}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_negative_sum_takes_the_negative_text() {
        assert_summed(HPREGEN, 0, -3, true, "Drain Life -3", "Drain de vie -3");
    }

    #[tag(unit)]
    #[test]
    fn a_sum_in_128ths_is_a_percentage() {
        assert_summed(
            ITEM_HOWL,
            0,
            64,
            true,
            "Hit Causes Monster to Flee +50%",
            "Le monstre touché s’enfuit à +50%",
        );
    }

    #[tag(unit)]
    #[test]
    fn a_sum_of_function_12_shows_its_number_over_1() {
        assert_summed(
            ITEM_FREEZE,
            0,
            1,
            false,
            "Freezes target",
            "Immobilise l’adversaire",
        );
        assert_summed(
            ITEM_FREEZE,
            0,
            2,
            true,
            "Freezes target +2",
            "Immobilise l’adversaire +2",
        );
    }

    #[tag(unit)]
    #[test]
    fn a_sum_may_exceed_the_value_of_one_item() {
        // 128 * 2^31 128ths: over i32, even before the percentage is taken
        assert_summed(
            ITEM_HOWL,
            0,
            1 << 38,
            true,
            "Hit Causes Monster to Flee +214748364800%",
            "Le monstre touché s’enfuit à +214748364800%",
        );
    }

    #[tag(unit)]
    #[test]
    fn every_summed_text_is_numbered_when_its_number_changes_it() {
        for kind in [GameKind::Expansion, GameKind::Warlock] {
            let describer = ItemDescriber::game(kind);
            for (id, language) in (0..368).flat_map(|id| [(id, En), (id, Fr)]) {
                // far enough apart for the 128ths; the first one is low enough for function 11 to show
                // a duration, "per second" being the same text for every high value
                let [some, more] =
                    [10, 1000].map(|value| describer.summed_stat_text(id, 0, value, language));
                assert_eq!(
                    some.as_ref().is_some_and(|text| text.numbered),
                    some != more,
                    "stat {id}: {some:?}"
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn every_stat_per_level_of_the_game_adds_its_value_over_a_power_of_two_at_each_level() {
        for kind in GameKind::ALL {
            let describer = ItemDescriber::game(kind);
            let mut described = 0;
            for id in 0..520 {
                let Some(def) = describer
                    .codec
                    .stat(id)
                    .filter(|def| def.name.contains("perlevel") && def.desc_func != 0)
                else {
                    continue;
                };
                described += 1;
                // "(Based on Character Level)" is the text the rule replaces
                assert_eq!(def.desc_func, 19, "{}", def.name);
                assert_eq!(def.desc_str2, "increaseswithplaylevelX", "{}", def.name);
                assert!([1, 3].contains(&def.op_param), "{}", def.name);
                // at a level that needs no rounding, the item shows level times the rule
                let rule = describer.stat_text(id, 0, Span::fixed(12), PerLevel::Rule, En);
                let rule = rule.expect("a text");
                let number = if def.op_param == 1 { "6" } else { "1.5" };
                assert!(rule.ends_with(" Per Level"), "{rule}");
                assert!(rule.contains(number), "{rule}");
                let computed = describer.stat_text(id, 0, Span::fixed(12), PerLevel::At(8), En);
                let expected = rule
                    .replace(number, if def.op_param == 1 { "48" } else { "12" })
                    .replace(" Per Level", " (Based on Character Level)");
                assert_eq!(computed, Some(expected));
            }
            assert_eq!(described, 37, "{kind:?}");
        }
    }
}
