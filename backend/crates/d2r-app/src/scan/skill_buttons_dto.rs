//! The skills of the two buttons of a character with a weapon set, as the API answers them: those
//! that it can put on them, those that they hold, and the values of these.

use d2r_core::placement::attributes::WeaponSet;
use d2r_core::statistics::auras::AuraChoice;
use d2r_core::statistics::button_choice::{AskedButtons, ChosenButtons};
use d2r_core::statistics::lasting_damage::LastingSpell;
use d2r_core::statistics::selected_skill::{
    ItemAura as CoreItemAura, SelectedSkill, SkillHit as CoreHit, SkillHits, character_item_auras,
    character_selected_skill, holy_shield_changes,
};
use d2r_core::statistics::shapes::{Shape, active_shape_of, possible_shapes};
use d2r_core::statistics::timed_skills::{HOLY_SHIELD, TimedSkill, counted_level};
use d2r_core::statistics::usable_skills::{UsableSkill as CoreUsable, usable_skills};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::skills_and_classes::SkillElement;
use d2r_save::character::Character;
use serde::Serialize;

use crate::scan::skills_dto::SkillNames;
use crate::scan::statistics_dto::{DamageKind, DamageLine, SourceNames, ValueWithSkills};

/// The skills of the two buttons of a character with the items of a weapon set.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SkillButtons {
    /// The skills that it can put on a button: Attack, the skills that throw its weapon, the skills
    /// of its class in the order of the save, then the other skills that its items give.
    pub usable: Vec<UsableSkill>,
    /// The skill of the left button.
    pub left: SkillButton,
    /// The skill of the right button.
    pub right: SkillButton,
    /// The auras that its items give and that deal damage around it, those that act: neither one
    /// that the user switched off, nor one that the right button holds at the same level or a higher
    /// one. Empty without any.
    pub auras: Vec<ItemAura>,
}

/// An aura that the items of a character give, with the damage that it deals around the character.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemAura {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub skill_id: i32,
    /// Its name, in the item language.
    pub name: String,
    /// Key of its icon (`frontend/src/assets/skills/`).
    pub icon: String,
    /// Its level, those of several items added up.
    pub level: i64,
    /// Its damage around the character, of the kind [`SkillValuesKind::Spell`].
    pub values: SkillValues,
}

/// A skill that a character can put on a button.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UsableSkill {
    /// Identifier of the skill (`*Id` of `skills.txt`).
    pub id: i32,
    /// Its name, in the item language.
    pub name: String,
    /// Key of its icon (`frontend/src/assets/skills/`).
    pub icon: String,
    /// Its damage element (`EType` of `skills.txt`), null without one.
    pub element: Option<SkillElement>,
    /// Points invested in it.
    pub base: i64,
    /// Its level with the items; null for Attack and for the skills that throw the weapon, which
    /// have none.
    pub level: Option<i64>,
    /// Its place in the trees of the class, null for another skill.
    pub cell: Option<TreePlace>,
    /// Whether it is an aura: the active one of the character while the right button holds it.
    pub aura: bool,
    /// The buttons that accept it.
    pub buttons: Buttons,
}

/// The place of a skill in the skill trees of its class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TreePlace {
    /// Its tree, 1 to 3.
    pub tree: u8,
    /// Its row in the tree, 1 to 6.
    pub row: u8,
    /// Its column in the tree, 1 to 3.
    pub column: u8,
}

/// The buttons that accept a skill, at least one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Buttons {
    /// Whether the left button accepts it.
    pub left: bool,
    /// Whether the right button accepts it.
    pub right: bool,
}

/// The skill that a button holds, and its values.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillButton {
    /// Identifier of the skill, one of [`SkillButtons::usable`].
    pub skill_id: i32,
    /// Identifier of the skill that the button holds without a choice of the user: the one of the
    /// save, or Attack when the character cannot use that one any more.
    pub saved_skill_id: i32,
    /// Its level in the values: the one of [`SkillButtons::usable`], raised by Battle Command when it
    /// is active. Null for a skill without a level, such as Attack.
    pub level: Option<i64>,
    /// The shapes of a Druid in which the character can use the skill, the default one first; empty
    /// for a skill that asks for no shape.
    pub shapes: Vec<Shape>,
    /// The shape of the values, one of `shapes`; null without one.
    pub shape: Option<Shape>,
    /// Whether the damage of Holy Shield is counted; null for a skill that it does not change, and
    /// for a character that cannot have it active.
    pub holy_shield: Option<bool>,
    /// The values of the skill.
    pub values: SkillValues,
}

/// What the values of a selected skill are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SkillValuesKind {
    /// The skill hits: its values are in [`SkillValues::hits`].
    Hits,
    /// The skill is a spell, or an aura that deals damage around its bearer: its damages are in
    /// [`SkillValues::damage`].
    Spell,
    /// The skill is a spell whose damage lasts ([`SkillValues::per_second`]).
    DamagePerSecond,
    /// The wearer does not hold the weapon that the skill asks for.
    OtherWeapon,
    /// No value: the skill deals no damage, or its calculation is not known.
    #[default]
    None,
}

/// The values of a selected skill. Those that its kind does not have are empty or null.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillValues {
    /// What the values are.
    pub kind: SkillValuesKind,
    /// The values with each weapon that the skill uses, the one of the right hand first; one with
    /// bare hands, with the shield or with a kick (`hits` only).
    pub hits: Vec<SkillHit>,
    /// The part of the physical damage of the hits that the skill deals as another damage. The
    /// damages are those before this change (`hits` only).
    pub converted: Option<ConvertedPart>,
    /// The damage of the skill itself, shown apart from that of the hits, of any type: its kind
    /// gives the type (`hits` only).
    pub own_damage: Option<DamageLine>,
    /// The damages of the spell, a line per kind (`spell`), or those that a spell whose damage lasts
    /// also deals at once (`damagePerSecond`).
    pub damage: Vec<DamageLine>,
    /// The average damage per second (`damagePerSecond` only).
    pub per_second: Option<DamageLine>,
}

/// The values of a skill with a weapon, with bare hands, with the shield or with a kick.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillHit {
    /// The name of the weapon, of the shield or of the boots, in the item language; null with bare
    /// hands, and for a kick without boots.
    pub name: Option<String>,
    /// The id (`ItemRecord.id`) of this item; null without one.
    pub item_id: Option<String>,
    /// The attack rating, null when the game shows none.
    pub attack_rating: Option<ValueWithSkills>,
    /// The damages, a line per kind that is not 0; null when a part of them is not known: a skill can
    /// have an attack rating alone.
    pub damage: Option<Vec<DamageLine>>,
}

/// The part of the physical damage that a skill deals as another damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ConvertedPart {
    /// The kind of damage that it becomes.
    pub kind: DamageKind,
    /// The part of the physical damage, in percent.
    pub percent: i64,
}

/// The skills that a character can use with a weapon set and those that its two buttons hold,
/// without their values: the aura that the right button holds changes these.
pub(crate) struct HeldSkills<'a> {
    kind: GameKind,
    character: &'a Character,
    weapon_set: WeaponSet,
    usable: Vec<CoreUsable>,
    /// Without a choice of the user.
    saved: ChosenButtons,
    chosen: ChosenButtons,
}

impl<'a> HeldSkills<'a> {
    /// The skills of the buttons of `character` with each weapon set, those `asked` by a user among
    /// them.
    pub(crate) fn of_each_set(
        kind: GameKind,
        character: &'a Character,
        asked: [AskedButtons; 2],
    ) -> [HeldSkills<'a>; 2] {
        let [first, second] = character.skill_buttons;
        let [asked_first, asked_second] = asked;
        [
            (WeaponSet::First, first, asked_first),
            (WeaponSet::Second, second, asked_second),
        ]
        .map(|(weapon_set, of_the_save, asked)| {
            let usable = usable_skills(kind, character, weapon_set);
            HeldSkills {
                kind,
                character,
                weapon_set,
                saved: ChosenButtons::of(&usable, of_the_save, AskedButtons::default()),
                chosen: ChosenButtons::of(&usable, of_the_save, asked),
                usable,
            }
        })
    }

    /// The active aura of the character itself, that of its right button.
    pub(crate) fn own_aura(&self) -> Option<i32> {
        self.chosen.own_aura(&self.usable)
    }

    /// The skills of the API, with the values of those of the buttons: the auras and the
    /// active skills of `auras` count. `timed` are the skills with a duration of the character with
    /// this weapon set. `names` names the skills and the sources.
    pub(crate) fn with_values(
        &self,
        auras: &AuraChoice,
        timed: &[TimedSkill],
        names: &SkillNames<'_>,
    ) -> SkillButtons {
        let holy_shield = names.skills.skill_named(HOLY_SHIELD);
        let holy_shield = holy_shield.expect("a skill of the game").id;
        // the character and an item can both give it
        let holy_shield = timed.iter().filter(|skill| skill.skill_id == holy_shield);
        let holy_shield = holy_shield.map(|skill| skill.active).max();
        let button = |skill_id, saved_skill_id| {
            let HeldSkills {
                kind,
                character,
                weapon_set,
                ..
            } = *self;
            let active = timed.iter().filter(|skill| skill.active);
            let active: Vec<i32> = active.map(|skill| skill.skill_id).collect();
            let mut shapes = possible_shapes(kind, character, weapon_set, skill_id);
            // the skill of the active shape can come from the other weapon set
            let active_shape = active_shape_of(kind, skill_id, &active);
            shapes.extend(active_shape.filter(|shape| !shapes.contains(shape)));
            let values = character_selected_skill(kind, character, weapon_set, auras, skill_id);
            SkillButton {
                skill_id,
                saved_skill_id,
                level: counted_level(kind, character, weapon_set, auras, skill_id),
                shape: active_shape.or_else(|| shapes.first().copied()),
                shapes,
                holy_shield: holy_shield.filter(|_| holy_shield_changes(kind, skill_id)),
                values: SkillValues::new(values, names.sources),
            }
        };
        let usable = self.usable.iter();
        SkillButtons {
            usable: usable.map(|skill| UsableSkill::new(skill, names)).collect(),
            left: button(self.chosen.left, self.saved.left),
            right: button(self.chosen.right, self.saved.right),
            auras: character_item_auras(self.kind, self.character, self.weapon_set, auras)
                .into_iter()
                .map(|aura| ItemAura::new(aura, names))
                .collect(),
        }
    }
}

impl ItemAura {
    /// The aura of the API, named by `names`.
    fn new(aura: CoreItemAura, names: &SkillNames<'_>) -> Self {
        ItemAura {
            skill_id: aura.skill_id,
            name: names.skill(aura.skill_id),
            icon: names.skills.skill_icon(aura.skill_id),
            level: aura.level,
            values: SkillValues::new(Some(aura.values), names.sources),
        }
    }
}

impl UsableSkill {
    /// The skill of the API, named by `names`.
    fn new(skill: &CoreUsable, names: &SkillNames<'_>) -> Self {
        let id = skill.skill_id;
        UsableSkill {
            id,
            name: names.skill(id),
            icon: names.skills.skill_icon(id),
            element: names.skills.skill_element(id),
            base: skill.level.map_or(0, |level| level.base),
            level: skill.level.map(|level| level.with_items),
            cell: skill.place.as_ref().map(|place| TreePlace {
                tree: place.page,
                row: place.row,
                column: place.column,
            }),
            aura: skill.aura,
            buttons: Buttons {
                left: skill.buttons.left,
                right: skill.buttons.right,
            },
        }
    }
}

impl SkillValues {
    /// The values of the API, their sources named by `names`.
    pub(crate) fn new(selected: Option<SelectedSkill>, names: &SourceNames<'_>) -> Self {
        let of_kind = |kind| SkillValues {
            kind,
            ..SkillValues::default()
        };
        match selected {
            None => SkillValues::default(),
            Some(SelectedSkill::OtherWeaponNeeded) => of_kind(SkillValuesKind::OtherWeapon),
            Some(SelectedSkill::Spell(damages)) => SkillValues {
                damage: names.damages(damages),
                ..of_kind(SkillValuesKind::Spell)
            },
            Some(SelectedSkill::Lasting(LastingSpell { per_second, hit })) => SkillValues {
                damage: names.damages(hit.into_iter().collect()),
                per_second: Some(DamageLine::new(per_second, names)),
                ..of_kind(SkillValuesKind::DamagePerSecond)
            },
            Some(SelectedSkill::Hits(SkillHits {
                weapons,
                converted,
                own_damage,
            })) => SkillValues {
                hits: weapons
                    .into_iter()
                    .map(|hit| SkillHit::new(hit, names))
                    .collect(),
                converted: converted.map(|part| ConvertedPart {
                    kind: part.kind.into(),
                    percent: part.percent,
                }),
                own_damage: own_damage.map(|damage| DamageLine::new(damage, names)),
                ..of_kind(SkillValuesKind::Hits)
            },
        }
    }
}

impl SkillHit {
    /// The values of the API, their sources and what hits named by `names`.
    fn new(hit: CoreHit, names: &SourceNames<'_>) -> Self {
        SkillHit {
            name: hit.index.map(names.item),
            item_id: hit.index.map(names.item_id),
            attack_rating: hit
                .attack_rating
                .map(|rating| ValueWithSkills::new(rating, names)),
            damage: hit.damage.map(|damages| names.damages(damages)),
        }
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::statistics::auras::{AuraChoice, AuraOrigin};
    use d2r_core::statistics::button_choice::AskedButtons;
    use d2r_core::statistics::damage::{Damage, DamageKind, DamagePart};
    use d2r_core::statistics::lasting_damage::LastingSpell;
    use d2r_core::statistics::selected_skill::{ConvertedPart, SelectedSkill, SkillHit, SkillHits};
    use d2r_core::statistics::shapes::Shape;
    use d2r_core::statistics::timed_skills::{TimedSkillId, available_timed_skills};
    use d2r_core::statistics::with_skills::ValueWithSkills;
    use d2r_core::statistics::{Contribution, Source};
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::item_stat::ItemStat;
    use d2r_game_data::language::Language;
    use d2r_game_data::skills_and_classes::SkillsAndClasses;
    use d2r_save::character::{Character, SkillButtons as SavedButtons};
    use d2r_save::item::{Item, Mode};
    use d2r_test_tag::tag;
    use serde_json::{Value, json};

    use super::{HeldSkills, SkillValues};
    use crate::scan::skills_dto::SkillNames;
    use crate::scan::statistics_dto::tests::NAMES;

    const PALADIN: u8 = 3;
    const BARBARIAN: u8 = 4;
    const DRUID: u8 = 5;

    /// A damage of `kind` that a skill gives.
    fn damage(kind: DamageKind, min: i64, max: i64) -> Damage {
        let source = Source::Skill {
            skill_id: 97,
            level: 5,
        };
        Damage {
            kind,
            min,
            max,
            frames: None,
            detail: vec![DamagePart { source, min, max }],
        }
    }

    /// The JSON of the damage [`damage`] of the kind `kind`.
    fn damage_line(kind: &str, min: i64, max: i64) -> Value {
        json!({
            "kind": kind, "min": min, "max": max, "seconds": null,
            "sources": [{
                "kind": "skill", "name": "Skill 97", "itemId": null, "pieces": null, "level": 5,
                "min": min, "max": max,
            }],
        })
    }

    /// The JSON of the values of `selected`.
    fn json_of(selected: Option<SelectedSkill>) -> Value {
        serde_json::to_value(SkillValues::new(selected, &NAMES)).expect("serializable")
    }

    /// The JSON of values of `kind`, but for its fields `changed`.
    fn values(kind: &str, changed: Value) -> Value {
        let mut values = json!({
            "kind": kind, "hits": [], "converted": null, "ownDamage": null, "damage": [],
            "perSecond": null,
        });
        for (name, value) in changed.as_object().expect("an object") {
            values[name] = value.clone();
        }
        values
    }

    #[tag(unit)]
    #[test]
    fn a_skill_that_hits_has_its_values_with_each_weapon() {
        let hits = SkillHits {
            weapons: vec![
                SkillHit {
                    index: Some(4),
                    attack_rating: Some(ValueWithSkills {
                        value: 150,
                        detail: vec![Contribution {
                            source: Source::Base,
                            value: 150,
                        }],
                    }),
                    damage: Some(vec![damage(DamageKind::Physical, 3, 6)]),
                },
                SkillHit {
                    index: None,
                    attack_rating: None,
                    damage: None,
                },
            ],
            converted: Some(ConvertedPart {
                kind: DamageKind::Magic,
                percent: 46,
            }),
            own_damage: Some(damage(DamageKind::Lightning, 47, 95)),
        };
        let expected = json!({
            "hits": [
                {
                    "name": "Item 4", "itemId": "/Owner#4",
                    "attackRating": { "value": 150, "sources": [{
                        "kind": "base", "name": null, "itemId": null, "pieces": null, "value": 150,
                    }] },
                    "damage": [damage_line("physical", 3, 6)],
                },
                { "name": null, "itemId": null, "attackRating": null, "damage": null },
            ],
            "converted": { "kind": "magic", "percent": 46 },
            "ownDamage": damage_line("lightning", 47, 95),
        });
        assert_eq!(
            json_of(Some(SelectedSkill::Hits(hits))),
            values("hits", expected)
        );
    }

    /// As a kick with ethereal boots, whose damage is not known.
    #[tag(unit)]
    #[test]
    fn a_skill_can_have_an_attack_rating_alone() {
        let rating = ValueWithSkills {
            value: 150,
            detail: Vec::new(),
        };
        let hits = SkillHits {
            weapons: vec![SkillHit {
                index: Some(4),
                attack_rating: Some(rating),
                damage: None,
            }],
            converted: None,
            own_damage: None,
        };
        let expected = json!({
            "hits": [{
                "name": "Item 4", "itemId": "/Owner#4",
                "attackRating": { "value": 150, "sources": [] },
                "damage": null,
            }],
        });
        assert_eq!(
            json_of(Some(SelectedSkill::Hits(hits))),
            values("hits", expected)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_spell_has_a_line_per_kind_of_damage_or_a_damage_per_second() {
        let spell = [
            damage(DamageKind::Fire, 10, 20),
            damage(DamageKind::Magic, 1, 2),
        ];
        let lines = json!([damage_line("fire", 10, 20), damage_line("magic", 1, 2)]);
        assert_eq!(
            json_of(Some(SelectedSkill::Spell(spell.into()))),
            values("spell", json!({ "damage": lines }))
        );
        let lasting = |hit| {
            json_of(Some(SelectedSkill::Lasting(LastingSpell {
                per_second: damage(DamageKind::Fire, 30, 40),
                hit,
            })))
        };
        let per_second = damage_line("fire", 30, 40);
        assert_eq!(
            lasting(None),
            values("damagePerSecond", json!({ "perSecond": per_second }))
        );
        let at_once = json!([damage_line("fire", 5, 6)]);
        assert_eq!(
            lasting(Some(damage(DamageKind::Fire, 5, 6))),
            values(
                "damagePerSecond",
                json!({ "perSecond": per_second, "damage": at_once })
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_skill_without_a_value_tells_when_it_asks_for_another_weapon() {
        assert_eq!(json_of(None), values("none", json!({})));
        assert_eq!(
            json_of(Some(SelectedSkill::OtherWeaponNeeded)),
            values("otherWeapon", json!({}))
        );
    }

    /// The identifier of the skill `name`.
    fn id(name: &str) -> i32 {
        let skills = SkillsAndClasses::game(GameKind::Warlock);
        skills.skill_named(name).expect(name).id
    }

    /// A character of class `class_id` with the points `points` in its skills, the left button of
    /// its weapon set I holding the first one.
    fn character(class_id: u8, points: &[(&str, u8)]) -> Character {
        let ids = SkillsAndClasses::game(GameKind::Warlock).class_skill_ids(class_id);
        let points: Vec<(i32, u8)> = points.iter().map(|&(name, n)| (id(name), n)).collect();
        let points_of = |skill: i32| points.iter().find(|&&(id, _)| id == skill);
        let held = SavedButtons {
            left: u32::try_from(points[0].0).expect("an identifier"),
            right: 0,
        };
        Character {
            class_id,
            level: 90,
            strength: 100,
            dexterity: 100,
            skills: std::array::from_fn(|index| points_of(ids[index]).map_or(0, |&(_, n)| n)),
            skill_buttons: [held, SavedButtons::default()],
            ..Character::default()
        }
    }

    /// The buttons of the weapon set I of `character`, `left` asked for on the left one, the skills
    /// with a duration `active` being active.
    fn buttons(character: &Character, left: Option<&str>, active: &[&str]) -> super::SkillButtons {
        let choice = AuraChoice {
            timed: active.iter().map(|name| id(name).into()).collect(),
            ..AuraChoice::default()
        };
        buttons_with(character, left, &choice)
    }

    /// The same buttons, the auras and the skills of `choice` being active.
    fn buttons_with(
        character: &Character,
        left: Option<&str>,
        choice: &AuraChoice,
    ) -> super::SkillButtons {
        let kind = GameKind::Warlock;
        let asked = AskedButtons {
            left: left.map(id),
            right: None,
        };
        let describer = ItemDescriber::game(kind);
        let names = SkillNames {
            skills: describer.skills_and_classes,
            strings: describer.strings,
            language: Language::Fr,
            sources: &NAMES,
        };
        let [held, _] = HeldSkills::of_each_set(kind, character, [asked, AskedButtons::default()]);
        let [timed, _] = available_timed_skills(kind, character, choice);
        held.with_values(choice, &timed, &names)
    }

    #[tag(unit)]
    #[test]
    fn the_usable_skills_have_their_name_their_icon_their_place_and_their_buttons() {
        let paladin = character(PALADIN, &[("Holy Bolt", 3), ("Concentration", 2)]);
        let buttons = buttons(&paladin, None, &[]);
        assert_eq!(
            serde_json::to_value(&buttons.usable).expect("serializable"),
            json!([
                {
                    "id": 0, "name": "Attaque", "icon": "attack", "element": null, "base": 0,
                    "level": null, "cell": null, "aura": false,
                    "buttons": { "left": true, "right": true },
                },
                {
                    "id": 101, "name": "Trait sacré", "icon": "holybolt", "element": "magic",
                    "base": 3, "level": 3, "cell": { "tree": 1, "row": 2, "column": 2 },
                    "aura": false, "buttons": { "left": true, "right": true },
                },
                {
                    "id": 113, "name": "Concentration", "icon": "concentration", "element": null,
                    "base": 2, "level": 2, "cell": { "tree": 2, "row": 4, "column": 1 },
                    "aura": true, "buttons": { "left": false, "right": true },
                },
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_button_tells_its_skill_and_that_of_the_save() {
        let paladin = character(PALADIN, &[("Holy Bolt", 1), ("Smite", 1)]);
        let [holy_bolt, smite] = ["Holy Bolt", "Smite"].map(id);
        let left = |asked| {
            let left = buttons(&paladin, asked, &[]).left;
            (left.skill_id, left.saved_skill_id)
        };
        assert_eq!(left(None), (holy_bolt, holy_bolt));
        assert_eq!(left(Some("Smite")), (smite, holy_bolt));
    }

    /// Holy Fire 3 of the helm: 2 + 2 × 1 = 4 and 6 + 2 × 2 = 10 half points, twice for the maximum.
    #[tag(unit)]
    #[test]
    fn an_aura_of_the_items_tells_its_name_its_level_and_its_damage() {
        let mut paladin = character(PALADIN, &[("Holy Bolt", 1)]);
        let holy_fire = id("Holy Fire");
        paladin.items = vec![Item {
            code: "cap".to_owned(),
            mode: Mode::Equipped,
            body_location: 1,
            stats: vec![ItemStat {
                id: 151,
                layer: holy_fire,
                value: 3,
            }],
            ..Item::new(0)
        }];
        let auras = |others: &[i32]| {
            let choice = AuraChoice {
                others: others.iter().map(|&id| (AuraOrigin::Item, id)).collect(),
                ..AuraChoice::default()
            };
            let auras = buttons_with(&paladin, None, &choice).auras;
            serde_json::to_value(auras).expect("serializable")
        };
        let mut line = damage_line("fire", 2, 10);
        line["sources"][0]["name"] = json!("Skill 102");
        line["sources"][0]["level"] = json!(3);
        assert_eq!(
            auras(&[holy_fire]),
            json!([{
                "skillId": 102, "name": "Feu sacré", "icon": "holyfire", "level": 3,
                "values": values("spell", json!({ "damage": [line] })),
            }])
        );
        assert_eq!(auras(&[]), json!([]));
    }

    /// The level is the one of the source of the skill in its values.
    #[tag(unit)]
    #[test]
    fn a_button_tells_the_level_that_counts() {
        let barbarian = character(BARBARIAN, &[("Berserk", 3), ("Battle Command", 1)]);
        let level = |asked, active: &[&str]| buttons(&barbarian, asked, active).left.level;
        assert_eq!(level(None, &[]), Some(3));
        assert_eq!(level(None, &["Battle Command"]), Some(4));
        assert_eq!(level(Some("Attack"), &["Battle Command"]), None);
    }

    /// The shape of the values is the active one, or the first one that the Druid has.
    #[tag(unit)]
    #[test]
    fn a_button_tells_the_shapes_of_a_druid_and_the_one_of_the_values() {
        let points = [
            ("Fire Claws", 1),
            ("Wearwolf", 1),
            ("Wearbear", 1),
            ("Maul", 1),
        ];
        let druid = character(DRUID, &points);
        let shape_of = |asked, active: &[&str]| {
            let left = buttons(&druid, asked, active).left;
            (left.shapes, left.shape)
        };
        let [wolf, bear] = [Shape::Werewolf, Shape::Werebear];
        let both = vec![wolf, bear];
        assert_eq!(shape_of(None, &[]), (both.clone(), Some(wolf)));
        assert_eq!(shape_of(None, &["Wearbear"]), (both, Some(bear)));
        // the only shape of the skill, whatever the active one
        let only_the_bear = (vec![bear], Some(bear));
        assert_eq!(shape_of(Some("Maul"), &["Wearwolf"]), only_the_bear);
        assert_eq!(shape_of(Some("Attack"), &["Wearwolf"]), (vec![], None));
        assert_eq!(json!([wolf, bear]), json!(["werewolf", "werebear"]));
    }

    /// Holy Shield counts for Smite when it is active, the weapon set I or II giving it. Without a
    /// shield, or without Holy Shield, it cannot be active.
    #[tag(unit)]
    #[test]
    fn a_button_tells_whether_holy_shield_counts_for_smite() {
        let worn = |code: &str, body_location, stats| Item {
            code: code.to_owned(),
            mode: Mode::Equipped,
            body_location,
            stats,
            ..Item::new(0)
        };
        let shield = || worn("buc", 5, Vec::new());
        // the weapon set II gives Holy Shield
        let staff = worn(
            "ssd",
            11,
            vec![ItemStat {
                id: 97,
                layer: id("Holy Shield"),
                value: 1,
            }],
        );
        let counts = |points: &[(&str, u8)], items: Vec<Item>| {
            let mut paladin = character(PALADIN, points);
            paladin.items = items;
            [&[][..], &["Holy Shield"]].map(|active: &[&str]| {
                let left = buttons(&paladin, None, active).left;
                left.holy_shield
            })
        };
        let both = [("Smite", 1), ("Holy Shield", 1)];
        let known = [Some(false), Some(true)];
        assert_eq!(counts(&both, vec![shield()]), known);
        assert_eq!(counts(&both[..1], vec![shield(), staff]), known);
        assert_eq!(counts(&both[..1], vec![shield()]), [None, None]);
        assert_eq!(counts(&both, Vec::new()), [None, None]);
        // an item casts it: the line of the item counts as the one of the character
        let caster = worn(
            "rin",
            6,
            vec![ItemStat {
                id: 201,
                layer: id("Holy Shield") * 64 + 5,
                value: 10,
            }],
        );
        let mut paladin = character(PALADIN, &both);
        paladin.items = vec![shield(), caster];
        let choice = AuraChoice {
            timed: [TimedSkillId {
                of_an_item: true,
                ..id("Holy Shield").into()
            }]
            .into(),
            ..AuraChoice::default()
        };
        let smite = buttons_with(&paladin, None, &choice).left;
        assert_eq!(smite.holy_shield, Some(true));
        assert_eq!(buttons(&paladin, None, &[]).left.holy_shield, Some(false));
        let other = [("Holy Bolt", 1), ("Holy Shield", 1)];
        assert_eq!(counts(&other, vec![shield()]), [None, None]);
    }

    /// A weapon of the set II gives Wearbear to a Druid who only has Wearwolf.
    #[tag(unit)]
    #[test]
    fn an_active_shape_that_the_other_weapon_set_gives_is_among_the_shapes() {
        let mut druid = character(DRUID, &[("Fire Claws", 1), ("Wearwolf", 1)]);
        druid.items = vec![Item {
            code: "ssd".to_owned(),
            mode: Mode::Equipped,
            body_location: 11,
            stats: vec![ItemStat {
                id: 97,
                layer: id("Wearbear"),
                value: 1,
            }],
            ..Item::new(0)
        }];
        let shapes = |active: &[&str]| {
            let left = buttons(&druid, None, active).left;
            (left.shapes, left.shape)
        };
        let [wolf, bear] = [Shape::Werewolf, Shape::Werebear];
        assert_eq!(shapes(&[]), (vec![wolf], Some(wolf)));
        assert_eq!(shapes(&["Wearbear"]), (vec![wolf, bear], Some(bear)));
        assert_eq!(shapes(&["Wearwolf"]), (vec![wolf], Some(wolf)));
    }
}
