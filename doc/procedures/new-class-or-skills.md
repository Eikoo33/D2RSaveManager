# Adding a character class, skills or skill trees

[← Index](../../llm.md)

Manual procedure for a patch or an expansion of Diablo II: Resurrected that adds one of these:

- a **character class** (a ninth one after the Warlock of *Reign of the Warlock*);
- **skills** to an existing class;
- a **skill tree**: a fourth tree, or a tree that changes place;
- class-specific item types: "(X Only)" items, class skill properties;
- a **mercenary type**.

**Symptoms today.** The application reads the save of a character of the new class, but:

- its card shows a "?" abbreviation instead of a portrait;
- its name is gold;
- its class is named "?";
- its Skills tab shows three empty trees titled "?";
- its statistics ignore its vitality and energy rates.

Also:

- a new skill of an existing class is missing from its tree;
- an item giving "+N to <new class> Skill Levels" may stop the scan (see [What happens today](#what-happens-today-with-an-unknown-class-skill-or-mercenary)).

**Related procedures.**

| Topic | Procedure |
|---|---|
| General steps of a patch: spot the problem, work on a copy, get the tables from their sources. Follow it first | [game-data-update.md](game-data-update.md) |
| The patch also changes the save layout: a new header field, a longer skills section with a new marker | [new-save-format.md](new-save-format.md) |
| A new class-specific base or item family | [new-item-type.md](new-item-type.md) |
| A new interface or game language | [new-language.md](new-language.md) |

This file only covers what is specific to classes and skills.

## Where a class and its skills live

### Codes and columns named in this file

Each class has a code of three letters. `skills.txt`, `itemtypes.txt`, `properties.txt` and `CLASS_CODES` use it. The class codes, in the order of their identifier:

| Identifier | Code | Class |
|---|---|---|
| 0 | `ama` | Amazon |
| 1 | `sor` | Sorceress |
| 2 | `nec` | Necromancer |
| 3 | `pal` | Paladin |
| 4 | `bar` | Barbarian |
| 5 | `dru` | Druid |
| 6 | `ass` | Assassin |
| 7 | `war` | Warlock |

`xyz` and `Xy` in the examples below stand for the code and the abbreviation of the new class.

The columns of the game tables read for a class:

| Table | Column | What it holds |
|---|---|---|
| `skills.txt` | `skill` | the skill's name in the table (also the source of its icon key) |
| `skills.txt` | `*Id` | the skill identifier |
| `skills.txt` | `charclass` | the class code of the skill |
| `skills.txt` | `skilldesc` | the link to its row of `skilldesc.txt` |
| `skills.txt` | `reqlevel` | the required character level |
| `skills.txt` | `reqskill1`–`3` | the prerequisite skills |
| `skills.txt` | `EType` | the damage element |
| `skills.txt` | `Param1`–`20` | the parameters of the skill, used by its formulas |
| `skills.txt` | `calc1`–`10` | numbered formulas, used by the symbols `clc1` to `clc9` and `clc0` |
| `skills.txt` | `ToHit`, `LevToHit`, `ToHitCalc` | the attack rating of the skill, used by the symbol `toht` |
| `skills.txt` | `EMin`, `EMinLev1`–`5`, `EMax`, `EMaxLev1`–`5`, `HitShift`, `EDmgSymPerCalc` | the elemental damage of the skill, used by the symbols `edmn`, `enms` and `exms` |
| `skills.txt` | `MinDam`, `MinLevDam1`–`5`, `MaxDam`, `MaxLevDam1`–`5`, `DmgSymPerCalc` | its physical damage by level, and its synergy |
| `skills.txt` | `ELen`, `ELevLen1`–`3` | the length of its elemental damage by level |
| `skills.txt` | `SrcDam` | the share of the damage of the weapon it deals |
| `skills.txt` | `passive`, `passivestate`, `passiveitype`, `passivereqweaponcount` | whether the skill is passive, its state, the type and the number of the weapons it asks for |
| `skills.txt` | `passivestat1`–`14`, `passivecalc1`–`14` | the passive statistics and their formulas |
| `skills.txt` | `aura`, `aurastate`, `aurafilter` | whether the skill is an aura, its state, whom it reaches |
| `skills.txt` | `auratargetstate` | the state that the skill puts on those it reaches. When it is another one than `aurastate`, the enemies get it |
| `skills.txt` | `aurastat1`–`6`, `aurastatcalc1`–`6` | the statistics of the aura and their formulas |
| `skilldesc.txt` | `SkillPage` | the tree of the skill, 1 to 3 |
| `skilldesc.txt` | `SkillRow`, `SkillColumn` | its row and column in the tree |
| `skilldesc.txt` | `str name` | the key of its name |
| `skilldesc.txt` | `descatt` | the number of the calculation of the attack rating on the character screen |
| `skilldesc.txt` | `descdam` | the number of the calculation of the damage on the character screen |
| `skilldesc.txt` | `ddam calc1`, `ddam calc2` | the formulas that the calculation of the damage uses |
| `skilldesc.txt` | `descmissile1` | the first missile of the description of the skill. The character screen shows its damage per second |
| `skilldesc.txt` | `descmissile2`–`3` | the other missiles of the description of the skill. Only a test reads them |
| `skilldesc.txt` | `desctexta1`–`6`, `desccalca1`–`6`, `dsc2texta1`–`5`, `dsc2calca1`–`5` | the texts of the description and their formulas. They give the part of the damage that an arrow or Lightning Bolt converts. The symbol `m1nm` means that the damage of the missile has the percent of its element |
| `states.txt` | `state`, `group` | the state of a skill, and its group. Two states of the same group exclude each other |
| `missiles.txt` | `Missile` | the name of the missile |
| `missiles.txt` | `HitShift`, `MinDamage`, `MinLevDam1`–`5`, `MaxDamage`, `MaxLevDam1`–`5` | its physical damage by level |
| `missiles.txt` | `HitShift`, `EType`, `EMin`, `MinELev1`–`5`, `EMax`, `MaxELev1`–`5`, `EDmgSymPerCalc` | its elemental damage by level, its element, its synergy |
| `missiles.txt` | `ELen`, `ELevLen1`–`3` | the length of its elemental damage by level |
| `missiles.txt` | `Range` | the formula of its range |
| `missiles.txt` | `SrcDamage` | the share of the damage of the weapon it adds |
| `missiles.txt` | `Skill` | the skill that gives its damage |
| `missiles.txt` | `Param1`–`5` | its parameters |
| `charstats.txt` | `StrAllSkills` | the key of the "+n to <class> Skill Levels" modifier |
| `charstats.txt` | `StrSkillTab1`–`3` | the keys of the "+n to <tab> Skills" modifiers |
| `charstats.txt` | `StrClassOnly` | the key of the "(<class> Only)" suffix |
| `charstats.txt` | `LifePerVitality`, `StaminaPerVitality`, `ManaPerMagic` | the rates of life and stamina per vitality point, of mana per energy point |
| `charstats.txt` | `ToHitFactor` | the points of attack rating the class starts with. The value is signed. It is negative for some classes. `ClassDef.to_hit_factor` holds it |
| `charstats.txt` | `Expansion` | a separator row, not a class |
| `properties.txt` | `code`, `val1`, `func1`, `stat1` | a property: its code, its parameter (the class id for a class skill property), its function (21) and its statistic |
| `hireling.txt` | `Id`, `Class`, `equivalentcharclass`, `Version` | the mercenary row: identifier, monster class, equivalent character class, game version (100 = the expansion) |
| `itemtypes.txt` (codec) | `Class` | the class code of a class-only item type |
| `itemtypes.txt` (codec) | `StaffMods` | the class whose skills a magic item of the type rolls (`scep` → `pal`) |
| `itemstatcost.txt` (codec) | `Save Param Bits` | the width of the parameter of a statistic in an item |
| `itemstatcost.txt` (codec) | `descfunc` | the description function of a statistic ("function 13" below) |

The item statistics of a class:

| Stat id | Name | Text in the game | `descfunc` | `Save Param Bits` |
|---|---|---|---|---|
| 83 | `item_addclassskills` | "+N to <class> Skill Levels" | 13 | 3: at most 8 classes |
| 188 | `item_addskill_tab` | "+N to <tree> Skills (<class> Only)" | 14 | 16 |
| 107 | `item_singleskill` | "+N to <skill> (<class> Only)" | 27 | 9: skill ids up to 511 |
| 97 | `item_nonclassskill` | "+N to <skill>", with no class | 28 | 9 |

### Sources and readers

| Data | Source | Read by |
|---|---|---|
| Class identifier (0 Amazon … 7 Warlock) | byte of the character section of the `.d2s` header | `backend/crates/d2r-save/src/character.rs`, `read_character_section` (`character.class_id = reader.read_u8()?`) |
| Points invested in each skill | skills section of the `.d2s`, after the `if` marker (`0x6669`): one byte per skill of the class. A header byte gives their number (`skill_count`, 30 in the game) | `character.rs`, `read_skills`; `Character.skills: [u8; CLASS_SKILL_COUNT]` (30) |
| Base attributes, unused points, life / mana / stamina | stats section of the `.d2s`, after the `gf` marker; widths from `itemstatcost.txt` of the codec | `character.rs`, `read_stats` |
| Class codes (`ama` … `war`) | hard-coded, in the order of the identifiers | `backend/crates/d2r-game-data/src/skills_and_classes.rs`, `CLASS_CODES` |
| Class name | `ui.json` of the strings (`Amazon` … `Warlock`) | `skills_and_classes.rs`, `CLASS_KEYS`, `class_name` |
| Tree names | `skills.json` of the strings (`SkillCategoryAm1` …) | `skills_and_classes.rs`, `TREE_KEYS`, `tree_name` |
| Skills: id, class, required level, prerequisites, element | `backend/crates/d2r-game-data/donnees/excel/reign-of-the-warlock/skills.txt` (`skill`, `*Id`, `charclass`, `skilldesc`, `reqlevel`, `reqskill1`–`3`, `EType`) | `skills_and_classes.rs`, `parse_skills`. A row without `*Id` is left out: the skill is unknown to that set of tables (the Warlock's skills in `donnees/excel/expansion/skills.txt`) |
| What a skill gives to the statistics | the same `skills.txt` (`Param1`–`20`, `calc1`–`10`, `passive…`, `aura…`, `ToHit`, `LevToHit`, `ToHitCalc`, `HitShift`, `EMin…`, `EMax…`, `EDmgSymPerCalc`, `ELen`, `ELevLen…`) | `backend/crates/d2r-game-data/src/skill_effects.rs`, `SkillEffects::read`. The formulas are calculated by `evaluate` of `skill_formulas.rs` |
| Place of a skill in its tree, its name key | `donnees/excel/reign-of-the-warlock/skilldesc.txt` (`SkillPage`, `SkillRow`, `SkillColumn`, `str name`) | `parse_skills` → `SkillTreeCell` |
| Damage of the missiles of a skill | `donnees/excel/reign-of-the-warlock/missiles.txt` (`Missile` and its other columns in the table above) | `backend/crates/d2r-game-data/src/missiles.rs`, `Missiles::parse` → `Missile` |
| States that exclude each other | `donnees/excel/reign-of-the-warlock/states.txt` (`state`, `group`) | `backend/crates/d2r-game-data/src/states.rs`, `States::parse` |
| What the character screen shows for a skill | the same `skilldesc.txt` (`descatt`, `descdam`, `ddam calc1`, `ddam calc2`, `descmissile1`, `desctexta1`–`6`, `desccalca1`–`6`, `dsc2texta1`–`5`, `dsc2calca1`–`5`) | `backend/crates/d2r-game-data/src/skill_screen.rs`, `SkillScreen::read` |
| How a skill uses the weapons | the same `skills.txt` (`weapsel`, `itypea1`–`3`, `itypeb1`–`3`, `etypea1`–`2`, `etypeb1`–`2`, `range`, `requiresweapon`, `State1`…, `ToHitCalc`, `SrcDam`, `MinDam`, `MinLevDam1`–`5`, `MaxDam`, `MaxLevDam1`–`5`, `DmgSymPerCalc`) | `backend/crates/d2r-game-data/src/skill_use.rs`, `SkillUse::read` |
| Which skill buttons accept a skill | the same `skills.txt` (`leftskill`, `rightskill`) | `backend/crates/d2r-game-data/src/skill_buttons.rs`, `AcceptedButtons::read` |
| Damage of a shield (Smite) and of boots (kicks) | `backend/crates/d2r-game-data/donnees/codec/105/armor.txt` (`mindam`, `maxdam`, `StrBonus`, `DexBonus`) | `backend/crates/d2r-game-data/src/codec_tables.rs`, `ItemBase`. `statistics/shield_and_boots.rs` uses it. The base damage that the attributes give to a kick is in no table: `kick_base` of `statistics/damage.rs` holds its numbers |
| Class rates and modifier keys | `donnees/excel/reign-of-the-warlock/charstats.txt` (`StrAllSkills`, `StrSkillTab1`–`3`, `StrClassOnly`, `LifePerVitality`, `StaminaPerVitality`, `ManaPerMagic`, `ToHitFactor`) | `parse_classes` → `ClassDef`. It skips the `Expansion` separator row. `ToHitFactor` goes into `ClassDef.to_hit_factor`, a signed number |
| Class skill properties of items (`ama` … `war` codes) | `donnees/excel/reign-of-the-warlock/properties.txt` (function 21, `val1` = class id, stat `item_addclassskills`) | `backend/crates/d2r-game-data/src/properties.rs` |
| Class-only item types | `backend/crates/d2r-game-data/donnees/codec/105/itemtypes.txt`, column `Class` (`amaz` → `ama`, `grim` → `war`…) | `backend/crates/d2r-core/src/placement/equipment.rs`, `EquipmentTypes::class_id`, `required_class_id` |
| Width of the class parameter of item stats | `codec/105/itemstatcost.txt`, `Save Param Bits` (table above) | `backend/crates/d2r-save/src/item.rs`, through `CodecTables` of `d2r-game-data` `save_codec.rs` |
| Mercenary types | `donnees/excel/reign-of-the-warlock/hireling.txt` (`Id`, `Class` = monster class, `equivalentcharclass`, `Version` 100) and names in `mercenaries.json` | `backend/crates/d2r-game-data/src/mercenaries.rs` |
| Class portrait, colour | `frontend/src/classIcons.ts`, `frontend/src/assets/classes/<class>.webp` | `CharacterCard.vue`, `CharacterRow.vue`, `CharacterDetail.vue`, `itemBadges.ts` |
| Skill icons | `frontend/src/assets/skills/<key>.png` | `frontend/src/skillIcons.ts` |
| Class name in the Skills summary | `frontend/src/components/character-sheet/skills/SkillsSummary.vue` (`CLASSES`) and i18n keys `skills.class.<name>` | `SkillsSummary.vue`, `bonusText` |

In `itemtypes.txt`, `amaz` is the Amazon-only type and `grim` the Grimoire, a Warlock-only shield type.

### One order everywhere

The order of the classes is the same everywhere. The identifier in the save is also:

- the index in `CLASS_CODES`;
- the index in `CLASS_KEYS` / `TREE_KEYS`;
- the row of `charstats.txt` without `Expansion`;
- the `val1` of the class property of `properties.txt`;
- the index in the three front-end arrays: `CLASS_COLOR` and `CLASS_FILES` of `frontend/src/classIcons.ts`, and `CLASSES` of `frontend/src/components/character-sheet/skills/SkillsSummary.vue`.

`CLASS_IMAGE` (`classIcons.ts`) is built from `CLASS_FILES`: it follows by itself.

A new class is always appended at the end.

## Impact by layer

### Backend internal

| Crate | What changes | Files |
|---|---|---|
| `d2r-save` | nothing for a class: the identifier is a byte, any value is kept | — |
| `d2r-save` | a class with **more than 30 skills**: `CLASS_SKILL_COUNT` | `src/character.rs` |
| `d2r-game-data` | the codec tables, when the patch widens the class parameter of stat 83 or adds stats | `donnees/codec/105/itemstatcost.txt`, `itemtypes.txt` |
| `d2r-game-data` | class arrays, game tables, tree mapping, mercenary kinds | `src/skills_and_classes.rs`, `src/mercenaries.rs`, `donnees/excel/<kind of game>/*.txt`, `donnees/strings/*.json` |
| `d2r-core` | description of class modifiers, class-specific hand rules, names of the mercenary kinds | `src/describe/stat.rs`, `src/placement/equipment.rs`, `src/mercenary_identity.rs`, `src/statistics/skills.rs` |
| `d2r-app` | nothing for a new class or new skills of a 3-tree class: the DTOs carry the identifier, names and lists built by `d2r-core` | — |
| `d2r-app` | a **fourth tree** needs `SkillTrees::new` (`(1..=3)`) | `src/scan/skills_dto.rs` |
| `d2r-app` | a new mercenary kind may need a text | `d2r-core/translations/en.json` / `fr.json` |
| `d2r-infra`, `d2r-http`, `d2r-server` | nothing | — |

What the files of `d2r-game-data` do:

| File | What it does |
|---|---|
| `src/skills_and_classes.rs` | class codes, class and tree names, skills of each class |
| `src/skill_effects.rs` | the parameters of a skill, its attack rating, its elemental damage with its length, and the statistics it gives with their formulas |
| `src/skill_formulas.rs` | the value of a formula for a level of the skill |
| `src/missiles.rs` | the missiles of the skills, and their damage by level |
| `src/skill_screen.rs` | what the character screen of the game shows for a skill |
| `src/skill_description.rs` | the lines of the description of a skill |
| `src/skill_use.rs` | how a skill uses the weapons, and its own physical damage |
| `src/skill_buttons.rs` | which of the two skill buttons accept a skill |
| `src/states.rs` | the groups of the states that exclude each other |
| `src/mercenaries.rs` | the mercenary types |

What the files of `d2r-core` do:

| File | What it does |
|---|---|
| `src/statistics/usable_skills.rs` | the skills that a character can put on a button |
| `src/statistics/shapes.rs` | the shapes of a Druid. A skill asks for a shape by its state (`wolf`, `bear`). When the test `the_skills_of_the_classes_ask_for_no_other_state_than_the_two_shapes` shows a new shape, add a value to `Shape` |
| `src/statistics/selected_skill.rs` | the attack rating and the damage of a selected skill. It knows the numbers of `descdam` listed in its constants. A new number gives no value |
| `src/statistics/attacker.rs` | who uses the selected skill: a character or its mercenary |
| `src/statistics/mercenary_skills.rs` | the skills of a mercenary, and the one whose values are shown |
| `src/statistics/button_choice.rs` | the skill that each button holds, and the aura of the character |
| `src/describe/stat.rs` | the text of the item statistics, class modifiers included |
| `src/placement/equipment.rs` | where an item can be equipped, class restrictions, hand rules, mercenary slots |
| `src/mercenary_identity.rs` | the name, the kind and the variant of the mercenary of a character |
| `src/statistics/skills.rs` | the skill levels of a character with its items |
| `src/statistics/passives.rs` | what its passive skills give to its statistics |
| `src/statistics/passive_lines.rs` | the passive skills whose effect no value of the sheet shows. A new statistic to show is a row of `LINES`. The test `the_skills_listed_are_these_in_both_kinds_of_game` lists the skills |
| `src/statistics/passive_chances.rs` | the chances of critical strike and of pierce of the passive skills, with those of the items. The test `the_skills_that_give_a_chance_are_these_in_both_kinds_of_game` lists the skills |
| `src/statistics/with_skills.rs` | the values of the sheet that these skills change |
| `src/statistics/auras.rs` | the auras that can act on a character, and what each one gives |
| `src/statistics/timed_skills.rs` | the skills with a duration that a user can make active. The list `TIMED_SKILLS` names them |
| `src/statistics/shield_and_boots.rs` | the attack rating and the damage of Smite and of the kicks, from the shield, or from the boots and the attributes |
| `src/statistics/spell_damage.rs` | the damage that a skill deals by itself. It is the whole damage of a spell, or what an arrow adds to the bow |
| `src/statistics/lasting_damage.rs` | the spells that show a damage per second. It knows the numbers of `descdam` listed in its constants |

### Front / back interface

- `CharacterInfo.classId` is an `int32` from -1 to 255 in the contract (`doc/technical/openapi.yaml`, schema `CharacterInfo`). `className` is a string. A new class value needs **no contract change**.
- `SkillTrees.trees` is an array: a fourth tree needs no schema change either, only new golden responses.
- New golden files are needed only:
  - if a reference save of the new class is added (with the user's approval);
  - or if the tables change the output of existing saves. `describe/stats/*.json` gets the new class texts when you add cases. See [Contract and golden files](#contract-and-golden-files).

### Front internal

| Element | File | What to add |
|---|---|---|
| Colour | `classIcons.ts`, `CLASS_COLOR` (also the doc comment listing the tints) | one hex colour, distinct from the eight others |
| Portrait | `classIcons.ts`, `CLASS_FILES`; image `frontend/src/assets/classes/<name>.webp`; `assets/classes/README.md` | file name and image |
| Summary of the Skills tab | `frontend/src/components/character-sheet/skills/SkillsSummary.vue`, `CLASSES` | the key suffix |
| i18n | `frontend/src/locales/en.ts`, `fr.ts`: `skills.class.<name>` | the class name in both languages |
| Skill icons | `frontend/src/assets/skills/<key>.png` and its `README.md` | one image per new skill |
| Skill tree layout (only for a 4th tree or a 7th row / 4th column) | `frontend/src/components/character-sheet/skills/SkillTreesPanel.vue` (`grid-template` of `.grid`) and `SkillArrows.vue` (the 3 and the 6 of `measure`) | the grid size |

## What happens today with an unknown class, skill or mercenary

Found by reading the code (not by a run).

The backend cases come first, by topic, then the front end.

### Unknown class

| Case | Code | Result |
|---|---|---|
| Class identifier 8 or more in a save | `character.rs`, `read_character_section` keeps any byte | the save is read normally; nothing refuses it |
| Class name | `skills_and_classes.rs` `class_name`: `CLASS_KEYS.get(..)` → `"?"` | `CharacterInfo.className` is `"?"` (see below) |
| Tree names | `skills_and_classes.rs` `tree_name` → `"?"` | the trees are titled "?" |
| Skills of the class | `class_skill_ids` (`skills_and_classes.rs`) filters `skills.txt` on `charclass`. A code missing from `CLASS_CODES` gives the skill class `-1` (`parse_skills`) | an empty list (see below) |
| Vitality / energy rates | `statistics.rs`, `class.map_or(Rates::default(), …)` | life, mana and stamina with items get nothing from the vitality and energy of the items (test `a_class_unknown_to_the_game_gets_nothing_from_vitality_and_energy`) |
| Attack rating | `statistics/attack.rs` `character_attack_rating`: `class_def(..)` → `None` | the attack rating has no bonus of the class (test `a_character_of_an_unknown_class_has_the_attack_rating_of_its_dexterity`) |
| Damage of a `1or2handed` sword | `statistics/damage.rs` `weapon_damage` compares the class with the constant `BARBARIAN` | the sword gives its two-handed damage, even with an item in the other hand |
| Hands rules | `equipment.rs` `class_code` → `None` | two weapons are refused (`TwoWeaponsNotAllowed`). A `1or2handed` sword takes both hands. A two-handed weapon is refused next to a grimoire |

`1or2handed` is a column of `weapons.txt`. It marks a two-handed sword that a barbarian can hold in one hand.

Where the `"?"` class name appears:

- in `CharacterInfo.className`;
- in the "Reserved for the ? class." texts of the move (`d2r-app/src/item_move/move_answer.rs`, `reserved_for_class`);
- in the searched text of its items (`owner_class`, `d2r-app/src/scan/search_index.rs`, `search_text`).

What the empty skill list gives:

- `SkillTrees::new` (`d2r-app/src/scan/skills_dto.rs`) still builds **three trees named "?" with no skill**;
- the points invested are ignored;
- `bonuses` keeps only `allSkills`: the other kinds need the class or its skills.

### Class items and class statistics

| Case | Code | Result |
|---|---|---|
| Class-only item type of the new class (code unknown to `CLASS_CODES`) | `equipment.rs` `EquipmentTypes::class_id` → `None` | the item is treated as usable by every class (details below) |
| `item_addclassskills` (stat 83) whose parameter is a class missing from `charstats.txt` | `describe/stat.rs`: `.class_def(layer).expect("class of the parameter")` | **Panic** (details below) |
| `item_addskill_tab` (188) of an unknown class or tab | `stat.rs` `skill_tab_text` → `None` | the property has no line on the card (golden `describe/stats`: layers 3, 11, 19… give `lines: []`) |
| `item_singleskill` (107) of an unknown skill | `stat.rs` `class_skill_text`, `skill_name` | "+N to #512" without "(X Only)" |
| Unknown skill elsewhere | `skill_name` of `skills_and_classes.rs`, `skill_icon` | named `"?"`, empty icon key: the front shows the name instead of an icon |
| A tab parameter of a class `c` and tab `t` | `statistics/skills.rs`, `character_skills`: tab = `8 × class + page − 1` | correct for any class while a class has at most 8 tabs |
| Skill identifier above 511 | `itemstatcost.txt` `Save Param Bits` 9 for stats 97 and 107 | the game cannot save it in an item with these widths. This is a codec change: see [new-save-format.md](new-save-format.md) |

An item of a class-only type of the new class is treated as usable by every class:

- its card has no "(X Only)" line (`DescribedItem.requiredClass` null);
- the move gives no class warning;
- its stats count for every character.

The panic of stat 83, not checked by a run:

- today the parameter is 3 bits wide (`Save Param Bits` of stat 83). It is always 0–7, and the 8 classes exist;
- with a ninth class, the game must widen it;
- an updated codec without the new `charstats.txt` row would then panic while describing that item;
- nothing around the describer catches a panic: the scan has no `catch_unwind`. The scan of that save fails.

### More skills or trees

| Case | Code | Result |
|---|---|---|
| Class with **more than 30 skills** | `character.rs`, `read_skills` reads `min(skill_count, 30)` bytes and skips the rest. `statistics/skills.rs`, `character_skills` zips the tree with the 30 points | the skills after the 30th (by identifier) are **silently missing** from the tree and from the levels |
| A skill whose `SkillPage` is 4 | `scan/skills_dto.rs`, `SkillTrees::new` builds pages 1 to 3 only | the skill is missing from the Skills tab; its level is still computed |

### Game version byte

| Case | Code | Result |
|---|---|---|
| New game version byte (4 or more) | `d2r-core/src/scan_labels.rs` `game_version_label` → `""` | no label. On saves before 104, the reader replaces a value outside 1–3 by 1 or 2 (`character.rs`, end of `read_character_section`) |

### New mercenary type

Case: an unknown `Class` in `hireling.txt`.

- `mercenaries.rs` `kind` → `None`: `Mercenaries::parse` (`mercenaries.rs`) skips the row.
- `Mercenaries::mercenary` → `None`: no identity (`CharacterDetail.mercenary` null), no mercenary statistics.
- The move refuses to equip it (`EquipRefusal::UnknownMercenary`, `equipment.rs`, `check_mercenary_equip`).
- An `equivalentcharclass` missing from `CLASS_CODES` gives `class_id: None` (`mercenaries.rs`). The move then refuses every class-only item (`ClassRestricted`).

### Front end

| Case | Code | Result |
|---|---|---|
| Portrait | `CharacterCard.vue`, `CharacterRow.vue`, `CharacterDetail.vue`, `OwnerPortrait.vue` (band of an item card): `CLASS_IMAGE[classId]` undefined | falls back to the first two letters of `className`: **"?"** for a class the backend does not know |
| Colour | `classIcons.ts` `classColor` → `var(--gold)`. The bar of the portrait takes the same colour on a card and on a row | name and bar in gold. On a card, "?" in gold too |
| Class filter of the Characters list | `CharactersView.vue`, `classes`, built from `classId` / `className` of the characters | an entry "?" with its count; works |
| Skills summary | `SkillsSummary.vue`, `CLASSES[classId]` undefined | "+N to class skills" (`skills.bonus.anyClassSkills`) instead of the class name |
| Grand charm badge "+1 to … Skills (X Only)" | `itemBadges.ts`, `skillTab`: `CLASS_IMAGE[classId]` undefined | no class icon, the class stays in the text |
| Skill icon | `skillIcons.ts` → `undefined` | the skill name is written instead (`SkillTreesPanel.vue`, `SkillDetails.vue`, `SkillPicture.vue`) |
| Prerequisite in another tree | `SkillArrows.vue`, `arrows`: `props.tree.skills.find(...)` | the arrow is left out, the rest of the panel renders |
| Skill at row 7 or column 4 | `SkillTreesPanel.vue`, `grid-template` of `.grid` | the browser adds a row or a column to the grid. The arrows of the tree are misplaced |

The game has no prerequisite in another tree today. The backend (`parse_skills`) does not filter `requires` to the same tree.

## Step by step

Work rules:

- strict TDD: each step starts with a failing test, then the minimal code, then a refactor ([Running the tests](game-data-update.md#running-the-tests));
- work on a `feature/<short-name>` branch;
- coverage stays at 100% lines and branches.

```mermaid
flowchart LR
    S1["1. Data and save"] --> S2["2. Game tables"] --> S3["3. Class arrays"] --> S4["4. Class modifiers"]
    S4 --> S5["5. Skills of the character"] --> S6["6. Class items"] --> S7["7. Statistics"]
    S7 --> S8["8. Fourth tree, if any"] --> S9["9. Mercenary, if any"] --> S10["10. Front end"]
```

### 1. Get the data and a save

1. **Get the tables.** From the sources of [game-data-update.md](game-data-update.md#sources-of-the-game-tables), get for the game version of the patch:
   - `skills.txt`, `skilldesc.txt`, `missiles.txt`, `states.txt`, `charstats.txt`, `properties.txt`;
   - `hireling.txt`, if mercenaries changed;
   - `itemtypes.txt` and `itemstatcost.txt` of the codec;
   - the strings `skills.json`, `ui.json`, `item-modifiers.json`, `mercenaries.json`.
2. **Note for the new class:**
   - its row in `charstats.txt` (after `Warlock`);
   - its code (`charclass` of `skills.txt`, three letters);
   - its `StrAllSkills`, `StrSkillTab1`–`3`, `StrClassOnly` keys;
   - the key of its name (`ui.json`) and of its trees (`SkillCategory<Xx><n>` of `skills.json`);
   - its skill identifiers;
   - whether `Save Param Bits` of `item_addclassskills` (stat 83) went from 3 to more.
3. **Make a save** of the new class with the game.
   - Ideally with points in each tree and an item with "+N to <class> Skill Levels" and "+N to <tree> Skills".
   - It goes into `backend/testdata/saves/` only with the user's approval. Otherwise tests build their input in memory.

### 2. Game tables (`d2r-game-data`)

Format rules:

- these `.txt` files are whole game files: copy them as they are, tab-separated, CRLF;
- the strings keep only `id`, `Key`, `enUS`, `frFR`;
- compare first and report the differences to the user: see [game-data-update.md](game-data-update.md#comparing-a-new-table-with-the-embedded-one) and [Converting the source data](game-data-update.md#converting-the-source-data).

Files to replace:

| Folder | Files | Note |
|---|---|---|
| `backend/crates/d2r-game-data/donnees/excel/reign-of-the-warlock/`, and `excel/expansion/` when the class also comes to the Expansion | `skills.txt`, `skilldesc.txt`, `missiles.txt`, `states.txt`, `charstats.txt`, `properties.txt`; `hireling.txt` if needed | `properties.txt` gets the new class property, e.g. `xyz  8  21  item_addclassskills` (`code`, `val1` = class id, `func1` = 21, `stat1`). Both folders keep the same rows: [Tables of each kind of game](game-data-update.md#tables-of-each-kind-of-game) |
| `backend/crates/d2r-game-data/donnees/strings/` | `skills.json`, `ui.json`, `item-modifiers.json` | the `StrAllSkills` / `StrSkillTab*` / `StrClassOnly` keys must be there (see below) |
| `backend/crates/d2r-game-data/donnees/codec/105/` | `itemtypes.txt`, `itemstatcost.txt` | class-only types, wider parameters |

A missing string shows as its key. When a key is missing, `StringTable::get` (`d2r-game-data` `string_table.rs`) returns the **key itself**. The card then shows `StrSklTabItem25`.

**Tests first:**

- `classes_of_the_game` in `skills_and_classes.rs`: extend `(-1..=8)` to the new bound, and assert the `ClassDef` of the new class (its keys and rates);
- a test of `properties.rs` for the new class property (layer = its id).

**The formulas of the skills.** The tests of `skill_effects.rs` and `skill_screen.rs` read the new tables. They fail when a skill brings something new:

| Test | When it fails | What to do |
|---|---|---|
| `every_numbered_column_of_the_tables_is_read` | the table has a new numbered column | follow the table of the new columns below |
| `every_formula_of_the_passive_skills_and_of_the_auras_is_evaluated_but_these` | a passive skill or an aura of the Paladin has a new formula | calculate its new symbol in `evaluate`, or add the formula to the list of the test. For a new class, raise the range of class identifiers that the test reads (`0..8`). Then set the number of formulas |
| `every_formula_of_a_row_marked_as_an_aura_is_evaluated_but_these` | an aura of any class, or of no class, has a new formula | calculate its new symbol in `evaluate`, or add the formula to the list of the test. The test reads the skill identifiers `0..1000`, not the classes. Raise this range when an identifier reaches 1000. Then set the number of formulas |
| `every_damage_formula_of_the_active_skills_is_evaluated_but_these` | an active skill has a new damage formula | calculate its new symbol in `evaluate`, or add the formula to the list of the test. For a new class, raise the range of class identifiers that the test reads (`0..8`). Then set the number of formulas |
| `the_screen_of_a_skill_names_its_calculations_and_gives_the_formulas_of_its_damage`, `the_damage_formulas_of_berserk_zeal_strafe_and_jab_at_some_levels`, `the_damage_formulas_of_the_warlock_use_the_formulas_of_the_skill` | a column of `skilldesc.txt`, a parameter or a formula of one of their skills changed | check the new values by hand from the table |
| `the_values_of_skills_of_the_game_at_some_levels`, and the tests of Fanaticism, Thorns, Holy Fire, Holy Freeze and Holy Shock | the parameters, the attack rating or the damage of a skill changed | check the new values by hand from the table |

What to do for a new numbered column:

| New column | What to do |
|---|---|
| `EMinLev…`, `EMaxLev…`, `MinLevDam…`, `MaxLevDam…` | follow the steps [A new range of levels of the damage](#a-new-range-of-levels-of-the-damage) |
| `ELevLen…` | follow the steps [A new column of the length](#a-new-column-of-the-length) |
| `Param…` | raise `PARAM_COUNT` |
| `calc…` | raise `CALC_COUNT` |
| `passivestat…`, `passivecalc…` | raise `PASSIVE_STAT_COUNT` |
| `aurastat…`, `aurastatcalc…` | raise `AURA_STAT_COUNT` |

<a id="a-new-range-of-levels-of-the-damage"></a>**A new range of levels of the damage.** The damage grows by another amount in each range of levels. The code has five ranges. Example of a sixth one: `EMinLev6`.

`missiles.txt` has the same ranges: `MinLevDam…`, `MaxLevDam…`, `MinELev…` and `MaxELev…`. No test shows a new column of this table. Compare its header with the old one by hand. A pair of columns can stay without a sixth column. Its list then repeats the column 5: `[1, 2, 3, 4, 5, 5]`.

1. Find in the game the level where the new range starts. No column gives it.
2. Add this range to `BRACKETS` in `skill_formulas.rs`. Each range holds the last level before it, then its own last level. So the fifth range ends where the new one starts. The array gets the size 6.
3. Change the size of `DamageByLevel::steps` in the same file: `[i64; 6]`.
4. Change the parameter `columns` of `by_level` in `skill_effects.rs`: `[u8; 6]`.
5. Change the list of `damage` in `skill_effects.rs`: `[1, 2, 3, 4, 5, 6]`. The skills use it for both damages.
6. Change the four lists `[1, 2, 3, 4, 5]` of `Missile::read` in `missiles.rs`, in the same way. This function does not use `damage`.
7. Change the two lists of the length to six numbers, even without a new column of the length: `[1, 2, 3, 3, 3, 3]`. They are `element_length` in `SkillEffects::read` and `length` in `Missile::read`.
8. In the test `every_numbered_column_of_the_tables_is_read`, the expected number of columns follows `steps`. Write 5 for the columns that still stop at 5.
9. Change the tests that write `steps` with five numbers. The compiler names them. They are in `skill_effects.rs`, `skill_formulas.rs` and `skill_use.rs`.
10. If `missiles.txt` has the new columns, raise the range `1..=5` of `missile_columns` in `d2r-game-data/tests/game_tables_per_kind.rs`.

<a id="a-new-column-of-the-length"></a>**A new column of the length.** The length of the elemental damage has three columns, `ELevLen1` to `ELevLen3`, for five ranges of levels. The list `[1, 2, 3, 3, 3]` gives the column of each range: the third column serves the last three ranges.

1. Find in the game the ranges that the new column serves. Example: when `ELevLen4` serves the last two ranges, the list becomes `[1, 2, 3, 4, 4]`.
2. Change the list of `element_length` in `SkillEffects::read` (`skill_effects.rs`).
3. Change the list of `length` in `Missile::read` (`missiles.rs`), if `missiles.txt` has the new column too.
4. In the test `every_numbered_column_of_the_tables_is_read`, change the expected number of `ELevLen` columns. This 3 is written in the test.
5. If `missiles.txt` has the new column, raise the range `1..=3` of `missile_columns` in `d2r-game-data/tests/game_tables_per_kind.rs`.

Then update [Formulas of a skill](../functional/calculation-engine.md#formulas-of-a-skill).

**The selected skills.** The tests of these files read the new tables:

- `statistics/selected_skill.rs`;
- `statistics/shield_and_boots.rs`;
- `statistics/spell_damage.rs`;
- `statistics/lasting_damage.rs`.

The table also names tests of `shapes.rs`, `skill_screen.rs`, `mercenary_skills.rs` and `attacker.rs`.

| Test | When it fails | What to do |
|---|---|---|
| `the_class_skills_that_have_a_value_are_these` of `selected_skill.rs` | a class has a new skill with a `descdam`, or a skill gained or lost a value | check the value of the skill in the game, then change the lists `EXPANSION` and `WARLOCK_KIND` of the test |
| `the_description_of_a_skill_gives_the_part_of_the_physical_damage_that_it_converts` of `skill_screen.rs` | the converted part of an arrow changed | check the formula in `skilldesc.txt`. For a new text, add its key to `CONVERSION_TEXTS`. For a new class, raise the range `0..8` of the test |
| `the_skills_of_the_classes_ask_for_no_other_state_than_the_two_shapes` of `shapes.rs` | a skill asks for a new state | add a value to `Shape`, with its state. For a new class, raise the range `0..8` of the test |
| `a_skill_of_a_shape_has_a_value_only_with_the_skill_of_this_shape` of `shapes.rs` | another skill asks for a shape | add the skill to the list of the test, with what it gives without a shape and in each shape. For a new class, raise the range `0..8` of the test |
| `the_descriptions_of_the_skills_give_the_hits_per_second` of `lasting_damage.rs` | the damage per second of a skill of the calculation 8 or 9 has another formula | check the formula in `skilldesc.txt`, then change `CHANNELLED_HITS` (8) or `ON_THE_GROUND_HITS` (9) |
| `the_descriptions_of_the_skills_give_the_hits_per_second` of `lasting_damage.rs` | another skill has the calculation 8 or 9 | check its formula in `skilldesc.txt`, then change the number of skills of the test |
| `the_missile_that_a_skill_leaves_has_the_element_of_the_skill` of `lasting_damage.rs` | a skill of the calculation 27 changed | give the missile its own element in `Caster::missile_per_second` |
| `the_description_of_a_skill_names_a_missile_with_or_without_the_percent_of_its_element` of `skill_screen.rs` | the missile of a skill or its formula changed | check the formula in `skilldesc.txt`, then change the values of the test |
| `every_skill_of_the_table_is_a_skill_of_the_game` of `mercenary_skills.rs` | a mercenary has a skill that `skills.txt` does not have, or another number of skills | check the columns `Skill1` to `Skill6` of `hireling.txt`, then change the numbers of the test. For a new type of mercenary, raise the range `0..39` |
| `only_a_desert_mercenary_has_an_aura` of `mercenary_skills.rs` | a mercenary of another act has an aura | check `Skill1` to `Skill6` in `hireling.txt`, then change the test. For a new type of mercenary, raise the range `0..39` |
| the tests of `attacker.rs` | a skill or a value of a mercenary changed | check the new values by hand from `hireling.txt` and `skills.txt` |
| the other tests, and those of `tests/selected_skill_reference_saves.rs` and `tests/spell_damage_reference_saves.rs` | the damage, a synergy or a mastery changed | check the new values by hand from the table |

The test `the_class_skills_that_have_a_value_are_these` also needs a change in these cases:

| Case | What to do |
|---|---|
| a new class | raise the range `0..8` |
| a new type of weapon | add a weapon of this type to the list `weapons` of `best_result`, like the javelin |

`best_result` also tries each skill with a shield and boots.

An active skill with a duration can change the values of a selected skill, as Holy Shield does for Smite. To add another one:

1. Add the skill to `TIMED_SKILLS` (`statistics/timed_skills.rs`), if it is not there.
2. Read it among the active bonuses (`SkillBonuses::active`) in the calculation, as `holy_shield_damage` does (`statistics/shield_and_boots.rs`).
3. Add a field to `SkillButton` (`d2r-app` `scan/skill_buttons_dto.rs`), if the card of the skill must tell what counted.
4. Update both `openapi.yaml`, then [api.md](../technical/api.md#skills-of-the-buttons).

Then update [Values of a selected skill](../functional/calculation-engine.md#values-of-a-selected-skill).

**The skill buttons.** The tests of `skill_buttons.rs` read the columns `leftskill` and `rightskill`:

| Test | When it fails | What to do |
|---|---|---|
| `no_button_accepts_a_passive_skill_and_the_left_one_accepts_no_aura` | a passive skill goes on a button | check in the game, then follow [A passive skill on a button](#a-passive-skill-on-a-button) |
| `no_button_accepts_a_passive_skill_and_the_left_one_accepts_no_aura` | an active skill does not go on the right button | check in the game, then follow [An active skill refused on the right](#an-active-skill-refused-on-the-right) |
| `no_button_accepts_a_passive_skill_and_the_left_one_accepts_no_aura` | the left button accepts an aura | check in the game, then follow the steps below |
| `a_skill_goes_on_the_buttons_that_the_table_gives_it` | the buttons of one of its skills changed | check in the game, then change the test |

For a new class, raise the range `0..8` of `no_button_accepts_a_passive_skill_and_the_left_one_accepts_no_aura`.

<a id="a-passive-skill-on-a-button"></a>**A passive skill on a button.** The code reads only `leftskill` and `rightskill`. So the application already offers the skill.

- **The game puts the skill on the button.** The code stays as it is:
  1. In the test, leave this skill out of the two checks. Name it in a comment.
  2. Add the skill and its buttons to the list of `a_skill_goes_on_the_buttons_that_the_table_gives_it`.
  3. Correct the comments that say that a passive skill goes on no button: `AcceptedButtons` (`skill_buttons.rs`) and `usable_skills` (`statistics/usable_skills.rs`).
- **The game refuses the skill.** The table is then not enough:
  1. Add the skill to the list of `a_skill_goes_on_the_buttons_that_the_table_gives_it`, with `NONE`. The test fails.
  2. In `AcceptedButtons::read`, accept no button when the column `passive` is 1.

<a id="an-active-skill-refused-on-the-right"></a>**An active skill refused on the right.** The application no longer offers the skill on the right button. A save that holds it there shows Attack.

- **The game refuses the skill too.** The code stays as it is:
  1. In the test, leave this skill out of the check of the right button. Name it in a comment.
  2. Add the skill and its buttons to the list of `a_skill_goes_on_the_buttons_that_the_table_gives_it`.
- **The game accepts the skill.** Another column or a rule of the game decides:
  1. Check that `skills.txt` comes from the version of the game that you play.
  2. If it does, tell the user what the game shows, and ask for the rule.
  3. Add the skill to the list of `a_skill_goes_on_the_buttons_that_the_table_gives_it`, with the buttons of the game. The test fails.
  4. Write the rule in `AcceptedButtons::read`.

**An aura on the left button.** If the left button accepts an aura, a character can hold two auras:

1. Ask the user for the rule.
2. Change `ChosenButtons::own_aura` of `statistics/button_choice.rs`.

Then update [Skills of the two buttons](../functional/calculation-engine.md#skills-of-the-two-buttons).

**The missiles of the skills.** The tests of `missiles.rs` read `missiles.txt` and `skilldesc.txt`:

| Test | When it fails | What to do |
|---|---|---|
| `every_missile_of_the_description_of_a_skill_is_a_missile_of_the_same_kind_of_game` | a description names a missile that `missiles.txt` does not have, or the number of the names changed | take both tables from the same version of the game. Then set the number of names |
| `no_missile_of_the_game_has_a_synergy_on_its_physical_damage` | a missile has a formula in `DmgSymPerCalc`. This column holds the synergy of its physical damage | read this column in `Missile::read`. The application does not calculate the physical damage of a missile yet: the calculation that is added uses this synergy |
| the tests of the damage and of the length | the values of a missile changed | check the new values by hand from the table |

Then update [Damage of a missile](../functional/calculation-engine.md#damage-of-a-missile).

**The passive skills of the statistics.** The code counts every passive skill that asks for no weapon in the values with the skills. No list in the code names these skills. The tests of `statistics/passives.rs` and `statistics/with_skills.rs` show what is new:

| Test | When it fails | What to do |
|---|---|---|
| `the_passive_skills_of_the_classes_that_count_are_these` | a class has a new passive skill without a weapon, or one of them gives other statistics | add the skill, or its new statistics, to the list of the test. For a new class, raise the range `0..8`. Then look at what the skill changes on the sheet |
| `the_skills_listed_are_these_in_both_kinds_of_game` (`statistics/passive_lines.rs`) | a class has a new passive skill with a line of its own | add the skill to the list of the test. A skill whose statistic no value shows and that has no row in `LINES` stays unseen here: look at its statistics in the test above |
| `the_skills_that_give_a_chance_are_these_in_both_kinds_of_game` (`statistics/passive_chances.rs`) | a class has a new passive skill that gives a chance of critical strike or of pierce | add the skill and its statistic to the list of the test. The code counts it without a change |
| the tests of the reference characters in `with_skills.rs` | the parameters of a skill changed | check the new values by hand from the table |

A new statistic may change a value of the sheet that no skill changed before. That value then needs a field in three places:

- `WithSkills` (`statistics/with_skills.rs`);
- `StatsWithSkills` (`d2r-app` `scan/statistics_dto.rs`);
- the contract.

`weapon_mastery` (`statistics/passives.rs`) reads every passive skill with a `passiveitype`, the type of weapon that the skill asks for. A new mastery needs no change of the code when it gives one of these statistics:

- `passive_mastery_melee_th`, the percent of the attack rating;
- `passive_mastery_melee_dmg`, the percent of the damage.

Add the new mastery to [Mastery of a weapon](../functional/calculation-engine.md#mastery-of-a-weapon).

Then update [Passive skills in the statistics](../functional/calculation-engine.md#passive-skills-in-the-statistics).

**The auras.** The code finds the auras in the tables. No list in the code names them. The tests of `statistics/auras.rs` show what is new:

| Test | When it fails | What to do |
|---|---|---|
| `the_auras_that_help_the_allies_are_these` | the game has a new aura that helps | add the aura to the list of the test |
| `the_auras_that_help_the_allies_are_these` | `srvdofunc` and `aurafilter` no longer agree | review `helps_allies` |
| `the_statistics_of_the_auras_that_are_left_out_are_these` | an aura gives a new statistic, and the sheet has a value for it | follow the steps below |
| `the_statistics_of_the_auras_that_are_left_out_are_these` | an aura gives a new statistic, and the sheet has no value for it | add it to the list of the test |
| `the_aura_of_a_mercenary_is_always_its_second_skill` | a mercenary has an aura in another column than `Skill2` | read this column too in `mercenaries.rs` and in `mercenary_skill` |
| the tests of the reference characters in `auras.rs`, and those of `tests/auras_on_the_sheet.rs` | the values of an aura changed | check the new values by hand from the table |

For a new statistic that has a value on the sheet:

1. Add the statistic to `SHEET_STATS`.
2. Check that `with_skills` counts it. A new speed also goes into `SPEEDS` of `statistics/advanced.rs`, with the key of its text.
3. Add an example to `tests/auras_on_the_sheet.rs`.

Then update [Auras that act on a character](../functional/calculation-engine.md#auras-that-act-on-a-character).

**The skills with a duration.** The list `TIMED_SKILLS` of `statistics/timed_skills.rs` names them. The tests of this file show what is new:

| Test | When it fails | What to do |
|---|---|---|
| `the_skills_of_a_state_that_do_not_count_are_these` | a class has a new skill that puts a state and gives statistics | look at its statistics in `skills.txt`. When the sheet has a value for one of them, follow the steps below. Otherwise add the skill to the list of the test, with the reason. For a new class, raise the range `0..8` |
| `each_skill_gives_its_statistics_at_level_1_and_at_level_20` | the row of a skill of the list changed | compute the values by hand from the row, then change the list of the test |
| `every_skill_of_the_list_changes_a_value` | a skill of the list no longer gives a statistic with a value, or changed its name | compare its row with the old one |
| `the_three_warcries_reach_the_mercenary` | another skill has the same `aurastate` and `auratargetstate` | check in the game that the mercenary gets it, then add it to the list of the test |
| `the_skills_of_a_same_group_exclude_each_other`, `a_skill_of_a_shape_goes_with_this_shape_alone` | a group of `states.txt` changed | check in the game which skills go together |
| the tests of `tests/timed_skills_on_the_sheet.rs` | the values of a skill changed | check the new values by hand from the table |
| `a_mark_of_an_item_counts_in_its_shape_alone`, `delirium_gives_two_speeds_and_excludes_the_shapes` | the row of a skill of Metamorphosis or of Delirium changed | check the new values by hand from the table |

A skill that no class has and that an item casts does not show in these tests. Look for it in `skills.txt`: its `charclass` is empty and its `aurastat…` are filled. The items that cast it name it in `runes.txt`, `uniqueitems.txt` and `setitems.txt`.

For a new skill that has a value on the sheet:

1. Add its name (`skill` of `skills.txt`) to `TIMED_SKILLS`.
2. Add its statistic to `SHEET_STATS` when it is not there. Check that `with_skills` counts it. A new speed also goes into `SPEEDS` of `statistics/advanced.rs`, with the key of its text.
3. When its statistics grow with its charges, add its name to `CHARGED`.
4. Add a test with a value computed by hand.

Then update [Skills with a duration](../functional/calculation-engine.md#skills-with-a-duration).

### 3. Class arrays (`d2r-game-data/src/skills_and_classes.rs`)

Append the class to the three arrays, sizes included:

```rust
pub const CLASS_CODES: [&str; 9] = ["ama", "sor", "nec", "pal", "bar", "dru", "ass", "war", "xyz"];
const CLASS_KEYS: [&str; 9] = [/* … */ "Warlock", "<key of the name in ui.json>"];
const TREE_KEYS: [[&str; 3]; 9] = [
    // …
    ["SkillCategoryWa1", "SkillCategoryWa2", "SkillCategoryWa3"],
    ["SkillCategoryXy?", "SkillCategoryXy?", "SkillCategoryXy?"],
];
```

| Array | What it holds |
|---|---|
| `CLASS_CODES` | the class codes, by identifier |
| `CLASS_KEYS` | the key of each class name in `ui.json` |
| `TREE_KEYS` | for each class, the keys of the names of its pages (`SkillPage` 1 to 3) in `skills.json` |

**The tree order is not the same for every class** (`business-rules.md`, "Skills"):

- the seven classes of D2 use `SkillCategory<Cl>(4 − p)`;
- the Warlock uses `SkillCategoryWa<p>`.

Find the right order for the new class from its skills:

- `skilldesc.txt` puts some skills on page `p`. Page `p` must be the tree whose tab title names these skills;
- `StrSkillTab<p>` of `charstats.txt` must name the same tree.

Both are checked by `the_tab_of_a_tab_bonus_is_the_tree_of_its_page_for_every_class` in `statistics/skills.rs` (see step 5).

**Tests first**, in the `tests` module of `skills_and_classes.rs`:

| Test | What to check |
|---|---|
| `a_class_is_named_by_the_strings_of_the_game_and_an_unknown_class_by_a_question_mark` | the new id gives its name in `En` and `Fr`, the next id `"?"` |
| `the_trees_of_a_class_are_named_in_the_order_of_their_pages_by_the_strings_of_the_game` | the three tree names of the new class; move the "unknown class" assertion to the next id |
| `the_skills_of_a_class_in_the_order_of_the_save_are_sorted_by_identifier` and a game-table test | `class_skill_ids(<new id>)` has the expected count and range |

Every other place that reads `CLASS_CODES` follows automatically:

| Function | File | What it takes from `CLASS_CODES` |
|---|---|---|
| `parse_skills` | `skills_and_classes.rs` | the class of a skill |
| `class_code` / `EquipmentTypes::class_id` | `equipment.rs` | the class of class-only types |
| `class_id` | `mercenaries.rs` | the equivalent class of a mercenary |

### 4. Description of class modifiers (`d2r-core/src/describe/stat.rs`)

The functions below are the `descfunc` values of `itemstatcost.txt` (see [Codes and columns named in this file](#codes-and-columns-named-in-this-file)).

- **Function 13** (`item_addclassskills`):
  - the comment "the parameter (3 bits) always names one of the 8 classes" and the `expect` hold only while every class the parameter can name has a `charstats.txt` row;
  - with the new row, they still hold: update the comment to the new count;
  - if you prefer that the item never stops a scan, return `None` instead of `expect`. This is a behaviour change: ask the user, then test it.
- **Functions 14** (`skill_tab_text`) **and 27** (`class_skill_text`) need nothing: they read `class_def`.
- **Tests first.** The golden `backend/testdata/golden/describe/stats/en.json` and `fr.json` hold the cases of stat 83 (layers 0 to 7) and stat 188 (layers `8 × class + tab`).
  1. Add by hand the cases of the new class: stat 83 layer 8 value 7; stat 188 layers 64, 65, 66 and 67 for a ninth class.
  2. Regenerate (see [Contract and golden files](#contract-and-golden-files)): the update mode writes their `lines`.
  3. Check them against the game: "+7 to <Class> Skill Levels", "+7 to <Tree> Skills (<Class> Only)".

### 5. Skills of the character (`d2r-save`, `d2r-core/src/statistics/skills.rs`)

**New skills of an existing class.**

- If the class still has 30 skills: nothing but the tables.
- If it has more:
  - raise `CLASS_SKILL_COUNT` in `backend/crates/d2r-save/src/character.rs`. It sizes `Character.skills`, and `read_skills` keeps that many bytes;
  - the rustdoc of `Character.skills`, of `CLASS_SKILL_COUNT` and of `read_skills` says "30": update them;
  - tests first, in `character.rs` `tests`: `reads_the_points_invested_in_each_skill_of_the_class` and `keeps_the_skills_of_the_class_and_skips_the_bytes_beyond_them` with the new count (the test builder writes `skills.len()` as the header count).
- If classes get **different** counts, `Character.skills` must become a `Vec<u8>` of `skill_count` bytes. This is a model change that also touches `golden/parse/` and every test that builds a `Character`.

**Order of the points.** `character_skills` (`statistics/skills.rs`) zips the class tree with `character.skills` in identifier order. The bytes of the save follow the skills sorted by `*Id` (`business-rules.md`, "Order of the skills in a save"). Check this order with the new save: the points of a known skill must be at the right place.

**Tab of a tree**: `8 × class + page − 1` (`statistics/skills.rs`). It is valid for the new class.

**Tests first:**

1. Test a character of the new class with points in one skill of each tree. Give it items with these stats:
   - 83 (layer = new id);
   - 188 (each tab);
   - 107 (one of its skills).

   Each raises the expected skills. The test goes in `backend/crates/d2r-core/tests/skill_levels_reference_saves.rs`, or in the `tests` module of `statistics/skills.rs` with an in-memory character.
2. The test `the_tab_of_a_tab_bonus_is_the_tree_of_its_page_for_every_class` (`statistics/skills.rs`) checks, for every class and tab listed in its `TABS` table:
   - that the game's text of the bonus names the tree that `tree_name` gives page `tab + 1`;
   - that the skills of that page are the ones raised.

   Add the three rows of the new class (class id, tab, text, tree name, first skill id of the tree). This is the test that validates the `TREE_KEYS` order.

### 6. Class-specific items and rules (`d2r-core/src/placement/equipment.rs`)

**Class-only item types** come from the `Class` column of `itemtypes.txt` (codec). Once the code is in `CLASS_CODES`, there is nothing to code.

- Tests first, in `equipment.rs` `tests`:
  - an item of the new class type gives `EquipWarning::Class { required_class_id: <new id> }` for another class, and no warning for the new class;
  - `required_class_id("<type>")` gives the new id.
- The description gets `requiredClass` automatically (`describe/described_item.rs`, `describe_item`).

**Hand rules.** Four functions of `equipment.rs` hold them:

| Function | What it checks |
|---|---|
| `check_hands` | whether a class can hold two items, one in each hand |
| `in_both_hands` | whether a weapon takes both hands of a class |
| `takes_a_grimoire` | whether a class can hold a two-handed weapon with a grimoire |
| `held_with_a_grimoire` | the same as `takes_a_grimoire`, and that the other item is a grimoire |

The first three functions name three classes:

- the barbarian: two weapons, `1or2handed` swords in one hand;
- the assassin: two claws;
- the Warlock: a two-handed weapon with a grimoire, except a bow or a crossbow.

The rule of the Warlock has its own refusal, `EquipRefusal::OnlyAGrimoire`.

Try the new class in the game. If it has such a rule, add:

- a constant next to `BARBARIAN` / `ASSASSIN` / `WARLOCK`;
- a case in `check_hands`, with its test;
- a line in `business-rules.md`.

If the new class holds a `1or2handed` sword in one hand, the damage must follow too. `weapon_damage` (`statistics/damage.rs`) has a rule for one class. The constant `BARBARIAN` of `statistics/damage.rs` names this class. It is not the constant of `equipment.rs`: it holds the class identifier, not the class code.

For this class, the damage of such a sword depends on the other hand:

| Other hand | Damage of the sword |
|---|---|
| holds an item, even one that the character cannot use | one-handed damage |
| holds nothing | two-handed damage |

`Weapon.alone` (`statistics/damage.rs`) is true in the second case.

To give the same rule to the new class:

1. Add the new class to these two tests of `statistics/damage.rs`:
   - `a_two_handed_sword_has_its_damage_in_both_hands_unless_a_barbarian_holds_an_item_in_the_other`;
   - `an_item_a_barbarian_cannot_use_keeps_his_two_handed_sword_in_one_hand`.
2. Add a constant next to `BARBARIAN`, and compare the class with both in `weapon_damage`.

If the refusal needs its own text, also add:

- a variant of `EquipRefusal`;
- the key of its text in `equip_message` (`d2r-app/src/item_move/move_error_reports.rs`);
- the same key in the two translation files of `d2r-core/translations/`;
- a case with its two texts in the test `a_refused_equipment_says_why` (`move_error_reports.rs`).

**Magic class items** roll their skills as ordinary stats (`StaffMods` of `itemtypes.txt`): nothing to do.

### 7. Character statistics (`d2r-core/src/statistics.rs`)

Nothing to code: `character_base` reads `LifePerVitality`, `StaminaPerVitality`, `ManaPerMagic` of the class through `class_def`.

**Test first**, in `statistics.rs` `tests`: a character of the new class with vitality and energy from an item gets the rates of its `charstats.txt` row.

- Model: the assassin test near `a_class_unknown_to_the_game_gets_nothing_from_vitality_and_energy`.
- The attack rating needs no code either: `ToHitFactor` of the class comes from `charstats.txt`. The test `the_to_hit_factor_of_each_class_of_the_game` (`skills_and_classes.rs`) lists the value of each class, in the order of the identifiers. Add the value of the new class, and raise the range of identifiers it reads (`0..8`).
- The "unknown" id of that test must move past the new class. It uses `class_id: 9`, still unknown with nine classes. `class_id: 8` would not be.

### 8. A fourth tree, or a bigger grid (only if the game does it)

What to change, by place:

- **`d2r-game-data`**:
  - `TREE_KEYS` becomes `[[&str; 4]; N]` (or a per-class slice);
  - `ClassDef.skill_tabs` and `parse_classes` read `StrSkillTab4`;
  - the `SkillTreeCell.page` doc ("1 to 3").
- **`d2r-app/src/scan/skills_dto.rs`**:
  - `SkillTrees::new` builds `(1..=3)` pages: take the number of pages of the class instead;
  - the doc comments of `SkillTrees.trees`, `SkillTree`, `SkillCell.row` / `column` ("1 to 6", "1 to 3").
- **`statistics/skills.rs`**: `SkillBonusKind::Tree { page }` filters `u8::try_from(stat.layer - 8 * class_id)` to 0..=2. Widen it.
- **Front**:
  - `SkillTreesPanel.vue` (`.grid`, `.trees` layout and its container queries);
  - `SkillArrows.vue` (`measure` divides the grid into 3 columns and 6 rows);
  - `SkillsSummary.vue` (one line per tree already comes from the data);
  - `ui-design.md`.
- **Tests**:
  - `scan/skills_dto.rs` `tests` (`trees_of`), `SkillTreesPanel.test.ts`, `SkillsSummary.test.ts`;
  - the golden API responses of a character of that class.

### 9. Mercenary types (`d2r-game-data/src/mercenaries.rs`, `d2r-core/src/placement/equipment.rs`)

**A new type.** A type is an `Id` of `hireling.txt`. The game has the types 0 to 38. For the type 39, whatever its monster class:

1. In `statistics/mercenary_skills.rs`, raise the range `0..39` of `every_skill_of_the_table_is_a_skill_of_the_game` and of `only_a_desert_mercenary_has_an_aura`.
2. Some tests use 39 as a type that does not exist. Give them the first free number instead:
   - `without_a_known_mercenary_there_is_no_skill` (`statistics/mercenary_skills.rs`);
   - `levels_of_the_mercenaries_of_the_game` (`mercenaries.rs`);
   - `a_mercenary_type_unknown_to_the_game_is_refused` and `a_lack_of_level_does_not_hide_a_refusal_of_the_mercenary` (`placement/equipment.rs`).
3. In `mercenaries_of_the_game` (`mercenaries.rs`), raise the range `0..=39` by one. Add the kind of the new type to the list `expected`, before the last `None`.

**A new monster class.** Only if the patch adds a mercenary whose monster class (`Class` of `hireling.txt`) is new:

1. **Kind**, in `mercenaries.rs` and `mercenary_identity.rs`:
   - `MercenaryKind` (`mercenaries.rs`): a new variant;
   - `kind()` (`mercenaries.rs`): its monster class code(s);
   - `kind_name()` (`mercenary_identity.rs`): its name, a string of the game if `ui.json` has it;
   - otherwise a backend text `mercenary.kind.<name>` in `backend/crates/d2r-core/translations/en.json` **and** `fr.json`, with sorted keys and the same parameters. The tests of `d2r_core::translations` check it.
2. **Slots**, in `equipment.rs`: `mercenary_slots()`, its slots and families, and `MERCENARY_FAMILIES` if it takes a new family.
3. **Names**: `NameFirst` / `NameLast` keys in `donnees/strings/mercenaries.json`.
4. **Tests first**:
   - `mercenaries.rs` `tests`: parse of the new rows, `level`, `attributes`;
   - `mercenary_identity.rs` `tests`: `identity`;
   - `equipment.rs` `tests`: what it takes on each slot, `MercenaryCannotUse` otherwise;
   - `statistics/mercenary_skills.rs` and `statistics/attacker.rs` `tests`: its skills, its default skill and their values;
   - `backend/crates/d2r-core/tests/mercenary_level_reference_saves.rs`, if a reference save has one.
5. **Front**: `MercenaryCard.vue` shows `kind` and the name of the variant as served. The icon of the variant skill comes from `assets/skills/` (`skillIcon(variantSkill)`).

### 10. Front end

In order, each with its test first (`frontend/src/**/<module>.test.ts`, Vitest):

1. **Colour and portrait file**, in `frontend/src/classIcons.ts`:
   - append to `CLASS_COLOR` (and its comment listing the tints) and to `CLASS_FILES`;
   - update the header comment ("Index des classes du jeu…");
   - tests in `classIcons.test.ts`:
     - the colour of the new id;
     - `classColor(<next id>)` still `var(--gold)` (the test uses `8` as unknown: move it);
     - the list of image files.
2. **Portrait**: `frontend/src/assets/classes/<name>.webp` (100 × 100, the name of `CLASS_FILES`), and its source in `assets/classes/README.md` (the list of names too).
3. **Skills summary**:
   - `frontend/src/components/character-sheet/skills/SkillsSummary.vue`, `CLASSES`: append the key;
   - `locales/en.ts` and `locales/fr.ts`: `skills.class.<name>`. `en` defines the key. `fr` is typed `Record<Key, string>`, so vue-tsc fails without it. The parity test of `i18n.test.ts` checks it again;
   - test in `SkillsSummary.test.ts`: a `classSkills` bonus of the new class is "+N to <Class> Skills".
4. **Skill icons**: one square image per skill in `frontend/src/assets/skills/`.
   - Each image is named by the `icon` key that the backend gives (`SkillTreeCell.icon`).
   - `icon_key` (`skills_and_classes.rs`) builds this key from the `skill` column of `skills.txt`: in lower case, with only ASCII letters and digits.
   - Update the count and the source in `assets/skills/README.md`.
   - Test in `skillIcons.test.ts`: the icon of one new skill exists.
5. **Check**:
   - the Characters list: card portrait and colour, filter by class;
   - the sheet header;
   - the Skills tab;
   - the tooltip of a class-only item: "(<Class> Only)" in the item language, red when the wearer is of another class (`ItemTooltip.vue`).

Languages of the names:

- the class name shown in the list and in the sheet comes from the backend (`className`, interface language);
- the names in the Skills tab follow the item language (`tItem`);
- the tree and skill names that the backend serves follow it too (`SkillNames` in `languages.items`).

## Contract and golden files

- **Contract.** No contract change for a new class or new skills. If you add a field (a fourth tree count, a new mercenary field):
  1. change `doc/technical/openapi.yaml` **and** `backend/testdata/openapi.yaml` the same way;
  2. check them:
     ```bash
     cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml
     ```
- **Golden files.** Regenerate them after an intended change of the output (new tables, new cases of `describe/stats`, a new reference save): [Golden files](game-data-update.md#golden-files).
  - In the diff, only the new class texts, the new skills and the new save may appear.
  - A new reference save needs two things for `/api/character`: its name in the request index (`API_REQUESTS` of `d2r-replay`), and a request file that holds only its `request`. The update mode writes its `parse/` and `describe/` files. Details: [backend/testdata/golden/README.md](../../backend/testdata/golden/README.md).
- **Changed golden files.** Updating `skills.txt`, `charstats.txt` or the strings may change existing golden files (a renamed skill, a reworded modifier). Report each such difference to the user before the commit.

## Checks

1. The tests: [Running the tests](game-data-update.md#running-the-tests).
2. The application on a **copy** of the saves: [Running on a copy of the saves](game-data-update.md#running-on-a-copy-of-the-saves).
3. Compare with the game, for the character of the new class:
   - class name and portrait, level;
   - the three trees: names, every skill at its row and column, the prerequisite arrows;
   - the points invested, and the levels with items for weapon sets I and II;
   - the life / mana / stamina with items (rates);
   - the card of an item with "+N to <Class> Skill Levels", "+N to <Tree> Skills (<Class> Only)" and "+N to <Skill> (<Class> Only)";
   - a class-only item on another class: warning in the move preview, red line on the card;
   - in the item search, the owner class name.
4. For a character of another class, check that nothing changed.

## Documents to update

| Document | What to write |
|---|---|
| `doc/functional/business-rules.md`, "Skills", and `doc/functional/calculation-engine.md`, "Skills and auras", for what a skill gives | the list of classes of `CLASS_CODES`; the skill identifiers of the new class in "Order of the skills in a save"; its `SkillCategory` order in "Names"; any new hand rule in "Game rules about items"; the source of each rule |
| `doc/functional/functional-specification.md` | [`EF-PERS-01`](../functional/functional-specification.md#ef-pers-01) (portraits and colours); [`RG-SKL-01`](../functional/functional-specification.md#rg-skl-01) if the trees change shape; the user guide's limits if a class is partly supported |
| `doc/technical/architecture.md` | the `d2r-save` row (`CLASS_SKILL_COUNT` if changed) and the `skills_and_classes` / `mercenaries` descriptions |
| `doc/technical/frontend.md` | `classIcons.ts`, skill icons |
| `doc/technical/ui-design.md` | "Character classes": the new colour |
| `doc/technical/data-model.md`, `api.md` and both `openapi.yaml` | only if a DTO changed |
| `doc/functional/user-guide.md` | its screenshots / PDF if the cards or the Skills tab look different (`npm run user-guide:pdf`) |
| `README.md` | if the supported game version changes |
| `doc/procedures/game-data-update.md` | the sources' commits and the game version, as for any table refresh |
| this file | if a step turned out different |
| `CLAUDE.md` | only if a convention changes (the class list in "Icons" or a new pitfall) |

## Pitfalls

- **One order everywhere**: the class identifier indexes `CLASS_CODES`, `CLASS_KEYS`, `TREE_KEYS`, `charstats.txt` (without `Expansion`), `properties.txt` `val1`, and three front-end arrays (`CLASS_COLOR`, `CLASS_FILES`, `CLASSES`: see [One order everywhere](#one-order-everywhere)). Appending everywhere at the end keeps them aligned. Inserting does not.
- **Tree order differs by class** (`TREE_KEYS`): never assume `SkillCategory<Xx><p>`.
- **The "unknown class" value of the tests** becomes a real class: `8` in `classIcons.test.ts`, in the `skills_and_classes.rs` tests and in `classes_of_the_game`. Move these assertions to the next free id.
- **A missing string is shown as its key** (`StringTable::get`): check that every new key exists in `enUS` and `frFR`.
- **Two languages.**
  - `className` and the move warnings are in the interface language (`languages.ui`).
  - Tree names, skill names and item cards are in the item language (`languages.items`, `tItem` on the front).
  - Do not mix them up.
- **Skills in save order** = sorted by `*Id`, not by tree nor by `skilldesc.txt` order.
- **Prerequisite outside the tree**: `SkillArrows.vue` leaves its arrow out without a message. If the game ever has one, decide how to show it.
- **Mercenary kinds** decide what a mercenary wears (`mercenary_slots`). The move refuses every item to a new kind without slots.
- **Backend texts** (`mercenary.kind.*`) go into `en.json` and `fr.json`, sorted, each key used as a literal in `crates/*/src`.
- **Rust lints.**
  - `CLASS_CODES` is `pub`: `placement/equipment.rs` of `d2r-core` reads it.
  - No truncating `as` when turning an index into a class id (`clippy::cast_possible_truncation`). The code uses `(0..).zip(CLASS_CODES)`: keep that pattern.
- **Golden JSON** written by a test: keys in their alphabetical place.
- **Reference saves**: a new save is added only with the user's approval, and never modified afterwards.

## Checklist

- [ ] Tables replaced and differences reported: `skills.txt`, `skilldesc.txt`, `missiles.txt`, `states.txt`, `charstats.txt`, `properties.txt`, `hireling.txt`, codec `itemtypes.txt` / `itemstatcost.txt`, strings `skills.json`, `ui.json`, `item-modifiers.json`, `mercenaries.json`
- [ ] `CLASS_CODES`, `CLASS_KEYS`, `TREE_KEYS` appended (sizes changed), tree order checked against `StrSkillTab*`
- [ ] `CLASS_SKILL_COUNT` checked (skills per class)
- [ ] Missiles of the skills: the tests of `missiles.rs` are green
- [ ] Formulas of the skills: the tests of `skill_effects.rs` and `skill_screen.rs` are green, their lists reviewed
- [ ] Selected skills: the tests of `statistics/selected_skill.rs`, `statistics/shield_and_boots.rs`, `statistics/spell_damage.rs` and `statistics/lasting_damage.rs` are green, the lists of the skills reviewed
- [ ] Skill buttons: the tests of `skill_buttons.rs` are green
- [ ] Passive skills: the list of `the_passive_skills_of_the_classes_that_count_are_these` reviewed
- [ ] Auras: the tests of `statistics/auras.rs` are green, their lists reviewed
- [ ] Skills with a duration: the tests of `statistics/timed_skills.rs` are green, their lists reviewed
- [ ] `describe/stat.rs` function 13 comment / `expect` reviewed; `describe/stats` golden cases for stats 83 and 188 of the new class
- [ ] Class-only types, hand rules, rates and skill levels tested for the new class
- [ ] Mercenary kind, slots and texts if a new mercenary type
- [ ] Front: `CLASS_COLOR`, `CLASS_FILES`, `SkillsSummary` `CLASSES`, `skills.class.<name>` (en, fr), portrait, skill icons and both READMEs
- [ ] Golden files regenerated and reviewed; `openapi.yaml` copies identical if touched
- [ ] Checks green: `cargo xtask verify --without-mutants`, `npm run test:coverage`, `npm run build`
- [ ] Checked on a copy of the saves against the game
- [ ] Documents updated: `business-rules.md`, `calculation-engine.md`, `functional-specification.md`, `architecture.md`, `frontend.md`, `ui-design.md`, user guide if the screens changed
