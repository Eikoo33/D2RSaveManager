# Data model

[← Index](../../llm.md)

The JSON DTOs returned by the API.

- **Serialisation.** By `serde`, in camelCase, with `null` written explicitly.
- **Field order.** Fields come in the order shown. Two exceptions keep the field order of earlier versions. Both are histories, written by `d2r-http` `views/history.rs`:
  - `ScanRun`: from `startedAt` to `errorCount`, then the other fields in alphabetical order;
  - `BackupRun`: all its fields in alphabetical order.
- **TypeScript.** The matching types are in `frontend/src/api.ts`.
- **Contract.** The contract of each schema is [openapi.yaml](openapi.yaml).

## Where they live in the Rust code

| File | DTOs |
|---|---|
| `backend/crates/d2r-core/src/describe/described_item.rs` | `DescribedItem` |
| `backend/crates/d2r-core/src/describe/badges.rs` | `Badge` |
| `backend/crates/d2r-core/src/describe/rolls.rs` | `RolledValue` |
| `backend/crates/d2r-core/src/describe/reference.rs` | `ReferenceItem`, `ReferenceProperty`, `ReferenceSetBonus` |
| `backend/crates/d2r-core/src/describe/reference_base.rs` | `ReferenceBase`: the first fields of `ReferenceItem`. `BaseRange`: the type `ValueRange` |
| `backend/crates/d2r-app/src/scan/saves_dto.rs` | `CharacterInfo`, `StashInfo`, `CharacterDetail`, `StashDetail`, `CharacterExperience`, `MercenaryInfo`, `MercenaryAura`, `CarryConflict`, `OccupiedCells`, `FolderInfo` |
| `backend/crates/d2r-app/src/scan/quests_dto.rs` | `QuestAct`, `QuestLine`, `WaypointLine`. `QuestStatus` is `d2r_core::quest_status::QuestStatus` |
| `backend/crates/d2r-app/src/scan/skills_dto.rs` | `SkillTrees`, `SkillTree`, `SkillCell`, `SkillBonus`, `ItemSkillLine`. Made from the skill levels of `d2r_core::statistics::skills` for both weapon sets, with their sources as `SourceLine`s |
| `backend/crates/d2r-app/src/scan/auras_dto.rs` | `AuraOption`, and the text of the origin of an aura. Made from the auras of `d2r_core::statistics::auras` for both weapon sets |
| `backend/crates/d2r-app/src/scan/passive_chances_dto.rs` | `PassiveChance`, `PassiveChanceKind`, `ChanceRoll`, `ChanceWeapon`. Made from `d2r_core::statistics::passive_chances` |
| `backend/crates/d2r-app/src/scan/passive_skills_dto.rs` | `PassiveSkill`. Made from `d2r_core::statistics::passive_lines` |
| `backend/crates/d2r-app/src/scan/skill_buttons_dto.rs` | `SkillButtons`, `UsableSkill`, `TreePlace`, `Buttons`, `SkillButton`, `SkillValues`, `SkillValuesKind`, `SkillHit`, `ConvertedPart`. Made from `usable_skills`, `button_choice`, `selected_skill` and `shapes` of `d2r_core::statistics` |
| `backend/crates/d2r-app/src/scan/mercenary_skills_dto.rs` | `MercenarySkills`, `MercenarySkill`, `MercenaryAttack`, `MercenaryAuraSkill`. Made from `mercenary_skills` and `selected_skill` of `d2r_core::statistics` |
| `backend/crates/d2r-app/src/scan/statistics_dto.rs` | `CharacterStats`, `MercenaryStats`, `DetailedValue`, `StatValues`, `Elements`, `StatBreakdown`, `SourceLine`, `SourceKind`, `StatsWithSkills`, `ValueWithSkills`, `AdvancedStatLine`, `DamageLine`, `DamageKind`, `DamageSourceLine`, `WeaponStats`, `MercenaryWeaponStats`, `WeaponStatsWithSkills`. Made from the values and the breakdowns of `d2r_core::statistics`, the defense of `d2r_core::statistics::defense`, the attack rating of `d2r_core::statistics::attack`, the damages of `d2r_core::statistics::damage`, the lines of `d2r_core::statistics::advanced`, the values of `d2r_core::statistics::with_skills` and those of `d2r_core::statistics::two_weapons` |
| `backend/crates/d2r-app/src/scan/timed_skills_dto.rs` | `TimedSkillOption`. Made from the `TimedSkill`s of `d2r_core::statistics::timed_skills` |
| `backend/crates/d2r-app/src/scan/items_dto.rs` | `ItemRecord`, `ItemPage`, `ItemGroup`, `Facet`, and `OwnerKind`, the type of an owner, written `character` or `stash` |
| `backend/crates/d2r-app/src/scan/sets_and_uniques_dto.rs` | `SetInfo`, `SetMember`, `UniqueInfo`, `RunewordInfo`, `SetOwner` |
| `backend/crates/d2r-app/src/spare/spare_dto.rs` | `SpareItems`, `BetterCopy`, `SpareItem` |
| `backend/crates/d2r-app/src/archive/archive_dto.rs` | `MoveResult` |
| `backend/crates/d2r-app/src/logs/logs_dto.rs` | `RecentLogs`, `LogEntry` |
| `backend/crates/d2r-app/src/backup/restore_dto.rs` | `BackupCopy`, `RestoreResult` |
| `backend/crates/d2r-app/src/export/export_dto.rs` | `ExportSheet` |
| `backend/crates/d2r-app/src/collection/collection_dto.rs` | `CollectionView`, `CollectionState`, `OriginLabels`, `CollectionGroup`, `CollectionEntry`, `EntryPicture`, `EntryState`, `EntryFind`, `FindOrigin`, `CollectionCopy`, `RecentFind`, `ProgressPoint`, `CollectionBackup`, `CollectionRestored`, `DatedOutcome` |
| `backend/crates/d2r-app/src/collection/catalogue_dto.rs` | `CatalogueMatch`, `CatalogueKind` |
| `backend/crates/d2r-app/src/collection/dated_collections_dto.rs` | `DatedCollections`, `DatedCollectionSummary`, `DatedCollectionState`, `TrophyEntry`, `DatedCollectionStarted`, `DatedCollectionDeleted` |
| `backend/crates/d2r-app/src/data/data_dto.rs` | `DataImportInspection`, `ImportedCollection`, `CurrentCollection`, `ImportedFavouriteList`, `ImportedHistory`, `ImportedDatedCollection`, `ImportedTrophies`, `HistoryKind`, `DataImportResult`, `DatedImported`, `TrophiesImported` |
| `backend/crates/d2r-app/src/item_move/move_answer.rs` | `MovePreview` (`MoveAnswer`), `MoveSeriesPreview` (`SeriesAnswer`, one `SeriesItemAnswer` per item), `MoveWarning` |
| `backend/crates/d2r-app/src/item_move/buffer_view.rs` | `BufferView`, `BufferedItem`, `RemovedBufferItem` (`RemovedItem`), `UnverifiedBufferItem` (`UnverifiedItem`) |
| `backend/crates/d2r-app/src/favourites/favourites_view.rs` | `FavouritesView`, `FavouriteListView`, `FavouriteItem`, `FavouritesBufferResult`, `BufferedFavourites` |
| `backend/crates/d2r-app/src/favourites/favourite_list.rs` | the stored entry of a favourite list, `StoredFavourite` |
| `backend/crates/d2r-http/src/router/collection.rs` | the answer when the novelties of a collection are cleared: `CollectionSeen` |
| `backend/crates/d2r-http/src/views.rs` | none of its own. It declares five modules in `views/`, below. They hold the answers that the API does not serve as `d2r-app` models them |
| `views/state.rs` | `Status`, `Settings` (`SettingsView`), `BackupOverview` |
| `views/history.rs` | `ScanRun`, `BackupRun` (`BackupRunRow`) |
| `views/saves.rs` | the served form of `CharacterInfo` (`CharacterView`), `CharacterDetail` (`CharacterDetailView`) and `StashInfo` (`StashView`). It writes their read error as a message in the interface language |
| `views/of_snapshot.rs` | the bodies read from a snapshot of the saves: folders, characters, character detail, shared stashes, stash detail, characters of a backup. Each body keeps the snapshot. It builds the answer only when it is serialized, without copying the snapshot |
| `views/archive.rs` | the answer `{ moved: MoveResult[] }` of the character move |
| `backend/crates/d2r-http/src/router/item_move.rs` | the request bodies of the item move: `MoveDestination` (`DestinationBody`, `SeriesDestinationBody`), `MoveSeriesItem` (`SeriesItemBody`) |
| `backend/crates/d2r-http/src/router/restore.rs` | the body of a restore, `RestoreRequest` (`RestoreBody`). It becomes the `RestoreRequest` of `d2r_app::backup::restore` |
| `backend/crates/d2r-core/src/game_mode.rs` | `GameMode` |
| `backend/crates/d2r-app/src/history/history_store.rs` | `RunPage` |
| `backend/crates/d2r-app/src/backup/git_sync.rs` | `GitRepo` |
| `backend/crates/d2r-http/src/api_error.rs` | the error body |

A name in parentheses is the name of the Rust type, when it differs from the name of the DTO.

A `location` (`ItemRecord`, `OccupiedCells`, `SetOwner`) is the enum `d2r_core::scan_labels::Location`, serialized by its key (`equipped`, `inventory`, `stash-tab-3`…).

## DescribedItem

An item as the game describes it, in a given language.

```ts
{
  name, baseName, code, category, categoryLabel,
  quality, qualityLabel,
  tier,
  runeword: boolean, ethereal: boolean, identified: boolean,
  itemLevel: number, levelReq?: number,
  strengthReq?: number, dexterityReq?: number,
  requiredClass?: { id: number, name: string },
  defense?: number,
  durability?: number, maxDurability?: number, quantity?: number,
  sockets: number,
  properties: string[],
  badges?: Badge[],
  rolls?: RolledValue[],
  setBonuses: string[],
  socketed: DescribedItem[],
  setKey?: string, setItemId?: number,
  uniqueId?: number,
  invWidth: number, invHeight: number,
  equipSlots: number[],
  graphic?: number
}
```

| Field | Meaning |
|---|---|
| `category` | the category of the item, see the table below |
| `quality` | `inferior`, `normal`, `superior`, `magic`, `set`, `rare`, `unique`, `crafted`, `tempered` or `unknown`. "runeword" is a facet and filter key, not a quality |
| `tier` | `normal`, `exceptional` or `elite`. Null for a base without a tier (charms, rings…) |
| `strengthReq`, `dexterityReq` | the required strength and dexterity ([`RG-OBJ-03`](../functional/functional-specification.md#rg-obj-03)). Null without requirement |
| `requiredClass` | the class the type of the base is restricted to. `id` as `CharacterInfo.classId` (0 Amazon … 7 Warlock), `name` in the item language. Null when every class can use it |
| `properties` | the lines as displayed in the game: the stats of the item, of its runeword and of its socketed items (gems, runes, jewels), merged |
| `badges` | the statistics shown as icons in the item lists, see [Badge](#badge). Absent when there is none |
| `rolls` | the values the game picked in a range when it made the unique item, the set item or the runeword, see [RolledValue](#rolledvalue). Absent when there is none |
| `socketed` | the socketed items, sorted in socket order |
| `setKey`, `setItemId` | a set item |
| `uniqueId` | a unique item (`uniqueitems.txt`) |
| `invWidth`, `invHeight` | the size in the inventory, in cells (always set) |
| `equipSlots` | the equipment slots (1–12) of a character that accept the type of the item, in ascending order. `[]` if it cannot be equipped. Rule of `check_equip`: `d2r-core` `placement::equipment::check_equip` says whether an item can be equipped on a slot |
| `graphic` | the image variant read from the save (0 to 7; charms, rings, amulets, jewels) |

The values of `category` are item type codes of the game. Each category covers a type and all its descendants.

| `category` | Category |
|---|---|
| `rune` | rune |
| `gem` | gem |
| `jewl` | jewel |
| `char` | charm |
| `ring` | ring |
| `amul` | amulet |
| `helm` | helm |
| `tors` | body armour |
| `shld` | shield |
| `glov` | gloves |
| `boot` | boots |
| `belt` | belt |
| `weap` | weapon. The throwing potions are `weap` |
| `poti` | potion. Listed only while [`showMiscItems`](configuration.md#showmiscitems) is true, otherwise only in `hiddenItems` |
| `misc` | miscellaneous |

### Badge

A statistic shown as an icon in the item lists.

```ts
{ stat, property: number, value: number, max?: number, classId?: number, text?: string }
```

| Field | Meaning |
|---|---|
| `stat` | `"fireResist"`, `"life"`, `"skillTab"`…: the 21 values of `BadgeStat` (openapi.yaml) |
| `property` | the index of its line in `DescribedItem.properties`, shown on hover |
| `value` | the number of that line. For a range, its minimum |
| `max` | the maximum of a range (poison damage a-b) |
| `classId` | `skillTab`: the class of the tab, as `CharacterInfo.classId` |
| `text` | `skillTab`: the line without its class, in the item language |

The backend chooses the statistics and their order. The front end draws them (`itemBadges.ts`). No text of a property is read back, so the icons are the same in every language. Rules in [business-rules.md](../functional/business-rules.md).

### RolledValue

A value the game picked in a range when it made a unique item, a set item or a runeword.

```ts
{ place: "properties" | "setBonuses" | "sockets", line?: number,
  value: number | null, min: number, max: number, inRange: boolean, text?: string }
```

| Field | Meaning |
|---|---|
| `place` | the list of the item that holds the line of the value: `properties` or `setBonuses`. `sockets` stands for the number of sockets, the field `sockets` of the item |
| `line` | the index of the line in that list. Absent when the card has no line for the value |
| `value` | the value of the item, without what its sockets add. For a runeword, it also leaves out what a superior base adds. This last point is deduced from the save format, to check. Null when the item does not hold the property |
| `min`, `max` | the range of the game tables. `max` is the best value, also in a negative range (-90 to -70). For `sockets`, `max` is never above what the base takes |
| `inRange` | true when `value` is between `min` and `max`, both included. False when `value` is null |
| `text` | the text of the roll alone, in the item language. Present only without `line`, and never for `sockets` |

The card has no line for the value in three cases:

| Case | `value` | `text` |
|---|---|---|
| `place` is `sockets` | the number of sockets | absent |
| the item does not hold the property | null | shows `min` |
| the damage of a socketed jewel hides a two-handed damage | the value of the item | shows `value` |

Examples:

```json
{ "place": "properties", "line": 7, "value": 34, "min": 30, "max": 50, "inRange": true }
{ "place": "properties", "line": 1, "value": 207, "min": 250, "max": 300, "inRange": false }
{ "place": "properties", "value": null, "min": 2, "max": 5, "inRange": false, "text": "+2 to Zeal (Paladin Only)" }
{ "place": "sockets", "value": 1, "min": 1, "max": 2, "inRange": true }
```

- The order is that of the properties in the row of the game table. The bonuses of the set come last.
- An item that is not identified has its rolls too, like its `properties`.
- A socketed item can split "All Resistances" into four lines. `line` is then the line of the fire resistance.
- A minimum damage and a maximum damage are two rolls that can have the same `line`.
- The text of the line can show a higher number than `value`. The line also counts the socketed items. For a runeword, it also counts what a superior base adds. This last point is deduced from the save format, to check: no reference save holds a runeword in a superior base.
- `value` is the number of the save. `min` and `max` are the numbers of the game table, in the same unit.
- A value per character level is not served. Example: the life per level of the runeword Fortitude. The save and the line do not give such a value in the same unit.
- Some texts write a minus themselves. The roll shown as "-5% to Enemy Magic Resistance" has the `value` 5.
- A roll of a statistic without text in the game is not served: `maxdurability`, `item_extrablood`, `coldlength`.
- A socketed unique jewel has its own `rolls`, in `socketed`.
- Rules: [Ranges of the variable values of an item](../functional/business-rules.md#ranges-of-the-variable-values-of-an-item).

## ItemRecord

An item of the saves, where it lies.

```ts
{ id,
  item: DescribedItem,
  ownerType: "character" | "stash", ownerId, ownerName, ownerClass?, ownerClassId?,
  folder, archived,
  location, locationLabel,
  x, y,
  contentHash,
  compact,
  duplicateId }
```

| Field | Meaning |
|---|---|
| `id` | `"1a2b3c4d"`, `"<ownerId>#1a2b3c4d"` or `"<ownerId>#<n>"`: see below |
| `ownerClass` | the name of the class of the owner, in the interface language. Null for a shared stash |
| `ownerClassId` | the identifier of that class, as `CharacterInfo.classId` (0 Amazon … 7 Warlock). Null for a shared stash. The front end recognises the class by it, never by `ownerClass`. The search and the CSV and Excel exports do not use it |
| `folder` | `""` = active (seen by the game) |
| `location` | see the values below |
| `x`, `y` | see the meaning below |
| `contentHash` | the fingerprint of the bytes of the item in its file, without its position. 16 lower-case hexadecimal digits (FNV-1a 64-bit). The item move checks it and refuses an item modified since it was listed |
| `compact` | a compact item of the game, with no game identifier: runes, gems, potions, scrolls, quest items, gold, ear… It moves only inside its own save ([`RG-DEP-19`](../functional/functional-specification.md#rg-dep-19)) |
| `duplicateId` | several items of the saves of the scan hold its game identifier |

### Forms of `id`

| Form | When |
|---|---|
| the game identifier in 8 lower-case hexadecimal digits (`1a2b3c4d`) | the general case. The same wherever the item lies |
| `<ownerId>#<8 hex digits>` | several saves hold this identifier (duplicated item) |
| `<ownerId>#<n>`. `n` is the order number of the item in the file, recomputed after each write | a compact item (no game identifier), or each copy of an identifier that the same save holds twice |

Backlog task TASK-49. A duplicate is counted over every top-level item of every readable save of the scan:

- active and archive folders;
- mercenary, corpses, golem, belt and materials tab included;
- socketed items are part of their item.

### Values of `location`

| Owner | Values |
|---|---|
| character | `equipped`, `inventory`, `belt`, `cube`, `stash` (personal stash), `cursor`, `mercenary`, `corpse`, `golem`, `other` (unknown storage page, damaged save) |
| shared stash | `stash-tab-<n>`, `stash-runes`, `stash-gems`, `stash-materials` |

### Meaning of `x` / `y`

- `equipped`: `x` = slot number (see the table below), `y` = 0.
- Grids: column and row from 0. Inventory 10×4, personal stash 10×10, cube 3×4, normal tab of a shared stash (`stash-tab-<n>`) 10×10.

| Slot | Number (`x`) |
|---|---|
| Head | 1 |
| Neck | 2 |
| Torso | 3 |
| Right hand (weapon), weapon set I | 4 |
| Left hand (shield), weapon set I | 5 |
| Right ring | 6 |
| Left ring | 7 |
| Belt | 8 |
| Feet | 9 |
| Gloves | 10 |
| Right hand, weapon set II | 11 |
| Left hand, weapon set II | 12 |

The weapon sets I and II are [the tabs I and II of the game](../functional/calculation-engine.md#the-two-tabs-of-weapons). The slot in the save can differ.

The `locationLabel` of slots 11 and 12 names the set: `Equipped — Right hand (weapon set II)`. That of slots 4 and 5 does not: `Equipped — Right hand`.

## Other DTOs

The sub-sections below group the DTOs by domain. Each gives the shape, then the meaning of the fields that need one.

### Characters

```ts
CharacterInfo   { id: "<folder>/<name>", name, folder, archived, classId, className, level, hardcore, dead, ladder,
                  gameVersion, gameVersionLabel, gameKind, saveVersion, lastModified, gold, stashGold, itemCount,
                  files: string[], error?, hasCube, hasMercenary, homonymFolders: string[] }
```

| Field | Meaning |
|---|---|
| `classId`, `className`, `level`, `error` | an unreadable file gives `classId` -1, `className` "?", `level` 0, and `error` set |
| `hasCube` | true when a Horadric Cube (code `box`) is in the inventory or the personal stash. It is the rule of the [`NO_CUBE`](api.md#no-cube) refusal of the item move. Computed by `d2r-core` `placement::occupancy::has_cube`, which looks for the cube in these two places. False for an unreadable file |
| `gameKind` | its kind of game, from `gameVersion`: `expansion` (2) or `rotw` (3). `null` when its file cannot be read or its game version is unknown. With `hardcore`, it gives its game mode ([`RG-MOD-01`](../functional/functional-specification.md#rg-mod-01)) |
| `homonymFolders` | the OTHER folders of the saves that hold a save of the same name, regardless of case (Backlog task TASK-50, [`RG-ARC-06`](../functional/functional-specification.md#rg-arc-06)). The active characters (`""`) come first, then the archive folders in the order of the scan. `[]` when the name is unique, and always for the characters of a dated backup |

```ts
CharacterDetail { character: CharacterInfo, items: ItemRecord[], hiddenCells: OccupiedCells[], hiddenItems: ItemRecord[],
                  inventoryCarryConflicts: CarryConflict[], experience: CharacterExperience | null, weaponSetInHand: 1 | 2,
                  stats: CharacterStats,
                  mercenaryStats: MercenaryStats | null, mercenary: MercenaryInfo | null, quests: QuestAct[],
                  skills: SkillTrees, auras: AuraOption[] }
```

| Field | Meaning |
|---|---|
| `hiddenItems` | see below |
| `inventoryCarryConflicts` | always present. Empty when the inventory holds at most one unique of each `carry1` group ([`RG-DEP-02`](../functional/functional-specification.md#rg-dep-02)). Otherwise one entry per group held more than once. Rule of the groups: [One unique per inventory](../functional/business-rules.md#one-unique-per-inventory) |
| `experience` | its experience and the experience of its level and of the next one (`experience.txt`). Null when its save could not be read. Also null when its level is outside 1 to 99, in a save the game does not write |
| `weaponSetInHand` | the weapon set in hand at the last save: 1 or 2, the tab I or II of the game. 1 when its save could not be read. The sheet opens on this set ([`EF-PERS-05`](../functional/functional-specification.md#ef-pers-05)) |
| `stats` | the statistics of the character ([`EF-PERS-08`](../functional/functional-specification.md#ef-pers-08)). When its save could not be read: every value is 0, except vitality, energy, mana and stamina, which are null. Resistances are `[0, 0, 0]`, maxResistances 0, and every list of `equippedSources` is empty |
| `mercenaryStats` | the statistics of its mercenary ([`EF-PERS-09`](../functional/functional-specification.md#ef-pers-09)). Null without a mercenary, or when its type is not in the column `Id` of `hireling.txt` (the mercenary table of the game) |
| `mercenary` | the identity of its mercenary (mercenary information, [`EF-PERS-10`](../functional/functional-specification.md#ef-pers-10)). Null without a mercenary, or with a type unknown to `hireling.txt` |
| `quests` | its quests and waypoints, for the five acts in order ([`RG-QUE-01`](../functional/functional-specification.md#rg-que-01)). Names are in the interface language. `[]` when its save could not be read. The quests and waypoints sections come before the items, so a save read far enough to give a character always gives them |
| `skills` | its skill trees and the skills its items give outside its class. `{ trees: [], itemSkills: [], bonuses: [[], []] }` when its save could not be read, because a file cut in the skills section is unreadable as a whole. For a class unknown to the game, three trees named "?" without skills |
| `auras` | the auras that act on the character or on its mercenary. See `AuraOption` in [Statistics](#statistics). `[]` when there is none, and when its save could not be read |

`hiddenItems` are the hidden items, that is the miscellaneous items while [`showMiscItems`](configuration.md#showmiscitems) is false:

- those of the inventory, personal stash, cube and equipment; not those of the belt, the cursor or stored elsewhere;
- as full records: id, `contentHash`, location, x / y, item in the item language;
- for the layouts only: never in `items`, never searched nor counted (`itemCount`);
- the cells of those of the grids are in `hiddenCells`;
- empty while [`showMiscItems`](configuration.md#showmiscitems) is true;
- a potion moves by its id like any item, never to a shared stash nor into the buffer ([`RG-DEP-18`](../functional/functional-specification.md#rg-dep-18)).

`hiddenCells` also holds the cells of the items the scan ignores, whatever [`showMiscItems`](configuration.md#showmiscitems). Such an item has a base unknown to the kind of game of its save ([`RG-OBJ-07`](../functional/functional-specification.md#rg-obj-07)). It is neither in `items` nor in `hiddenItems`.

```ts
CharacterExperience { experience, levelExperience, nextLevelExperience: number | null }
```

| Field | Meaning |
|---|---|
| `experience` | the experience of the save |
| `levelExperience` | the experience that reaches its level (`CharacterInfo.level`) |
| `nextLevelExperience` | the experience that reaches the next level. Null at level 99, the highest level. Rule: [Experience of a character](../functional/business-rules.md#experience-of-a-character) |

```ts
CarryConflict   { itemIds: string[] }
```

`itemIds` are the `ItemRecord.id` of the inventory items that share a `carry1` group. There are 2 or more, in their order in the save. The groups come in the order of their first item. Computed by `d2r-core` `placement::limited_charms::inventory_conflicts`, which finds the groups held more than once. An item the scan ignores ([`RG-OBJ-07`](../functional/functional-specification.md#rg-obj-07)) is never there.

```ts
OccupiedCells   { code, location: "inventory"|"stash"|"cube"|"stash-tab-<n>", x, y, width, height }
```

The cells taken by a hidden item. `code` is the base code of the item, to draw its image: `hp5` (Super Healing Potion), `tbk` (Tome of Town Portal), `key` (Key)…, column `code` of `misc.txt`.

### Skills

```ts
SkillTrees      { trees: SkillTree[3], itemSkills: ItemSkillLine[], bonuses: [SkillBonus[], SkillBonus[]] }
```

| Field | Meaning |
|---|---|
| `trees` | those of its class, in the game's order: `SkillPage` 1 to 3 of `skilldesc.txt` (the tree of each skill) |
| `itemSkills` | the skills and the auras its items give, see below |
| `bonuses` | the skill bonuses of the active items with weapon set I, then II: the summary of the Skills tab. Sorted by kind (enum order), value descending, source name, then target |

`itemSkills` holds two kinds of lines, sorted by id, a skill before the aura of that skill:

- the skills of its items (`item_nonclassskill`) that are not skills of its class, of a level above 0 with weapon set I or II;
- the auras its items give when equipped (`item_aura`, `aura: true`), even of a skill of its class.

```ts
SkillBonus      { kind: 'allSkills' | 'classSkills' | 'tree' | 'elementSkills' | 'skill' | 'otherSkill' | 'aura', value: number,
                  target: string | null, source: 'item' | 'ownSetBonus' | 'setBonus', name: string,
                  itemId: string | null, pieces: number | null }
```

The `kind` of a bonus names the statistic of `itemstatcost.txt` it comes from. Rules in [calculation-engine.md](../functional/calculation-engine.md#the-bonuses).

| `kind` | Statistic | What it is |
|---|---|---|
| `allSkills` | `item_allskills` | +N to all skills |
| `classSkills` | `item_addclassskills` of its class | +N to the skills of a class |
| `tree` | `item_addskill_tab` of its class | +N to a skill tree |
| `elementSkills` | `item_elemskill` | +N to the skills of an element: Magefist's +1 to Fire Skills |
| `skill` | `item_singleskill` of a skill of its class | +N to one class skill |
| `otherSkill` | `item_nonclassskill` | +N to one skill, for any class |
| `aura` | `item_aura` | an aura when equipped. `value` is its level |

| Field | Meaning |
|---|---|
| `value` | the levels it adds. The stats of the same source and kind are summed. Never 0 |
| `target` | the tree (`tree`) or skill (`skill`, `otherSkill`, `aura`) name in the item language. For `elementSkills`, the text of the game without its value ("to Fire Skills", « aux compétences de Feu »). Null otherwise |
| `source` | the kind of its source, as in `SourceLine` |
| `name` | the item or set name, in the item language |
| `itemId` | the `ItemRecord.id` of the item. Null for a whole set |
| `pieces` | the active pieces of a whole set |

```ts
SkillTree       { name: string, skills: SkillCell[] }
```

`name` is the key `SkillCategory<class><n>` of `skills.json` (the title of the skill tree tab of the game), in the item language. `skills` are in save order (by id).

```ts
SkillCell       { id, name, icon, row: 1–6, column: 1–3, requiredLevel, requires: number[], element, base,
                  levels: [number, number], sources: [SourceLine[], SourceLine[]] }
```

| Field | Meaning |
|---|---|
| `id` | the column `*Id` of `skills.txt`, the identifier of the skill |
| `name` | in the item language |
| `icon` | the column `skill` of `skills.txt` (the name of the skill in the table), in lower case, letters and digits only |
| `row`, `column` | the columns `SkillRow` / `SkillColumn` of `skilldesc.txt`: its place in the tree |
| `requiredLevel` | the column `reqlevel` of `skills.txt` |
| `requires` | the ids of `reqskill1` to `reqskill3` of `skills.txt`, its prerequisite skills |
| `element` | a `SkillElement`, its damage element |
| `base` | the points invested |
| `levels` | the level with the active items of weapon set I, then II. Computed by `d2r-core` `statistics::skills`. Rules in [calculation-engine.md](../functional/calculation-engine.md#level-of-a-skill-of-the-class) |
| `sources` | the parts of each level, adding up to it: a base line when `base` > 0, then each item and set bonus, named in the item language |

```ts
ItemSkillLine   { id, name, icon, element, aura: boolean, levels: [number, number], sources: [SourceLine[], SourceLine[]] }
```

As `SkillCell`, and:

- `levels` 0 and `sources` `[]` for a weapon set that does not give the skill;
- `icon` empty and `element` null for a skill unknown to `skills.txt`;
- `aura`: an aura its items give when equipped (`item_aura`). Its level is the value of the stat alone. The levels of a same aura given by several items add up, with one source line per item.

```ts
SkillElement    'fire' | 'cold' | 'lightning' | 'poison' | 'magic' | null
```

The damage element of a skill, from the column `EType` of `skills.txt` (rule in business-rules.md). `d2r-game-data` `skills_and_classes::SkillElement` is this enum.

| `EType` | `SkillElement` |
|---|---|
| `fire` | `fire` |
| `cold` | `cold` |
| `ltng` | `lightning` |
| `pois` | `poison` |
| `mag` | `magic` |
| empty, or not a damage element (`stun`) | null |

### Quests

```ts
QuestAct        { act: 1–5, quests: QuestLine[], waypoints: WaypointLine[] }
QuestLine       { id: string, name: string, difficulties: QuestStatus[3] }
QuestStatus     { state: 'done' | 'started' | 'notStarted', reward: 'pending' | 'imbue' | 'socket' | 'personalize' | 'scroll' | null }
WaypointLine    { name: string, active: boolean[3] }
```

| Type | Field | Meaning |
|---|---|---|
| `QuestAct` | `quests` | the quests of the act, in save order: 6, or 3 in act IV |
| `QuestAct` | `waypoints` | the waypoints of the act, in the bit order of the save: 9, or 3 in act IV |
| `QuestLine` | `id` | the stable key `a<act>q<n>` (`a1q1` … `a5q6`, save order) |
| `QuestLine` | `name` | the title of `quests.json`, key `qstsa<act>q<n>` |
| `QuestLine` | `difficulties` | Normal, Nightmare, Hell |
| `QuestStatus` | `state`, `reward` | the state of a quest in a difficulty, and its reward not collected yet. `d2r-core` `quest_status` reads them from its saved word ([`RG-QUE-01`](../functional/functional-specification.md#rg-que-01)). Bits in business-rules.md, "Quests and waypoints" |
| `WaypointLine` | `name` | the area name (`levels.json`) |
| `WaypointLine` | `active` | in Normal, Nightmare, Hell |

### Statistics

```ts
CharacterStats  { unusedStatPoints, unusedSkillPoints, base: StatValues, equipped: StatValues[],
                  equippedSources: StatBreakdown[], advanced: AdvancedStatLine[][],
                  passiveChances: PassiveChance[][], passiveSkills: PassiveSkill[][],
                  timedSkills: TimedSkillOption[][], mercenaryTimedSkills: TimedSkillOption[],
                  defense: DetailedValue[],
                  attackRating: DetailedValue[], damage: (DamageLine[] | null)[], unusableItems: string[][],
                  withSkills: (StatsWithSkills | null)[], skillButtons: (SkillButtons | null)[],
                  twoWeapons?: (WeaponStats[] | null)[] }
```

| Field | Meaning |
|---|---|
| `base` | the values of the save, without the items |
| `equipped` | two values with the active items ([`RG-PERS-01`](../functional/functional-specification.md#rg-pers-01)): with the weapon set I (slots 4 / 5), then the weapon set II (slots 11 / 12) |
| `equippedSources` | the detail by source of each, parallel to `equipped` |
| `advanced` | the advanced statistics, parallel to `equipped`: one list of lines per weapon set. The line `item_deadlystrike` is not there when `passiveChances` holds a `criticalStrike`. The line `item_pierce` is not there when it holds a `pierce`. Both lists are empty when the save cannot be read. See `AdvancedStatLine` |
| `passiveChances` | the chances of critical strike and of pierce of the passive skills and of the items, parallel to `equipped`: one list per weapon set. Both lists are empty when the save cannot be read. See `PassiveChance` |
| `passiveSkills` | what the passive skills give and no other field shows, parallel to `equipped`: one list of skills per weapon set. Both lists are empty when the save cannot be read. See `PassiveSkill` |
| `timedSkills` | the skills with a duration that the character can have active, parallel to `equipped`: one list per weapon set shown. Both lists are empty when the save cannot be read. See `TimedSkillOption` |
| `mercenaryTimedSkills` | the skills that the items of its mercenary cast, for the mercenary alone. One list, empty without a mercenary or without such an item. See `TimedSkillOption` |
| `defense` | the defense with each weapon set, parallel to `equipped`. The auras and the skills do not count. See `DetailedValue` |
| `attackRating` | the attack rating with each weapon set, parallel to `equipped`. The auras, the skills and the bonuses against demons and undead do not count. See `DetailedValue` |
| `damage` | the damages with each weapon set, parallel to `equipped`. Only the kinds that are not 0 are there, in the order physical, fire, cold, lightning, poison. The auras and the skills do not count. See `DamageLine` |
| `skillButtons` | the skills of the two buttons with each weapon set, and their values. See [Skills of the buttons](#skills-of-the-buttons) |
| `unusableItems` | parallel to `equipped`. The ids (`ItemRecord.id`) of the active items (worn items, charms of the inventory) that do not count with that weapon set, because the character does not meet their requirements ([`RG-PERS-01`](../functional/functional-specification.md#rg-pers-01)). `[]` when everything counts. An item the scan ignores ([`RG-OBJ-07`](../functional/functional-specification.md#rg-obj-07)) is never there. Computed by `d2r-core` `placement::attributes::character_unusable` |

```ts
StatsWithSkills { life: ValueWithSkills | null, mana: ValueWithSkills | null, stamina: ValueWithSkills | null,
                  resistances: { fire, cold, lightning, poison: ValueWithSkills[] | null },   // [normal, nightmare, hell]
                  maxResistances: { fire, cold, lightning, poison: ValueWithSkills | null },
                  defense: ValueWithSkills | null, attackRating: ValueWithSkills | null,
                  damage: DamageLine[] | null, advanced: AdvancedStatLine[] }
ValueWithSkills { value, sources: SourceLine[] }
```

`withSkills` holds the values that the passive skills, the auras and the active skills with a duration change ([`RG-PERS-03`](../functional/functional-specification.md#rg-pers-03), [`RG-PERS-10`](../functional/functional-specification.md#rg-pers-10)). It has one element per weapon set, parallel to `equipped`.

- The aura of the character itself is that of its right button. The other auras are those that the parameter `auras` of the request [chooses](api.md#auras-that-count). Without it, they are those [counted by default](../functional/calculation-engine.md#auras-counted-by-default).
- In `CharacterStats`, `withSkills`, the `withSkills` of each weapon of `twoWeapons` and `skillButtons` count the skills. `passiveChances` and `passiveSkills` show the passive skills. An active Battle Command raises their levels too.
- Rules: [Passive skills in the statistics](../functional/calculation-engine.md#passive-skills-in-the-statistics) and [Auras that act on a character](../functional/calculation-engine.md#auras-that-act-on-a-character).
- `statistics::with_skills` of `d2r-core` computes the values.

| Field | Meaning |
|---|---|
| an element of `withSkills` | null when the skills change no value with this weapon set. Both elements are null when the save could not be read |
| `resistances` | the resistances with the skills, capped. Null for an element that no skill changes. A skill that raises the maximum can change it without a line of its own |
| `maxResistances` | the maximum resistances with the skills, capped as in `StatValues`. Null for an element when no skill raises its maximum. Only an aura raises a maximum, active or not |
| `life`, `mana`, `stamina`, `defense`, `attackRating` | the value with the skills. Null when no skill changes it. `life`, `mana` and `stamina` are the maximum values. Only a skill with a duration changes `life` and `mana`. `mana` and `stamina` are always null for a mercenary. `attackRating` counts the mastery of the only weapon that the character can use |
| `damage` | every damage that is not 0, with the skills. See below |
| `advanced` | only the lines that the skills change or add. Each one replaces the line of the field `advanced` of the wearer (`CharacterStats` or `MercenaryStats`) with the same `stat` and `layer`. When that field has no such line, the line comes from the skills alone |
| `value`, `sources` | the value and its detail. See below |

The lines of the detail, in `sources` of `ValueWithSkills`:

- They add up to the value.
- Each passive skill that counts has its own `skill` line.
- Each active aura has one too. The same aura from two origins has one line.
- Each active skill with a duration has one too. Its line comes after those of the auras. It has no `origin`.
- These auras give a bonus when they are not active: Blessed Aim, Resist Fire, Resist Cold and Resist Lightning. This bonus also has a `skill` line, without `origin`. Its `passiveAuraPoints` holds the points invested in the aura.

The field `damage` of `StatsWithSkills`:

- It counts the auras and the active skills with a duration.
- It counts the mastery of the only weapon that the character can use.
- It counts Fire Mastery and Lightning Mastery. They raise the damage of their element.
- It is null when no mastery, no aura and no active skill with a duration changes the damages.
- It is null with a usable weapon in each hand. The damages with the skills are then in `twoWeapons`.

In `CharacterStats`, the `damage` of a weapon set is null in two cases:

- The character can use the weapon of each of its two hands. The damages of each weapon are in `twoWeapons`.
- The save could not be read. The defenses and the attack ratings are then 0, without sources. The interface shows no statistics.

```ts
WeaponStats           { name, itemId, attackRating: DetailedValue, damage: DamageLine[],
                        withSkills: WeaponStatsWithSkills | null }
WeaponStatsWithSkills { attackRating: ValueWithSkills | null, damage: DamageLine[] | null }
```

`twoWeapons` holds the values of each weapon of a character who can use one in each hand. `MercenaryStats` has a field of the same name, described below. Rules: [Two weapons in hand](../functional/calculation-engine.md#two-weapons-in-hand). `statistics::two_weapons` of `d2r-core` computes them.

| Field | Meaning |
|---|---|
| `twoWeapons` | one element per weapon set, parallel to `equipped`. Absent when neither weapon set has two usable weapons, and when the save could not be read |
| an element of `twoWeapons` | the weapon of the right hand, then the one of the left hand. Null for a weapon set without two usable weapons |
| `name`, `itemId` | the name of the weapon in the item language and its `ItemRecord.id` |
| `attackRating`, `damage` | the values with this weapon, without the skills |
| `withSkills` | the values that the passive skills, the auras and the active skills with a duration change. The mastery of the weapon counts. Null when they change none |

```ts
MercenaryStats  { level, base: StatValues, equipped: StatValues, equippedSources: StatBreakdown,
                  advanced: AdvancedStatLine[], defense: DetailedValue, attackRating: DetailedValue,
                  damage: DamageLine[] | null, unusableItems: string[],
                  withSkills: (StatsWithSkills | null)[],
                  twoWeapons?: MercenaryWeaponStats[], skills: MercenarySkills }
MercenaryWeaponStats { name, itemId, attackRating: DetailedValue, damage: DamageLine[],
                  withSkills: (WeaponStatsWithSkills | null)[] }
```

| Field | Meaning |
|---|---|
| `level` | from its experience (`hireling.txt`), for the requirements of its items |
| `base` | the values of its type at its level |
| `equipped` | with the items it wears (no weapon swap) |
| `equippedSources` | its detail by source |
| `advanced` | its advanced statistics with the items it wears. `[]` when they give none. See `AdvancedStatLine` |
| `defense` | its defense. The auras and the skills do not count. See `DetailedValue` |
| `attackRating` | its attack rating. The auras, the skills and the bonuses against demons and undead do not count. With two weapons, the bonuses of both count. See `DetailedValue` |
| `damage` | its damages with the items it wears, only the kinds that are not 0, in the order physical, fire, cold, lightning, poison. `[]` without any damage. Null with a usable weapon in each hand. The damages are then in `twoWeapons`. The auras and the skills do not count. Rules: [Damage of the mercenary](../functional/calculation-engine.md#damage-of-the-mercenary). Computed by `d2r-core` `statistics::damage` |
| `unusableItems` | the ids (`ItemRecord.id`) of the items it wears that do not count, because the mercenary does not meet their requirements. `[]` when everything counts. An item the scan ignores ([`RG-OBJ-07`](../functional/functional-specification.md#rg-obj-07)) is never there. Computed by `d2r-core` `placement::attributes::mercenary_unusable` |
| `withSkills` | the values that the auras change. See below |
| `twoWeapons` | the `MercenaryWeaponStats` of each of its two weapons. Absent without a usable weapon in each hand |
| `skills` | its skills and their values. See [Skills of the mercenary](#skills-of-the-mercenary) |

The field `withSkills` of `MercenaryStats`:

- It has one element per weapon set of the character (I, then II). The auras of the character depend on its weapon set.
- An element is null when no value changes. These can change one: the auras, the passive skill of the mercenary, the active skills of the character that reach the mercenary, and the active skills that its items cast. `reachesMercenary` of [`timedSkills`](api.md#active-skills-with-a-duration) names the skills of the character. [`mercenaryTimedSkills`](api.md#mercenarytimedskills-of-stats) holds those of the items.
- The `stamina` of an element is always null. Its `advanced` has no line of the mana regeneration nor of the stamina recovery.
- The [passive skill of the mercenary](../functional/calculation-engine.md#passive-skill-of-the-mercenary) counts, whatever the auras. Its line in `defense` has no `origin`.

The field `twoWeapons` of `MercenaryStats`:

- It holds the weapon of the right hand, then the one of the left hand.
- It has no list of weapon sets, because the mercenary has one set.
- The `withSkills` of each weapon has one element per weapon set of the character, like `MercenaryStats.withSkills`. An element is null when the auras change neither the attack rating nor the damage.
- Rules: [Two weapons of a mercenary](../functional/calculation-engine.md#two-weapons-of-a-mercenary).
- `statistics::two_weapons` of `d2r-core` computes it.
- `name`, `itemId`, `attackRating` and `damage` have the same meaning as in `WeaponStats`.

```ts
AuraOption      { key, skillId, name, origin: AuraOrigin, levels: (number | null)[],
                  reachesCharacter: boolean, reachesMercenary: boolean, sources: AuraSource[], levelSources: AuraSource[] }
AuraSource      { name, itemId: string | null, slot: number | null }
AuraOrigin      = "own" | "item" | "mercenary" | "mercenaryItem"
```

An `AuraOption` is an aura that a user can switch on. Those of the character itself are not there: they are on its [buttons](#skills-of-the-buttons). So no `AuraOption` has the origin `own`. Only the lines of a detail have it. The list `auras` of `CharacterDetail` has one element per origin and skill. It is sorted by origin, in the order of `AuraOrigin`, then by `skillId`. `AuraOption::all` makes this list. Rules: [Where the auras come from](../functional/calculation-engine.md#where-the-auras-come-from).

| Field | Meaning |
|---|---|
| `key` | `<origin>:<skillId>`, for example `mercenary:98`. It names the aura in the parameter `auras` of the [character detail](api.md#auras-that-count) |
| `skillId` | the skill (`*Id` of `skills.txt`) |
| `name` | the name of the skill, in the item language |
| `origin` | where the aura comes from. See the next table |
| `levels` | the level with each weapon set of the character (I, then II). Null for a weapon set without the aura. One of the two is always a number. An active Battle Command raises the level of the aura of the mercenary |
| `sources` | the items that give the aura. See below |
| `reachesCharacter`, `reachesMercenary` | whether the aura changes a value of the sheet of the character, and of the one of its mercenary, with one of the weapon sets at least ([rule](../functional/calculation-engine.md#on-whom-an-aura-has-an-effect)). `reachesMercenary` is false without a known mercenary |
| `levelSources` | the items that only raise its level. See below |

| `origin` | Where the aura comes from |
|---|---|
| `own` | a skill that the character has at level 1 or more, by its points or by its items |
| `item` | an active item of the character |
| `mercenary` | the skill of its mercenary, dead or alive |
| `mercenaryItem` | an item that its mercenary wears. An item whose requirements the mercenary does not meet gives no aura |

The `origin` tells which list is filled. The other one is always `[]`:

| `origin` | `sources` | `levelSources` |
|---|---|---|
| `item` | the active items of the character that give the aura (`item_aura`) | `[]` |
| `mercenary` | `[]` | the items of the mercenary that raise its level |
| `mercenaryItem` | the items of the mercenary that give the aura (`item_aura`) | `[]` |

- `levelSources` is `[]` too when no item raises the level. Battle Command is not an item, so it is not there.
- A bonus to the skills does not raise an aura that an item gives.

The bonuses that raise the level of the aura of the mercenary are only a bonus to all skills (`item_allskills`), or to this skill for any class (`item_nonclassskill`).

An `AuraSource` is an item or the bonuses of a whole set:

| Field | Meaning |
|---|---|
| `name` | the name of the item or of the set, in the item language |
| `itemId` | the `ItemRecord.id` of the item, among the items of its wearer. Null for a set |
| `slot` | the slot number of the item, as in the `x` of its `ItemRecord`. Null for a charm, which is not worn, and for a set |

- Each item is there once. Its own set bonuses are not a separate source.
- Two items of the same name are two sources.
- The slot of an item held in a hand tells the weapon set of the character. Slots 4 and 5 are the hands of the weapon set I. Slots 11 and 12 are the hands of the weapon set II.
- The items of the weapon set I come first, then those that only the weapon set II adds.

```ts
AdvancedStatLine { stat, layer, text, value, numbered: boolean, sources: SourceLine[] }
```

A line of the advanced statistics. It gives the sum of one statistic over the active items. Most lines are those of the Advanced Stats screen of the game. The application adds the lines of the auras, of the chances to cast and of the reanimations. The game does not list them. The application gives no line to the statistics that vary with the time of day in the game. No item of the game gives them, so no line is missing. Rules: [Advanced statistics](../functional/calculation-engine.md#advanced-statistics). Computed by `d2r-core` `statistics::advanced`.

| Field | Meaning |
|---|---|
| `stat` | the name of the statistic, column `Stat` of `itemstatcost.txt` (`item_magicbonus` is the magic find). It does not depend on the language |
| `layer` | the parameter of the statistic, 0 without parameter. See the table below |
| `text` | the text of the game with the sum, in the item language |
| `value` | the sum, in the unit of the text. It has the sign that the text shows: -18 for "-18% to Enemy Physical Damage Resistance". It is never 0 |
| `numbered` | whether the text shows a number |
| `sources` | the parts of `value`, adding up to it: `item`, `ownSetBonus` and `setBonus` lines. There is no `base` line. A part at 0 is left out |

| Statistic | Its `layer` |
|---|---|
| an aura | the skill |
| a chance to cast | the skill × 64 + the level |
| a reanimation | the monster |

- **Speeds of the skills.** Only the `advanced` of `withSkills` holds them. Their two lines come after the other lines: `attackrate`, then `velocitypercent`. Their `sources` are all of kind `skill`. Rules: [Speeds of the skills](../functional/calculation-engine.md#speeds-of-the-skills).
- **Order.** The other lines are in the order of the rows of `itemstatcost.txt`. The screen of the game has the same order.
- **Key.** Two lines can have the same `stat`, such as two auras. `stat` and `layer` together identify a line in its list.
- **Text without number.** `numbered` is false for "Monster Fire Immunity is Sundered". Its `value` is 300. This number means nothing to a player. The interface lists the sources of such a line and shows no value.
- **Monsters that flee** (`item_howl`). The save counts this statistic in 128ths. `value` is the percentage of the text: the number of the save × 100 / 128, rounded toward 0.
- **Whole points.** The parts are whole numbers that add up to `value`. The points that the decimals make go to the parts with the largest decimals ([rule](../functional/calculation-engine.md#whole-points-of-the-parts)).

```ts
PassiveChance   { kind: "criticalStrike" | "thrownCriticalStrike" | "pierce", value, text, rolls: ChanceRoll[], weapon?: ChanceWeapon }
ChanceRoll      { chance, value, sources: SourceLine[] }
ChanceWeapon    { name, itemId }
```

A chance that a passive skill of a character gives, with what its items add to it ([`RG-PERS-06`](../functional/functional-specification.md#rg-pers-06)). A mercenary has none. Rules: [Critical strike and pierce](../functional/calculation-engine.md#critical-strike-and-pierce). Computed by `d2r-core` `statistics::passive_chances`.

| Field | Meaning |
|---|---|
| `kind` | what the chance is for: a critical strike, a critical strike with a thrown weapon, or a missile that passes through its target. The kinds are in this order. With two weapons whose chances differ, a kind is there once per weapon that has it: the right hand, then the left hand. Otherwise it is there once at most |
| `value` | the whole chance, in percent, rounded down |
| `text` | the text of the game for it, in the item language |
| `rolls` | the successive rolls, at least one. The pierce has one |
| `weapon` | the weapon whose hits have this chance: its `name` in the item language and its `itemId` (`ItemRecord.id`). Absent when both weapons have the same chance, and without two weapons |
| `chance` | the chance of a roll alone, in percent, at most 100 |
| `value` of a roll | what the roll adds to the whole chance. The values of the rolls add up to it. It can be 0 after a roll of 100 |
| `sources` | the parts of `chance`, adding up to it: the skills, then the items, then the `cap` above 100 |

```ts
PassiveSkill    { skillId, name, level, lines: string[] }
```

A passive skill of a character, with what it gives that no other field shows ([`RG-PERS-06`](../functional/functional-specification.md#rg-pers-06)). A mercenary has none. Rules: [Lines of the passive skills](../functional/calculation-engine.md#lines-of-the-passive-skills). Computed by `d2r-core` `statistics::passive_lines`.

| Field | Meaning |
|---|---|
| `id` | the name of the line, unique in the list. It is `60` for the skill 60 of the character and `60i` for the one of an item |
| `skillId` | the identifier of the skill, column `*Id` of `skills.txt`. A list holds it twice when the character has the skill and an item gives it |
| `name` | the name of the skill, in the item language |
| `level` | its level with the items of the weapon set, 1 or more |
| `lines` | the texts of the game for what it gives, in the item language, such as "42% chance". There is at least one |

- **Order.** The skills of the class come first, in the order of the save. Those that the items give come after.
- **Skill without a line.** A skill that gives nothing with a weapon set is not in its list.

```ts
TimedSkillOption { id: string, skillId, name, icon, level, weaponSet: 1 | 2, item: TimedSkillItem | null,
                  reachesMercenary: boolean, excludes: string[], group: number | null, asksFor: string | null,
                  chosen: boolean, active: boolean }
TimedSkillItem  { name, trigger: 'attack' | 'striking' | 'kill' | 'struck' | 'charges', chance: number | null }
```

A skill with a duration that the character can have active, such as Battle Orders ([`RG-PERS-10`](../functional/functional-specification.md#rg-pers-10)). Rules: [Skills with a duration](../functional/calculation-engine.md#skills-with-a-duration). Computed by `d2r-core` `statistics::timed_skills`. The parameter `timedSkills` of the request [chooses the active ones](api.md#active-skills-with-a-duration). `mercenaryTimedSkills` uses the same type for the [skills that the items of the mercenary cast](../functional/calculation-engine.md#skills-that-the-items-of-the-mercenary-cast). A [parameter of its own](api.md#active-skills-of-the-items-of-the-mercenary) chooses them.

| Field | Meaning |
|---|---|
| `skillId` | the identifier of the skill, column `*Id` of `skills.txt`. A list holds it once |
| `name`, `icon` | as in `UsableSkill` |
| `level` | its level with the items of `weaponSet`, 1 or more. Battle Command raises it when it is active. The `skill` lines of the details have the same level |
| `weaponSet` | the weapon set whose items give the highest level. When both sets give the same level, it is the set shown |
| `item` | the [item that casts the skill or holds it in charges](../functional/calculation-engine.md#skills-that-the-items-cast-or-hold-in-charges). Null for the skill of the character. `name` is in the item language. `chance` is in percent, and null for charges |
| `reachesMercenary` | whether it changes the values of the mercenary too |
| `excludes` | the `id` of the lines of the list that cannot be active with it |
| `group` | the [group](../functional/calculation-engine.md#skills-that-exclude-each-other) of the state of the skill, column `group` of `states.txt`. Null when the state has none. A skill can have a group and exclude no other one of the list |
| `asksFor` | the `id` of the line that gives the shape it asks for: Werewolf for Feral Rage, Werebear for Maul. When two lines give it, the chosen one, or else the first one. Null for the others |
| `chosen` | whether the request names it |
| `active` | whether it counts. A chosen skill does not count when the skill of `asksFor` is not active. It does not count either when a chosen skill before it in the list excludes it |

```ts
DetailedValue   { base, withItems, sources: SourceLine[] }
```

A defense or an attack rating, of a character or of its mercenary. Computed by `d2r-core` `statistics::defense` and `statistics::attack`. Rules:

- [Defense of the character](../functional/calculation-engine.md#defense-of-the-character)
- [Defense of the mercenary](../functional/calculation-engine.md#defense-of-the-mercenary)
- [Attack rating of the character](../functional/calculation-engine.md#attack-rating-of-the-character)
- [Attack rating of the mercenary](../functional/calculation-engine.md#attack-rating-of-the-mercenary)

| Field | Meaning |
|---|---|
| `base` | the value without the items. It includes what the own dexterity of the wearer gives |
| `withItems` | the value with the active items |
| `sources` | the detail, adding up to `withItems`. A line at 0 is left out |

Order of the lines of `sources`:

1. a `base` line, equal to `base`;
2. the `item`, `ownSetBonus` and `setBonus` lines;
3. a `dexterity` line: what the dexterity of the items adds;
4. for an attack rating only, a `percent` line: what the percent bonuses of the items add.

```ts
StatValues      { strength, dexterity, vitality: number | null, energy: number | null, life, mana: number | null,
                  stamina: number | null,
                  resistances: { fire, cold, lightning, poison: [normal, nightmare, hell] },
                  maxResistances: { fire, cold, lightning, poison },
                  attackSpeed, castRate, hitRecovery, runWalk, blockRate, magicFind, goldFind,
                  damageReduced, damageReducedPercent, magicDamageReduced }
```

Rules: [Statistics of a wearer](../functional/calculation-engine.md#statistics-of-a-wearer). Computed by `d2r-core` `statistics`.

| Field | Meaning |
|---|---|
| `vitality`, `energy`, `mana`, `stamina` | null for a mercenary |
| `life`, `mana`, `stamina` | the maximum ([`RG-PERS-04`](../functional/functional-specification.md#rg-pers-04)) |
| `resistances` | each resistance in Normal, Nightmare and Hell, with Anya's scrolls, the penalty of the difficulty and the cap applied ([`RG-PERS-02`](../functional/functional-specification.md#rg-pers-02), [Resistances](../functional/calculation-engine.md#resistances)) |
| `maxResistances` | the maximum resistances, capped ([Resistances](../functional/calculation-engine.md#resistances)) |
| the speeds (`attackSpeed`, `castRate`, `hitRecovery`, `runWalk`, `blockRate`), the find (`magicFind`, `goldFind`) and `damageReducedPercent` | in percent |
| `damageReduced`, `magicDamageReduced` | in points |

```ts
StatBreakdown   { strength, dexterity, vitality, energy, life, mana, stamina: SourceLine[],
                  resistances: { fire, cold, lightning, poison: SourceLine[][] },   // [normal, nightmare, hell]
                  attackSpeed, castRate, hitRecovery, runWalk, blockRate, magicFind, goldFind,
                  damageReduced, damageReducedPercent, magicDamageReduced: SourceLine[] }
```

- The parts of each value of `StatValues`, adding up to it. `maxResistances` is not detailed.
- `[]` for a null value (vitality, energy, mana, stamina of a mercenary).
- Made at scan time from `d2r-core` `statistics::character_breakdown` / `mercenary_breakdown`, which split each value by source.

```ts
SourceLine      { kind: "base"|"quest"|"item"|"ownSetBonus"|"setBonus"|"skill"|"percent"|"dexterity"|"penalty"|"cap",
                  name: string | null, itemId: string | null, pieces: number | null, level?: number,
                  origin?: AuraOrigin, passiveAuraPoints?: number, value }
```

One part of a value.

| `kind` | What the line holds |
|---|---|
| `base` | the base value |
| `quest` | Anya's scrolls, in the resistances of a character ([Resistances](../functional/calculation-engine.md#resistances)) |
| `item` | an active item: its own stats, runeword, socketed items |
| `ownSetBonus` | the own set bonuses of an active set item |
| `setBonus` | the bonuses of a whole set |
| `skill` | `withSkills` only: a passive skill of the character or of its mercenary (Iron Skin), an active aura, the bonus of an aura that is not active, or an active skill with a duration |
| `percent` | the percent bonuses of life / mana, or of an attack rating |
| `dexterity` | what the dexterity of the items adds to the defense and to the attack rating, in a `DetailedValue` or in a `withSkills` |
| `penalty` | the penalty of the difficulty |
| `cap` | the bound of a resistance: its maximum, or -100. Also the bound of the chance of a roll: 100 |

| Field | Meaning |
|---|---|
| `name` | the item (`item`, `ownSetBonus`) as the describer names it, the set (`setBonus`) or the skill (`skill`), in the item language (`itemLanguage`). Null otherwise |
| `level` | the level of the skill with the items (`skill`). The field is absent from the other lines |
| `origin` | where the aura comes from. Only the `skill` line of an active aura has this field. The line of a passive skill or of a skill with a duration does not have it. Neither does the line of an aura that is not active |
| `passiveAuraPoints` | the points invested in the aura, without the items. Only the `skill` line of an aura that is not active has this field. The bonus of the aura depends on these points, not on `level` ([rule](../functional/calculation-engine.md#what-an-aura-gives-when-it-is-not-active)) |
| `itemId` | the `ItemRecord.id` of that item (`item`, `ownSetBonus`) among the items of its wearer: `CharacterDetail.items`, or `hiddenItems` for a hidden one. The Skills tab uses it to open the item. Null otherwise |
| `pieces` | `setBonus` only: the active pieces of the set |

Order of the lines:

1. base;
2. quest;
3. the items, worn items by slot then the charms, each followed by its own set bonuses;
4. the whole sets;
5. dexterity;
6. percent;
7. the lines `skill`: the passive skills, then the bonuses of the auras that are not active, then the active auras, then the active skills with a duration;
8. penalty;
9. cap.

A part at 0 is left out. The parts are whole numbers that add up to the value ([rule](../functional/calculation-engine.md#whole-points-of-the-parts)). In a `ChanceRoll`, the lines `skill` come before the items.

```ts
DamageLine      { kind: "physical" | "fire" | "cold" | "lightning" | "poison" | "magic", min, max,
                  seconds: number | null, tenths?: number, sources: DamageSourceLine[] }
```

- For poison, `min` / `max` are the total damage over its length, and `seconds` its length in seconds ([Poison damage](../functional/calculation-engine.md#poison-damage)).
- `seconds` is null for the other kinds.
- `tenths` is only there for a poison of less than a second, such as that of Venom. It is the length in tenths of a second, rounded down. `seconds` is then 0.
- `magic` is only in [`skillButtons`](#skills-of-the-buttons): the damage of a spell, or the part of a hit that a skill converts.

```ts
DamageSourceLine { kind: "base" | "item" | "ownSetBonus" | "setBonus" | "percent" | "strength" | "dexterity"
                  | "skill" | "synergy", name: string | null, itemId: string | null,
                  pieces: number | null, level?: number, points?: number, origin?: AuraOrigin, min, max }
```

The lines of a `DamageLine` add up to its `min` and to its `max`, each bound apart ([rule](../functional/calculation-engine.md#whole-points-of-the-parts)). A line at 0 on both is left out. Rules of each line: [Damage of the mercenary](../functional/calculation-engine.md#damage-of-the-mercenary) and [Damage of the character](../functional/calculation-engine.md#damage-of-the-character). In order:

| `kind` | What the line holds |
|---|---|
| `base` | physical only: the damage of the type of a mercenary at its level, or the damage of the bare hands of a character. Without a weapon it can use, a mercenary has the sum of the two. For a kick, it is the damage that the strength and the dexterity give, before the percents ([rule](../functional/calculation-engine.md#smite-and-the-kicks)) |
| `item`, `ownSetBonus`, `setBonus` | as in `SourceLine`. The line of the weapon also holds the damage of the weapon itself |
| `strength` | physical only: the damage the strength gives, with the weapon, with the bare hands, or with the shield or the boots that hit |
| `dexterity` | physical only: the damage the dexterity gives with the weapon |
| `percent` | physical: the damage the enhanced damage of the other items gives. Element: the damage the percents of the items give, such as "+x% to Cold Skill Damage". The line of an element exists for a character only |
| `skill` | only in a `withSkills`. Physical: the damage the mastery of a weapon or an aura gives. Element: the damage Fire Mastery, Lightning Mastery or an aura gives |
| `synergy` | only in `skillButtons`: what the points invested in another skill add to the damage of the selected skill |

- `name`: a name in the item language, by `kind`:
  - `item`, `ownSetBonus`: the name of the item;
  - `setBonus`: the name of the set;
  - `skill`: the name of the skill;
  - `synergy`: the name of the other skill;
  - the other kinds: null.
- `itemId`: as in `SourceLine`.
- `pieces`: `setBonus` only.
- `level`: `skill` only. It is the level of the skill. The other lines have no `level`.
- `points`: `synergy` only. They are the points invested in the other skill, without the items.
- `origin`: as in `SourceLine`.
- There is no `passiveAuraPoints`. The bonus of an aura that is not active never changes a damage.

#### Skills of the buttons

```ts
SkillButtons    { usable: UsableSkill[], left: SkillButton, right: SkillButton, auras: ItemAura[] }
ItemAura        { skillId, name, icon, level, values: SkillValues }
UsableSkill     { id, name, icon, element, base, level: number | null, cell: TreePlace | null, aura: boolean,
                  buttons: { left: boolean, right: boolean } }
TreePlace       { tree: 1–3, row: 1–6, column: 1–3 }
SkillButton     { skillId, savedSkillId, level: number | null, shapes: Shape[], shape: Shape | null,
                  holyShield: boolean | null, values: SkillValues }
Shape           = "werewolf" | "werebear"
SkillValues     { kind: "hits" | "spell" | "damagePerSecond" | "otherWeapon" | "none", hits: SkillHit[],
                  converted: ConvertedPart | null, ownDamage: DamageLine | null, damage: DamageLine[],
                  perSecond: DamageLine | null }
SkillHit        { name: string | null, itemId: string | null, attackRating: ValueWithSkills | null,
                  damage: DamageLine[] | null }
ConvertedPart   { kind: "fire" | "cold" | "lightning" | "poison" | "magic", percent }
```

The field `skillButtons` of `CharacterStats` has one `SkillButtons` per weapon set, parallel to `equipped`. An element is null when the save could not be read. The parameters of the request [choose the skills](api.md#skills-of-the-buttons). What each `kind` of `SkillValues` fills is in [`skillButtons` of `stats`](api.md#skillbuttons-of-stats). Rules: [Skills of the two buttons](../functional/calculation-engine.md#skills-of-the-two-buttons) and [Values of a selected skill](../functional/calculation-engine.md#values-of-a-selected-skill).

| Type | Field | Meaning |
|---|---|---|
| `UsableSkill` | `id`, `name`, `icon`, `element`, `base` | as in `SkillCell`. The skills of the character that are not in its trees, such as Attack (id 0), have them too |
| `UsableSkill` | `level` | its level with the items of the weapon set. Battle Command does not count here. Null for Attack, Throw and Left Hand Throw |
| `UsableSkill` | `cell` | its place in the skill trees. `tree` is the index in `SkillTrees.trees` plus 1. Null for a skill that is not of the class |
| `UsableSkill` | `aura` | whether it is an aura |
| `UsableSkill` | `buttons` | the buttons that accept it |
| `SkillButton` | `skillId` | the skill that the button holds. It is always in `usable` |
| `SkillButton` | `savedSkillId` | the skill that the button holds without a choice: the one of the save, or 0 (Attack) when the character cannot use it any more |
| `SkillButton` | `level` | the level of the skill in `values`: the one of `usable`, raised by an active Battle Command. Null for Attack, Throw and Left Hand Throw |
| `SkillButton` | `shapes`, `shape` | the shapes in which the character can use the skill, and the shape that the values count. This one is the active shape, or the first element of `shapes`. `[]` and null for a skill that asks for no shape |
| `SkillButton` | `holyShield` | whether the values count the damage of an active Holy Shield. Null when the skill is not Smite, or when Holy Shield is not in `timedSkills` of the weapon set |
| `SkillButtons` | `auras` | the auras of the items that deal damage around the character and that act. `[]` without any. Rule: [Aura that an item gives](../functional/calculation-engine.md#aura-that-an-item-gives) |
| `ItemAura` | `level` | its level with the items of the weapon set. The levels of several items add up. Battle Command does not raise it |
| `ItemAura` | `values` | its damage around the character. Its `kind` is always `spell` |
| `SkillHit` | `name`, `itemId` | the weapon, the shield (Smite) or the boots (a kick). Null with bare hands, and for a kick without boots, which has a damage too |
| `SkillHit` | `attackRating`, `damage` | each one can be null alone. Smite has no attack rating. A skill whose damage is not known has an attack rating without any damage |
| `SkillValues` | `ownDamage` | the damage of the skill itself, shown apart, of any type: its `kind` gives the type. A poison has its `seconds`, as for Plague Javelin. It does not add up with the damages of `hits` |
| `ConvertedPart` | `percent` | the part of the physical damage of the hits that becomes the type `kind` |

#### Skills of the mercenary

```ts
MercenarySkills { usable: MercenarySkill[], attack: MercenaryAttack, aura: MercenaryAuraSkill | null }
MercenarySkill  { id, name, icon, element, base, level, aura: boolean }
MercenaryAttack { skillId, defaultSkillId, level, values: SkillValues[] }
MercenaryAuraSkill { skillId, level, values: SkillValues }
```

The field `skills` of `MercenaryStats`. `SkillValues` is the type of the [skills of the buttons](#skills-of-the-buttons). Rules: [Skills of the mercenary](../functional/calculation-engine.md#skills-of-the-mercenary).

| Type | Field | Meaning |
|---|---|---|
| `MercenarySkills` | `usable` | every skill of its type, in the order of `hireling.txt`. A skill without a value is there |
| `MercenarySkills` | `aura` | its aura. Null for a mercenary of another act than 2 |
| `MercenarySkill` | `id`, `name`, `icon`, `element` | as in `UsableSkill` |
| `MercenarySkill` | `base` | its level at the level of the mercenary, without the items. It is not a number of points |
| `MercenarySkill` | `level` | its level with the items that the mercenary wears. Battle Command does not count here |
| `MercenarySkill` | `aura` | whether it is the aura of the mercenary. It is then never in `attack` |
| `MercenaryAttack` | `skillId` | the skill of the values. The parameter `mercenarySkill` [chooses it](api.md#skill-of-the-mercenary) |
| `MercenaryAttack` | `defaultSkillId` | the skill without a choice: the first one that deals damage, whatever the weapon and the items |
| `MercenaryAttack`, `MercenaryAuraSkill` | `level` | the level of the skill in `values`: the one of `usable`, raised by an active Battle Command of the character |
| `MercenaryAttack` | `values` | one element per weapon set of the character (I, then II), like `withSkills` |
| `MercenaryAuraSkill` | `values` | `spell` for Holy Freeze, `none` for the other auras |

### Mercenary

```ts
MercenaryInfo   { name, kind, act, difficulty, variant, variantSkill, variantSkillLevel,
                  variantSkillLevelWithItems, variantSkillLevelSources: SourceLine[], auras: MercenaryAura[],
                  dead, level, experience, levelExperience, nextLevelExperience }
```

The variant skill is the skill of the column `Skill2` of its row of `hireling.txt`. Rules: [Mercenary identity](../functional/business-rules.md#mercenary-identity).

| Field | Meaning |
|---|---|
| `name`, `kind`, `variant` | in the interface language. `name` is "?" for a name number outside its list. `variant` is "" when the row has no `Skill2` |
| `variantSkill` | the same skill, language-independent: its column `skill` of `skills.txt` (e.g. "Holy Freeze", "Fire Arrow", "Stun"). "" without `Skill2` |
| `act` | 1–5 |
| `difficulty` | 1–3: hired in Normal, Nightmare, Hell |
| `levelExperience`, `nextLevelExperience` | the experience of the current level and of the next one. The next one is null at 98 |
| `variantSkillLevel` | the base level of the variant skill ([Level of the variant skill](../functional/calculation-engine.md#level-of-the-variant-skill)) |
| `variantSkillLevelWithItems` | its level with the items it wears and the set bonuses they make active |
| `variantSkillLevelSources` | its detail by source, adding up to it: base line, then item / ownSetBonus / setBonus lines. A line at 0 is left out |
| `auras` | the auras the items it wears give when equipped (`item_aura`), see below |

- Without `Skill2`, `variantSkillLevel`, `variantSkillLevelWithItems` and `variantSkillLevelSources` are 0, 0 and `[]`. The level is computed by `d2r-core` `statistics::mercenary_variant_skill_level`.
- `auras`:
  - the items whose requirements it does not meet are left out;
  - sorted by skill id (`*Id` of `skills.txt`), `[]` without any;
  - its own aura (variant) is not one of them;
  - computed by `d2r-core` `statistics::skills::mercenary_item_auras`.

```ts
MercenaryAura   { skill, name, element: SkillElement, level, sources: SourceLine[] }
```

| Field | Meaning |
|---|---|
| `skill` | the language-independent identifier, column `skill` of `skills.txt` (e.g. "Concentration"), for the icon. "" if unknown |
| `name` | in the item language. "?" if unknown |
| `element` | its damage element, as `ItemSkillLine.element` (`EType` of `skills.txt`): Holy Freeze "cold", Concentration null. Null without one or for an unknown skill |
| `level` | the levels of the items that give it, added up |
| `sources` | one item line per item (name, itemId, value), adding up to `level` |

### Stashes

```ts
StashInfo       { id, name, gameKind, hardcore, file, lastModified, tabCount, itemCount, error?,
                  normalTabs, materialsTab, gold, runes, gems, materials, uniques, sets, runewords }
StashDetail     { items: ItemRecord[], hiddenCells: OccupiedCells[], hiddenItems: ItemRecord[] }
```

`StashInfo` mode:

| Field | Meaning |
|---|---|
| `gameKind`, `hardcore` | the game mode of the stash, taken from its file name, see below |

- A file name that starts with `modern` belongs to Reign of the Warlock (`rotw`). Any other belongs to the Expansion (`expansion`).
- `hardcore` in the file name makes the stash hardcore.
- Classic has no shared stash.

`StashInfo` counters. All of them are 0 if the file is unreadable.

| Field | Meaning |
|---|---|
| `gold` | the sum of the gold of all the tabs of the `.d2i`, materials included |
| `runes` | the runes, `r01`–`r33` |
| `gems` | category `gem`: gems and skulls |
| `materials` | the other stacks of the Materials tab: keys, essences, shards… Materials tab only |
| `uniques`, `sets`, `runewords` | the number of unique items, set items and runewords, all tabs |

For `runes`, `gems` and `materials`: a stack of the materials tab counts its quantity, an item of a normal tab counts 1, and an empty stack does not count.

`StashDetail` is the answer of `GET /api/stash`:

- `items`: the listed items;
- `hiddenItems` / `hiddenCells`: the hidden items of the normal tabs with their cells (`stash-tab-<n>`), for the layouts only;
- `hiddenCells` also holds the cells of the items the scan ignores ([`RG-OBJ-07`](../functional/functional-specification.md#rg-obj-07));
- those of the materials tab are neither listed nor served;
- empty lists for an unknown stash.

### Folders, search and export

```ts
FolderInfo      { name, label, active, characterCount, holdsOtherModes }
ItemPage        { total, entryTotal, page, size, entries: ItemGroup[], categories: Facet[], qualities: Facet[], owners: Facet[],
                  codes: Facet[] }
ItemGroup       { key, catalogueKey, items: ItemRecord[] }
Facet           { key, label, count }
ExportSheet     { sheet, label, items: ItemRecord[] }
```

| Type | Field | Meaning |
|---|---|---|
| `ItemPage` | `codes` | the base types of the chosen categories. Bases with the same name form one entry. Its key is their codes joined by ",". Empty without a category |
| `ItemGroup` | `key` | `unique:<id>`, `set:<setItemId>`, `runeword:<normalised name>:<category key of the base>` (such as `runeword:spirit:shld`; [`RG-OBJ-06`](../functional/functional-specification.md#rg-obj-06)) or `item:<id>` |
| `ItemGroup` | `catalogueKey` | the `key` of its entry in the catalogue of the collection ([`CatalogueMatch`](#collection)): `unique:<id>`, `set:<id>`, `rune:<code>` or `runeword:<name>` (the English name, normalized). The item language does not change it. Null when the catalogue of the kind of game shown does not hold the item |
| `ExportSheet` | `sheet` | `uniques`, `sets`, `runewords`, `rares`, `tempered`, `crafted`, `magic`, `normal`, `charms` or `materials` |
| `ExportSheet` | `label` | the label of the sheet in the interface language |
| `ExportSheet` | `items` | as the item search returns them. At least one |

`ExportSheet` is a sheet of the JSON export (`GET /items/export?format=json`). The answer is `ExportSheet[]` in the order of the sheets. A sheet with no items is absent.

### Sets and uniques

```ts
SetInfo         { key, name, members: SetMember[] }
SetMember       { id, name, baseName, code, category, categoryLabel, owners: SetOwner[] }
UniqueInfo      { id, name, baseName, owners: SetOwner[] }
RunewordInfo    { name, category, categoryLabel, owners: SetOwner[] }
SetOwner        { itemId, ownerType, ownerId, ownerName, ownerClass?, folder, archived, location, locationLabel }
```

| Type | Field | Meaning |
|---|---|---|
| `RunewordInfo` | `name` | the name of the runeword in the item language, that of its first copy |
| `RunewordInfo` | `category` | the category key of the base of its copies: `weap`, `tors`, `helm` or `shld` (`DescribedItem.category`) |
| `RunewordInfo` | `categoryLabel` | the label of that category, that of its first copy (`DescribedItem.categoryLabel`) |
| `RunewordInfo` | `owners` | the copies made in a base of that category, at least one. Active owners come first, then by owner name. The sort ignores accents and capitals. It reads a ligature as its two letters ([`RG-OBJ-06`](../functional/functional-specification.md#rg-obj-06)) |

### Spare copies of an item

```ts
SpareItems      { better: BetterCopy[], spare: SpareItem[], cells: number }
BetterCopy      { worn: ItemRecord, stored: ItemRecord }
SpareItem       { copy: ItemRecord, kept: ItemRecord, cells: number }
```

| Type | Field | Meaning |
|---|---|---|
| `SpareItems` | `better` | the stored copies better than a worn one. A worn copy has one row for each better copy that no other one beats. Of several equal copies, only the first one has a row |
| `SpareItems` | `spare` | the copies that you do not need ([`RG-OBJ-08`](../functional/functional-specification.md#rg-obj-08)) |
| `SpareItems` | `cells` | the number of cells that all the spare copies take in the grids. It is the sum of the `cells` of `spare` |
| `BetterCopy` | `worn` | the copy worn by a character that is not a mule, or by its mercenary |
| `BetterCopy` | `stored` | the stored copy, better than `worn`. A mule or its mercenary can wear it |
| `SpareItem` | `copy` | the spare copy |
| `SpareItem` | `kept` | the kept copy that makes `copy` spare. The same kept copy can be in several rows |
| `SpareItem` | `cells` | the number of cells that `copy` takes in a grid: `invWidth` × `invHeight` of `copy.item`. It is 0 when a mule or its mercenary wears `copy` |

A `stored` copy of `better` is never the `copy` of a row of `spare`. It can be the `kept` copy of such a row. The order of the two lists is in the description of [`GET /api/spare`](api.md#spare-copies).

### State and settings

```ts
Status          { savesDir, savesDirExists, language, itemLanguage, gameRunning, characterCount, archivedCount, itemCount,
                  scannedAt, revision, lastScanTrigger, scanIntervalMinutes, nextScanAt, muleRegex,
                  liveScan, version, gameMode, gameModes: GameMode[], settingsVersion, collectionNovelties }
Settings        { savesDir, savesDirImposed, language, itemLanguage, scanIntervalMinutes, muleRegex, liveScanSeconds,
                  showMiscItems, datedCollections, logLevel, gameKind, hardcore, gameModeLocked,
                  maxFloatingCards, overlayOpacity, overlayStartWithGame, overlayPlace, overlayShortcut,
                  settingsVersion }
GameMode        { gameKind: 'expansion' | 'rotw', hardcore }
RecentLogs      { entries: LogEntry[], categories }
LogEntry        { time, level, category, message, details }
```

| Type | Field | Meaning |
|---|---|---|
| `Status` | `liveScan` | the continuous scan is active (game running) |
| `Status` | `lastScanTrigger` | `STARTUP`, `SCHEDULED`, `MANUAL`, `CHANGE` or `LIVE` |
| `Status` | `version` | the version of the application: the version of the Cargo workspace (`1.7.0`, or a version that ends with `-beta` between two releases) |
| `Status` | `gameMode` | the game mode shown. It is always the mode of the settings, even when that mode has no save |
| `Status` | `gameModes` | the modes that have at least one save, in the order Reign of the Warlock, Expansion, softcore before hardcore |
| `Status` | `characterCount`, `archivedCount`, `itemCount` | counted in the mode shown |
| `Status` | `collectionNovelties` | the finds of the collection of the mode shown not seen by the user yet (`CollectionView.novelties`). 0 when the collection is not started or cannot be read. When the [`datedCollections`](configuration.md#datedcollections) setting is on and a readable dated collection is in progress, it counts the novelties of the dated collection instead. Read from memory, so that the interface can poll it cheaply |
| `Status`, `Settings`, `BackupOverview` | `settingsVersion` | the version number of the settings. 1 at start-up, plus 1 at each change of a value of the settings or of the backup settings. In a change request: the number the client read them at (optional) |
| `Settings` | `savesDirImposed` | the saves folder was given at the start of the application (`d2r.saves-dir`, `D2R_SAVES_DIR`). Fixed until the application stops, never written to `settings.json`. A change request ignores it |
| `Settings` | [`gameKind`](configuration.md#gamekind), [`hardcore`](configuration.md#hardcore) | the game mode chosen. `rotw` and false by default |
| `Settings` | [`gameModeLocked`](configuration.md#gamemodelocked) | the game mode cannot be changed while true. False by default |
| `Settings` | [`showMiscItems`](configuration.md#showmiscitems) | the miscellaneous items (potions, tomes, scrolls…) are listed. False by default |
| `Settings` | [`datedCollections`](configuration.md#datedcollections) | the dated collections are used. True by default. When false, the dated collection in progress pauses and the trophies stay as they are. The scans record nothing in them. What is found meanwhile never counts |
| `Settings` | [`maxFloatingCards`](configuration.md#maxfloatingcards) | the highest number of floating cards open at the same time on one screen. 10 by default, at least 1. Set in `settings.json` only: a change request ignores it |
| `Settings` | [`overlayOpacity`](configuration.md#overlayopacity) | the opacity of the surfaces of the overlay, in percent. A whole number from 10 to 100, 50 by default |
| `Settings` | [`overlayStartWithGame`](configuration.md#overlaystartwithgame) | whether the overlay starts when the game starts. True by default. At the end of the game, the application asks the overlay to stop, whatever the value |
| `Settings` | [`overlayPlace`](configuration.md#overlayplace) | where the band and the panel of the overlay sit at the top of the screen: `left`, `centre` (default) or `right` |
| `Settings` | [`overlayShortcut`](configuration.md#overlayshortcut) | the shortcut that opens and folds the overlay. Its text follows a [fixed form](configuration.md#shortcut-of-the-overlay), such as `Ctrl+Alt+F5`. `Ctrl+Space` by default |
| `Settings` | [`logLevel`](configuration.md#loglevel) | the lowest level written to the logs: `error`, `warn`, `info` (default) or `debug` |
| `RecentLogs` | `entries` | the last events of the logs, from the oldest to the newest |
| `RecentLogs` | `categories` | every category of the logs, sorted. The list is the same for the logs of the application and for those of the overlay |
| `LogEntry` | `time` | the local date and time as written in the log (`2026-12-18 13:20:56.508`). A text, not a date of the API |
| `LogEntry` | `level` | `ERROR`, `WARN`, `INFO` or `DEBUG` |
| `LogEntry` | `category` | the part of the application that wrote the line (`scan`, `git`, `move`…, see [configuration.md](configuration.md#categories)) |
| `LogEntry` | `message` | the first line of the event |
| `LogEntry` | `details` | its continuation lines, without their indentation. Often empty |

### Histories and backups

```ts
ScanRun         { id, startedAt, durationMs, triggerType, savesDir, language, itemLanguage, build, fingerprint,
                  changed, writtenFiles, removedFiles, characterCount, stashCount, itemCount, errorCount,
                  reparsedFiles, cachedFiles,
                  fullRewrite,
                  details }
```

| Field | Meaning |
|---|---|
| `startedAt` | RFC 3339 UTC, 3 fraction digits: `2026-01-01T10:15:30.120Z` |
| `reparsedFiles`, `cachedFiles` | the saves re-read from disk / taken from the in-memory cache |
| `fullRewrite` | every save counted as rewritten: folder, language or build changed, or no history file |
| `details` | null if no line. Otherwise one line per file, `STATUS\tidentifier[\tmessage]`, errors first. Whole lines are kept while they fit in 3,900 UTF-16 units (the length JavaScript counts). The first line that does not fit is replaced by a last line `…`, and the lines after it are dropped. `STATUS` is `NEW`, `MODIFIED`, `REWRITTEN`, `REMOVED` or `ERROR` |

```ts
BackupOverview  { enabled, dir, dirExists, onStartup, gameIntervalMinutes, dailyTime,
                  git, gitMessage, defaultGitMessage, gitSshKey, keptCopies,
                  running, gameRunning,
                  nextDailyAt, nextGameAt,
                  lastRun,
                  gitRepo }
```

| Field | Meaning |
|---|---|
| `dir` | the backup folder. `""` = none |
| `dirExists` | the backup folder is set and exists on the disk (`d2r-app` `Application::backup_dir_exists`). False otherwise. The interface then disables its button that opens the folder |
| `git` | commit / push after each backup (only if enabled) |
| `gitMessage` | the commit message template: `{date}`, `{time}`, `{trigger}` |
| `defaultGitMessage` | the default template in the interface language (`git.defaultMessage` of the translation files) |
| `gitSshKey` | the SSH private key for the push (path as entered). `""` = the machine's ssh |
| `keptCopies` | the number of dated backups kept for each game mode after a backup. 10 by default. `0` = keep every backup. Also a field of the body of `PUT /api/backup`, refused when negative (see [api.md](api.md#backups-kept)) |
| `nextDailyAt`, `nextGameAt` | in ms. 0 = none |
| `lastRun` | the last backup (`BackupRun`), or null |
| `gitRepo` | the `GitRepo` of the saves folder. Its detection is cached for 30 s |

```ts
GitRepo         { gitFound, repo, branch, upstream, error }
```

| Field | Meaning |
|---|---|
| `gitFound` | false: the git command was not found |
| `repo` | the repository root. Null if the folder is not in a repository |
| `branch` | null: detached HEAD or empty repository |
| `upstream` | the tracked remote branch (`origin/main`). Null = no push |

```ts
RunPage<T>      { items: T[], total, page, size }
```

A page of a history (`/api/scans`, `/api/backup/runs`), most recent first. `total` counts the records of all the pages. With `hideUnchanged=true`, the `total` of `/api/scans` counts only the scans left by the filter ([api.md](api.md#histories)).

```ts
BackupRun       { id, startedAt, durationMs, triggerType, sourceDir, targetDirs, createdFolder, copiedFiles,
                  unchangedFiles, copiedBytes, failedFiles,
                  failures,
                  copiedNames,
                  error,
                  gitStatus,
                  gitCommit,
                  gitMessage }
```

| Field | Meaning |
|---|---|
| `startedAt` | same format as `ScanRun.startedAt` |
| `triggerType` | `STARTUP`, `GAME_START`, `GAME`, `GAME_STOP`, `DAILY` or `MANUAL` |
| `targetDirs` | the dated folders the backup filled, `<dir>/YYYYMMDD-<mode>`. There is one per game mode that had something to copy, in the order of the modes. See below |
| `createdFolder` | this backup created at least one of these folders |
| `copiedNames` | null if no file was copied. Otherwise the paths of the copied files, relative to the saves folder, one per line. Each path is added whole. Once the text reaches 3,900 UTF-16 units (the length JavaScript counts), a last line "…" is added, and the paths after it are dropped. The path that reaches the limit is kept, so the text can pass 3,900 units |
| `error` | the blocking error, or the first failure on a file. It is the first item of `failures` |
| `failures` | every cause of the failure of the backup, as texts, `error` first. Empty when `error` is null. See below |
| `gitStatus` | `NOTHING`, `COMMITTED`, `PUSHED` or `ERROR`. Null = git option disabled |
| `gitCommit` | the short hash of the commit this backup created, or null |
| `gitMessage` | the git error (output of the command), or "no remote branch" |

The list `targetDirs` holds the dated folder of a mode in these cases:

| The mode has | Its folder is in `targetDirs` |
|---|---|
| a character the backup can read, or a shared stash | yes, even when the copy of its files failed |
| a collection, a dated collection or trophies to copy | yes, even when the file was already up to date or its copy failed |
| nothing: no such character, no shared stash, no collection, no dated collection, no trophy | no |
| no such character nor shared stash, and only an empty collection, dated or not | no |
| no such character nor shared stash, and only collection files that cannot be read | no |
| no such character nor shared stash, and only a mix of the two: an empty collection and collection files that cannot be read | no |

- In a "no" case, the folder is not in the list even when it was written earlier in the day.
- The list is empty when no mode is in a "yes" case.
- It is also empty when the backup could not start its copy: the saves folder is missing, or the backup folder is inside it.
- [Backups of a collection](../functional/business-rules.md#backups-of-a-collection) tells when a collection is copied.

The list `failures`:

| Case | Content |
|---|---|
| the saves folder is missing, or the backup folder is inside it | that one reason |
| the backup ran | first the reasons that stopped the backup into a dated folder, each one once. Then the failure of each file, in the order of the backup |
| more than 50 causes | the first 50, then a last item "…". `failedFiles` still counts every file |
| a backup recorded before this list existed | its `error` alone, even when several files failed |

- `failedFiles` does not count the reasons that stopped the backup into a dated folder.
- The failure of a file is written `<file>: <reason>` in English, `<file> : <reason>` in French. When its temporary file could not be deleted, the text also says so, with the reason.
- A character save that cannot be read is the failure of a file. Its file does not open, its date cannot be read, or its content cannot be read.
- Each cause is 1,000 characters at most.

```ts
BackupCopy      { day: "20261216-ROTW", date: "2026-12-16", characterCount }
RestoreResult   { name, folder, replaced: boolean, setAside: string | null, files: string[] }
RestoreRequest  { folder?, name }
```

`BackupCopy` is a dated folder of the game mode shown, `<backupDir>/YYYYMMDD-<mode>`. Its name is eight ASCII digits forming a valid date, then `ROTW`, `ROTW-HC`, `EXPANSION` or `EXPANSION-HC`. `day` is that name. The list is newest first. `characterCount` counts its `.d2s` files at its root and in its archive folders, without reading them. A dated or archive folder that cannot be listed counts 0, and the day is still listed.

| Type | Field | Meaning |
|---|---|---|
| `RestoreResult` | `folder` | where the character was restored. `""` for the active characters |
| `RestoreResult` | `replaced` | a current character of that name was set aside, into `setAside` |
| `RestoreResult` | `setAside` | full path, in the data folder: `"C:\Users\player\.d2r-save-manager\set-aside\20261216\Lydia-143012"`. Null when there was none |
| `RestoreResult` | `files` | the names of the restored files |
| `RestoreRequest` | `folder` | in the body of `POST /api/backup/copies/{day}/restore`: the archive folder of the character in the dated backup. Absent, empty or only spaces: the character is at the top of the dated backup, where the active characters are. It also sets the destination when no current character has that name: the files then go to the folder of the same name in the saves folder, created if missing, or to the top of the saves folder when `folder` is empty. When a current character has that name, the files go to its folder, whatever `folder` says |
| `RestoreRequest` | `name` | required. [`MISSING_PARAMETER`](api.md#missing-parameter) without it |

### Character move

```ts
MoveResult      { name, from, to, files: string[] }
```

A character moved by `POST /api/characters/move`. The route answers `{ moved: MoveResult[] }`, in the order asked.

- `from` / `to`: folders, `""` for the active characters;
- `files`: the names of the files moved.

### Item move

```ts
MoveDestination { owner, place, slot?, cell? }
MovePreview     { location, locationLabel, x, y, contentHash, warnings: MoveWarning[] }
MoveSeriesItem  { itemId, cell?, slot? }
MoveSeriesPreview { items: [{ itemId, preview: MovePreview | null, error: { code, message } | null }] }
MoveWarning     { kind, message, required, actual, base }
```

| Type | Field | Meaning |
|---|---|---|
| `MoveDestination` | `owner` | the id of a `CharacterInfo` / `StashInfo` |
| `MoveDestination` | `place` | `inventory`, `stash`, `cube`, `equipped`, `mercenary` or `stash-tab-<n>` |
| `MoveDestination` | `slot` | 1–12, for `equipped` / `mercenary` only |
| `MoveDestination` | `cell` | `{ x, y }`, optional (first free cell) |
| `MovePreview` | `location`, `locationLabel` | where the item arrives: `ItemRecord.location` and its label in the interface language |
| `MovePreview` | `x`, `y` | column and row. Equipment: `x` = slot number (1–12), `y` = 0 |
| `MovePreview` | `contentHash` | of the item, to give back to `POST /api/items/move` |
| `MovePreview` | `warnings` | in the order class, level, strength, dexterity. They never block the move |
| `MoveSeriesItem` | `cell`, `slot` | an item of the series of `POST /api/items/move/preview-series`. Its `cell` `{ x, y }` or `slot` overrides the one of the destination. For `equipped` / `mercenary` without any slot, the server finds the first free slot that takes the item, and gives it in `x` of its preview |
| `MoveSeriesPreview` | `items` | the answer of the series preview, one entry per item in the order given |
| `MoveSeriesPreview` | `preview` | where the item would arrive, after the previous accepted items |
| `MoveSeriesPreview` | `error` | why it is refused: code and message of the single preview |
| `MoveWarning` | `kind` | `class`, `level`, `strength` or `dexterity` |
| `MoveWarning` | `required`, `actual` | null for the class |
| `MoveWarning` | `actual` | strength / dexterity: the effective value of the wearer, base + active items ([`RG-DEP-08`](../functional/functional-specification.md#rg-dep-08)) |
| `MoveWarning` | `base` | strength / dexterity: without the items. Null for class and level |

### Move buffer

```ts
BufferView      { entries: BufferedItem[], removed: RemovedBufferItem[], unverified: UnverifiedBufferItem[] }
BufferedItem    { reference, name, itemId, duplicateId, item: DescribedItem,
                  ownerId, folder, location, locationLabel, x, y,
                  invWidth, invHeight, equipSlots, contentHash }
RemovedBufferItem { name, reason, message }
UnverifiedBufferItem { reference, name, file }
```

| Type | Field | Meaning |
|---|---|---|
| `BufferedItem` | `reference` | the key of the reference: `<folder>/<file>\|<list>\|<start>-<end>\|<identifier>\|<hash>` |
| `BufferedItem` | `name` | in the item language when it was added |
| `BufferedItem` | `itemId` | where the item lies now, as in `ItemRecord` |
| `BufferedItem` | `duplicateId` | as `ItemRecord.duplicateId`, from the last scan |
| `BufferedItem` | `item` | the item as read when the buffer is read, described as `ItemRecord.item`, for its image and card. In the item language, at the level of its owner: the character's, or 99 for a shared stash |
| `BufferedItem` | `ownerId`, `folder`, `location`, `locationLabel`, `x`, `y` | where the item lies now, as in `ItemRecord` |
| `BufferedItem` | `invWidth`, `invHeight` | the inventory size of the item (as `DescribedItem`), for the footprint of a dragged entry |
| `BufferedItem` | `equipSlots` | the slots that accept the item (as `DescribedItem`), for the footprint on a doll |
| `BufferedItem` | `contentHash` | to give to `POST /api/items/move` |
| `RemovedBufferItem` | `reason` | `missing` or `modified` |
| `RemovedBufferItem` | `message` | in the interface language, without the name |
| `UnverifiedBufferItem` | `file` | `<folder>/<file>` that cannot be read. The reference is kept |

### Favourite lists

```ts
FavouritesView  { lists: FavouriteList[] }
FavouriteList   { name, entries: FavouriteItem[] }
FavouriteItem   { id, name, baseName, quality, code, category, graphic, uniqueId, setItemId, invWidth, invHeight,
                  lastSeen: FavouriteLastSeen | null,
                  copies: ItemRecord[] }
FavouriteLastSeen { ownerType, ownerId, ownerName, folder, archived, location, x, y }
FavouritesBufferResult { favourites: FavouritesView, buffer: BufferView,
                  added: string[], alreadyInBuffer: string[], notFound: string[], firstCopyOnly: string[] }
```

**`FavouritesView`**: the favourite lists (Backlog task TASK-26), sorted by name regardless of case.

**`FavouriteList`** (`FavouriteListView` in the Rust code): `name` is as typed (trimmed). `entries` come in the order of the list. An entry is added at the end, or at the `position` of the request ([api.md](api.md#favourite-lists)).

**`FavouriteItem`**: the stored entry (`StoredFavourite`), its fields at the level of the entry.

| Field | Meaning |
|---|---|
| `id` | the game identifier of the item, in 8 lower-case hexadecimal digits. It is the key of the entry, never an `ItemRecord.id` with an owner |
| `name`, `baseName`, `quality`, `code`, `category`, `graphic`, `uniqueId`, `setItemId`, `invWidth`, `invHeight` | a snapshot of the `DescribedItem`, see below |
| `lastSeen` | where its first copy lay the last time a scan found it, kept while not found. Null when no scan has recorded it |
| `copies` | the listed items of the last scan that hold its game identifier, in the order of the scan. `[]` = not found (hidden items are not listed). Several = a duplicated identifier |

The snapshot holds the name, baseName, quality and category keys, base code, image variant, unique / set item id and inventory size:

- it is taken when the entry is added, and again from its first copy by each scan that finds it;
- in the item language of that moment;
- so that an item the saves do not hold is still shown by its name and its image.

**`FavouriteLastSeen`** (`LastSeen` in the Rust code): the fields of `ItemRecord` of the same names and types.

- It has no labels of the interface language (no `locationLabel`, no `ownerClass`): the front end labels location / x / y itself.
- `ownerName` is the name of a character, or the label of a shared stash in the interface language of the scan that saw it last.
- `location` is stored as its key (`ItemRecord.location`) in the list file ([storage.md](storage.md)). Renaming a key of `Location` leaves the old key in the `lastSeen` of the lists written before.

**`FavouritesBufferResult`**: the answer of `POST /api/favourites/{name}/buffer`. Its names are those of the entries that the request chose (`entryIds`, [api.md](api.md#favourite-lists)).

| Field | Meaning |
|---|---|
| `favourites` | every list, unchanged by the route |
| `buffer` | the buffer once the items were added (labels in the interface language) |
| `added` | the names of the chosen entries (`FavouriteItem.name`) whose item was added |
| `alreadyInBuffer` | those whose item the buffer already held |
| `notFound` | those without copy, or whose first copy the buffer refused |
| `firstCopyOnly` | those whose identifier several items hold. Only the first copy was taken. Each is also in one of the three lists above |

Each list of names is in the order of the favourite list.

### Collection

```ts
CollectionView  { gameMode: GameMode, state, startedAt, found, total, novelties,
                  originLabels: OriginLabels,
                  categories: CollectionGroup[],
                  lastFinds: RecentFind[],
                  progress: ProgressPoint[] }
OriginLabels    { chronicle, scan, foundBefore }
CollectionGroup { key, label, found, total, groups: CollectionGroup[], entries: CollectionEntry[] }
CollectionEntry { key, name, code, category, uniqueId, setItemId, runes: string[], state,
                  find: EntryFind | null,
                  copies: CollectionCopy[] }
EntryFind       { foundAt, origin, source, novelty }
CollectionCopy  { itemId, ownerType, ownerId, ownerName, ownerClass, folder, archived, location, locationLabel,
                  socketedIn }
RecentFind      { key, name, foundAt, origin, source }
ProgressPoint   { date, found }
CollectionSeen  { seen }
CollectionBackup   { day, date, readable, startedAt, found, datedStartedAt, datedUnreadable, trophies,
                     currentWonAsTrophy }
CollectionRestoreRequest { day, dated? }
CollectionRestored { day, startedAt, found, setAside, dated: DatedOutcome, datedSetAside, datedWonAsTrophy,
                     trophiesAdded }
DatedOutcome       'none' | 'restored' | 'kept' | 'replaced' | 'alreadyTrophy' | 'unreadable'
DatedCollections   { enabled, total, dated: DatedCollectionSummary, trophies: TrophyEntry[],
                     trophiesReadable }
DatedCollectionSummary { state, startedAt, endedAt, found }
TrophyEntry        { startedAt, endedAt, found }
DatedCollectionStarted { startedAt }
DatedCollectionDeleted { found, setAside }
CatalogueMatch     { key, kind, name, baseName, code, category, uniqueId, setItemId, runes: string[], state,
                     copyCount, socketedCount }
```

**`CollectionView`**: the collection of the game mode shown, for the Collection tab (Backlog task TASK-25). Rules in [business-rules.md](../functional/business-rules.md#collection). The same view also shows the dated collection of the mode and its trophies. The parameter `which` of `GET /api/collection` chooses which one (see [api.md](api.md#collection)). It is built from:

- the catalogue of the kind of game of the mode;
- the collection kept in memory;
- the items of the last scan.

| Field | Type | Meaning |
|---|---|---|
| `gameMode` | `GameMode` | the mode shown, whose collection this is (`{ gameKind, hardcore }`, as in the status) |
| `state` | string | `notStarted` (no scan has found a save of the mode yet), `started` or `unreadable` |
| `startedAt` | integer or null | when the collection was started, in milliseconds since 1970 (UTC), like `lastModified`. Null unless `started` |
| `found` | integer | entries of the catalogue found. 0 unless `started` |
| `total` | integer | entries of the catalogue of the mode (676 in Reign of the Warlock, 639 in the Expansion). 0 when `unreadable` |
| `novelties` | integer | finds of entries of the catalogue not seen by the user yet. 0 unless `started` |
| `originLabels` | `OriginLabels` | the label of each origin of a find, in the interface language, given once for the whole view |
| `categories` | `CollectionGroup[]` | the four categories, in this order: `uniques`, `setItems`, `runes`, `runewords`. `notStarted`: the four categories with their `total` alone (`found` 0, no `groups`, no `entries`). `unreadable`: `[]` |
| `lastFinds` | `RecentFind[]` | the 20 most recent finds whose `origin` is `chronicle` or `scan`, most recent first, then by `key`. The `foundBefore` finds are left out. `[]` unless `started` |
| `progress` | `ProgressPoint[]` | one point per local day holding at least one find, oldest first. `[]` unless `started` |

The three states hold:

| `state` | `startedAt` | `found`, `novelties` | `total` | `categories` | `lastFinds`, `progress` |
|---|---|---|---|---|---|
| `notStarted` | null | 0 | the catalogue | totals only | `[]` |
| `started` | the start | counted | the catalogue | the full wall | counted |
| `unreadable` | null | 0 | 0 | `[]` | `[]` |

**`CollectionGroup`**: a category of the wall or one of its sub-groups. The same shape at every depth.

| Field | Type | Meaning |
|---|---|---|
| `key` | string | the key of the group, see below. Unique among the groups of a same parent, so the path of keys names a group (`uniques/weapons/axes/elite`) |
| `label` | string | in the interface language. The name of a set is in the item language |
| `found` | integer | entries found in this group and all its sub-groups. The percentage is `found / total` |
| `total` | integer | entries in this group and all its sub-groups |
| `groups` | `CollectionGroup[]` | its sub-groups |
| `entries` | `CollectionEntry[]` | its own entries, outside its sub-groups |

The values of `key`:

| Group | `key` |
|---|---|
| a category | `uniques`, `setItems`, `runes`, `runewords` |
| a family of uniques | `weapons`, `armour`, `jewelleryAndCharms` |
| a type of weapon | the category of the item type of the bases in the interface of the game (`UICategory` of `itemtypes.txt`): `axes`, `wands`, `maces`, `scept`, `sword`, `daggs`, `spear`, `poles`, `stave`, `bows`, `xbows`, `amazo`, `sorce`, `assas`, `throw`, `javel` |
| a type of armour | the same `UICategory`: `helms`, `armor`, `shlds`, `glove`, `boots`, `belts`, `barbh`, `necro`, `palad`, `druid`, `circl`, `warlo` |
| a type of jewellery | the category of the bases, a key of `DescribedItem.category`: `amul`, `ring`, `char`, `jewl` |
| a type of weapon or armour whose item type has no `UICategory` | the category of the bases, as for jewellery: `weap`, `helm`… |
| the tier of the bases of a type of weapon or of armour | `normal`, `exceptional`, `elite` |
| a set | the key of the set (`SetInfo.key`) |

The tree of the wall:

| Category | `groups` | `entries` |
|---|---|---|
| `uniques` | the three families, in the order of their first unique (`weapons`, `armour`, `jewelleryAndCharms`) | `[]` |
| `weapons` | one sub-group per type of weapon, in the order of their first unique | `[]` |
| `armour`, `jewelleryAndCharms` | one sub-group per category of base, in the order of their first unique | `[]` |
| a type of weapon or of armour | one sub-group per tier of base present: `normal`, `exceptional`, `elite`, in this order | its uniques whose base has no tier, by identifier (none in the game) |
| a type of jewellery (`amul`, `ring`, `char`, `jewl`) | `[]` (their bases have no tier) | its uniques, by identifier |
| a tier | `[]` | its uniques, by identifier |
| `setItems` | one sub-group per set, in the order of the table | `[]` |
| a set | `[]` | its items, by identifier |
| `runes` | `[]` | the runes, from `r01` (El) to `r33` (Zod) |
| `runewords` | `[]` | the runewords, in the order of `runes.txt` |

**`CollectionEntry`**: something to find. A missing entry carries its name and its picture too, so that the wall shows it greyed.

| Field | Type | Meaning |
|---|---|---|
| `key` | string | `unique:<id>`, `set:<id>`, `rune:<code>` or `runeword:<name>` (the English name, normalized). The keys `unique:` and `set:` are those of the result grouping (`ItemGroup.key`). A runeword row of the results has another key, which adds the category of its base. `ItemGroup.catalogueKey` holds the key of the entry of the row, or null |
| `name` | string | in the item language |
| `code` | string or null | the code of the base, for its picture. Null for a runeword |
| `category` | string or null | the category of the base (`DescribedItem.category`), for its pictogram when no picture exists. Null for a runeword |
| `uniqueId` | integer or null | the identifier of a unique, for its own picture (`DescribedItem.uniqueId`) |
| `setItemId` | integer or null | the identifier of a set item, for its own picture (`DescribedItem.setItemId`) |
| `runes` | string[] | the codes of the runes of a runeword, in the order they go into the item. Its picture is these runes side by side. `[]` for the other entries |
| `state` | string | `missing`, `owned` or `notOwned`, see below |
| `find` | `EntryFind` or null | its find. Null when `missing` |
| `copies` | `CollectionCopy[]` | the copies of the last scan, active owners first, then by owner name. The sort ignores accents and capitals. It reads a ligature as its two letters. `[]` unless `owned` |

| `state` | When |
|---|---|
| `missing` | never found. A rune can stay `missing` though the last scan holds it, see the two cases under [`copyCount`](#catalogue-match-missing) |
| `owned` | found, and the last scan sees a copy |
| `notOwned` | found, but no copy in the last scan |

An entry has no picture variant (`DescribedItem.graphic`). A ring, an amulet, a jewel or a charm without an own picture shows its first variant.

**`CatalogueMatch`**: an entry of the catalogue whose name matches a search. The answer of `GET /api/catalogue` is a list of them (see [api.md](api.md#search-of-the-catalogue)). The list gives an entry whether the saves hold it or not.

| Field | Type | Meaning |
|---|---|---|
| `key`, `name`, `code`, `category`, `uniqueId`, `setItemId`, `runes` | as in `CollectionEntry` | the entry, its name and its picture |
| `kind` | string | `unique`, `setItem`, `rune` or `runeword` |
| `baseName` | string or null | the name of the base, in the item language. Null for a runeword |
| `state` | string or null | the `state` of `CollectionEntry`, in the global collection of the mode shown. Null when this collection is not started or cannot be read |
| `copyCount` | integer | the number of copies the last scan holds. It includes the copies in a socket. See below |
| `socketedCount` | integer | how many of these copies are in a socket of another item |

`copyCount` by kind of entry:

| Entry | Counted |
|---|---|
| a unique, a set item | each item |
| a runeword | each item, whatever its base |
| a rune | each rune. A stack counts its quantity |

The search results (`GET /items`) list no item in a socket. For a unique, a set item or a runeword, they hold `copyCount` − `socketedCount` copies. In these results, a runeword has one row per category of base.

Example: one copy in a socket and one copy outside give `copyCount` 2 and `socketedCount` 1.

`state` and `copyCount`:

| `state` | `copyCount` |
|---|---|
| `owned` | 1 or more. A unique jewel or a rune can have all its copies in sockets |
| `notOwned` | 0 |
| `missing` | 0 without a copy. 1 or more when the collection did not record the copy |

<a id="catalogue-match-missing"></a>The collection does not record a rune in two cases:

- the scan takes the rune as made in the Horadric Cube. It does so when the runes just below that are gone are enough to make it. This is a guess: a rune that was picked up can be left out too;
- the last scan could not read every save. The rune waits for a scan that reads them all.

**`EntryFind`**:

| Field | Type | Meaning |
|---|---|---|
| `foundAt` | integer | the first time it was found, in milliseconds since 1970 (UTC) |
| `origin` | string | `chronicle`, `scan` or `foundBefore`. Labelled by `originLabels` |
| `source` | string or null | the name of the monster or object that dropped it, in the item language, when the Chronicle gives a known one |
| `novelty` | boolean | not seen by the user yet |

**`CollectionCopy`**: the fields of `SetOwner`, then `socketedIn`. The front end opens the sheet of the owner on `itemId`, as for the copies of a unique.

| Field | Type | Meaning |
|---|---|---|
| `itemId`, `ownerType`, `ownerId`, `ownerName`, `ownerClass`, `folder`, `archived`, `location`, `locationLabel` | as in `SetOwner` | the item that lies in the save. It is the copy itself, or the item that holds it for a copy in a socket |
| `socketedIn` | string or null | the name of the item that holds the copy in a socket, in the item language. Null for a copy that is not socketed |

**`RecentFind`**: `key`, `name`, `foundAt`, `origin` and `source`, as in `CollectionEntry` and `EntryFind`.

**`ProgressPoint`**:

| Field | Type | Meaning |
|---|---|---|
| `date` | string | the local day, `YYYY-MM-DD`, in the time zone of the machine |
| `found` | integer | the entries found by the end of that day. The last point gives `found` of the view |

**`CollectionSeen`**: the answer of `POST /api/collection/seen`.

| Field | Type | Meaning |
|---|---|---|
| `seen` | integer | the novelties cleared. They are those of the collection plus those of the dated collection in progress. 0 when there was none or when the collection is not started |

**`CollectionBackup`**: a backup of the collection of the mode shown. A backup of the saves writes this file at the top of its dated folder (`collection.json`). The answer of `GET /api/collection/copies` lists these backups, newest first.

| Field | Type | Meaning |
|---|---|---|
| `day` | string | the name of the dated folder, `YYYYMMDD-<suffix of the mode>` (`20261216-ROTW`), as `BackupCopy.day`. It is the key of the restore |
| `date` | string | the same day, `YYYY-MM-DD` |
| `readable` | boolean | false when the backup cannot be read. Such a backup is never restored |
| `startedAt` | integer or null | when the collection in this backup was started, in milliseconds since 1970. Null when it cannot be read |
| `found` | integer or null | the entries of the catalogue found in this backup, counted as `found` of the view. Null when it cannot be read |
| `datedStartedAt` | integer or null | when the dated collection kept in this backup was started, in milliseconds since 1970. Null when the backup keeps none, or when it cannot be read |
| `datedUnreadable` | boolean | true when the dated collection kept in this backup cannot be read. The restore never puts it back |
| `trophies` | integer or null | the trophies kept in this backup. 0 when it keeps none. Null when they cannot be read |
| `currentWonAsTrophy` | boolean | a trophy kept in this backup has the start date of the dated collection in progress of the mode. That dated collection was already won. The restore sets it aside and ends it, without a choice. False when the trophies or the collection of this backup cannot be read |

**`CollectionRestoreRequest`**: the body of `POST /api/collection/restore`.

| Field | Type | Meaning |
|---|---|---|
| `day` | string | the dated folder of the backup to restore (`CollectionBackup.day`). Absent or null is refused with [`MISSING_PARAMETER`](api.md#missing-parameter) |
| `dated` | string or null, optional | the choice of the user when the backup holds another dated collection than the one in progress. `keep` keeps the one in progress. `replace` puts back the one of the backup. Absent or null means no choice. Another value is refused with [`MALFORMED_BODY`](api.md#malformed-body) |

**`CollectionRestored`**: the answer of `POST /api/collection/restore`.

| Field | Type | Meaning |
|---|---|---|
| `day` | string | the dated folder of the restored backup |
| `startedAt` | integer | when the collection restored was started, in milliseconds since 1970 |
| `found` | integer | the entries of the catalogue it holds as found |
| `setAside` | string or null | the full path of the file the collection replaced. That file is set aside in `<data folder>\set-aside\YYYYMMDD\collection-<suffix>-HHMMSS.json`. When that name was taken, the file ends with `-2`, `-3`… before `.json`. Null when the mode had no collection file |
| `dated` | `DatedOutcome` | what became of the dated collection of the backup |
| `datedSetAside` | string or null | the full path of the set-aside file of the dated collection in progress. That file goes to `<data folder>\set-aside\YYYYMMDD\dated-collection-<suffix>-HHMMSS.json`. When that name was taken, the file ends with `-2`, `-3`… before `.json`. Null when no dated collection was replaced nor ended, or when it had no file |
| `datedWonAsTrophy` | boolean | a trophy of the backup has the start date of the dated collection in progress. That dated collection was already won. The restore set it aside, then deleted it or replaced it with the one of the backup |
| `trophiesAdded` | integer | the trophies of the backup added to those of the mode. A trophy is left out when the mode already has a trophy with its start date |

**`DatedOutcome`**: what became of the dated collection that a restore or an import brings back. Rules: [business-rules.md](../functional/business-rules.md#dated-collection-and-trophies-of-a-backup).

| Value | Meaning |
|---|---|
| `none` | there was none to bring back |
| `restored` | put back. No dated collection was in progress, or the one in progress was already won as a trophy |
| `kept` | not put back: the user kept the one in progress |
| `replaced` | it replaced the one in progress, set aside first |
| `alreadyTrophy` | not put back: a trophy has its start date |
| `unreadable` | not put back: it cannot be read |

**`DatedCollections`**: the answer of `GET /api/collection/dated`. It holds the dated collection of the game mode shown and its trophies (Backlog task TASK-86, [`EF-COL-12`](../functional/functional-specification.md#ef-col-12) to [`EF-COL-16`](../functional/functional-specification.md#ef-col-16)). The selector of the Collection tab needs nothing more. Rules in [business-rules.md](../functional/business-rules.md#dated-collections).

| Field | Type | Meaning |
|---|---|---|
| `enabled` | boolean | the setting [`datedCollections`](configuration.md#datedcollections). When false, `dated.state` is `none` and `trophies` is empty |
| `total` | integer | entries of the catalogue of the mode. This is the 100 % of a dated collection and of a trophy |
| `dated` | `DatedCollectionSummary` | the dated collection of the mode |
| `trophies` | `TrophyEntry[]` | the trophies, sorted by start date. Empty when they cannot be read |
| `trophiesReadable` | boolean | false when the trophies of the mode cannot be read |

**`DatedCollectionSummary`**: the dated collection of the mode shown.

| Field | Type | Meaning |
|---|---|---|
| `state` | string | `none`, `inProgress`, `paused`, `complete` or `unreadable` (below) |
| `startedAt` | integer or null | when it started, in milliseconds since 1970. Null for `none` and `unreadable` |
| `endedAt` | integer or null | when it was complete, in milliseconds since 1970. Null unless `complete` |
| `found` | integer | entries of the catalogue found. 0 for `none` and `unreadable` |

| `state` | Meaning |
|---|---|
| `none` | the mode has no dated collection. One can start |
| `inProgress` | each scan records its finds |
| `paused` | the setting was off. It resumes at the first scan that runs with the setting on and reads every save |
| `complete` | every entry is found. The next scan keeps it as a trophy |
| `unreadable` | its file cannot be read. It can only be deleted |

**`TrophyEntry`**: a trophy. A trophy is a complete dated collection. It is read-only.

| Field | Type | Meaning |
|---|---|---|
| `startedAt` | integer | when its dated collection started, in milliseconds since 1970. It names the trophy in `GET /api/collection?which=trophy&started=<startedAt>` |
| `endedAt` | integer | when it was complete, in milliseconds since 1970 |
| `found` | integer | entries of the catalogue found |

The interface computes the duration of a trophy from `startedAt` and `endedAt`.

**`DatedCollectionStarted`**: the answer of `POST /api/collection/dated` (status 201).

| Field | Type | Meaning |
|---|---|---|
| `startedAt` | integer | when the dated collection started, in milliseconds since 1970 |

**`DatedCollectionDeleted`**: the answer of `DELETE /api/collection/dated`.

| Field | Type | Meaning |
|---|---|---|
| `found` | integer or null | entries of the catalogue it had found, now lost. Null when it could not be read |
| `setAside` | string or null | the full path of the file set aside, `<data folder>\set-aside\YYYYMMDD\dated-collection-<suffix>-HHMMSS.json`. When that name was taken, the file ends with `-2`, `-3`… before `.json`. Null when it had no file |

### ReferenceItem

A unique or a set item described from the game tables. The saves do not have to hold it. `GET /api/reference` returns it (see [api.md](api.md#item-described-from-the-tables)). The rules are in [Whole description of an item from the tables](../functional/business-rules.md#whole-description-of-an-item-from-the-tables).

```ts
{
  key, name, baseName, code, category, categoryLabel, quality, qualityLabel, tier?,
  uniqueId?: number, setItemId?: number, setKey?: string,
  invWidth: number, invHeight: number,
  requiredClass?: { id: number, name: string },
  levelReq?: number, strengthReq?: number, dexterityReq?: number,
  defense?: ValueRange, oneHandDamage?: ValueRange, twoHandDamage?: ValueRange, throwDamage?: ValueRange,
  maxDurability?: number, sockets?: ValueRange, ethereal: boolean,
  properties: ReferenceProperty[], setBonuses: ReferenceSetBonus[],
  undescribed: number
}
```

A field marked `?` above is always written. It is null when the item has no such value. The texts are in the item language.

| Field | Meaning |
|---|---|
| `key` | the key of the item: `unique:<id>` or `set:<id>`, as in [`CatalogueMatch`](#collection) |
| `name`, `baseName`, `code`, `category`, `categoryLabel`, `tier`, `requiredClass`, `invWidth`, `invHeight` | as in [`DescribedItem`](#describeditem) |
| `quality`, `qualityLabel` | `unique` or `set`, and its label |
| `uniqueId` | the identifier of a unique. Null for a set item |
| `setItemId`, `setKey` | the identifier of a set item, and its set. Null for a unique |
| `levelReq` | the required level: the highest of the level of the item in its table, the level of its base and the levels of the skills it gives |
| `strengthReq`, `dexterityReq` | the required strength and dexterity |
| `defense` | the defense of the base, without the properties of the item, except `ethereal` |
| `oneHandDamage`, `twoHandDamage` | the damage of a weapon in one hand and in both hands, without the properties of the item, except `ethereal` |
| `throwDamage` | the damage of a thrown weapon, without the properties of the item, except `ethereal` |
| `maxDurability` | the maximum durability of the base, without the properties of the item, except `ethereal`. Null for an indestructible item and for a base without durability |
| `sockets` | the number of sockets that the properties of the item give. Null when they give none |
| `ethereal` | whether the item is always ethereal |
| `properties` | the lines of its properties, in the order of the game |
| `setBonuses` | the bonuses that come with other pieces of its set. `[]` for a unique |
| `undescribed` | the number of properties and of set bonuses that cannot be described from the tables |

A skill picked at random does not count in `levelReq`.

An item that is always ethereal has the values of an ethereal item:

- `strengthReq` and `dexterityReq` are 10 less;
- `defense`, `oneHandDamage`, `twoHandDamage` and `throwDamage` are half more than those of the base, rounded down;
- `maxDurability` is half that of the base, rounded down, plus 1.

When it is indestructible, its `maxDurability` stays null.

**`ValueRange`**: the two ends of a value.

| Field | Type | Meaning |
|---|---|---|
| `min` | integer | the lowest value |
| `max` | integer | the highest value. Equal to `min` when the value is fixed |

**`ReferenceProperty`**: a property line.

| Field | Type | Meaning |
|---|---|---|
| `text` | string | the line of the game, with its ranges: `+(60-70)% Enhanced Damage` |
| `min`, `max` | integer | the two ends of its range. Left out unless the line has exactly one range |

**`ReferenceSetBonus`**: bonuses that come together.

| Field | Type | Meaning |
|---|---|---|
| `pieces` | integer | the number of worn pieces of the set that the bonuses need, from 2 to 6. Left out in the two cases below |
| `full` | boolean | whether the bonuses need the full set |
| `own` | boolean | `true` for the bonuses of the item, `false` for those of its set |
| `lines` | string[] | the lines of the bonuses, in the order of the game, with their ranges |

`pieces` is left out in two cases:

- the bonuses need the full set;
- each line names the piece it needs.

The groups come in this order:

1. the bonuses of the item;
2. the partial bonuses of the set;
3. the bonuses of the full set.

### Import of the data

```ts
DataImportInspection  { exportedAt, applicationVersion, settings,
                        collections: ImportedCollection[],
                        favouriteLists: ImportedFavouriteList[],
                        histories: ImportedHistory[],
                        datedCollections: ImportedDatedCollection[],
                        trophies: ImportedTrophies[] }
ImportedCollection    { mode: GameMode, startedAt, found, current: CurrentCollection }
CurrentCollection     { state, startedAt, found }
ImportedFavouriteList { mode: GameMode, name, exists }
ImportedHistory       { history, exists }
ImportedDatedCollection { mode: GameMode, startedAt, currentStartedAt, currentUnreadable, alreadyTrophy,
                          currentWonAsTrophy, choiceRequired }
ImportedTrophies      { mode: GameMode, trophies, trophiesAdded }
DataImportResult      { settings, collections, favouriteLists, histories,
                        datedCollections: DatedImported[],
                        trophies: TrophiesImported[] }
DatedImported         { mode: GameMode, dated: DatedOutcome, setAside, wonAsTrophy }
TrophiesImported      { mode: GameMode, trophiesAdded }
```

**`DataImportInspection`**: the answer of `POST /api/data/import/inspect`. It compares what the zip of an export holds with the data folder ([`EF-DON-02`](../functional/functional-specification.md#ef-don-02), see [api.md](api.md#import-of-the-data)). Each list follows the order of the zip.

| Field | Type | Meaning |
|---|---|---|
| `exportedAt` | integer | when the export was written, in milliseconds since 1970 (UTC), from its manifest |
| `applicationVersion` | string | the version of the application that wrote it, from its manifest (`1.7.0`) |
| `settings` | boolean | the zip holds the settings |
| `collections` | `ImportedCollection[]` | the collections of the zip |
| `favouriteLists` | `ImportedFavouriteList[]` | the favourite lists of the zip |
| `histories` | `ImportedHistory[]` | the histories of the zip |
| `datedCollections` | `ImportedDatedCollection[]` | first, one entry per game mode that has a dated collection in the zip, in the order of the zip. Then one entry per game mode that has only trophies in the zip, when one of these trophies ends the dated collection in progress |
| `trophies` | `ImportedTrophies[]` | one entry per game mode that has a trophy file in the zip |

**`ImportedCollection`**: a collection of the zip, and the collection of the same mode in the data folder. The import replaces that one.

| Field | Type | Meaning |
|---|---|---|
| `mode` | `GameMode` | its game mode (`{ gameKind, hardcore }`) |
| `startedAt` | integer | when it was started, in milliseconds since 1970 (UTC) |
| `found` | integer | its finds among the entries of the catalogue of its mode, counted as `found` of `CollectionView` |
| `current` | `CurrentCollection` | the collection of that mode in the data folder |

**`CurrentCollection`**: the collection of a mode in the data folder, read from its file.

| Field | Type | Meaning |
|---|---|---|
| `state` | string | `notStarted`, `started` or `unreadable` |
| `startedAt` | integer or null | when it was started. Null unless `started` |
| `found` | integer or null | its finds, counted as `found` of `ImportedCollection`. Null unless `started` |

**`ImportedFavouriteList`**: a favourite list of the zip.

| Field | Type | Meaning |
|---|---|---|
| `mode` | `GameMode` | its game mode |
| `name` | string | its name: the name of its file without the extension |
| `exists` | boolean | the data folder holds a list of that file. The import replaces it |

**`ImportedHistory`**: a history of the zip.

| Field | Type | Meaning |
|---|---|---|
| `history` | string | `scans` (the history of the scans) or `backups` (the history of the backups) |
| `exists` | boolean | the data folder holds that history. The import replaces it |

**`ImportedDatedCollection`**: what a zip brings for the dated collection of a game mode. It compares the zip with the dated collection in progress of that mode and with its trophies. The zip brings its dated collection of that mode. Or it brings only trophies, when one of them ends the dated collection in progress.

| Field | Type | Meaning |
|---|---|---|
| `mode` | `GameMode` | its game mode |
| `startedAt` | integer or null | when the dated collection of the zip was started, in milliseconds since 1970 (UTC). Null when the zip holds no dated collection of that mode, only trophies. `currentWonAsTrophy` is then true |
| `currentStartedAt` | integer or null | when the dated collection in progress of that mode was started. Null when there is none, or when it cannot be read |
| `currentUnreadable` | boolean | the dated collection in progress of that mode cannot be read |
| `alreadyTrophy` | boolean | a trophy of that mode has its start date, in the data folder or in the zip. The import does not put it back. When the trophies of the data folder cannot be read, they count as none |
| `currentWonAsTrophy` | boolean | a trophy of the zip has the start date of the dated collection in progress of that mode. That dated collection was already won. The import sets it aside and ends it, without a choice |
| `choiceRequired` | boolean | another dated collection of that mode is in progress, readable or not. The import needs the choice of the user |

**`ImportedTrophies`**: the trophies a zip brings for a game mode, compared with those of the data folder. A mode has an entry here even when its trophies end no dated collection.

| Field | Type | Meaning |
|---|---|---|
| `mode` | `GameMode` | its game mode |
| `trophies` | integer | the number of trophies of the zip for that mode |
| `trophiesAdded` | integer | the number of these trophies that the import adds. A trophy is left out when the mode already has a trophy with its start date. When the trophies of the data folder cannot be read, they count as none. Every trophy of the zip then counts as added. The import itself is refused in that case |

**`DataImportResult`**: the answer of `POST /api/data/import`, what the import replaced.

| Field | Type | Meaning |
|---|---|---|
| `settings` | boolean | the settings were replaced |
| `collections` | integer | the collections replaced |
| `favouriteLists` | integer | the favourite lists written |
| `histories` | integer | the histories replaced |
| `datedCollections` | `DatedImported[]` | what became of each dated collection of the zip, in the order of the zip. Then one line for each mode where a trophy of the zip ended the dated collection in progress, when the zip holds no dated collection of that mode |
| `trophies` | `TrophiesImported[]` | one line per game mode that has a trophy file in the zip, in the order of the zip |

**`DatedImported`**: what an import did with the dated collections of a mode: the one of the zip, and the one in progress.

| Field | Type | Meaning |
|---|---|---|
| `mode` | `GameMode` | its game mode |
| `dated` | `DatedOutcome` | what became of the dated collection of the zip (see `DatedOutcome` above). `none` when the zip holds none of that mode |
| `setAside` | string or null | the full path of the set-aside file of the dated collection in progress. That file goes to `<data folder>\set-aside\YYYYMMDD\dated-collection-<suffix>-HHMMSS.json`. When that name was taken, the file ends with `-2`, `-3`… before `.json`. Null when no dated collection was replaced nor ended, or when it had no file |
| `wonAsTrophy` | boolean | a trophy of the zip has the start date of the dated collection in progress. That dated collection was already won. The import set it aside, then deleted it or replaced it with the one of the zip |

**`TrophiesImported`**: the trophies an import added to those of a game mode.

| Field | Type | Meaning |
|---|---|---|
| `mode` | `GameMode` | its game mode |
| `trophiesAdded` | integer | the number of trophies of the zip added to those of the mode. It is counted like `trophiesAdded` of `ImportedTrophies`. 0 when no trophy was new |

### Error

```ts
Error           { code, message, timestamp }
```

| Field | Meaning |
|---|---|
| `code` | an application code, or a code of the HTTP layer: [`ROUTE_NOT_FOUND`](api.md#route-not-found) (404), [`METHOD_NOT_ALLOWED`](api.md#method-not-allowed) (405, `Allow` header), [`MALFORMED_BODY`](api.md#malformed-body) (400), [`UNSUPPORTED_MEDIA_TYPE`](api.md#unsupported-media-type) (415, `Accept` header), [`MISSING_PARAMETER`](api.md#missing-parameter) (400), [`PAYLOAD_TOO_LARGE`](api.md#payload-too-large) (413, body over 2 MB) |
| `message` | in the interface language |
| `timestamp` | when it was answered: RFC 3339 UTC with milliseconds |

See [api.md](api.md#error-format) for the codes.
