# Data model

[← Index](../../llm.md)

JSON DTOs returned by the API, serialised by `serde` in camelCase, fields in the order shown (except `ScanRun`, from `startedAt` to `errorCount` then the other fields in alphabetical order, and `BackupRun`, all its fields in alphabetical order: the order of the format kept from earlier versions, `d2r-http` `views/history.rs`), `null` written explicitly. Where they live in the Rust code:
- `DescribedItem`: `backend/crates/d2r-core/src/describe/described_item.rs`;
- the DTOs of the saves, the search, the sets and uniques, the folders and the moves (`CharacterInfo`, `ItemRecord`, `ItemPage`…): `backend/crates/d2r-app/src/models.rs`, which declares one module per domain in `models/`: `saves.rs` (`CharacterInfo`, `StashInfo`, `CharacterDetail`, `StashDetail`, `CharacterExperience`, `OccupiedCells`, `FolderInfo`), `quests.rs` (`QuestAct`, `QuestLine`, `WaypointLine`; `QuestStatus` is `d2r_core::quest_status::QuestStatus`), `skills.rs` (`SkillTrees`, `SkillTree`, `SkillCell`, `ItemSkillLine`, made from the skill levels of `d2r_core::statistics::skills` of both weapon sets, their sources as `SourceLine`s), `statistics.rs` (`CharacterStats`, `MercenaryStats`, `MercenaryDefense`, `StatValues`, `Elements`, `StatBreakdown`, `SourceLine`, `SourceKind`, `DamageLine`, `DamageKind`, `DamageSourceLine`, made from the values and the breakdowns of `d2r_core::statistics`, the defense of `d2r_core::statistics::defense` and the damages of `d2r_core::statistics::damage`), `items.rs` (`ItemRecord`, `ItemPage`, `ItemGroup`, `Facet`, and `OwnerKind`, the type of an owner, written `character` or `stash`), `sets_and_uniques.rs` (`SetInfo`, `SetMember`, `UniqueInfo`, `SetOwner`), `archive.rs` (`MoveResult`), `restore.rs` (`BackupCopy`, `RestoreResult`), `export.rs` (`ExportSheet`) and `favourites.rs` (`FavouritesView`, `FavouriteListView`, `FavouriteItem`, `FavouritesBufferResult`, `BufferedFavourites`; the stored entry, `StoredFavourite`, is in `backend/crates/d2r-app/src/favourites/favourite_list.rs`); A `location` (`ItemRecord`, `OccupiedCells`, `SetOwner`) is the enum `d2r_core::scan_labels::Location`, serialized by its key (`equipped`, `inventory`, `stash-tab-3`…).
- the DTOs of the state routes and of the histories (`Status`, `Settings` (`SettingsView`), `BackupOverview`, `ScanRun`, `BackupRun` (`BackupRunRow`)): `backend/crates/d2r-http/src/views.rs`, which declares its modules in `views/` (`state.rs`, `history.rs`), built from the records of the use cases; `RunPage`: `backend/crates/d2r-app/src/history/history_store.rs`; `GitRepo`: `backend/crates/d2r-app/src/backup/git_sync.rs`;
- the error body: `backend/crates/d2r-http/src/api_error.rs`.

The matching TypeScript types are in `frontend/src/api.ts`. The contract of each schema is [openapi.yaml](openapi.yaml).

## DescribedItem
```ts
{
  name, baseName, code, category, categoryLabel,   // category : rune | gem | jewl | char | ring | amul | helm | tors | shld | glov | boot | belt | weap | poti | misc (poti: potions, listed only while showMiscItems is true, otherwise only in hiddenItems; throwing potions are weap)
  quality, qualityLabel,                            // quality : inferior | normal | superior | magic | set | rare | unique | crafted | tempered | unknown ("runeword" is a facet and filter key, not a quality)
  tier,                                             // normal | exceptional | elite, null for a base without a tier (charms, rings…)
  runeword: boolean, ethereal: boolean, identified: boolean,
  itemLevel: number, levelReq?: number,
  strengthReq?: number, dexterityReq?: number,         // required strength and dexterity (RG-OBJ-03), null without requirement
  requiredClass?: { id: number, name: string },        // class the type of the base is restricted to: id as CharacterInfo.classId (0 Amazon … 7 Warlock), name in the item language; null for every class
  defense?: number,
  durability?: number, maxDurability?: number, quantity?: number,
  sockets: number,
  properties: string[],        // lines as displayed in the game: the item's, its runeword's and its socketed items' (gems, runes, jewels) stats merged
  badges?: Badge[],            // statistics shown as icons in the item lists; absent when there is none
  setBonuses: string[],
  socketed: DescribedItem[],   // socketed items, sorted in socket order
  setKey?: string, setItemId?: number,   // set item
  uniqueId?: number,                     // unique item (uniqueitems.txt)
  invWidth: number, invHeight: number,   // size in the inventory, in cells (always set)
  equipSlots: number[],        // equipment slots (1–12) that accept the type of the item on a character, ascending; [] if it cannot be equipped (rule of check_equip)
  graphic?: number                       // image variant read from the save (0 to 7; charms, rings, amulets, jewels)
}
```

### Badge
```ts
{ stat,                        // "fireResist" | "life" | "skillTab"…: the 21 values of BadgeStat (openapi.yaml)
  property: number,            // index of its line in DescribedItem.properties (shown on hover)
  value: number,               // number of that line; the minimum of a range
  max?: number,                // maximum of a range (poison damage a-b)
  classId?: number,            // skillTab: class of the tab, as CharacterInfo.classId
  text?: string }              // skillTab: the line without its class, in the item language
```
The backend chooses the statistics and their order, the front end draws them (`itemBadges.ts`): no text of a property is read back, so the icons are the same in every language (user decision, 2026-12-17). Rules in [business-rules.md](../functional/business-rules.md).

## ItemRecord
```ts
{ id,                         // "1a2b3c4d" | "<ownerId>#1a2b3c4d" | "<ownerId>#<n>": see below
  item: DescribedItem,
  ownerType: "character" | "stash", ownerId, ownerName, ownerClass?,
  folder, archived,           // folder "" = active (seen by the game)
  location, locationLabel,
  x, y,
  contentHash,                // fingerprint of the bytes of the item in its file, without its position:
                              // 16 lower-case hexadecimal digits (FNV-1a 64-bit); the item move checks it
                              // to refuse an item modified since it was listed
  compact,                    // compact item of the game (no game identifier: runes, gems, potions, scrolls,
                              // quest items, gold, ear…): it moves only inside its own save (RG-DEP-19)
  duplicateId }               // its game identifier is held by several items of the saves of the scan
```
- `id`: the game identifier of the item in 8 lower-case hexadecimal digits (`1a2b3c4d`), the same wherever the item lies; `<ownerId>#<8 hex digits>` when several saves hold this identifier (duplicated item); `<ownerId>#<n>`, `n` its order number in the file (recomputed after each write), for a compact item (no game identifier) and for each copy of an identifier its own save holds twice (Backlog task TASK-49). A duplicate is counted over every top-level item of every readable save of the scan (active and archive folders; mercenary, corpses, golem, belt and materials tab included; socketed items are part of their item).
Values of `location`:
- **character**: `equipped`, `inventory`, `belt`, `cube`, `stash` (personal stash), `cursor`, `mercenary`, `corpse`, `golem`, `other` (unknown storage page, damaged save);
- **shared stash**: `stash-tab-<n>`, `stash-runes`, `stash-gems`, `stash-materials`.

Meaning of `x` / `y`:
- `equipped` : `x` = slot number (see the table below), `y` = 0 ;
- grids: column and row from 0; inventory 10×4, personal stash 10×10, cube 3×4, normal tab of a shared stash (`stash-tab-<n>`) 10×10.

| Slot | Number (`x`) |
|---|---|
| Head | 1 |
| Neck | 2 |
| Torso | 3 |
| Right hand (weapon) | 4 |
| Left hand (shield) | 5 |
| Right ring | 6 |
| Left ring | 7 |
| Belt | 8 |
| Feet | 9 |
| Gloves | 10 |
| Right hand, second weapon set | 11 |
| Left hand, second weapon set | 12 |

## Other DTOs
```ts
CharacterInfo   { id: "<folder>/<name>", name, folder, archived, classId, className, level, hardcore, dead, ladder,
                  expansion, gameVersion, gameVersionLabel, saveVersion, lastModified, gold, stashGold,
                  itemCount, files: string[], error?, hasCube, hasMercenary,
                  homonymFolders: string[] }   // unreadable file: classId -1, className "?", level 0, error set
                  // homonymFolders (Backlog task TASK-50, RG-ARC-06): the OTHER folders of the saves holding a save of the
                  // same name, regardless of case; "" the active characters, first, then the archive folders in the order of
                  // the scan; [] when the name is unique, and always for the characters of a dated backup
                  // hasCube: a Horadric Cube (code box) in the inventory or the personal stash, the rule of the
                  // NO_CUBE refusal of the item move (d2r-core placement::occupancy::has_cube); false for an unreadable file
CharacterDetail { character: CharacterInfo, items: ItemRecord[], hiddenCells: OccupiedCells[], hiddenItems: ItemRecord[],
                  inventoryCarryConflicts: CarryConflict[], experience: CharacterExperience | null, stats: CharacterStats,
                  mercenaryStats: MercenaryStats | null, mercenary: MercenaryInfo | null, quests: QuestAct[],
                  skills: SkillTrees }
                  // hiddenItems: the hidden items (miscellaneous items while showMiscItems is false) of the
                  // inventory, personal stash, cube and equipment (not those of the belt, the cursor or stored
                  // elsewhere), as full records (id, contentHash, location, x / y, item in the item language), for
                  // the layouts only: never in items, searched nor counted (itemCount); the cells of those of the
                  // grids are in hiddenCells; empty while showMiscItems is true; a potion moves by its id like any
                  // item, never to a shared stash nor into the buffer (RG-DEP-18)
                  // inventoryCarryConflicts: always present, empty when the inventory holds at most one unique of
                  // each carry1 group of the game (RG-DEP-02); one entry per group held more than once
                  // experience: its experience and the experience of its level and of the next one (experience.txt),
                  // null when its save could not be read (or, for a save the game does not write, when its level is
                  // outside 1 to 99)
                  // stats: statistics of the character (EF-PERS-08); all 0 (vitality, energy, mana, stamina null,
                  // resistances [0, 0, 0], maxResistances 0, every list of equippedSources empty) when its save could
                  // not be read
                  // mercenaryStats: statistics of its mercenary (EF-PERS-09), null without a mercenary of known type
                  // (hireling.txt) and experience
                  // mercenary: identity of its mercenary (mercenary information, EF-PERS-10), null without a mercenary
                  // or with a type unknown to hireling.txt
                  // quests: its quests and waypoints, the five acts in order (RG-QUE-01), names in the interface
                  // language; [] when its save could not be read (the quests and waypoints sections come before
                  // the items: a save read far enough to give a character always gives them)
                  // skills: its skill trees and the skills its items give outside its class; { trees: [],
                  // itemSkills: [], bonuses: [[], []] } when its save could not be read (a file cut in the skills section is
                  // unreadable as a whole); for a class unknown to the game, three trees named "?" without skills
SkillTrees      { trees: SkillTree[3], itemSkills: ItemSkillLine[], bonuses: [SkillBonus[], SkillBonus[]] }
                  // trees: those of its class in the game's order (SkillPage 1 to 3 of skilldesc.txt);
                  // itemSkills: the skills of its items (item_nonclassskill) that are not skills of its class, of a
                  // level above 0 with weapon set I or II, and the auras its items give when equipped (item_aura,
                  // aura: true), even of a skill of its class; sorted by id, a skill before the aura of that skill;
                  // bonuses: the skill bonuses of the active items with weapon set I, then II (the summary of the
                  // Skills tab), sorted by kind (enum order), value descending, source name, then target
SkillBonus      { kind: 'allSkills' | 'classSkills' | 'tree' | 'elementSkills' | 'skill' | 'otherSkill' | 'aura', value: number,
                  target: string | null, source: 'item' | 'ownSetBonus' | 'setBonus', name: string,
                  itemId: string | null, pieces: number | null }
                  // kind: item_allskills, item_addclassskills of its class, item_addskill_tab of its class,
                  // item_elemskill (Magefist's +1 to Fire Skills), item_singleskill of a skill of its class,
                  // item_nonclassskill, item_aura (an aura when equipped, value its level; rules in business-rules.md);
                  // value: the levels it adds, the stats of a same source and kind summed, never 0; target: the
                  // tree (tree) or skill (skill, otherSkill, aura) name in the item language, for elementSkills the
                  // text of the game without its value ("to Fire Skills", « aux compétences de Feu »), null
                  // otherwise;
                  // source, name, itemId, pieces: its source as in SourceLine (kind, item or set name in the
                  // item language, ItemRecord.id of the item, null for a whole set, active pieces of a whole set)
SkillTree       { name: string, skills: SkillCell[] }
                  // name: SkillCategory<class><n> of skills.json, in the item language; skills: in save order (by id)
SkillCell       { id, name, icon, row: 1–6, column: 1–3, requiredLevel, requires: number[], element, base,
                  levels: [number, number], sources: [SourceLine[], SourceLine[]] }
                  // id: *Id of skills.txt; name: in the item language; icon: skill column of skills.txt in lower
                  // case, letters and digits only; row / column: SkillRow / SkillColumn of skilldesc.txt;
                  // requiredLevel: reqlevel; requires: ids of reqskill1 to reqskill3;
                  // element: SkillElement, its damage element; base: the points invested;
                  // levels: the level with the active items of weapon set I, then II (d2r-core statistics::skills,
                  // rules in business-rules.md); sources: their parts, a base line when base > 0, then each item
                  // and set bonus, named in the item language, adding up to the level
ItemSkillLine   { id, name, icon, element, aura: boolean, levels: [number, number], sources: [SourceLine[], SourceLine[]] }
                  // as SkillCell; levels 0 and sources [] for a weapon set that does not give the skill; icon empty
                  // and element null for a skill unknown to skills.txt; aura: an aura its items give when equipped
                  // (item_aura), its level the value of the stat alone, the highest of the items giving it, with
                  // the source of that item only
SkillElement    'fire' | 'cold' | 'lightning' | 'poison' | 'magic' | null
                  // EType of skills.txt: fire, cold, ltng, pois, mag; null when EType is empty or is not a damage
                  // element (stun) (d2r-core skills_and_classes::SkillElement, rule in business-rules.md)
QuestAct        { act: 1–5, quests: QuestLine[], waypoints: WaypointLine[] }
                  // quests: those of the act in save order (6, 3 in act IV); waypoints: those of the act in the bit
                  // order of the save (9, 3 in act IV)
QuestLine       { id: string, name: string, difficulties: QuestStatus[3] }
                  // id: stable key a<act>q<n> (a1q1 … a5q6, save order); name: quests.json title (qstsa<act>q<n>);
                  // difficulties: Normal, Nightmare, Hell
QuestStatus     { state: 'done' | 'started' | 'notStarted', reward: 'pending' | 'imbue' | 'socket' | 'personalize' | 'scroll' | null }
                  // state and reward not collected yet of a quest in a difficulty, from its saved word (RG-QUE-01;
                  // d2r-core quest_status; bits in business-rules.md, "Quests and waypoints")
WaypointLine    { name: string, active: boolean[3] }
                  // name: area name (levels.json); active: in Normal, Nightmare, Hell
CharacterExperience { experience, levelExperience, nextLevelExperience: number | null }
                  // experience: the experience of the save; levelExperience: the experience that reaches its level
                  // (CharacterInfo.level); nextLevelExperience: the one that reaches the next level, null at level 99
                  // (MaxLvl of experience.txt; the same values for every class)
CharacterStats  { unusedStatPoints, unusedSkillPoints, base: StatValues, equipped: StatValues[],
                  equippedSources: StatBreakdown[], unusableItems: string[][] }
                  // base: the values of the save, without the items; equipped: two values with the active items
                  // (RG-PERS-01), with the weapon set I (slots 4 / 5) then the weapon set II (slots 11 / 12);
                  // equippedSources: the detail by source of each, parallel to equipped; unusableItems: parallel to
                  // equipped, the ids (ItemRecord.id) of the active items (worn items, charms of the inventory)
                  // that do not count with that weapon set, the character not meeting their requirements
                  // (RG-PERS-01; d2r-core placement::attributes::character_unusable), [] when everything counts
MercenaryStats  { level, base: StatValues, equipped: StatValues, equippedSources: StatBreakdown,
                  defense: MercenaryDefense, damage: DamageLine[], unusableItems: string[] }
                  // unusableItems: the ids (ItemRecord.id) of the items it wears that do not count, the mercenary
                  // not meeting their requirements (d2r-core placement::attributes::mercenary_unusable), [] when
                  // everything counts
MercenaryDefense { base, withItems, sources: SourceLine[] }
                  // the defense of the mercenary as the mercenary panel of the game shows it: base, that of its
                  // type at its level (hireling.txt Defense, Def/Lvl) plus a quarter of its base dexterity (rounded
                  // down, M19); withItems, with the items it wears (each armour with its own enhanced defense, the
                  // defense and defense per level of every item and set bonus) and a quarter of its dexterity with
                  // them; neither the auras nor the skills; sources: its detail, a base line (= base) then item /
                  // ownSetBonus / setBonus lines, then a dexterity line (what the dexterity of the items adds), a
                  // line at 0 left out, adding up to withItems (rules:
                  // business-rules.md, "Defense of the mercenary"; d2r-core statistics::defense)
MercenaryInfo   { name, kind, act, difficulty, variant, variantSkill, variantSkillLevel,
                  variantSkillLevelWithItems, variantSkillLevelSources: SourceLine[], auras: MercenaryAura[],
                  dead, level, experience, levelExperience, nextLevelExperience }
                  // name, kind, variant in the interface language; name "?" for a name number outside its list;
                  // variant "" when the row has no Skill2; variantSkill: the same skill, language-independent
                  // (its skill column of skills.txt, e.g. "Holy Freeze", "Fire Arrow", "Stun"), "" without Skill2; act 1–5; difficulty 1–3 (hired in Normal, Nightmare, Hell);
                  // levelExperience / nextLevelExperience: experience of the current / next level, next null at 98
                  // variantSkillLevel: base level of the variant skill (hireling.txt Level2, LvlPerLvl2);
                  // variantSkillLevelWithItems: with the +all skills and +that skill of the items it wears and
                  // of the set bonuses they make active; variantSkillLevelSources: its detail by source (base line,
                  // then item / ownSetBonus / setBonus lines, a line at 0 left out), adding up to it; 0, 0 and []
                  // without Skill2 (rules: business-rules.md, "Mercenary identity"; d2r-core
                  // statistics::mercenary_variant_skill_level)
                  // auras: the auras the items it wears give when equipped (item_aura), the items whose
                  // requirements it does not meet left out, sorted by skill id (*Id of skills.txt), [] without any;
                  // its own aura (variant) is not one of them (d2r-core statistics::skills::mercenary_item_auras)
MercenaryAura   { skill, name, element: SkillElement, level, sources: SourceLine[] }
                  // skill: language-independent identifier (skill column of skills.txt, e.g. "Concentration"),
                  // for the icon, "" if unknown; name: in the item language, "?" if unknown; element: its damage
                  // element (EType of skills.txt, as ItemSkillLine.element: Holy Freeze "cold", Concentration
                  // null), null without one or for an unknown skill; level: the levels of
                  // the items that give it, added up; sources: one item line per item (name, itemId, value),
                  // adding up to level
                  // level: from its experience (hireling.txt), for the requirements of its items; base: the values of
                  // its type at its level; equipped: with the items it wears (no weapon swap); equippedSources: its
                  // detail by source
                  // damage (MercenaryStats): its damages with the items it wears, only the kinds that are not 0, in
                  // the order physical, fire, cold, lightning, poison, magic; [] without any damage (auras and
                  // skills not counted; rules: business-rules.md, "Damage of the mercenary"; d2r-core
                  // statistics::damage)
DamageLine      { kind: "physical" | "fire" | "cold" | "lightning" | "poison" | "magic", min, max,
                  seconds: number | null, sources: DamageSourceLine[] }
                  // poison: min / max are the total damage over its length, seconds its length (the average of its
                  // sources, 25 frames per second); seconds null for the other kinds
DamageSourceLine { kind: "base" | "item" | "ownSetBonus" | "setBonus" | "percent" | "strength" | "dexterity"
                  | "rounding", name: string | null, itemId: string | null, pieces: number | null, min, max }
                  // the lines of a DamageLine add up to its min and to its max (a line at 0 on both left out), in
                  // order: base (the damage of its type, hireling.txt Dmg-Min / Dmg-Max / Dmg/Lvl; physical only),
                  // item / ownSetBonus / setBonus as in SourceLine (the weapon's item line holds its base damage
                  // raised by its own enhanced damage, plus its flat damage), then for the physical damage only:
                  // strength / dexterity (the damage the attribute gives with the weapon, weapons.txt StrBonus /
                  // DexBonus), percent (the damage the enhanced damage of the items other than the weapon gives),
                  // rounding; name: the item or set name in the item language, null otherwise; itemId: as in
                  // SourceLine; pieces: setBonus only
StatValues      { strength, dexterity, vitality: number | null, energy: number | null, life, mana: number | null,
                  stamina: number | null,
                  resistances: { fire, cold, lightning, poison: [normal, nightmare, hell] },
                  maxResistances: { fire, cold, lightning, poison },
                  attackSpeed, castRate, hitRecovery, runWalk, blockRate, magicFind, goldFind,
                  damageReduced, damageReducedPercent, magicDamageReduced }
                  // vitality, energy, mana, stamina: null for a mercenary; life, mana, stamina: maximum (RG-PERS-04)
                  // resistances: +10 per scroll of Anya's quest the character read in that difficulty or a
                  // previous one (not for a mercenary), penalty 0 / 40 / 100 applied, between -100 and the
                  // maximum resistance (RG-PERS-02);
                  // maxResistances: 75 + the maximum resistance of the items, at most 95; speeds, find and the
                  // percent reduction in percent, damageReduced and magicDamageReduced in points
                  // (rules: business-rules.md, "Statistics of a wearer"; d2r-core statistics)
StatBreakdown   { strength, dexterity, vitality, energy, life, mana, stamina: SourceLine[],
                  resistances: { fire, cold, lightning, poison: SourceLine[][] },   // [normal, nightmare, hell]
                  attackSpeed, castRate, hitRecovery, runWalk, blockRate, magicFind, goldFind,
                  damageReduced, damageReducedPercent, magicDamageReduced: SourceLine[] }
                  // the parts of each value of StatValues (but maxResistances, not detailed), adding up to it;
                  // [] for a null value (vitality, energy, mana, stamina of a mercenary); made from
                  // d2r-core statistics::character_breakdown / mercenary_breakdown at scan time
SourceLine      { kind: "base"|"quest"|"item"|"ownSetBonus"|"setBonus"|"percent"|"dexterity"|"rounding"|"penalty"|"cap",
                  name: string | null, itemId: string | null, pieces: number | null, value }
                  // kind: base value; the scrolls of Anya's quest read in that difficulty or a previous one
                  // (resistances of a character, +10 each); an active item (its own stats, runeword, socketed
                  // items); the own set bonuses
                  // of an active set item; the bonuses of a whole set; the percent bonuses of life / mana; what the
                  // dexterity of the items adds (MercenaryDefense.sources only); the rounding; the penalty of the difficulty; the bound of a resistance (its maximum, or -100)
                  // name: the item (item, ownSetBonus) as the describer names it, or the set (setBonus), in the item
                  // language (itemLanguage); null otherwise. itemId: the ItemRecord.id of that item (item,
                  // ownSetBonus) among the items of its wearer (CharacterDetail.items, or hiddenItems for a hidden
                  // one), to open it (Skills tab); null otherwise. pieces: setBonus only, the active pieces of the set
                  // order: base, quest, the items (worn by slot, then the charms) each followed by its own set bonuses, the
                  // whole sets, then percent / rounding, or rounding / penalty / cap; a part at 0 is left out
OccupiedCells   { code, location: "inventory"|"stash"|"cube"|"stash-tab-<n>", x, y, width, height }   // cells taken by a hidden item; code: base code of the item (hp5, tbk, key…), to draw its image
StashDetail     { items: ItemRecord[], hiddenCells: OccupiedCells[], hiddenItems: ItemRecord[] }   // GET /api/stash: the listed items,
                  // and the hidden items of the normal tabs with their cells (stash-tab-<n>), for the layouts only;
                  // those of the materials tab are neither listed nor served; empty lists for an unknown stash
CarryConflict   { itemIds: string[] }   // ItemRecord.id of the items of the inventory sharing a carry1 group (2 or more),
                  // in their order in the save; groups in the order of their first item
                  // (d2r-core placement::limited_charms::inventory_conflicts)
StashInfo       { id, name, folder, archived, file, lastModified, tabCount, itemCount, error?, normalTabs, materialsTab,
                  gold, runes, gems, materials, uniques, sets, runewords }
                  // gold: sum of the gold of all the tabs of the .d2i (materials included)
                  // runes (r01–r33), gems (category gem: gems and skulls), materials (other stacks of the
                  // Materials tab: keys, essences, shards…): a stack of the materials tab counts its quantity, an item
                  // of a normal tab counts 1, an empty stack does not count (materials: materials tab only)
                  // uniques, sets, runewords: number of unique items, set items and runewords, all tabs
                  // all these counters are 0 if the file is unreadable
FolderInfo      { name, label, active, characterCount }
ItemPage        { total, entryTotal, page, size, entries: ItemGroup[], categories: Facet[], qualities: Facet[], owners: Facet[],
                  codes: Facet[] }   // codes: base types of the chosen category; key = codes joined by "," (bases with the same name grouped), empty without a category
ItemGroup       { key, items: ItemRecord[] }        // key : unique:<id> | set:<setItemId> | runeword:<normalised name> | item:<id>
Facet           { key, label, count }
ExportSheet     { sheet, label, items: ItemRecord[] }   // a sheet of the JSON export (GET /items/export?format=json), the answer
                  // being ExportSheet[] in the order of the sheets, a sheet with no items absent;
                  // sheet: uniques | sets | runewords | rares | tempered | crafted | magic | normal | charms | materials;
                  // label: label of the sheet in the interface language; items: as the item search returns them (at least one)
SetInfo         { key, name, members: SetMember[] }
SetMember       { id, name, baseName, code, category, categoryLabel, owners: SetOwner[] }
UniqueInfo      { id, name, baseName, owners: SetOwner[] }
SetOwner        { itemId, ownerType, ownerId, ownerName, ownerClass?, folder, archived, location, locationLabel }
Status          { savesDir, savesDirExists, language, itemLanguage, gameRunning, characterCount, archivedCount, itemCount,
                  scannedAt, revision, lastScanTrigger, scanIntervalMinutes, nextScanAt, muleRegex,
                  liveScan, version }   // liveScan: continuous scan active (game running); lastScanTrigger: STARTUP | SCHEDULED | MANUAL | CHANGE | LIVE;
                                        // version: version of the application (1.2.0, the version of the Cargo workspace)
Settings        { savesDir, language, itemLanguage, scanIntervalMinutes, muleRegex, liveScanSeconds,
                  showMiscItems }   // showMiscItems: the miscellaneous items (potions, tomes, scrolls…) are listed, false by default
ScanRun         { id, startedAt (RFC 3339 UTC, 3 fraction digits: 2026-01-01T10:15:30.120Z), durationMs, triggerType, savesDir, language, itemLanguage, build, fingerprint,
                  changed, writtenFiles, removedFiles, characterCount, stashCount, itemCount, errorCount,
                  reparsedFiles, cachedFiles,  // saves re-read from disk / taken from the in-memory cache
                  fullRewrite,                 // every save counted as rewritten (folder, language or build changed, or no history file)
                  details }                    // null if no line; otherwise one line per file: STATUS\tidentifier[\tmessage]; STATUS: NEW | MODIFIED |
                                               // REWRITTEN | REMOVED | ERROR (errors first); truncated to ~3,900 characters ("…")
BackupOverview  { enabled, dir, onStartup, gameIntervalMinutes, dailyTime,
                  git,                       // commit / push after each backup (only if enabled)
                  gitMessage,                // commit message template: {date}, {time}, {trigger}
                  defaultGitMessage,         // default template in the interface language (git.defaultMessage of the translation files)
                  gitSshKey,                 // SSH private key for the push (path as entered), "" = the machine's ssh
                  running, gameRunning,
                  nextDailyAt, nextGameAt,   // ms, 0 = none
                  lastRun,                   // last backup (BackupRun) or null
                  gitRepo }                  // GitRepo of the saves folder (detection cached for 30 s)
GitRepo         { gitFound,                  // false: git command not found
                  repo,                      // repository root, null if the folder is not in a repository
                  branch,                    // null: detached HEAD or empty repository
                  upstream,                  // tracked remote branch (origin/main), null = no push
                  error }
RunPage<T>      { items: T[], total, page, size }   // paginated histories (/api/scans, /api/backup/runs), most recent first
BackupRun       { id, startedAt (same format), durationMs, triggerType, sourceDir, targetDir, createdFolder, copiedFiles,
                  unchangedFiles, copiedBytes, failedFiles,
                  copiedNames,               // relative paths copied, one per line (cut at 3,900 UTF-16 units, final line "…"), null if none
                  error,                     // blocking error, or first failure on a file
                  gitStatus,                 // NOTHING | COMMITTED | PUSHED | ERROR ; null = git option disabled
                  gitCommit,                 // short hash of the commit created by this backup, or null
                  gitMessage }               // git error (output of the command), or "no remote branch"
                  // triggerType: STARTUP | GAME_START | GAME | GAME_STOP | DAILY | MANUAL ; targetDir: <dir>/YYYYMMDD
BackupCopy      { day: "20261216", date: "2026-12-16", characterCount }
                  // a dated folder <backupDir>/YYYYMMDD (eight ASCII digits forming a valid date), newest first;
                  // characterCount: its .d2s files at its root and in its archive folders, counted without being read
                  // (a dated or archive folder that cannot be listed counts 0, the day still listed)
RestoreResult   { name, folder, replaced: boolean, setAside: string | null, files: string[] }
                  // folder: where the character was restored, "" for the active characters; replaced: a current
                  // character of that name was set aside, into setAside (full path, in the data folder:
                  // "C:\Users\player\.d2r-save-manager\set-aside\20261216\Lydia-143012"; null when there was none);
                  // files: names of the restored files
MoveResult      { name, from, to, files: string[] }   // a character moved by POST /api/characters/move, answered as
                  // { moved: MoveResult[] } in the order asked; from / to: folders, "" for the active characters;
                  // files: names of the files moved
RestoreRequest  { folder?, name }   // body of POST /api/backup/copies/{day}/restore: folder of the character in the
                  // backup ("" or absent: its top), name required (MISSING_PARAMETER without it)
MoveDestination { owner, place, slot?, cell? }   // item move: owner = id of CharacterInfo / StashInfo; place = inventory | stash | cube |
                  // equipped | mercenary | stash-tab-<n>; slot 1–12 for equipped / mercenary only; cell { x, y } optional (first free cell)
MovePreview     { location, locationLabel,       // where the item arrives (ItemRecord.location and its label in the interface language)
                  x, y,                           // column and row; equipment: x = slot number (1–12), y = 0
                  contentHash,                    // of the item, to give back to POST /api/items/move
                  warnings: MoveWarning[] }       // in the order class, level, strength, dexterity; they never block the move
MoveSeriesItem  { itemId, cell?, slot? }         // POST /api/items/move/preview-series: an item of the series; cell { x, y } or slot overrides the destination's;
                  // for equipped / mercenary without any slot, the server finds the first free slot that takes the item (in x of its preview)
MoveSeriesPreview { items: [{ itemId,            // answer of the series preview, one entry per item in the order given
                  preview: MovePreview | null,    // where the item would arrive, after the previous accepted items
                  error: { code, message } | null }] }  // why it is refused (code and message of the single preview)
MoveWarning     { kind, message, required, actual, base }  // kind: class | level | strength | dexterity; required / actual: null for the class;
                                                       // strength / dexterity: actual = effective value of the wearer (base + active items, RG-DEP-08), base = without the items; base null for class and level
BufferView      { entries: BufferedItem[], removed: RemovedBufferItem[], unverified: UnverifiedBufferItem[] }  // move buffer
BufferedItem    { reference,                      // key of the reference (<folder>/<file>|<list>|<start>-<end>|<identifier>|<hash>)
                  name,                           // in the item language when it was added
                  itemId,                         // where the item lies now, as in ItemRecord
                  duplicateId,                    // as ItemRecord.duplicateId, from the last scan
                  item: DescribedItem,            // the item as read at this read of the buffer, described as ItemRecord.item (items language,
                                                  // at the level of its owner: the character's, 99 for a shared stash), for its image and card
                  ownerId, folder, location, locationLabel, x, y,  // where the item lies now, as in ItemRecord
                  invWidth, invHeight,            // inventory size of the item (as DescribedItem), for the footprint of a dragged entry
                  equipSlots,                     // slots that accept the item (as DescribedItem), for the footprint on a doll
                  contentHash }                   // to give to POST /api/items/move
RemovedBufferItem { name, reason, message }       // reason: missing | modified; message in the interface language, without the name
UnverifiedBufferItem { reference, name, file }    // file: <folder>/<file> that cannot be read; the reference is kept
FavouritesView  { lists: FavouriteList[] }        // favourite lists (Backlog task TASK-26), sorted by name regardless of case
FavouriteList   { name, entries: FavouriteItem[] }  // name as typed (trimmed); entries in the order they were added
                                                  // (FavouriteListView in the Rust code)
FavouriteItem   { id, name, baseName, quality, code, category, graphic, uniqueId, setItemId, invWidth, invHeight,
                                                  // the stored entry (StoredFavourite), its fields at the level of the entry:
                                                  // id = game identifier of the item, 8 lower-case hexadecimal digits (the key
                                                  // of the entry, never an ItemRecord.id with an owner); the other fields are a
                                                  // snapshot of the DescribedItem, taken when it was added and again from its
                                                  // first copy by each scan that finds it, in the item language of that moment
                                                  // (name, baseName, quality and category keys, base code, image variant,
                                                  // unique / set item id, inventory size), so that an item no longer in the
                                                  // saves is still shown by its name and its image
                  lastSeen: FavouriteLastSeen | null,  // where its first copy lay the last time a scan found it (kept while
                                                  // not found); null when no scan found it since the field exists
                  copies: ItemRecord[] }          // the listed items of the last scan that hold its game identifier, in the order
                                                  // of the scan: [] = not found (hidden items are not listed), several = duplicated
                                                  // identifier
FavouriteLastSeen { ownerType, ownerId, ownerName, folder, archived, location, x, y }
                                                  // (LastSeen in the Rust code) the fields of ItemRecord of the same names and
                                                  // types, without the labels of the interface language (no locationLabel,
                                                  // ownerClass): the front end labels location / x / y itself; ownerName is the
                                                  // name of a character, or the label of a shared stash in the interface
                                                  // language of the scan that saw it last
                                                  // location is stored as its key (ItemRecord.location) in the list file
                                                  // (storage.md): renaming a key of Location leaves the old key in the
                                                  // lastSeen of the lists written before
FavouritesBufferResult { favourites: FavouritesView,  // every list, unchanged by POST /api/favourites/{name}/buffer
                  buffer: BufferView,             // the buffer once the items were added (labels in the interface language)
                  added: string[],                // names of the entries (FavouriteItem.name) whose item was added
                  alreadyInBuffer: string[],      // whose item the buffer already held
                  notFound: string[],             // without copy, or whose first copy the buffer refused
                  firstCopyOnly: string[] }       // whose identifier is held by several items: only the first copy was taken
                                                  // (also counted in one of the three lists above); each list in the order of the list
Error           { code, message, timestamp }         // message in the interface language; timestamp: when it was answered, RFC 3339 UTC with milliseconds
                  // code: an application code, or ROUTE_NOT_FOUND (404) / METHOD_NOT_ALLOWED (405, Allow header) /
                  // MALFORMED_BODY (400) / UNSUPPORTED_MEDIA_TYPE (415, Accept header) / MISSING_PARAMETER (400) /
                  // PAYLOAD_TOO_LARGE (413, body over 2 MB) of the HTTP layer
```
