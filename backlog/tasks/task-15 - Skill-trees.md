---
id: TASK-15
title: Skill trees
status: Done
assignee: []
created_date: '2026-12-16T19:00:15Z'
updated_date: '2026-12-16T19:34:45Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-8
dependencies: []
type: feature
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Skills tab of a character (three trees as in the game, levels raised by items in blue, composition by source, summary and detail in the right column, clickable item sources, grey arrows towards inactive skills, skills from items outside the class), skills section of the save, open in-game checks; merged into `main` (fd20140).

> Working file of the feature (branch `feature/skill-trees`, created from `main` on 2026-12-15). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to `doc/functional/roadmap/archive/`.

**State (2026-12-15): S1 to S8 done; merged into `main` (fd20140).**

### Goal

User's request (2026-12-15): a new tab of the character sheet with the skill trees of the character, laid out as in the game; the level of a skill written in the normal colour when it is only the points invested, in blue when items raise it; a tooltip that shows how the current level is made up.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Scope | State |
|---|---|---|
| S1 | `d2r-save`: read the skills section (`if` marker, then as many bytes as the skill count of the header, 30 in every save seen; the first 30 kept, the rest skipped, missing ones 0): `Character.skills`; a file cut inside these bytes is a fatal `EndOfFile` | done (runner: `GATES OK`, 2153 tests) |
| S2 | `d2r-core`: tree layout of a class from `skills.txt` / `skilldesc.txt` (page, row, column, prerequisites, required level, icon key) and the names of the skills and trees in a language (`class_skill_ids`, `class_skill_tree`, `skill_name`, `tree_name`; tree titles from `SkillCategory<Cl><n>` of `skills.json`, page order deduced from their skills; 8 classes × 30 skills, Warlock included) | done (runner: `GATES OK`, 2154 tests) |
| S3 | `d2r-core`: skill levels of a character by weapon set, with their sources, and the skills from items outside the class (`statistics::character_skills` → `CharacterSkills { class, items }`, `SkillLevel` and `Contribution` of the mercenary skill reused; tab of `item_addskill_tab` = layer − 8 × class, 0..2 = page 1..3, checked on Lydia's grand charms); Eikar Ring of Fire 20 → 28 (I) / 25 (II), Lydia Fire Arrow 20 → 25, Ilda Lightning Mastery 20 → 26 / 22 | done (runner: `GATES OK`, 2170 tests) |
| S4 | `d2r-app` / `d2r-http`: `CharacterDetail.skills` (`models/skills.rs`: `SkillTrees`, `SkillTree`, `SkillCell`, `ItemSkillLine`; `Snapshot.skills`; names in the interface language, sources in the item language through `SourceNames`; `SkillsAndClasses::skill_icon`), unreadable save → `{ trees: [], itemSkills: [] }`, golden files (18 character details gain `skills`), `openapi.yaml`, `api.md`, `data-model.md` | done (runner: `GATES OK`, 2179 tests, both `openapi.yaml` identical) |
| S5 | front end: the skill icons from diablo2.io (`…/styles/zulu/theme/images/items/<image>_graphic.png`, image names matched by displayed skill name), 240 files saved under the backend icon key (8 classes × 30, Warlock included, 112×112 for it, 100×100 for the others); `skillIcons.ts` unchanged | done (runner: 1076 tests, 100% lines and branches, build OK) |
| S6 | front end: Skills tab (`SkillTreesPanel`): three trees (grid 6×3, 64×72 px cells), SVG arrows from each prerequisite, level hidden at 0, normal when equal to `base`, blue when raised, `StatSources` tooltip on hover / focus, weapon set I / II toggle always shown, "Skills from items" list, hidden for mules, i18n `detail.tab.skills`, `skills.fromItems`; a skill at level 0 is dimmed like an unlearned skill in the game (developer's choice, to confirm with the user) | done (runner: 1094 tests, 55 files, 100% lines and branches, build OK) |
| S6b | front end: arrows from the centre of the icons, level in a small square in the interface colours (`--panel-3`, `--gold-dim` border), tooltip not cut at the edges, rows of 96 px so that the arrow between two rows stays visible (user feedback) | done (runner: 1098 tests, 55 files, 100% lines and branches, build OK) |
| S6c | front end: detail of a clicked skill in the right column; rows of 84 px (72 too tight, 96 too stretched); composition box fitted to its text; own hint in the empty column; texts in the item language | done (runner: 1120 tests, 56 files, 100% lines and branches, build OK) |
| S6e | front end: weapon set toggle above the right edge of the trees (container queries) | done (runner: 1121 tests, 56 files, 100% lines and branches, build OK) |
| S6f | backend: skill bonuses of the items per weapon set (`SkillTrees.bonuses`); bonuses listed even when no point is invested in the skills they would raise (developer's choice, confirmed by the user on 2026-12-15) | done (runner: GATES OK, 2181 tests, openapi copies identical) |
| S6g | front end: skills summary in the right column by default (points per tree, item bonuses with their source, hint line on top; class names of the bonuses in the item language) | done (runner: 1128 tests, 57 files, 100% lines and branches, build OK) |
| S6h | backend: `itemId` of the item in `SourceLine`, `DamageSourceLine` and `SkillBonus` | done (runner: GATES OK, openapi copies identical) |
| S6i | front end: item names clickable in the right column of the Skills tab (`button.link`, one `showItem` path shared with the `focus` prop) | done (runner: 1132 tests, 57 files, 100% lines and branches, build OK) |
| S6d | backend: names of the trees and skills in the item language | done (runner: GATES OK, openapi copies identical, golden files unchanged) |
| S7 | user guide (text, screenshot, PDF), documents of their category, final check | done: user guide (Skills section, `skills.png` and `skills-summary.png`, PDF), `RG-SKL-01` to `RG-SKL-03` written; final runners green (Rust GATES OK, 2181 tests; front 1132 tests, 57 files, 100% lines and branches, build OK) |
| S8 | front end: an arrow whose target skill has level 0 (weapon set shown) is grey, head included (`.inactive`, second marker per tree, `--faint`; user request) | done (runner: 1133 tests, 57 files, 100% lines and branches, build OK) |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

- **Layout** (user decision, 2026-12-15, among "three trees side by side" and "one tree at a time, as in the game"): a new **Skills** tab of the character sheet showing the three trees of the class side by side, each as in the game: a grid of 6 rows × 3 columns (`SkillRow`, `SkillColumn` of `skilldesc.txt`), the icon of each skill, arrows from each prerequisite (`reqskill1` to `reqskill3` of `skills.txt`); stacked when the tab is too narrow, like the tables of the Quests tab.
- **Tab name** (user decision, 2026-12-15): "Skills" in English, « Compétences » in French.
- **Level** (user request): under each skill, its current level; written in the normal colour when it equals the points invested, in blue when items raise it. A skill without points nor bonus shows no level (as in the game).
- **What counts** (user decision, 2026-12-15, among "usable items, by source" and "by kind of bonus"): the points invested (skills section of the save), plus the skill bonuses of the active items the character can use, the same items as its statistics (`attributes` `counted`: worn items of the weapon set shown and charms of the inventory; an item drawn in red gives nothing), set bonuses included: `item_allskills` (+all skills), `item_addclassskills` (+class skills, the class of the character only), `item_addskill_tab` (+skill tab, a tab of its class only), `item_singleskill` (+a skill, class only), `item_nonclassskill` (+a skill from an item, any class).
- **Unlearned skill** (orchestrator choice, deduced from the game, to be confirmed in the game): a skill without points invested only receives the `item_nonclassskill` bonuses; the other bonuses need at least one point.
- **Tooltip** (user decision): hovering a level shows its composition, one line per source, like the detail of the statistics: the points invested (`base`), then each item, set bonus, with its value.
- **After the first screenshot** (user decisions, 2026-12-15): the layout stays as it is (on a 1440 px window two trees side by side, the third below, the item card column kept); a skill at level 0 stays dimmed like an unlearned skill in the game; the arrows start from the centre of the icon of the prerequisite (lines under the icons, ending on the edge of the icon of the skill with their head; same-row prerequisites thus get a horizontal arrow), and the level under an icon is written in a small square in the colours of the interface (user decisions, 2026-12-15: a square, then smaller and in the theme colours instead of light grey), opaque, so that an arrow passes behind it instead of crossing it. Fix: the tooltip of a level near the edge of a tree was cut by the frame.
- **Detail on click** (user request, 2026-12-15): clicking a skill shows, in the right column of the sheet (where the item card is, as the Quests tab does for a quest), the information on its level: icon and name, tree, required level and prerequisites, points invested, level with weapon set I and II, and the composition of the level shown (one line per source, as the tooltip); the tooltip on hover stays. A click on an item, a change of tab or of character gives the column back to the item card.
- **Language** (user decision, 2026-12-15): the content of the Skills tab follows the item language, like an item card: names of the trees and skills (backend), labels of the trees, of the tooltip and of the detail (front end, `tItem()`). The tab name, the weapon set toggle, the Close button and the hint of the empty column stay in the interface language.
- **Summary by default** (user decision, 2026-12-15): in the Skills tab, while no skill is chosen, the right column shows a summary of the skills (like the summary of the quests), never the card of the item looked at before: points invested per tree and in total, then the skill bonuses of the items for the weapon set shown (+ all skills, + class skills, + a tree, + a single skill, a skill of another class), each with the item (or set) that gives it. "Close" on a skill detail goes back to this summary.
- **Clickable items** (user request, 2026-12-15): in the right column of the Skills tab (skill detail composition and summary bonuses), the name of an item is clickable and opens it in the character sheet, as the rows of the set and unique panels do (the Items tab shows, the item is selected and its card shown). A set bonus (whole set) is not clickable. The hover tooltips stay as they are. The backend gives the `ItemRecord.id` of the item in `SourceLine.itemId` and `SkillBonus.itemId` (null for a set bonus).
- **Confirmations** (user answers, 2026-12-15): the summary lists the skill bonuses of the items even when no point is invested in the skills they would raise; the French wording of a class bonus is « +1 aux compétences de la classe Sorcière ».
- **Grey arrows** (user request, 2026-12-15): an arrow whose target skill is not active (level 0 with the weapon set shown) is drawn in grey; an arrow towards a skill of level > 0 keeps its colour.
- **Weapon set**: the levels follow the weapon set I / II shown, like the statistics (same toggle).
- **Skills from items outside the class** (user decision, 2026-12-15): the skills an item gives that are not skills of the class (for example Teleport of Enigma on a Barbarian) are listed under the trees ("Skills from items") with their level and its tooltip.
- **Not for mules** (user decision, 2026-12-15): like the Quests tab, the Skills tab is not offered on the sheet of a mule.
- **Icons** (user decision, 2026-12-15): the game's skill icons from [diablo2.io](https://diablo2.io/skills/), like the 14 icons of the mercenary card, in `frontend/src/assets/skills/`, one file per skill named after the `skill` column of `skills.txt` in lower case without spaces.
- **Names** (orchestrator choice): skill and tree names in the interface language (like the quests), the names of the source items and sets in the item language (like the statistics).
- **API** (orchestrator choice, 2026-12-15): `CharacterDetail.skills: SkillTrees`:
  - `SkillTrees { trees: SkillTree[3], itemSkills: ItemSkillLine[] }`, the trees in the game's order (`SkillPage` 1 to 3);
  - `SkillTree { name, skills: SkillCell[] }`;
  - `SkillCell { id, name, icon, row: 1–6, column: 1–3, requiredLevel, requires: number[] (ids of its prerequisites), base, levels: [number, number], sources: [SourceLine[], SourceLine[]] }`: `levels` and `sources` by weapon set (I, II), `sources` starting with a `base` line when `base` > 0;
  - `ItemSkillLine { id, name, icon, levels: [number, number], sources: [SourceLine[], SourceLine[]] }`, only the skills whose level is above 0 in one of the sets;
  - `SourceLine` is the type of the detail of the statistics (`kind`, `name`, `pieces`, `value`).

### Open questions

- To be confirmed in the game: the unlearned skill rule above; whether the game shows a level on a skill with 0 points raised only by `item_nonclassskill`.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.4, merge commit fd20140. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
