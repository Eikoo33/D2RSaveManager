import { t, type Lang } from './i18n'
// Client of the API of the backend (relayed by Vite on /api).

export interface Status {
  /** version of the application (version of the Cargo workspace, such as 1.2.0) */
  version: string
  savesDir: string
  savesDirExists: boolean
  /** language of the interface */
  language: Lang
  /** language of the items (names, properties…) */
  itemLanguage: Lang
  gameRunning: boolean
  characterCount: number
  archivedCount: number
  itemCount: number
  scannedAt: number
  /** changes only when the save files change */
  revision: string
  /** STARTUP, SCHEDULED, MANUAL or CHANGE */
  lastScanTrigger: string | null
  /** minutes between two automatic scans, 0 = off */
  scanIntervalMinutes: number
  /** date of the next automatic scan (ms), 0 when it is off */
  nextScanAt: number
  /** regular expression (whatever the case) that recognises the mules by their name, empty = no mule */
  muleRegex: string
  /** continuous scan running (game launched): the saves written by the game are taken into account at once */
  liveScan?: boolean
  /**
   * mode shown: the one of the settings, even without any save (it is then missing from `gameModes`); lists, search and
   * counters only cover it
   */
  gameMode: GameMode
  /** modes that have saves */
  gameModes: GameMode[]
  /**
   * version of the settings (those of the backups included), one more at each change; starts at 1 again when the
   * backend restarts
   */
  settingsVersion: number
  /** finds of the collection of the mode shown not seen yet (0 when it is not started or is unreadable) */
  collectionNovelties: number
}

/** game kinds handled, in the order of release of the game (Classic is not one of them: its saves are ignored) */
export const GAME_KINDS = ['expansion', 'rotw'] as const
export type GameKind = (typeof GAME_KINDS)[number]

/** game mode: game kind and softcore / hardcore; the characters of two modes exchange nothing */
export interface GameMode {
  gameKind: GameKind
  hardcore: boolean
}

export interface Settings {
  /** saves folder in use */
  savesDir: string
  /** saves folder given at the start of the application: the backend ignores another one */
  savesDirImposed: boolean
  language: Lang
  itemLanguage: Lang
  scanIntervalMinutes: number
  muleRegex: string
  /** continuous scan while the game runs, in seconds, 0 = off */
  liveScanSeconds: number
  /** miscellaneous items (potions, tomes, scrolls, keys, ammunition, ears, quest items) listed, searched and counted */
  showMiscItems: boolean
  /**
   * dated collections in use (true by default); when they are off, the dated collection in progress is paused and
   * nothing is recorded in it
   */
  datedCollections: boolean
  /** most floating item cards open at the same time, at least 1; changed in settings.json only */
  maxFloatingCards: number
  /** level of the logs: this level and the more serious ones are written; can be changed without a restart */
  logLevel: LogLevel
  /** chosen mode (game kind), the one that the status shows (`Status.gameMode`) */
  gameKind: GameKind
  /** chosen mode: hardcore or not */
  hardcore: boolean
  /** locked mode: the backend refuses to change gameKind / hardcore, the header no longer shows their selectors */
  gameModeLocked: boolean
  /** opacity of the surfaces of the overlay above the game, in percent, from 10 to 100 */
  overlayOpacity: number
  /** the overlay starts with the game */
  overlayStartWithGame: boolean
  /** where the band and the panel of the overlay sit at the top of the screen */
  overlayPlace: OverlayPlace
  /** shortcut that opens and folds the overlay, in the only form that the backend accepts: `Ctrl+Alt+F5` */
  overlayShortcut: string
  /**
   * version of the settings returned; sent by a save of the settings, refused (SETTINGS_CHANGED) when they have changed
   * since
   */
  settingsVersion: number
}

/** places of the overlay on the top edge of the screen, from left to right */
export const OVERLAY_PLACES = ['left', 'centre', 'right'] as const
export type OverlayPlace = (typeof OVERLAY_PLACES)[number]

/** levels of the logs, from the most serious to the most detailed */
export const LOG_LEVELS = ['error', 'warn', 'info', 'debug'] as const
export type LogLevel = (typeof LOG_LEVELS)[number]

/** an event of the log; `time` is the local time, already formatted (2026-12-18 13:20:56.508) */
export interface LogEntry {
  time: string
  level: 'ERROR' | 'WARN' | 'INFO' | 'DEBUG'
  /** short category: scan, backup, git, move, http, server… */
  category: string
  message: string
  /** continuation lines of the event (output of a git command…), often empty */
  details: string[]
}

/** last lines of the log, from the oldest to the most recent, and existing categories */
export interface LogView {
  entries: LogEntry[]
  categories: string[]
}

/** most events of the log that one request gives, the limit of the route */
export const MAX_LOG_LINES = 1000

/** the two logs, each one written by its own process: the application, and the overlay above the game */
export const LOG_SOURCES = ['application', 'overlay'] as const
export type LogSource = (typeof LOG_SOURCES)[number]

/** filters of the log, each one optional: log read, minimum level, category, number of events (200 by default) */
export interface LogFilter {
  /** the log of the application by default */
  source?: LogSource
  level?: LogLevel
  category?: string
  /** from 1 to `MAX_LOG_LINES` */
  lines?: number
}

/** instant written as text by the backend: RFC 3339 UTC with three decimals (2026-01-01T10:15:30.120Z) */
export type ApiInstant = string

/** a scan of the saves (summary recorded in the history of the scans) */
export interface ScanRun {
  id: number
  startedAt: ApiInstant
  durationMs: number
  /** STARTUP, SCHEDULED, MANUAL, CHANGE or LIVE */
  triggerType: string
  savesDir: string
  changed: boolean
  writtenFiles: number
  removedFiles: number
  characterCount: number
  stashCount: number
  itemCount: number
  errorCount: number
  /** saves read again on the disk / taken from the parse cache */
  reparsedFiles: number
  cachedFiles: number
  /** the whole index was written again (another folder, another language, new version) */
  fullRewrite: boolean
  /** one line per file: NEW|MODIFIED|REWRITTEN|REMOVED|ERROR, tab, identifier [, tab, message] */
  details: string | null
}

/** a copy of the saves into the dated folders */
export interface BackupRun {
  id: number
  startedAt: ApiInstant
  durationMs: number
  /** STARTUP, GAME_START, GAME, GAME_STOP, DAILY or MANUAL */
  triggerType: string
  sourceDir: string
  /** dated folders filled, one per game mode (…/YYYYMMDD-ROTW); empty when no mode had files */
  targetDirs: string[]
  createdFolder: boolean
  copiedFiles: number
  unchangedFiles: number
  copiedBytes: number
  failedFiles: number
  /**
   * every cause of failure, `error` first; empty when `error` is null. At most 50 causes, then a last element “…”.
   * A run recorded before this list has its `error` alone, even when several files failed
   */
  failures: string[]
  /** relative paths copied, one per line (truncated) */
  copiedNames: string | null
  /** what stopped the run, or the first failure on a file */
  error: string | null
  /** git commit / push after the copy: NOTHING, COMMITTED, PUSHED, ERROR; null = option off */
  gitStatus: 'NOTHING' | 'COMMITTED' | 'PUSHED' | 'ERROR' | null
  /** short hash of the commit created, or null */
  gitCommit: string | null
  /** git error, or remark (no remote branch) */
  gitMessage: string | null
}

export interface BackupSettings {
  enabled: boolean
  /** target folder: each copy goes into <dir>/YYYYMMDD-<suffix of the mode> */
  dir: string
  onStartup: boolean
  /** while the game runs: at its launch, every N minutes and when it closes; 0 = none */
  gameIntervalMinutes: number
  /** HH:mm, empty = no daily copy */
  dailyTime: string
  /** after each copy: commit (and push) of the saves folder if it is in a git repository */
  git: boolean
  /** template of the commit message: {date}, {time}, {trigger} replaced; empty = default message */
  gitMessage: string
  /** private SSH key (no passphrase) of the push; empty = ssh configuration of the account running the application */
  gitSshKey: string
  /**
   * dated copies kept per game mode: after each successful copy, the oldest ones beyond this number are permanently
   * deleted; 0 = all kept
   */
  keptCopies: number
}

/** git repository that holds the saves folder */
export interface GitRepo {
  /** false when the git command is not found */
  gitFound: boolean
  /** root of the repository, or null when the folder is not in a repository */
  repo: string | null
  branch: string | null
  /** remote branch tracked (origin/main), null = no push */
  upstream: string | null
  error: string | null
}

export interface BackupOverview extends BackupSettings {
  /** default commit message, in the language of the interface (the one of a gitMessage sent empty) */
  defaultGitMessage: string
  running: boolean
  gameRunning: boolean
  /** next daily copy (ms), 0 = none */
  nextDailyAt: number
  /** next copy during the game (ms), 0 = none */
  nextGameAt: number
  /** last copy, or null */
  lastRun: BackupRun | null
  /** detected even when the git option is off */
  gitRepo: GitRepo
  /** version of the settings served (see `Settings.settingsVersion`) */
  settingsVersion: number
  /** true when the backup folder is set and exists on the disk */
  dirExists: boolean
}

/** page of a history (from the most recent to the oldest) */
export interface RunPage<T> {
  items: T[]
  /** total number of lines, all pages together */
  total: number
  page: number
  size: number
}

export function instantMs(v: ApiInstant): number {
  return Date.parse(v)
}

export interface FolderInfo {
  name: string
  label: string
  active: boolean
  /** characters of the folder in the mode shown */
  characterCount: number
  /** the folder holds characters or shared stashes of other modes: it cannot be deleted */
  holdsOtherModes: boolean
}

export interface CharacterInfo {
  id: string
  name: string
  folder: string
  archived: boolean
  classId: number
  className: string
  level: number
  hardcore: boolean
  dead: boolean
  ladder: boolean
  gameVersion: number
  gameVersionLabel: string
  /** game kind, null when the save could not be read (the character is then listed in every mode) */
  gameKind: GameKind | null
  saveVersion: number
  lastModified: number
  gold: number
  stashGold: number
  itemCount: number
  files: string[]
  error: string | null
  /** the character has a mercenary */
  hasMercenary: boolean
  /** the character has a Horadric Cube (in its inventory or its personal stash) */
  hasCube: boolean
  /**
   * the other folders that have a character of the same name, whatever the case ('': the active characters); empty when
   * the name is unique, and for the characters of a dated backup
   */
  homonymFolders: string[]
}

export interface DescribedItem {
  name: string
  baseName: string
  code: string
  category: string
  categoryLabel: string
  quality: string
  qualityLabel: string
  tier: 'normal' | 'exceptional' | 'elite' | null
  runeword: boolean
  ethereal: boolean
  identified: boolean
  itemLevel: number
  levelReq: number | null
  /** required strength and dexterity (ethereal and socketed items counted), null without a requirement */
  strengthReq: number | null
  dexterityReq: number | null
  /** only class that can wear the item (identifier like CharacterInfo.classId, name in the language of the items) */
  requiredClass: { id: number; name: string } | null
  defense: number | null
  durability: number | null
  maxDurability: number | null
  quantity: number | null
  sockets: number
  properties: string[]
  setBonuses: string[]
  socketed: DescribedItem[]
  /** set of the item (index of sets.txt) and identifier of the item in the set, null except for set items */
  setKey: string | null
  setItemId: number | null
  /** identifier of the unique in uniqueitems.txt, null except for unique items */
  uniqueId: number | null
  /** size in the inventory, in cells, null when unknown */
  invWidth: number | null
  invHeight: number | null
  /** image variant (charms, rings, amulets, jewels), null when the item has none */
  graphic: number | null
  /** equipment slots (1 to 12) of a character that accept the type of the item; empty when it cannot be worn */
  equipSlots: number[]
  /** statistic icons chosen by the backend, in their display order; missing when there is none */
  badges?: ItemStatBadge[]
  /** values that the game picked in a range when it made the item; missing when there is none */
  rolls?: RolledValue[]
}

/** value picked by the game in a range of its tables */
export interface RolledValue {
  /** list of the item that shows the value; `sockets`: the number of sockets of the item */
  place: 'properties' | 'setBonuses' | 'sockets'
  /** index of its line in this list, missing when no line shows it */
  line?: number
  /** value of the item without what its sockets add, null when the item does not have the property */
  value: number | null
  /** ends of the range; `max` is the best one, even in a negative range */
  min: number
  max: number
  inRange: boolean
  /** text of the value alone, only without `line` and never for `sockets` */
  text?: string
}

/** statistic shown by an icon in the lists of items */
export type BadgeStat =
  | 'fireResist'
  | 'coldResist'
  | 'lightningResist'
  | 'poisonResist'
  | 'allResist'
  | 'minDamage'
  | 'maxDamage'
  | 'enhancedDamage'
  | 'attackSpeed'
  | 'castRate'
  | 'life'
  | 'mana'
  | 'manaPerKill'
  | 'lifeLeech'
  | 'manaLeech'
  | 'runSpeed'
  | 'poisonDamage'
  | 'hitRecovery'
  | 'goldFind'
  | 'magicFind'
  | 'skillTab'

/** icon of a statistic of an item, independent of the language (the text stays the one of the property) */
export interface ItemStatBadge {
  stat: BadgeStat
  /** index in `DescribedItem.properties` of the original line, shown in the tooltip */
  property: number
  /** number shown */
  value: number
  /** end of a range (`value`-`max`), poison damage only */
  max?: number
  /** class of the skill tree (identifier like CharacterInfo.classId), skillTab only */
  classId?: number
  /** the line without the class in parentheses, skillTab only */
  text?: string
}

export interface SetOwner {
  itemId: string
  ownerType: string
  ownerId: string
  ownerName: string
  ownerClass: string | null
  folder: string
  archived: boolean
  location: string
  locationLabel: string
}

export interface SetMember {
  id: number
  name: string
  baseName: string
  code: string
  category: string
  categoryLabel: string
  owners: SetOwner[]
}

export interface UniqueInfo {
  id: number
  name: string
  baseName: string
  /** all the copies owned: active characters first */
  owners: SetOwner[]
}

/** copies of a runeword on one family of base (weapon, armour, helm, shield) */
export interface RunewordInfo {
  name: string
  /** key of the family of the base, the one of `DescribedItem.category` */
  category: string
  categoryLabel: string
  /** all the copies owned: active characters first */
  owners: SetOwner[]
}

export interface SetInfo {
  key: string
  name: string
  members: SetMember[]
}

/** cells of a grid taken by a hidden item (miscellaneous item not listed: potion, tome, key…) */
export interface OccupiedCells {
  location: string
  x: number
  y: number
  width: number
  height: number
}

/**
 * items of the inventory in one "only one per inventory" group of the game (carry1: Annihilus, Hellfire Torch, Gheed's
 * Fortune, "Renewed" charms…), when it has several: `ItemRecord.id` of the same answer
 */
export interface CarryConflict {
  itemIds: string[]
}

export interface ItemRecord {
  id: string
  item: DescribedItem
  ownerType: 'character' | 'stash'
  ownerId: string
  ownerName: string
  ownerClass: string | null
  /** class identifier of the owner (`CharacterInfo.classId`); null for a shared stash */
  ownerClassId: number | null
  folder: string
  archived: boolean
  location: string
  locationLabel: string
  x: number
  y: number
  /** fingerprint of the item (16 hexadecimal digits, without the bits of the position): guard of the move */
  contentHash: string
  /** compact item of the game (runes, gems, potions, scrolls, quest items…), without a game identifier */
  compact: boolean
  /** its game identifier is held by several items (duplicated item) */
  duplicateId: boolean
}

/** copies that the player does not need, and stored copies better than a worn one (`GET /api/spare`) */
export interface SpareItems {
  /** a worn copy has one row for each better copy that no other one beats; of several equal ones, only the first */
  better: { worn: ItemRecord; stored: ItemRecord }[]
  /**
   * `kept`: the kept copy that makes `copy` spare; `cells`: the cells that `copy` takes, 0 for a copy worn by a mule
   */
  spare: { copy: ItemRecord; kept: ItemRecord; cells: number }[]
  /** cells that all the spare copies take */
  cells: number
}

/** sheet of a character (`GET /api/character`) */
export interface CharacterDetail {
  character: CharacterInfo
  items: ItemRecord[]
  hiddenCells: OccupiedCells[]
  /**
   * hidden items of the inventory, of the personal stash, of the cube and of the equipment (quiver): for the layouts
   * only (drawn, chosen, moved), never listed nor counted; the cells of those of the grids are also in `hiddenCells`.
   * Empty when the setting `showMiscItems` lists them
   */
  hiddenItems: ItemRecord[]
  inventoryCarryConflicts: CarryConflict[]
  /** weapon set in hand at the last save: 1 (tab I of the game, slots 4 and 5) or 2 (tab II, slots 11 and 12) */
  weaponSetInHand: number
  stats: CharacterStats
  /** missing without a mercenary of known type and experience */
  mercenaryStats: MercenaryStats | null
  /** identity of the mercenary; missing without a mercenary, or for a type unknown to `hireling.txt` */
  mercenary: MercenaryInfo | null
  /** experience of the character; its level is `character.level` */
  experience: CharacterExperience | null
  /** quests and waypoints, the 5 acts in order; empty when the sections of the save are unreadable */
  quests: QuestAct[]
  /** skill trees of the class and skills given by the items: Skills tab of the sheet */
  skills: SkillTrees
  /**
   * auras of the items and of the mercenary that act on the character or on its mercenary, sorted by origin; [] when
   * there is none. The aura of the character itself is the one of its right button (`CharacterStats.skillButtons`)
   */
  auras: AuraOption[]
}

/** where an aura comes from: a skill of the character, one of its items, its mercenary, an item of its mercenary */
export type AuraOrigin = 'own' | 'item' | 'mercenary' | 'mercenaryItem'

/** aura that the user can make count in the values with the skills */
export interface AuraOption {
  /** `<origin>:<skillId>`, its name in a choice (`auraChoice.ts`) */
  key: string
  skillId: number
  /** name of the skill, in the language of the items */
  name: string
  origin: Exclude<AuraOrigin, 'own'>
  /** level with each weapon set of the character (I, II), null for a set without the aura; at least one is known */
  levels: (number | null)[]
  /** items that give the aura, each one once; [] for `mercenary` */
  sources: AuraSource[]
  /** items that only raise its level, each one once; [] for `item` and `mercenaryItem` */
  levelSources: AuraSource[]
  /** it has an effect on the character */
  reachesCharacter: boolean
  /** it has an effect on its mercenary */
  reachesMercenary: boolean
}

/** item, or bonuses of a whole set, that gives an aura or raises its level */
export interface AuraSource {
  /** name of the item or of the set, in the language of the items */
  name: string
  /** `ItemRecord.id` of the item; null for a set */
  itemId: string | null
  /** equipment slot of the item, 1 to 12 (`ItemRecord.x` of a worn item); null for a charm and for a set */
  slot: number | null
}

/** skills of a character: the three trees of its class, then the skills of the items outside its class */
export interface SkillTrees {
  /** the three trees, in the order of the game */
  trees: SkillTree[]
  /** skills given by the items outside the class, whose level is not zero with one of the weapon sets */
  itemSkills: ItemSkillLine[]
  /** skill bonuses of the active items, per weapon set (I, II), sorted by the backend: summary of the tab */
  bonuses: [SkillBonus[], SkillBonus[]]
}

/**
 * skill bonus of a source: all the skills, those of the class, of a tree, of one skill of the class, of any skill
 * (`otherSkill`) or those of a damage element (`elementSkills`, "+1 to Fire Skills": the statistic `item_elemskill` of
 * the game)
 */
export interface SkillBonus {
  kind: 'allSkills' | 'classSkills' | 'tree' | 'skill' | 'otherSkill' | 'elementSkills' | 'aura'
  /** levels added, never 0; aura: its level */
  value: number
  /**
   * name of the tree (tree) or of the skill (skill, otherSkill, aura), or text of the game without the value
   * (elementSkills: "to Fire Skills"), in the language of the items; null otherwise
   */
  target: string | null
  /** source, named like a line `SourceLine`: item, own bonus of a set item, complete set */
  source: 'item' | 'ownSetBonus' | 'setBonus'
  name: string
  /** setBonus only: number of pieces worn */
  pieces: number | null
  /** `ItemRecord.id` of the item (item, ownSetBonus); null for a complete set */
  itemId: string | null
}

/** a skill tree: its name (language of the interface) and its skills, placed in its grid of 6 × 3 */
export interface SkillTree {
  name: string
  skills: SkillCell[]
}

/** a skill of a tree */
export interface SkillCell {
  id: number
  /** name, in the language of the interface */
  name: string
  /** key of its icon (`skillIcon`) */
  icon: string
  /** row (1 to 6) and column (1 to 3) of the tree */
  row: number
  column: number
  requiredLevel: number
  /** ids of the prerequisite skills, of the same tree */
  requires: number[]
  /** points spent */
  base: number
  /** level with items, per weapon set (I, II) */
  levels: [number, number]
  /** what this level is made of, per weapon set; starts with a `base` line when `base` > 0 */
  sources: [SourceLine[], SourceLine[]]
  /** element of the damage of the skill, null when it deals neither elemental nor magic damage */
  element: SkillElement | null
}

/** element of the damage of a skill (class `damage <element>` of `style.css`, key `skills.element.<element>`) */
export type SkillElement = 'fire' | 'cold' | 'lightning' | 'poison' | 'magic'

/**
 * skill given by the items outside the class, or aura given by an item (`aura`): the same skill can appear twice, skill
 * then aura (lines sorted by id)
 */
export interface ItemSkillLine {
  id: number
  name: string
  icon: string
  /**
   * aura given by an item (statistic `item_aura`): its level is the one written on the item, which no skill bonus
   * raises
   */
  aura: boolean
  levels: [number, number]
  sources: [SourceLine[], SourceLine[]]
  /** element of the damage, like `SkillCell.element` */
  element: SkillElement | null
}

/** quests and waypoints of an act: Quests and waypoints tab of the sheet */
export interface QuestAct {
  /** 1 to 5 */
  act: number
  quests: QuestLine[]
  waypoints: WaypointLine[]
}

/** a quest and its state in each difficulty */
export interface QuestLine {
  /** stable key `a1q1` … `a5q6`, order of the save */
  id: string
  /** name in the language of the interface */
  name: string
  /** Normal, Nightmare, Hell */
  difficulties: QuestStatus[]
}

export interface QuestStatus {
  state: 'done' | 'started' | 'notStarted'
  /** reward not taken yet, null when there is none */
  reward: 'pending' | 'imbue' | 'socket' | 'scroll' | 'personalize' | null
}

/** a waypoint, and whether it is activated in each difficulty (Normal, Nightmare, Hell) */
export interface WaypointLine {
  name: string
  active: boolean[]
}

/** experience of the character: progress bar towards the next level of the Character tab */
export interface CharacterExperience {
  experience: number
  /** experience at the start of the current level */
  levelExperience: number
  /** experience of the next level; null at the maximum level (99) */
  nextLevelExperience: number | null
}

/**
 * aura given by the items of the mercenary ("Level 12 Conviction Aura When Equipped" of Infinity…); the same aura given
 * by several items adds up their levels
 */
export interface MercenaryAura {
  /** identifier independent of the language (column `skill` of skills.txt), for its icon */
  skill: string
  /** name of the aura, in the language of the items */
  name: string
  /** element of its damage, like `SkillCell.element`; null without elemental or magic damage */
  element: SkillElement | null
  /** sum of the levels given by the items */
  level: number
  /** one `item` line per item that gives it (name, `itemId`, level), whose sum gives `level` */
  sources: SourceLine[]
}

/** identity and experience of the mercenary, texts in the language of the interface */
export interface MercenaryInfo {
  name: string
  /** type: Rogue Scout, Desert Mercenary, Iron Wolf, Barbarian… */
  kind: string
  /** act where it is hired, 1 to 5 */
  act: number
  /** difficulty where it is hired: 1 normal, 2 nightmare, 3 hell */
  difficulty: number
  /** variant: name of its first skill (Prayer, Holy Freeze…), empty when there is none */
  variant: string
  /**
   * skill of the variant, identifier independent of the language (column `skill` of skills.txt: Prayer, Holy Freeze,
   * Cold Arrow…), empty when there is none; gives its icon
   */
  variantSkill: string
  /** base level of the skill of the variant, without items; 0 without a skill of the variant */
  variantSkillLevel: number
  /** level of the skill of the variant with the items of the mercenary (+ all skills…); 0 without a skill */
  variantSkillLevelWithItems: number
  /**
   * detail by source of the level with items: the base, then the items and the set bonuses, whose sum gives
   * `variantSkillLevelWithItems`; [] without a skill of the variant
   */
  variantSkillLevelSources: SourceLine[]
  /** auras given by the items worn (not the one of the variant), sorted by identifier; [] when there is none */
  auras: MercenaryAura[]
  dead: boolean
  level: number
  experience: number
  /** experience at the start of the current level */
  levelExperience: number
  /** experience of the next level; null at the maximum level */
  nextLevelExperience: number | null
}

/** statistics of a wearer, base ones or with its items */
export interface StatValues {
  strength: number
  dexterity: number
  /** null for the mercenary */
  vitality: number | null
  energy: number | null
  life: number
  mana: number | null
  stamina: number | null
  /** [normal, nightmare, hell], capped */
  resistances: { fire: number[]; cold: number[]; lightning: number[]; poison: number[] }
  maxResistances: { fire: number; cold: number; lightning: number; poison: number }
  attackSpeed: number
  castRate: number
  hitRecovery: number
  runWalk: number
  blockRate: number
  magicFind: number
  goldFind: number
  damageReduced: number
  damageReducedPercent: number
  magicDamageReduced: number
}

export interface CharacterStats {
  unusedStatPoints: number
  unusedSkillPoints: number
  base: StatValues
  /** [weapon set I, weapon set II] */
  equipped: StatValues[]
  /** detail of the values with items, parallel to `equipped` */
  equippedSources: StatBreakdown[]
  /**
   * unusable items, parallel to `equipped`: ids (`ItemRecord.id`) of the items worn and of the charms of the inventory
   * not counted with this weapon set, because their requirements are not met (red background, as in the game)
   */
  unusableItems: string[][]
  /** defence, attack rating and damage of each weapon set, always two: I, II */
  defense: DetailedValue[]
  attackRating: DetailedValue[]
  /** null: a usable weapon in each hand, whose damage is in `twoWeapons`, or a save that could not be read */
  damage: (DamageLine[] | null)[]
  /** advanced statistics, always two lists: weapon set I, weapon set II */
  advanced: AdvancedStatLine[][]
  /** values that the skills change (`StatsWithSkills`), parallel to `equipped`; null: none with this weapon set */
  withSkills: (StatsWithSkills | null)[]
  /**
   * chances of critical strike and of pierce of the passive skills, with those of the items, always two lists: weapon
   * set I, weapon set II
   */
  passiveChances: PassiveChance[][]
  /** passive skills whose effect no other value shows, always two lists: weapon set I, weapon set II */
  passiveSkills: PassiveSkill[][]
  /**
   * weapon of the right hand then of the left one, parallel to `equipped`; null for a weapon set without two usable
   * weapons, absent when neither weapon set has them
   */
  twoWeapons?: (WeaponStats[] | null)[]
  /** skills with a duration that can be active, always two lists: weapon set shown I, II */
  timedSkills: TimedSkillOption[][]
  /** skills with a duration that the items of the mercenary cast; they change its values only. Empty without one */
  mercenaryTimedSkills: TimedSkillOption[]
  /** skills of the two buttons, parallel to `equipped`; null: a save that could not be read */
  skillButtons: (SkillButtons | null)[]
}

/** item that casts a skill by itself, or that holds charges of it */
export interface SkillItem {
  /** in the language of the items */
  name: string
  /** what makes the item cast the skill; `charges`: the player casts it */
  trigger: 'attack' | 'striking' | 'kill' | 'struck' | 'charges'
  /** in percent, null for charges */
  chance: number | null
}

/** skill with a duration that the user can make active, such as Battle Orders */
export interface TimedSkillOption {
  /** its name in a choice (`timedSkillChoice.ts`), unique in the list: `60` for the skill of the character, `60i` for
   *  the one of an item */
  id: string
  /** `*Id` of skills.txt; two options share it when the character has the skill and an item gives it too */
  skillId: number
  /** in the language of the items */
  name: string
  /** key of its icon, like `SkillCell.icon` */
  icon: string
  /** level with the items of `weaponSet` */
  level: number
  /** item that casts the skill or that holds charges of it; null: the skill of the character */
  item: SkillItem | null
  /** weapon set that gives the highest level (1 or 2); the one shown when both give the same */
  weaponSet: number
  /** it changes the values of the mercenary too */
  reachesMercenary: boolean
  /** `id` of the skills of the list that cannot be active with it */
  excludes: string[]
  /** group of its state (`group` of states.txt), which names the skills that exclude each other; null without one */
  group: number | null
  /** `id` of the skill of the list that gives the shape it asks for, null when it asks for none */
  asksFor: string | null
  /** the request names it */
  chosen: boolean
  /** it counts: a chosen skill does not without its shape, nor after a chosen skill that excludes it */
  active: boolean
}

/** chance that a passive skill of a character gives, with what its items add to it */
export interface PassiveChance {
  /** a list can hold a kind twice: one chance per weapon */
  kind: 'criticalStrike' | 'thrownCriticalStrike' | 'pierce'
  /** whole chance, in percent */
  value: number
  /** text of the game, in the language of the items */
  text: string
  /** at least one; a roll only counts when the ones before it failed */
  rolls: ChanceRoll[]
  /**
   * weapon whose hits have this chance, only when the chances of the two weapons differ: one line per weapon, the one
   * of the right hand first
   */
  weapon?: Pick<WeaponStats, 'name' | 'itemId'>
}

/** roll of a chance */
export interface ChanceRoll {
  /** chance of this roll alone, in percent */
  chance: number
  /** what it adds to the whole chance: the values of the rolls add up to it */
  value: number
  /** at least one; they add up to `chance` */
  sources: SourceLine[]
}

/** what a passive skill gives and no other value shows; texts of the game, in the language of the items */
export interface PassiveSkill {
  /** `*Id` of skills.txt */
  skillId: number
  name: string
  /** with the items of the weapon set */
  level: number
  /** at least one */
  lines: string[]
}

/** skills of the two buttons of a character with a weapon set */
export interface SkillButtons {
  /** skills that the character can put on a button; the passive skills are not there */
  usable: UsableSkill[]
  left: SkillButton
  /** when its skill is an aura, it is the active aura of the character itself with this weapon set */
  right: SkillButton
  /** active auras of the items of the character that deal a damage around it; [] when there is none */
  auras: ItemAura[]
}

/** aura that an item gives to the character, with the damage that it deals around it */
export interface ItemAura {
  /** `*Id` of skills.txt */
  skillId: number
  /** in the language of the items */
  name: string
  /** key of its icon, like `SkillCell.icon` */
  icon: string
  /** with the weapon set */
  level: number
  values: SkillValues
}

/** skill that a character can put on a button */
export interface UsableSkill {
  /** `*Id` of skills.txt; 0: Attack */
  id: number
  /** in the language of the items */
  name: string
  /** key of its icon, like `SkillCell.icon` */
  icon: string
  element: SkillElement | null
  /** points invested in it */
  base: number
  /** with the items of the weapon set; null for Attack and the throws, which have none */
  level: number | null
  /** null for a skill that is not of the class */
  cell: TreePlace | null
  aura: boolean
  /** buttons that accept it, at least one */
  buttons: { left: boolean; right: boolean }
}

/** place of a skill in the skill trees of its class */
export interface TreePlace {
  /** 1 to 3: index in `SkillTrees.trees` plus 1 */
  tree: number
  /** 1 to 6 */
  row: number
  /** 1 to 3 */
  column: number
}

/** shape of a Druid */
export type Shape = 'werewolf' | 'werebear'

/** skill that a button holds, and its values */
export interface SkillButton {
  /** among those of `SkillButtons.usable` */
  skillId: number
  /** skill that the button holds without a choice of the user */
  savedSkillId: number
  /** level that the values count: the one of `usable`, raised by an active Battle Command; null like it */
  level: number | null
  /** shapes in which the character can use the skill, the default one first; [] for a skill that asks for none */
  shapes: Shape[]
  /** shape of the values; null when `shapes` is empty */
  shape: Shape | null
  /** whether the damage of Holy Shield counts; null for a skill other than Smite, or without Holy Shield in `timedSkills` */
  holyShield: boolean | null
  values: SkillValues
}

/** values of a skill, the passive skills, the auras and the active skills included; a field without a value is [] or null */
export interface SkillValues {
  /**
   * hits: with a weapon, bare hands, the shield or a kick; spell; damagePerSecond: a spell whose damage lasts;
   * otherWeapon: the weapon that it asks for is not held; none: no damage, or a calculation that is not known
   */
  kind: 'hits' | 'spell' | 'damagePerSecond' | 'otherWeapon' | 'none'
  /** hits only: one element per weapon used, the right hand first */
  hits: SkillHit[]
  /** hits only: part of the physical damage dealt as another type; `hits` holds the damage before this change */
  converted: ConvertedPart | null
  /** hits only: damage of the skill itself, of any type; not added up with `hits` */
  ownDamage: DamageLine | null
  /** spell: its damage, one line per type; damagePerSecond: what it also deals at once */
  damage: DamageLine[]
  /** damagePerSecond only: average damage per second */
  perSecond: DamageLine | null
}

/** values of a skill with a weapon, bare hands, the shield or a kick */
export interface SkillHit {
  /** weapon, shield or boots, in the language of the items; null with bare hands, and for a kick without boots */
  name: string | null
  /** its `ItemRecord.id` */
  itemId: string | null
  /** null when the game shows none (Smite) */
  attackRating: ValueWithSkills | null
  /** null when a part of it is not known: the attack rating is then alone */
  damage: DamageLine[] | null
}

/** part of the physical damage that a skill deals as another type */
export interface ConvertedPart {
  kind: Exclude<DamageKind, 'physical'>
  /** 1 to 100 */
  percent: number
}

/** value with the items, the passive skills, the auras and the active skills; `sources` add up to `value` */
export interface ValueWithSkills {
  value: number
  sources: SourceLine[]
}

/**
 * values of a wearer that its passive skills, the auras and the active skills with a duration change; null for a value
 * that none changes
 */
export interface StatsWithSkills {
  /** only an active skill changes the life and the mana */
  life: ValueWithSkills | null
  /** always null for a mercenary, like the stamina */
  mana: ValueWithSkills | null
  stamina: ValueWithSkills | null
  /** [normal, nightmare, hell] */
  resistances: Record<'fire' | 'cold' | 'lightning' | 'poison', ValueWithSkills[] | null>
  /** only an aura raises a maximum */
  maxResistances: Record<'fire' | 'cold' | 'lightning' | 'poison', ValueWithSkills | null>
  defense: ValueWithSkills | null
  attackRating: ValueWithSkills | null
  damage: DamageLine[] | null
  /** only the lines changed or added, in the order of the game */
  advanced: AdvancedStatLine[]
}

/** values of a wearer (character or mercenary) with one of the two weapons it holds */
export interface WeaponStats {
  /** name of the weapon, in the language of the items */
  name: string
  /** its `ItemRecord.id` */
  itemId: string
  attackRating: DetailedValue
  damage: DamageLine[]
  /** null: no skill changes a value */
  withSkills: Pick<StatsWithSkills, 'attackRating' | 'damage'> | null
}

/** values of a mercenary with one of its two weapons; `withSkills` has one element per weapon set of the character */
export interface MercenaryWeaponStats extends Omit<WeaponStats, 'withSkills'> {
  withSkills: WeaponStats['withSkills'][]
}

/** `level`: for the requirements of its items */
export interface MercenaryStats {
  level: number
  base: StatValues
  equipped: StatValues
  equippedSources: StatBreakdown
  defense: DetailedValue
  attackRating: DetailedValue
  /**
   * damage with items, one type per line and only those that are not zero, in the order physical, fire, cold,
   * lightning, poison; [] without damage; null: a usable weapon in each hand, whose damage is in `twoWeapons`
   */
  damage: DamageLine[] | null
  /** ids (`ItemRecord.id`) of the items of the mercenary not counted, because their requirements are not met */
  unusableItems: string[]
  /** advanced statistics; [] when its items give none */
  advanced: AdvancedStatLine[]
  /**
   * values that its passive skill (Iron Skin of a Barbarian), the auras and the active skills of the character change,
   * one element per weapon set of the character (I, II), whose auras depend on it; null: they change none. The skills
   * that it casts do not count
   */
  withSkills: (StatsWithSkills | null)[]
  /** weapon of the right hand then of the left one (a single weapon set); absent without two usable weapons */
  twoWeapons?: MercenaryWeaponStats[]
  /** its skills, the values of its attack skill and those of its aura */
  skills: MercenarySkills
}

/** skills of a mercenary, and the values of those that are shown */
export interface MercenarySkills {
  /** every skill of its type, those without a value included */
  usable: MercenarySkill[]
  attack: MercenaryAttack
  /** its aura, always active; null for a mercenary without one */
  aura: MercenaryAuraSkill | null
}

/** skill of a mercenary; its fields are those of `UsableSkill`, except these */
export interface MercenarySkill extends Pick<UsableSkill, 'id' | 'name' | 'icon' | 'element'> {
  /** at the level of the mercenary, without its items: not a number of points */
  base: number
  /** with its items */
  level: number
  /** its aura: never the skill of `MercenaryAttack` */
  aura: boolean
}

/** attack skill of a mercenary; the save holds no choice for it */
export interface MercenaryAttack {
  /** among those of `MercenarySkills.usable` that are not an aura */
  skillId: number
  /** skill without a choice of the user */
  defaultSkillId: number
  /** level that the values count: the one of `usable`, raised by an active Battle Command of the character */
  level: number
  /** one element per weapon set of the character (I, II), whose auras depend on it */
  values: SkillValues[]
}

export interface MercenaryAuraSkill {
  /** among those of `MercenarySkills.usable` */
  skillId: number
  /** like the one of `MercenaryAttack` */
  level: number
  /** what it deals around the mercenary, whether it counts in the statistics or not */
  values: SkillValues
}

/**
 * damage type, in the order of the screen of the game; magic: of a skill of the buttons only, the magic damage of the
 * items does not count
 */
export type DamageKind = 'physical' | 'fire' | 'cold' | 'lightning' | 'poison' | 'magic'

/** damage of a type: minimum, maximum and their detail by source */
export type DamageLine = {
  min: number
  max: number
  /** lines whose `min` and `max` add up to `min` and `max` */
  sources: DamageSourceLine[]
} & (
  | {
      kind: 'poison'
      /** duration, in whole seconds */
      seconds: number
      /** only for less than a second, `seconds` being 0: duration in tenths of a second */
      tenths?: number
    }
  | { kind: Exclude<DamageKind, 'poison'>; seconds: null }
)

/** kind of a line of the detail of the damage */
export type DamageSourceKind =
  | 'base'
  | 'item'
  | 'ownSetBonus'
  | 'setBonus'
  | 'percent'
  | 'strength'
  | 'dexterity'
  | 'skill'
  | 'synergy'

/** share of a source in the damage of a type: its minimum and its maximum */
export interface DamageSourceLine {
  kind: DamageSourceKind
  /**
   * name of the item (item, ownSetBonus), of the set (setBonus) or of the skill (skill, synergy), in the language of
   * the items; null otherwise
   */
  name: string | null
  /** setBonus only: number of pieces worn */
  pieces: number | null
  /** skill only: level of the skill with the items */
  level?: number
  /** synergy only: points invested in the skill, without the items */
  points?: number
  /** aura only: where it comes from */
  origin?: AuraOrigin
  /** `ItemRecord.id` of the item (item, ownSetBonus); null otherwise */
  itemId: string | null
  min: number
  max: number
}

/** kind of a line of the detail of a value */
export type SourceKind =
  | 'base'
  | 'quest'
  | 'item'
  | 'ownSetBonus'
  | 'setBonus'
  | 'skill'
  | 'percent'
  | 'dexterity'
  | 'penalty'
  | 'cap'

/** share of a source in a value; the lines of a statistic add up to its value with items */
export interface SourceLine {
  kind: SourceKind
  /**
   * name of the item (item, ownSetBonus), of the set (setBonus) or of the skill (skill), in the language of the items;
   * null otherwise
   */
  name: string | null
  /** setBonus only: number of pieces worn */
  pieces: number | null
  /** skill only: level of the skill with the items */
  level?: number
  /** aura only: where it comes from */
  origin?: AuraOrigin
  /** bonus of an aura that is not active only: points invested in the aura, without the items */
  passiveAuraPoints?: number
  /** `ItemRecord.id` of the item (item, ownSetBonus); null otherwise */
  itemId: string | null
  value: number
}

/** value of a wearer (defence, attack rating), without and with items; `sources` add up to `withItems` */
export interface DetailedValue {
  base: number
  withItems: number
  sources: SourceLine[]
}

/**
 * Line of the advanced statistics; `stat` and `layer` together identify it in its list. The Advanced Stats screen of
 * the game does not list the auras, the chances to cast nor the reanimations: the application adds these lines.
 */
export interface AdvancedStatLine {
  /** name of the statistic in `itemstatcost.txt`, the same in every language */
  stat: string
  /** parameter of the statistic (skill of an aura…), 0 without parameter */
  layer: number
  /** complete text of the game, in the language of the items */
  text: string
  value: number
  /** false: the text shows no number, and neither do its sources */
  numbered: boolean
  /** lines that add up to `value` */
  sources: SourceLine[]
}

/** detail by source of each value with items; [] for a missing value */
export interface StatBreakdown {
  strength: SourceLine[]
  dexterity: SourceLine[]
  vitality: SourceLine[]
  energy: SourceLine[]
  life: SourceLine[]
  mana: SourceLine[]
  stamina: SourceLine[]
  /** [normal, nightmare, hell] */
  resistances: { fire: SourceLine[][]; cold: SourceLine[][]; lightning: SourceLine[][]; poison: SourceLine[][] }
  attackSpeed: SourceLine[]
  castRate: SourceLine[]
  hitRecovery: SourceLine[]
  runWalk: SourceLine[]
  blockRate: SourceLine[]
  magicFind: SourceLine[]
  goldFind: SourceLine[]
  damageReduced: SourceLine[]
  damageReducedPercent: SourceLine[]
  magicDamageReduced: SourceLine[]
}

export interface Facet {
  key: string
  label: string
  count: number
}

/**
 * line of results: an item, or all the copies of one unique / set item / runeword (the latter by family of base:
 * weapon, armour, helm, shield)
 */
export interface ItemGroup {
  /** opaque key: `unique:<id>`, `set:<id>`, `runeword:<normalised name>:<family>` or `item:<id>` */
  key: string
  /**
   * key of its entry in the catalogue (`CatalogueMatch.key`), whatever the language of the items; null when the
   * catalogue of the kind of game shown does not hold the item
   */
  catalogueKey: string | null
  items: ItemRecord[]
}

export interface ItemPage {
  /** number of items */
  total: number
  /** number of lines (copies of one unique / set item / runeword grouped) */
  entryTotal: number
  page: number
  size: number
  entries: ItemGroup[]
  categories: Facet[]
  qualities: Facet[]
  owners: Facet[]
  /** base types of the chosen categories (small / large / grand charm…), empty without a category */
  codes?: Facet[]
}

/** detail of a shared stash (`GET /api/stash`) */
export interface StashDetail {
  /** items listed */
  items: ItemRecord[]
  /** cells of the normal tabs taken by the hidden items */
  hiddenCells: OccupiedCells[]
  /** hidden items of the normal tabs: for the layouts only, never listed nor counted */
  hiddenItems: ItemRecord[]
}

export interface StashInfo {
  id: string
  name: string
  file: string
  /** game kind, read in the name of the file (ModernSharedStash…: Reign of the Warlock, SharedStash…: Expansion) */
  gameKind: GameKind
  /** hardcore stash ("HardCore" in the name of the file) */
  hardcore: boolean
  lastModified: number
  tabCount: number
  itemCount: number
  error: string | null
  /** normal tabs, empty ones included */
  normalTabs: number
  /** modern stash: Runes, Gems and Materials tabs */
  materialsTab: boolean
  /** total gold of the tabs of the shared stash */
  gold: number
  /** number of runes (stacks counted by quantity) */
  runes: number
  /** number of gems (stacks counted by quantity) */
  gems: number
  /** number of materials: keys, organs, essences… (stacks counted by quantity) */
  materials: number
  /** number of unique items */
  uniques: number
  /** number of set items */
  sets: number
  /** number of runewords */
  runewords: number
}

export interface CharacterRef {
  folder: string
  name: string
}

export interface MoveResult {
  name: string
  from: string
  to: string
  files: string[]
}

/** destination of an item move: owner (id of a character or of a stash), place, slot, cell */
export interface MoveDestination {
  owner: string
  /** key of the place: inventory, stash, cube, equipped, mercenary, stash-tab-<n> */
  place: string
  /** equipment slot 1 to 12, for equipped and mercenary only */
  slot?: number
  /** chosen cell; missing: first free cell */
  cell?: { x: number; y: number }
}

/** warning of the preview of a move, in this order: does not prevent the backend from moving */
export interface MoveWarning {
  kind: 'class' | 'level' | 'strength' | 'dexterity'
  /** in the language of the interface */
  message: string
  required: number
  /** effective value of the character (strength or dexterity: with the bonuses of its equipment) */
  actual: number
  /** base strength or dexterity (without bonuses), shown in the message; `null` for the class and the level */
  base: number | null
}

/** preview (or result) of an item move: place of arrival and fingerprint of the item */
export interface MovePreview {
  location: string
  locationLabel: string
  x: number
  y: number
  contentHash: string
  warnings: MoveWarning[]
}

/** item of the preview of a series: cell (grid) or slot (doll) chosen, otherwise the backend places it */
export interface MoveSeriesItem {
  itemId: string
  cell?: { x: number; y: number }
  slot?: number
}

/** answer of the preview of a series, item by item in the order given: accepted preview, or refusal */
export interface MoveSeriesPreview {
  items: { itemId: string; preview: MovePreview | null; error: { code: string; message: string } | null }[]
}

/**
 * key of a reference of the buffer, given by its view and sent back to remove it:
 * `<folder>/<file>|<list>|<start>-<end>|<identifier>|<fingerprint>`
 */
export type BufferReference = string

/** item of the buffer found again in its save, where it is now */
export interface BufferedItem {
  reference: BufferReference
  /** name of the item, in the language of the items when it was added */
  name: string
  /** `ItemRecord.id` of the item, where it is now */
  itemId: string
  ownerId: string
  /** "" = active */
  folder: string
  location: string
  /** in the language of the interface */
  locationLabel: string
  x: number
  y: number
  /** size of the item in cells of the inventory, like `DescribedItem.invWidth` / `invHeight` */
  invWidth: number
  invHeight: number
  /** equipment slots that accept the item, like `DescribedItem.equipSlots` */
  equipSlots: number[]
  /** fingerprint of the item, to give to the move */
  contentHash: string
  /** duplicated game identifier, like `ItemRecord.duplicateId` */
  duplicateId: boolean
  /** the item described, like `ItemRecord.item` */
  item: DescribedItem
}

/** reference removed from the buffer by this reading: item gone or changed */
export interface RemovedBufferItem {
  name: string
  reason: 'missing' | 'modified'
  /** the reason, in the language of the interface, without the name of the item */
  message: string
}

/** reference kept without a check: its save cannot be read */
export interface UnverifiedBufferItem {
  reference: BufferReference
  name: string
  /** unreadable `<folder>/<file>` */
  file: string
}

/** move buffer, each reference searched again in the saves */
export interface BufferView {
  entries: BufferedItem[]
  removed: RemovedBufferItem[]
  unverified: UnverifiedBufferItem[]
}

/**
 * item of a favourite list: the image of the item taken when it was added (in the language of the items at that time),
 * to show it even when it is no longer in the saves, and the items of the last scan that have its identifier
 */
export interface FavouriteItem {
  /** game identifier, 8 hexadecimal digits in lower case */
  id: string
  name: string
  baseName: string
  quality: string
  code: string
  category: string
  graphic: number | null
  uniqueId: number | null
  setItemId: number | null
  invWidth: number | null
  invHeight: number | null
  /** items listed that have this identifier: none = not found, several = duplicated identifier */
  copies: ItemRecord[]
  /** last place where a scan found it (kept when it is not found), null as long as no scan has found it */
  lastSeen: FavouriteLastSeen | null
}

/** last place where a scan found a favourite: the fields of the same name of `ItemRecord` */
export interface FavouriteLastSeen {
  ownerType: 'character' | 'stash'
  ownerId: string
  /** name of the owner; for a shared stash, in the language of the scan that saw it */
  ownerName: string
  folder: string
  archived: boolean
  /** key of the place (`inventory`, `equipped`, `stash-tab-2`…) */
  location: string
  /** cell (column, row), or number of the equipment slot in `x` */
  x: number
  y: number
}

/** named favourite list, its items in their order: a new one goes at the end, unless a position is given */
export interface FavouriteList {
  name: string
  entries: FavouriteItem[]
}

/** favourite lists, sorted by name whatever the case: the answer of every route of the favourites */
export interface FavouritesView {
  lists: FavouriteList[]
}

/** answer of "put a list in the buffer": the two views, then the names of the items by what became of them */
export interface FavouritesBufferResult {
  favourites: FavouritesView
  buffer: BufferView
  added: string[]
  alreadyInBuffer: string[]
  notFound: string[]
  /** duplicated identifier: only the first copy entered the buffer */
  firstCopyOnly: string[]
}

/** state of the collection of a mode: not started, started, or unreadable (its file cannot be read) */
export type CollectionState = 'notStarted' | 'started' | 'unreadable'
/** origin of a find: the Chronicle of the game, a scan, or already there at the start (existing items taken over) */
export type FindOrigin = 'chronicle' | 'scan' | 'foundBefore'
/** state of an entry: never found, found and seen by the last scan, found but no longer seen */
export type EntryState = 'missing' | 'owned' | 'notOwned'

/** collection of the mode shown, for the Collection tab (`GET /api/collection`); dates in milliseconds */
export interface CollectionView {
  gameMode: GameMode
  state: CollectionState
  /** null except for `started` */
  startedAt: number | null
  found: number
  /** entries of the catalogue of the mode; 0 when `unreadable` */
  total: number
  novelties: number
  /** label of each origin, in the language of the interface */
  originLabels: Record<FindOrigin, string>
  /** uniques, set items, runes, runewords; `notStarted`: their total only; `unreadable`: none */
  categories: CollectionGroup[]
  /** the 20 most recent finds, the most recent first */
  lastFinds: RecentFind[]
  /** one point per local day that has a find, the oldest first */
  progress: ProgressPoint[]
}

/** category of the wall or one of its sub-groups, the same shape at every depth */
export interface CollectionGroup {
  key: string
  /** in the language of the interface; name of a set in the language of the items */
  label: string
  found: number
  total: number
  groups: CollectionGroup[]
  entries: CollectionEntry[]
}

/** what there is to find: a unique, a set item, a rune or a runeword */
export interface CollectionEntry {
  /** `unique:<id>`, `set:<id>`, `rune:<code>` or `runeword:<name>` */
  key: string
  /** in the language of the items */
  name: string
  /** code of the base, for its image; null for a runeword */
  code: string | null
  category: string | null
  uniqueId: number | null
  setItemId: number | null
  /** codes of the runes of a runeword, in order; empty otherwise */
  runes: string[]
  state: EntryState
  /** null when `missing` */
  find: EntryFind | null
  /** copies of the last scan; empty except for `owned` */
  copies: CollectionCopy[]
}

/** entry whose name matches a search (`GET /api/catalogue`), whether the saves hold it or not */
export interface CatalogueMatch
  extends Pick<CollectionEntry, 'key' | 'name' | 'code' | 'category' | 'uniqueId' | 'setItemId' | 'runes'> {
  kind: 'unique' | 'setItem' | 'rune' | 'runeword'
  /** in the language of the items; null for a runeword */
  baseName: string | null
  /** in the global collection of the mode shown; null when it is not started or cannot be read */
  state: EntryState | null
  /** copies of the last scan */
  copyCount: number
  /** how many of these copies are in a socket */
  socketedCount: number
}

/** two ends of a value that the game tables give as a range; equal when the value is fixed */
export interface ValueRange {
  min: number
  max: number
}

/**
 * unique or set item described from the game tables, whether the saves hold it or not (`GET /api/reference`), in the
 * language of the items
 */
export interface ReferenceItem
  extends Pick<
    DescribedItem,
    | 'name'
    | 'baseName'
    | 'code'
    | 'category'
    | 'categoryLabel'
    | 'qualityLabel'
    | 'tier'
    | 'uniqueId'
    | 'setItemId'
    | 'setKey'
    | 'requiredClass'
    | 'levelReq'
    | 'strengthReq'
    | 'dexterityReq'
    | 'maxDurability'
    | 'ethereal'
  > {
  /** key of the entry of the catalogue: `unique:<id>` or `set:<id>` */
  key: string
  quality: 'unique' | 'set'
  /** size in the inventory, in cells */
  invWidth: number
  invHeight: number
  /**
   * defense and damage of the base, without the properties of the item: only an item that is always ethereal has half
   * more; null when the base has none
   */
  defense: ValueRange | null
  oneHandDamage: ValueRange | null
  twoHandDamage: ValueRange | null
  /** damage of a throwing weapon when it is thrown */
  throwDamage: ValueRange | null
  sockets: ValueRange | null
  properties: ReferenceProperty[]
  /** the own bonuses of the item, then the partial and the full bonuses of its set */
  setBonuses: ReferenceSetBonus[]
  /** number of properties and of set bonuses that could not be described */
  undescribed: number
}

/** property of a `ReferenceItem`: its text holds its ranges already; `min` and `max` only when it has exactly one */
export interface ReferenceProperty extends Partial<ValueRange> {
  text: string
}

/** set bonuses that come together */
export interface ReferenceSetBonus {
  /** bonuses of the item itself; false for the ones of its set */
  own: boolean
  /** number of pieces worn that gives them, 2 to 6; missing for the full set, or when each line names its piece */
  pieces?: number
  /** the whole set must be worn */
  full: boolean
  lines: string[]
}

export interface EntryFind {
  foundAt: number
  origin: FindOrigin
  /** what dropped it (Chronicle), in the language of the items; null otherwise */
  source: string | null
  /** not seen yet */
  novelty: boolean
}

/** copy of an entry: the fields of SetOwner, and the item that holds it when it is in a socket */
export interface CollectionCopy extends SetOwner {
  /** name of the item that holds it, in the language of the items; null when it is not in a socket */
  socketedIn: string | null
}

export interface RecentFind {
  key: string
  name: string
  foundAt: number
  origin: FindOrigin
  source: string | null
}

export interface ProgressPoint {
  /** local day, `YYYY-MM-DD` */
  date: string
  /** entries found at the end of this day */
  found: number
}

/**
 * copy of the collection of the mode shown, kept by a daily backup (`GET /api/collection/copies`, the most recent
 * first); an unreadable copy has neither a start date nor finds, and cannot be restored
 */
export interface CollectionBackup {
  /** name of the folder of the copy (`20261216-ROTW`): the key of the restoration, never shown */
  day: string
  /** same day, in the ISO format (`2026-12-16`) */
  date: string
  readable: boolean
  /** start of the copied collection, in milliseconds; null when the copy is unreadable */
  startedAt: number | null
  /** entries found of the copied collection; null when the copy is unreadable */
  found: number | null
  /** start of the dated collection kept by the copy; null when it keeps none, or when it is unreadable */
  datedStartedAt: number | null
  /** the dated collection kept by the copy is unreadable: it is not put back */
  datedUnreadable: boolean
  /** trophies kept by the copy; null when they are unreadable */
  trophies: number | null
  /** a trophy of the copy has the start date of the dated collection in progress: restoring it ends the latter */
  currentWonAsTrophy: boolean
}

/**
 * choice of the user between two dated collections, when a copy is restored or a zip imported: keep the one in
 * progress, or replace it with the one brought (the one in progress is set aside first)
 */
export type DatedChoice = 'keep' | 'replace'

/**
 * what became of the dated collection brought by a restoration or an import: none to bring, put back, the one in
 * progress kept (choice), the one in progress replaced, already a trophy, or unreadable
 */
export type DatedOutcome = 'none' | 'restored' | 'kept' | 'replaced' | 'alreadyTrophy' | 'unreadable'

/** collection restored from a copy (`POST /api/collection/restore`) */
export interface CollectionRestored {
  day: string
  startedAt: number
  found: number
  /** full path of the file of the collection replaced, set aside; null when the mode had none */
  setAside: string | null
  /** what became of the dated collection of the copy */
  dated: DatedOutcome
  /** full path of the file of the dated collection in progress, replaced or ended, set aside; null otherwise */
  datedSetAside: string | null
  /** a trophy of the copy has the start date of the dated collection in progress: already won, it is ended */
  datedWonAsTrophy: boolean
  /** trophies of the copy added to those of the mode */
  trophiesAdded: number
}

/**
 * collection shown by the Collection tab (`which` of `GET /api/collection`): the global one, the dated collection in
 * progress, or a trophy named by its start date (`TrophyEntry.startedAt`)
 */
export type CollectionChoice = { which: 'global' } | { which: 'dated' } | { which: 'trophy'; started: number }

/**
 * state of the dated collection of a mode: none, in progress, paused (setting off), complete (trophy at the next scan)
 * or unreadable (it can only be deleted)
 */
export type DatedCollectionState = 'none' | 'inProgress' | 'paused' | 'complete' | 'unreadable'

/** dated collection of the mode shown; dates in milliseconds */
export interface DatedCollectionSummary {
  state: DatedCollectionState
  /** null for `none` and `unreadable` */
  startedAt: number | null
  /** null except for `complete` */
  endedAt: number | null
  found: number
}

/** trophy: a complete dated collection, read-only; dates in milliseconds */
export interface TrophyEntry {
  startedAt: number
  endedAt: number
  found: number
}

/** dated collection of the mode shown and its trophies (`GET /api/collection/dated`), for the selector of the tab */
export interface DatedCollections {
  /** setting `datedCollections`; false: `dated.state` is `none` and `trophies` is empty */
  enabled: boolean
  /** entries of the catalogue of the mode: the 100% of a dated collection */
  total: number
  dated: DatedCollectionSummary
  /** sorted by start date; empty when they are unreadable */
  trophies: TrophyEntry[]
  trophiesReadable: boolean
}

/** dated collection deleted (`DELETE /api/collection/dated`) */
export interface DatedCollectionDeleted {
  /** finds lost; null when it was unreadable */
  found: number | null
  /** full path of the file set aside; null when it had no file */
  setAside: string | null
}

/** current collection of a mode, compared to the one of an import zip; start and finds null except for `started` */
export interface CurrentCollection {
  state: 'notStarted' | 'started' | 'unreadable'
  startedAt: number | null
  found: number | null
}

/** collection of a mode held by an import zip */
export interface ImportedCollection {
  mode: GameMode
  /** start, in milliseconds */
  startedAt: number
  found: number
  current: CurrentCollection
}

/** favourite list of a mode held by an import zip; `exists`: it replaces a list of the same name */
export interface ImportedFavouriteList {
  mode: GameMode
  name: string
  exists: boolean
}

/** history held by an import zip; `exists`: it replaces the one of the application */
export interface ImportedHistory {
  history: 'scans' | 'backups'
  exists: boolean
}

/** content of an export zip (`POST /api/data/import/inspect`), nothing is written */
export interface DataImportInspection {
  /** time of the export, in UTC milliseconds */
  exportedAt: number
  applicationVersion: string
  /** the zip holds the settings */
  settings: boolean
  collections: ImportedCollection[]
  favouriteLists: ImportedFavouriteList[]
  histories: ImportedHistory[]
  datedCollections: ImportedDatedCollection[]
  /** one element per file of trophies of the zip, in the order of the zip */
  trophies: ImportedTrophies[]
}

/**
 * trophies of a mode held by an import zip: `trophies` those of the zip, `trophiesAdded` those that the import adds
 * (the mode has no trophy of the same start date; all of them when the trophies of the mode are unreadable)
 */
export interface ImportedTrophies {
  mode: GameMode
  trophies: number
  trophiesAdded: number
}

/**
 * dated collection of a mode brought by an import zip, or what its trophies alone do there, compared to the one in
 * progress of the mode and to its trophies; dates in milliseconds
 */
export interface ImportedDatedCollection {
  mode: GameMode
  /**
   * start of the dated collection of the zip; null when the zip only brings trophies, one of which ends the one in
   * progress
   */
  startedAt: number | null
  /** start of the dated collection in progress; null when there is none, or when it is unreadable */
  currentStartedAt: number | null
  currentUnreadable: boolean
  /** a trophy of the mode or of the zip has its start date: it is not put back */
  alreadyTrophy: boolean
  /** a trophy of the zip has the start date of the dated collection in progress: already won, the import ends it */
  currentWonAsTrophy: boolean
  /** another dated collection is in progress, readable or not: the import asks for the choice of the user */
  choiceRequired: boolean
}

/** what an import did to the dated collections of a mode */
export interface DatedImported {
  mode: GameMode
  dated: DatedOutcome
  /** full path of the file of the dated collection in progress, replaced or ended, set aside; null otherwise */
  setAside: string | null
  /** a trophy of the zip has the start date of the dated collection in progress: already won, it is ended */
  wonAsTrophy: boolean
}

/** what an import wrote (`POST /api/data/import`) */
export interface DataImportResult {
  settings: boolean
  collections: number
  favouriteLists: number
  histories: number
  datedCollections: DatedImported[]
  /** one element per file of trophies of the zip, in the order of the zip */
  trophies: TrophiesImported[]
}

/** trophies of the zip added to those of a mode by an import; 0 when none was new */
export interface TrophiesImported {
  mode: GameMode
  trophiesAdded: number
}

/** daily backup of the saves, in the backup folder (`GET /api/backup/copies`, the most recent first) */
export interface BackupCopy {
  /** name of the folder of the copy (`20261216-ROTW`): the key of the other routes of the copy, never shown */
  day: string
  /** same day, in the ISO format (`2026-12-16`) */
  date: string
  characterCount: number
}

/** character restored from a daily backup (`POST /api/backup/copies/{day}/restore`) */
export interface RestoreResult {
  name: string
  /** "" = active */
  folder: string
  /** a character of the same name was at this place */
  replaced: boolean
  /**
   * full path of the folder where the files replaced were set aside, in the data folder of the application
   * (`C:\Users\player\.d2r-save-manager\set-aside\20261216\Lydia-143012`), null when nothing was replaced
   */
  setAside: string | null
  /** files restored */
  files: string[]
}

/**
 * error codes of the backend: those of the application, then those of the HTTP layer; the list follows the contract
 * openapi.yaml
 */
export const API_ERROR_CODES = [
  'BAD_REQUEST',
  'NOT_FOUND',
  'IO_ERROR',
  'GAME_RUNNING',
  'SAME_FOLDER',
  'FILE_EXISTS',
  'FOLDER_EXISTS',
  'FOLDER_NOT_EMPTY',
  'FOLDER_HOLDS_OTHER_MODES',
  'SAVE_UNREADABLE',
  'SOURCE_NOT_ALLOWED',
  'DIFFERENT_GAME_MODE',
  'DEAD_HARDCORE_CHARACTER',
  'VERSION_MISMATCH',
  'UNKNOWN_SIZE',
  'CUBE_LEAVES_CHARACTER',
  'CUBE_INTO_ITSELF',
  'HIDDEN_ITEM_TO_SHARED_STASH',
  'COMPACT_ITEM_STAYS_IN_FILE',
  'NO_CUBE',
  'UNIQUE_CHARM_ALREADY_IN_INVENTORY',
  'NO_ROOM',
  'CELL_REFUSED',
  'EQUIP_REFUSED',
  'ITEM_CHANGED',
  'ALREADY_IN_BUFFER',
  'HIDDEN_ITEM_NOT_BUFFERABLE',
  'COMPACT_ITEM_NOT_BUFFERABLE',
  'MOVE_FAILED',
  'FAVOURITE_LIST_EXISTS',
  'COMPACT_ITEM_NOT_FAVOURITE',
  'HIDDEN_ITEM_NOT_FAVOURITE',
  'SETTINGS_CHANGED',
  'BACKUP_RUNNING',
  'BACKUP_DELETION_RUNNING',
  'DATA_EXPORT_FAILED',
  'DATA_IMPORT_NOT_AN_EXPORT',
  'DATA_IMPORT_UNREADABLE_FILE',
  'DATA_IMPORT_WRITE_FAILED',
  'DATA_IMPORT_RUNNING',
  'COLLECTION_RESTORE_RUNNING',
  'COLLECTION_COPY_NOT_FOUND',
  'COLLECTION_COPY_UNREADABLE',
  'DATED_COLLECTIONS_TURNED_OFF',
  'DATED_COLLECTION_CHOICE_REQUIRED',
  'DATED_COLLECTION_IN_PROGRESS',
  'DATED_COLLECTION_NOT_TROPHY_YET',
  'DATED_COLLECTION_UNREADABLE_SAVE',
  'DATED_COLLECTION_NO_SAVES',
  'DATED_COLLECTION_NOT_FOUND',
  'TROPHY_NOT_FOUND',
  'TROPHIES_UNREADABLE',
  'ROUTE_NOT_FOUND',
  'METHOD_NOT_ALLOWED',
  'MALFORMED_BODY',
  'UNSUPPORTED_MEDIA_TYPE',
  'MISSING_PARAMETER',
  'PAYLOAD_TOO_LARGE',
] as const
export type ApiErrorCode = (typeof API_ERROR_CODES)[number]

/** body of every error answer of the backend, application and HTTP layer alike */
export interface ApiErrorBody {
  code: ApiErrorCode
  /** in the language of the interface */
  message: string
  /** time of the answer */
  timestamp: ApiInstant
}

/**
 * error of a call: `code` is an ApiErrorCode, or OFFLINE (backend unreachable, status 0), or ERROR (unreadable body)
 */
export class ApiError extends Error {
  constructor(
    public readonly status: number,
    public readonly code: string,
    message: string,
  ) {
    super(message)
  }
}

/** error body of the API: code and message present (otherwise answer of an intermediary, without a usable body) */
function isApiErrorBody(data: unknown): data is ApiErrorBody {
  const body = data as Partial<ApiErrorBody> | null
  return typeof body?.code === 'string' && typeof body.message === 'string'
}

/** headers and body of a request: nothing, a zip (`Blob`) sent as it is, or data in JSON */
function payload(body: unknown): Pick<RequestInit, 'headers' | 'body'> {
  if (body === undefined) return { headers: undefined, body: undefined }
  // forced type: a browser may name a zip application/x-zip-compressed, which the backend refuses
  if (body instanceof Blob) return { headers: { 'Content-Type': 'application/zip' }, body }
  return { headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) }
}

async function request<T>(method: string, url: string, body?: unknown): Promise<T> {
  let res: Response
  try {
    res = await fetch(url, { method, ...payload(body) })
  } catch {
    throw new ApiError(0, 'OFFLINE', t('offline'))
  }
  if (!res.ok) {
    const data: unknown = await res.json().catch(() => null)
    if (isApiErrorBody(data)) throw new ApiError(res.status, data.code, data.message)
    throw new ApiError(res.status, 'ERROR', t('httpError', { status: res.status }))
  }
  // 204: answer without content
  if (res.status === 204) return undefined as T
  return (await res.json()) as T
}

const enc = encodeURIComponent

/** what the user chooses on the sheet of a character; a field left out: the default choice */
export interface SheetChoice {
  /** auras of the items and of the mercenary that count (`aurasParameter`), '' for none; default: all of them */
  auras?: string
  /** skill of each button with the weapon set I then II (`UsableSkill.id`, 0: Attack); default: the one of the save */
  leftSkill1?: number
  rightSkill1?: number
  leftSkill2?: number
  rightSkill2?: number
  /** active skills with a duration (`timedSkillsParameter`); default: none */
  timedSkills?: string
  /** active ones among the skills that the items of the mercenary cast (`timedSkillsParameter`); default: none */
  mercenaryTimedSkills?: string
  /** attack skill of the mercenary (`MercenarySkill.id`); default: its first one that deals damage */
  mercenarySkill?: number
  /**
   * values of the weapon set I with its two weapons exchanged, a simulation that writes nothing; the items of the
   * answer keep their real slots. Only sent when true
   */
  exchangedHands1?: true
  /** the same for the weapon set II */
  exchangedHands2?: true
}

/** character of a sheet and what is chosen on it, in the address */
const sheetQuery = (folder: string, name: string, choice: SheetChoice = {}) =>
  Object.entries({ folder, name, ...choice })
    .filter(([, value]) => value !== undefined)
    .map(([key, value]) => `${key}=${enc(value)}`)
    .join('&')

/** parameters of `GET /api/collection`: none for the global collection */
function collectionQuery(choice: CollectionChoice): string {
  if (choice.which === 'global') return ''
  return choice.which === 'dated' ? '?which=dated' : `?which=trophy&started=${choice.started}`
}

/** export formats of the inventory (`GET /api/items/export`): CSV (zip of one file per sheet), JSON, Excel */
export const EXPORT_FORMATS = ['csv', 'json', 'xlsx'] as const
export type ExportFormat = (typeof EXPORT_FORMATS)[number]

export const api = {
  status: () => request<Status>('GET', '/api/status'),
  /** spare copies of the uniques, set items and runewords, and stored copies better than a worn one */
  spare: () => request<SpareItems>('GET', '/api/spare'),
  rescan: () => request<Status>('POST', '/api/rescan'),
  settings: () => request<Settings>('GET', '/api/settings'),
  saveSettings: (s: Partial<Settings>) => request<Settings>('PUT', '/api/settings', s),
  /** history of the scans; `hideUnchanged` leaves out those that changed nothing, unless they have unreadable files */
  scans: (page = 0, size = 20, hideUnchanged = false) =>
    request<RunPage<ScanRun>>(
      'GET',
      `/api/scans?page=${page}&size=${size}${hideUnchanged ? '&hideUnchanged=true' : ''}`,
    ),
  backup: () => request<BackupOverview>('GET', '/api/backup'),
  saveBackup: (b: Partial<BackupSettings> & { settingsVersion?: number }) =>
    request<BackupOverview>('PUT', '/api/backup', b),
  runBackup: () => request<BackupOverview>('POST', '/api/backup/run'),
  backupRuns: (page = 0, size = 20) =>
    request<RunPage<BackupRun>>('GET', `/api/backup/runs?page=${page}&size=${size}`),
  /** daily backups of the backup folder, the most recent first */
  backupCopies: () => request<BackupCopy[]>('GET', '/api/backup/copies'),
  /** characters of a copy; `folder` / `archived` give their place in the copy */
  backupCharacters: (day: string) => request<CharacterInfo[]>('GET', `/api/backup/copies/${enc(day)}/characters`),
  /** sheet of a character of a copy, read-only; `choice` as for `character` */
  backupCharacter: (day: string, folder: string, name: string, choice?: SheetChoice) =>
    request<CharacterDetail>('GET', `/api/backup/copies/${enc(day)}/character?${sheetQuery(folder, name, choice)}`),
  /**
   * restores a character of a copy at its place; the one it replaces is set aside in the `set-aside` folder of the data
   * folder of the application
   */
  restoreCharacter: (day: string, folder: string, name: string) =>
    request<RestoreResult>('POST', `/api/backup/copies/${enc(day)}/restore`, { folder, name }),
  /** opens the backup folder of the settings in the Windows Explorer */
  openBackupFolder: () => request<void>('POST', '/api/backup/open-folder'),
  /** opens the folder of a dated copy in the Windows Explorer */
  openBackupCopyFolder: (day: string) => request<void>('POST', `/api/backup/copies/${enc(day)}/open-folder`),
  /** sends a dated copy to the Windows recycle bin */
  deleteBackupCopy: (day: string) => request<void>('DELETE', `/api/backup/copies/${enc(day)}`),

  folders: () => request<FolderInfo[]>('GET', '/api/folders'),
  createFolder: (name: string) => request<FolderInfo[]>('POST', '/api/folders', { name }),
  renameFolder: (name: string, newName: string, force = false) =>
    request<FolderInfo[]>('PATCH', `/api/folders/${enc(name)}`, { newName, force }),
  deleteFolder: (name: string) => request<FolderInfo[]>('DELETE', `/api/folders/${enc(name)}`),

  characters: () => request<CharacterInfo[]>('GET', '/api/characters'),
  /** sheet of a character of the saves, with what the user chose on it */
  character: (folder: string, name: string, choice?: SheetChoice) =>
    request<CharacterDetail>('GET', `/api/character?${sheetQuery(folder, name, choice)}`),
  move: (characters: CharacterRef[], target: string, opts: { createTarget?: boolean; force?: boolean } = {}) =>
    request<{ moved: MoveResult[] }>('POST', '/api/characters/move', { characters, target, ...opts }),

  stashes: () => request<StashInfo[]>('GET', '/api/stashes'),
  stash: (id: string) => request<StashDetail>('GET', `/api/stash?id=${enc(id)}`),

  set: (key: string) => request<SetInfo>('GET', `/api/set?key=${enc(key)}`),

  unique: (id: number) => request<UniqueInfo>('GET', `/api/unique?id=${id}`),
  /** copies of a runeword whose base is of the same family as `category` */
  runeword: (name: string, category: string) =>
    request<RunewordInfo>('GET', `/api/runeword?name=${enc(name)}&category=${enc(category)}`),

  /** preview of the move of an item: place of arrival and warnings, nothing is written */
  previewItemMove: (itemId: string, destination: MoveDestination) =>
    request<MovePreview>('POST', '/api/items/move/preview', { itemId, destination }),
  /**
   * preview of a series towards the same destination, nothing is written: each accepted item is placed after the
   * previous ones, a refused item takes no room
   */
  previewItemMoveSeries: (destination: MoveDestination, items: MoveSeriesItem[]) =>
    request<MoveSeriesPreview>('POST', '/api/items/move/preview-series', { destination, items }),
  /** moves an item, refused when it has changed since it was read (`contentHash`) */
  moveItem: (itemId: string, contentHash: string, destination: MoveDestination) =>
    request<MovePreview>('POST', '/api/items/move', { itemId, contentHash, destination }),

  /** move buffer, each reference searched again in the saves */
  buffer: () => request<BufferView>('GET', '/api/buffer'),
  /** puts an item in the buffer (allowed while the game runs: no save is written) */
  addToBuffer: (itemId: string) => request<BufferView>('POST', '/api/buffer', { itemId }),
  /** removes a reference from the buffer; the item stays in its save */
  removeFromBuffer: (reference: BufferReference) =>
    request<BufferView>('POST', '/api/buffer/remove', { reference }),
  /** empties the buffer; the items stay in their saves */
  clearBuffer: () => request<BufferView>('DELETE', '/api/buffer'),

  /** last lines of a log, that of the application unless `source` says otherwise, with the filters given */
  logs: (filter: LogFilter = {}) => {
    const qs = Object.entries(filter)
      .filter(([, v]) => v)
      .map(([k, v]) => `${k}=${enc(v)}`)
      .join('&')
    return request<LogView>('GET', qs ? `/api/logs?${qs}` : '/api/logs')
  },
  /** opens the folder of the logs in the Explorer (204) */
  openLogFolder: () => request<void>('POST', '/api/logs/open-folder'),

  /** favourite lists, each item searched in the last scan */
  favourites: () => request<FavouritesView>('GET', '/api/favourites'),
  createFavouriteList: (name: string) => request<FavouritesView>('POST', '/api/favourites', { name }),
  renameFavouriteList: (name: string, newName: string) =>
    request<FavouritesView>('PATCH', `/api/favourites/${enc(name)}`, { newName }),
  deleteFavouriteList: (name: string) => request<FavouritesView>('DELETE', `/api/favourites/${enc(name)}`),
  /**
   * adds an item (`ItemRecord.id`) to a list, at this index of its entries, otherwise at the end; an item already in
   * the list keeps its place
   */
  addFavourite: (list: string, itemId: string, position?: number) =>
    request<FavouritesView>('POST', `/api/favourites/${enc(list)}/items`, { itemId, position }),
  /** removes an item from a list by its game identifier (`FavouriteItem.id`) */
  removeFavourite: (list: string, id: string) =>
    request<FavouritesView>('DELETE', `/api/favourites/${enc(list)}/items/${enc(id)}`),
  /** adds these items of a list (`FavouriteItem.id`) to the buffer, without touching the list */
  favouritesToBuffer: (list: string, entryIds: string[]) =>
    request<FavouritesBufferResult>('POST', `/api/favourites/${enc(list)}/buffer`, { entryIds }),

  /** collection of the mode shown: the global one by default, its dated collection or one of its trophies */
  collection: (choice: CollectionChoice = { which: 'global' }) =>
    request<CollectionView>('GET', `/api/collection${collectionQuery(choice)}`),
  /** dated collection of the mode shown and its trophies */
  datedCollections: () => request<DatedCollections>('GET', '/api/collection/dated'),
  /** starts the dated collection of the mode shown, now */
  startDatedCollection: () => request<{ startedAt: number }>('POST', '/api/collection/dated'),
  /** deletes the dated collection of the mode shown, after setting it aside */
  deleteDatedCollection: () => request<DatedCollectionDeleted>('DELETE', '/api/collection/dated'),
  /** clears the new finds of the collection of the mode shown; returns their number */
  markCollectionSeen: () => request<{ seen: number }>('POST', '/api/collection/seen'),
  /** entries of the catalogue whose name matches `q`, with the syntax of the search of items, owned or not */
  catalogue: (q: string) => request<CatalogueMatch[]>('GET', `/api/catalogue?q=${enc(q)}`),
  /** item of the catalogue described from the game tables; `key`: `unique:<id>` or `set:<id>` */
  reference: (key: string) => request<ReferenceItem>('GET', `/api/reference?key=${enc(key)}`),
  /** copies of the collection of the mode shown kept by the daily backups, the most recent first */
  collectionCopies: () => request<CollectionBackup[]>('GET', '/api/collection/copies'),
  /**
   * replaces the collection of the mode shown with its copy of the dated folder `day`; the current one is set aside.
   * `dated`: the choice of the user when the copy keeps another dated collection than the one in progress
   */
  restoreCollection: (day: string, dated?: DatedChoice) =>
    request<CollectionRestored>('POST', '/api/collection/restore', { day, dated }),

  items: (params: Record<string, string | number | boolean | undefined | null>) => {
    const qs = Object.entries(params)
      .filter(([, v]) => v !== undefined && v !== null && v !== '' && v !== false)
      .map(([k, v]) => `${enc(k)}=${enc(String(v))}`)
      .join('&')
    return request<ItemPage>('GET', `/api/items?${qs}`)
  },
  /** `ItemRecord.id` of every copy that `items` finds for the same text, without its pages */
  itemIds: (q: string) => request<string[]>('GET', `/api/items/ids?q=${enc(q)}`),
  /**
   * URL to download the whole inventory (without search nor filter): the page navigates to it, without fetch, and the
   * backend names the file (Content-Disposition)
   */
  exportUrl: (format: ExportFormat) => `/api/items/export?format=${format}`,

  /** URL to download the zip of the data of the application: the page navigates to it, the backend names the file */
  dataExportUrl: () => '/api/data/export',
  /** what an export zip holds and what it would replace; nothing is written */
  inspectDataImport: (zip: Blob) => request<DataImportInspection>('POST', '/api/data/import/inspect', zip),
  /** imports an export zip: its files replace those of the application, without a copy of what they replace */
  importData: (zip: Blob, dated?: DatedChoice) =>
    request<DataImportResult>('POST', dated ? `/api/data/import?dated=${dated}` : '/api/data/import', zip),
}
