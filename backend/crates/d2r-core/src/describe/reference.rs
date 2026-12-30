//! Reference description of a unique or a set item: the whole card of an item that nobody has
//! to own, from the game tables alone. It joins the base part (`reference_base`), the property
//! lines with their ranges (`table_rows`), the other effects of the properties
//! (`properties::effects`) and the bonuses of the set.

use d2r_game_data::codec_tables::ItemBase;
use d2r_game_data::language::Language;
use d2r_game_data::properties::Property;
use d2r_game_data::properties::effects::Effect;
use d2r_game_data::uniques_and_sets::{OwnBonusCondition, SetItemDef};
use serde::Serialize;

use super::item_describer::ItemDescriber;
use super::reference_base::{BaseRange, ReferenceBase, ReferenceBaseError};
use super::stats::{Line, SpanStat};
use super::table_rows::{RowStats, WithoutLine};
use super::text_format::plain;
use crate::translations;

// itemstatcost.txt
/// Levels of the skills of a class.
const ITEM_ADDCLASSSKILLS: i32 = 83;
/// Levels of one skill of a class.
const ITEM_SINGLESKILL: i32 = 107;
/// An indestructible item.
const ITEM_INDESCTRUCTIBLE: i32 = 152;

/// A unique or a set item described from the tables.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceItem {
    /// Its base part, an item that is always ethereal having the requirements, the
    /// defense, the damage and the maximum durability of an ethereal item, an indestructible one
    /// having no durability.
    #[serde(flatten)]
    pub base: ReferenceBase,
    /// Lowest and highest number of sockets its row gives, `None` when it gives none.
    pub sockets: Option<BaseRange>,
    /// Whether the item is always ethereal.
    pub ethereal: bool,
    /// The lines of its properties, in the order of the game, with those of its own set bonuses
    /// that always count.
    pub properties: Vec<ReferenceProperty>,
    /// The bonuses that come with other pieces of its set: its own ones, the partial ones of the
    /// set by number of pieces, then those of the full set.
    pub set_bonuses: Vec<ReferenceSetBonus>,
    /// Number of properties and of set bonuses that the tables do not let describe.
    pub undescribed: usize,
}

/// A property line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ReferenceProperty {
    /// Text of the game, with the ranges.
    pub text: String,
    /// Lowest number of its only range; left out of the JSON for a line without range, or with
    /// two.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
    /// Highest number of its only range; left out like `min`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
}

/// Bonuses that come together.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ReferenceSetBonus {
    /// Number of pieces of the set worn that gives them; left out of the JSON for the full set,
    /// and when each line names the piece it needs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pieces: Option<u8>,
    /// Whether they need the full set.
    pub full: bool,
    /// Whether they are those of the item, or those of the set.
    pub own: bool,
    /// Their lines, in the order of the game, with their ranges.
    pub lines: Vec<String>,
}

impl From<Line> for ReferenceProperty {
    fn from(line: Line) -> ReferenceProperty {
        ReferenceProperty {
            text: line.text,
            min: line.range.map(|range| range.min),
            max: line.range.map(|range| range.max),
        }
    }
}

/// What a list of properties gives.
#[derive(Default)]
struct DescribedProperties {
    lines: Vec<Line>,
    sockets: Option<BaseRange>,
    ethereal: bool,
    indestructible: bool,
    undescribed: usize,
}

impl ItemDescriber<'_> {
    /// Description of the unique or set item of key `key` (`unique:<id>`, `set:<id>`), in
    /// `language`.
    ///
    /// # Errors
    ///
    /// [`ReferenceBaseError`] if the tables of this describer know no such item, or not its base.
    pub fn describe_reference(
        &self,
        key: &str,
        language: Language,
    ) -> Result<ReferenceItem, ReferenceBaseError> {
        let (row, base) = self.row_and_base(key)?;
        let permanent = row.set_item.into_iter();
        let permanent = permanent.flat_map(SetItemDef::permanent_bonuses);
        let properties = row.properties.iter().chain(permanent);
        let own = self.described_properties(properties, base, language);
        let mut base_part = self.base_part(key, &row, base, own.ethereal, language);
        if own.indestructible {
            base_part.max_durability = None;
        } else if own.ethereal {
            base_part.max_durability = base_part.max_durability.map(|maximum| maximum / 2 + 1);
        }
        let (set_bonuses, of_the_bonuses) =
            row.set_item.map_or_else(Default::default, |set_item| {
                self.described_set_bonuses(set_item, base, language)
            });
        Ok(ReferenceItem {
            base: base_part,
            sockets: own.sockets,
            ethereal: own.ethereal,
            properties: own.lines.into_iter().map(ReferenceProperty::from).collect(),
            set_bonuses,
            undescribed: own.undescribed + of_the_bonuses,
        })
    }

    /// Description of `properties`, those of the row of an item of base `base` or bonuses that
    /// come together.
    fn described_properties<'p>(
        &self,
        properties: impl IntoIterator<Item = &'p Property>,
        base: &ItemBase,
        language: Language,
    ) -> DescribedProperties {
        let rows: Vec<(usize, &Property)> = properties.into_iter().enumerate().collect();
        let RowStats {
            given,
            without_line,
        } = self.rows_stats(&rows);
        let mut stats: Vec<SpanStat> = given.into_iter().flat_map(|(_, stats)| stats).collect();
        let mut described = DescribedProperties::default();
        let mut random = Vec::new();
        for (index, reason) in without_line {
            let effect = (reason == WithoutLine::OtherFunction)
                .then(|| {
                    let (_, property) = rows[index];
                    let (tables, skills) = (self.codec, self.skills_and_classes);
                    self.properties.effect(tables, skills, base, property)
                })
                .flatten();
            match effect {
                Some(Effect::Stats(fixed)) => stats.extend(fixed.into_iter().map(SpanStat::fixed)),
                Some(Effect::Sockets { min, max }) => {
                    let [min, max] =
                        [min, max].map(|end| u32::try_from(end).expect("a number of sockets"));
                    described.sockets = Some(BaseRange { min, max });
                }
                Some(Effect::Ethereal) => described.ethereal = true,
                Some(Effect::RandomSkill { levels, class_id }) => {
                    let text = self.random_skill_text(levels, class_id, language);
                    random.push((text, ITEM_SINGLESKILL));
                }
                Some(Effect::RandomClassSkills { levels }) => {
                    let text = self.random_class_skills_text(levels, language);
                    random.push((text, ITEM_ADDCLASSSKILLS));
                }
                None => described.undescribed += 1,
            }
        }
        described.indestructible = stats.iter().any(|stat| stat.id == ITEM_INDESCTRUCTIBLE);
        described.lines = self.lines_as_saved(stats, language);
        for (text, stat) in random {
            self.insert_line(&mut described.lines, text, stat);
        }
        described
    }

    /// The bonuses that `set_item`, of base `base`, gets from the other pieces of its set, and the
    /// number of those that cannot be described. A list of bonuses without line is left out.
    fn described_set_bonuses(
        &self,
        set_item: &SetItemDef,
        base: &ItemBase,
        language: Language,
    ) -> (Vec<ReferenceSetBonus>, usize) {
        let tables = self.uniques_and_sets;
        let mut undescribed = 0;
        let mut lines = |bonuses: Vec<&Property>| -> Vec<String> {
            let described = self.described_properties(bonuses, base, language);
            undescribed += described.undescribed;
            described.lines.into_iter().map(|line| line.text).collect()
        };
        let mut bonuses = Vec::new();
        let mut with_a_piece = Vec::new();
        for list in 1..=5 {
            let own = set_item.own_bonuses.iter();
            let own = own.filter(|(number, _)| *number == list);
            let own = own.map(|(_, bonus)| bonus);
            match tables.own_bonus_condition(set_item, list) {
                Some(OwnBonusCondition::Pieces(pieces)) => {
                    bonuses.push(ReferenceSetBonus {
                        pieces: Some(pieces),
                        full: false,
                        own: true,
                        lines: lines(own.collect()),
                    });
                }
                Some(OwnBonusCondition::Piece(piece)) => {
                    let piece = plain(self.text(&piece.name_key, language));
                    with_a_piece.extend(lines(own.collect()).into_iter().map(|line| {
                        translations::text_with(
                            language,
                            "setBonus.withPiece",
                            &[("line", &line), ("piece", &piece)],
                        )
                    }));
                }
                None => {}
            }
        }
        bonuses.push(ReferenceSetBonus {
            pieces: None,
            full: false,
            own: true,
            lines: with_a_piece,
        });
        let of_the_set = tables.set_bonuses(&set_item.set_key);
        for pieces in 2..=5 {
            let partial = of_the_set.into_iter().flat_map(|bonuses| &bonuses.partial);
            let partial = partial.filter(|(number, _)| *number == usize::from(pieces));
            bonuses.push(ReferenceSetBonus {
                pieces: Some(pieces),
                full: false,
                own: false,
                lines: lines(partial.map(|(_, bonus)| bonus).collect()),
            });
        }
        let full = of_the_set.into_iter().flat_map(|bonuses| &bonuses.full);
        bonuses.push(ReferenceSetBonus {
            pieces: None,
            full: true,
            own: false,
            lines: lines(full.collect()),
        });
        bonuses.retain(|bonus| !bonus.lines.is_empty());
        (bonuses, undescribed)
    }
}

#[cfg(test)]
mod tests {
    use d2r_game_data::game_kind::GameKind::{self, Expansion, Warlock};
    use d2r_game_data::language::Language::{self, En, Fr};
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_game_data::uniques_and_sets::UniquesAndSets;
    use d2r_test_tag::tag;

    use super::{ReferenceItem, ReferenceSetBonus};
    use crate::describe::item_describer::ItemDescriber;
    use crate::describe::reference_base::{BaseRange, ReferenceBaseError};

    fn described(kind: GameKind, key: &str, language: Language) -> ReferenceItem {
        let item = ItemDescriber::game(kind).describe_reference(key, language);
        item.expect("an item of the tables")
    }

    /// The property lines of the item `key`, in Reign of the Warlock.
    fn lines(key: &str, language: Language) -> Vec<String> {
        let properties = described(Warlock, key, language).properties;
        properties.into_iter().map(|line| line.text).collect()
    }

    #[tag(unit)]
    #[test]
    fn a_property_line_has_its_range_when_its_value_varies() {
        // The Gnasher
        let properties = described(Warlock, "unique:0", En).properties;
        assert_eq!(
            serde_json::to_string(&properties[..2]).expect("serializable"),
            r#"[{"text":"+(60-70)% Enhanced Damage","min":60,"max":70},{"text":"+20% Chance of Crushing Blow"}]"#
        );
        assert_eq!(properties.len(), 4);
    }

    #[tag(unit)]
    #[test]
    fn the_charges_and_the_indestructible_line_are_at_the_place_of_the_game() {
        // Hellrack: its charges between its other lines
        assert_eq!(
            lines("unique:328", En),
            [
                "+20% Increased Attack Speed",
                "+(180-230)% Enhanced Damage",
                "(100-150)% Bonus to Attack Rating",
                "Adds 63-324 fire damage",
                "Adds 63-324 lightning damage",
                "Adds 63-324 cold damage",
                "Level 18 Immolation Arrow (150/150 Charges)",
            ]
        );
        assert_eq!(lines("unique:261", En)[0], "Indestructible");
        // Tomb Reaver
        assert!(lines("unique:298", En).contains(&"10% Reanimate as: Returned".to_owned()));
    }

    #[tag(unit)]
    #[test]
    fn what_the_game_picks_at_random_is_at_the_place_of_its_stat() {
        // Hellfire Torch, whose class has the priority of the skills of a class
        assert_eq!(
            lines("unique:400", En),
            [
                "5% Chance to cast level 10 Firestorm on striking",
                "+3 to a Random Class' Skill Levels",
                "+(10-20) to all Attributes",
                "All Resistances +(10-20)",
                "+8 to Light Radius",
                "Level 30 Hydra (10/10 Charges)",
            ]
        );
        // Ormus' Robes, whose skill has the priority of the levels of a skill of a class
        assert_eq!(
            lines("unique:358", En),
            [
                "+20% Faster Cast Rate",
                "+(10-15)% to Fire Skill Damage",
                "+(10-15)% to Lightning Skill Damage",
                "+(10-15)% to Cold Skill Damage",
                "+3 to a random skill (Sorceress Only)",
                "+(10-20) Defense",
                "Regenerate Mana (10-15)%",
            ]
        );
        assert_eq!(
            lines("unique:358", Fr)[4],
            "+3 à une compétence aléatoire (Sorcière uniquement)"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_sockets_are_a_range_the_same_number_twice_when_it_is_fixed() {
        let sockets = |key| described(Warlock, key, En).sockets;
        // Crown of Ages, Hellrack, The Gnasher
        assert_eq!(sockets("unique:344"), Some(BaseRange { min: 1, max: 2 }));
        assert_eq!(sockets("unique:328"), Some(BaseRange { min: 2, max: 2 }));
        assert_eq!(sockets("unique:0"), None);
    }

    #[tag(unit)]
    #[test]
    fn an_item_always_ethereal_requires_10_less_and_has_half_its_durability_plus_1() {
        let state = |key| {
            let item = described(Warlock, key, En);
            let base = item.base;
            let attributes = (base.strength_req, base.dexterity_req);
            (item.ethereal, attributes, base.max_durability)
        };
        // Wraithflight, a Ghost Glaive (89 strength, 137 dexterity, durability 16)
        let ethereal = state("unique:386");
        assert_eq!(ethereal, (true, (Some(79), Some(127)), Some(9)));
        // Ethereal Edge, indestructible: no durability
        let indestructible = state("unique:324");
        assert_eq!(indestructible, (true, (Some(156), Some(55)), None));
        // The Gnasher
        assert!(!state("unique:0").0);
    }

    #[tag(unit)]
    #[test]
    fn an_item_always_ethereal_has_half_more_damage_than_its_base() {
        let damages = |key| {
            let base = described(Warlock, key, En).base;
            (
                base.one_hand_damage,
                base.two_hand_damage,
                base.throw_damage,
            )
        };
        let range = |min, max| Some(BaseRange { min, max });
        // Ethereal Edge, a Silver-edged Axe (62 to 110)
        assert_eq!(damages("unique:324"), (None, range(93, 165), None));
        // Ghostflame, a Legend Spike (31 to 47)
        assert_eq!(damages("unique:333").0, range(46, 70));
        // Shadowkiller, a Battle Cestus (36 to 42)
        assert_eq!(damages("unique:334").0, range(54, 63));
        // Wraithflight, a Ghost Glaive (19 to 60, thrown 30 to 85)
        let thrown = (range(28, 90), None, range(45, 127));
        assert_eq!(damages("unique:386"), thrown);
    }

    #[tag(unit)]
    #[test]
    fn an_indestructible_item_has_no_durability_and_keeps_its_line() {
        // Immortal King's Stone Crusher, then Crown of Ages
        for key in ["set:75", "unique:344"] {
            assert_eq!(
                described(Warlock, key, En).base.max_durability,
                None,
                "{key}"
            );
            assert_eq!(lines(key, En)[0], "Indestructible", "{key}");
        }
        // The Gnasher
        let gnasher = described(Warlock, "unique:0", En).base;
        assert!(gnasher.max_durability.is_some());
    }

    #[tag(unit)]
    #[test]
    fn the_properties_that_the_tables_do_not_explain_are_counted() {
        let undescribed = |kind, key| described(kind, key, En).undescribed;
        // an unknown code, a skill without level, a monster without name
        assert_eq!(undescribed(Expansion, "unique:22"), 1);
        assert_eq!(undescribed(Warlock, "unique:137"), 1);
        assert_eq!(undescribed(Warlock, "unique:182"), 1);
        // The Gnasher, then a durability, which the game never writes: Bloodletter
        assert_eq!(undescribed(Warlock, "unique:0"), 0);
        assert_eq!(undescribed(Warlock, "unique:7"), 0);
    }

    #[tag(unit)]
    #[test]
    fn a_key_of_another_entry_is_an_error() {
        for key in ["rune:r15", "runeword:Enigma", "unique:9999"] {
            let error = ItemDescriber::game(Warlock).describe_reference(key, En);
            let key = key.to_owned();
            assert_eq!(error, Err(ReferenceBaseError::UnknownItem { key }));
        }
    }

    fn bonus(pieces: Option<u8>, own: bool, lines: &[&str]) -> ReferenceSetBonus {
        ReferenceSetBonus {
            pieces,
            full: pieces.is_none() && !own,
            own,
            lines: lines.iter().map(|&line| line.to_owned()).collect(),
        }
    }

    #[tag(unit)]
    #[test]
    fn a_set_item_has_its_own_bonuses_then_those_of_its_set_by_number_of_pieces() {
        // Civerb's Icon
        assert_eq!(
            described(Warlock, "set:1", En).set_bonuses,
            [
                bonus(Some(2), true, &["Cold Resist +25%"]),
                bonus(Some(3), true, &["+25 Defense"]),
                bonus(Some(2), false, &["Fire Resist +25%"]),
                bonus(
                    None,
                    false,
                    &[
                        "25% Bonus to Attack Rating",
                        "+200% Damage to Undead",
                        "+50 Defense",
                        "+15 to Strength",
                        "Lightning Resist +25%",
                    ]
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_own_bonuses_that_need_a_given_piece_name_it() {
        let own = |language| {
            let bonuses = described(Warlock, "set:0", language).set_bonuses;
            bonuses.into_iter().find(|bonus| bonus.own)
        };
        assert_eq!(
            own(En),
            Some(bonus(
                None,
                true,
                &[
                    "+(21-22) to Mana (with Civerb's Icon)",
                    "Poison Resist +(25-26)% (with Civerb's Cudgel)",
                ]
            ))
        );
        assert_eq!(own(Fr).expect("own bonuses").lines.len(), 2);
    }

    #[tag(unit)]
    #[test]
    fn a_set_bonus_that_the_tables_do_not_explain_is_counted_and_its_empty_list_left_out() {
        let uniques_and_sets = UniquesAndSets::parse(
            "",
            "index\t*ID\tset\titem\tadd func\tprop1\tmin1\tmax1\taprop1a\tamin1a\tamax1a\n\
             Ring\t1\tPair\trin\t2\t*hp\t5\t5\t*mana\t5\t5\n",
            "index\tFCode1\tFMin1\tFMax1\tFCode2\tFMin2\tFMax2\n\
             Pair\tstr\t5\t5\t*enr\t5\t5\n",
            SkillsAndClasses::game(Warlock),
        );
        let describer = ItemDescriber {
            uniques_and_sets: &uniques_and_sets,
            ..ItemDescriber::game(Warlock)
        };
        let ring = describer.describe_reference("set:1", En).expect("its row");
        assert_eq!(ring.undescribed, 3);
        assert_eq!(ring.set_bonuses, [bonus(None, false, &["+5 to Strength"])]);
    }

    #[tag(unit)]
    #[test]
    fn a_reference_item_is_written_in_one_object_after_the_fields_of_its_base() {
        // Civerb's Ward
        let text = serde_json::to_string(&described(Warlock, "set:0", En)).expect("serializable");
        assert_eq!(
            text,
            r#"{"key":"set:0","name":"Civerb's Ward","baseName":"Large Shield","code":"lrg","category":"shld","categoryLabel":"Shields","quality":"set","qualityLabel":"Set","tier":"normal","uniqueId":null,"setItemId":0,"setKey":"Civerb's Vestments","invWidth":2,"invHeight":3,"requiredClass":null,"levelReq":9,"strengthReq":34,"dexterityReq":null,"defense":{"min":12,"max":14},"oneHandDamage":null,"twoHandDamage":null,"throwDamage":null,"maxDurability":24,"sockets":null,"ethereal":false,"properties":[{"text":"15% Increased Chance of Blocking"},{"text":"+15 Defense"}],"setBonuses":[{"full":false,"own":true,"lines":["+(21-22) to Mana (with Civerb's Icon)","Poison Resist +(25-26)% (with Civerb's Cudgel)"]},{"pieces":2,"full":false,"own":false,"lines":["Fire Resist +25%"]},{"full":true,"own":false,"lines":["25% Bonus to Attack Rating","+200% Damage to Undead","+50 Defense","+15 to Strength","Lightning Resist +25%"]}],"undescribed":0}"#
        );
    }

    #[tag(unit)]
    #[test]
    fn a_unique_has_no_set_bonus() {
        assert_eq!(described(Warlock, "unique:0", En).set_bonuses, []);
    }
}
