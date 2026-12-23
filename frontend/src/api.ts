import { t, type Lang } from './i18n'
// Client de l'API du backend (relayée par Vite sur /api).

export interface Status {
  /** version de l'application (version du workspace Cargo, ex. 1.2.0) */
  version: string
  savesDir: string
  savesDirExists: boolean
  /** langue de l'interface */
  language: Lang
  /** langue des objets (noms, propriétés…) */
  itemLanguage: Lang
  gameRunning: boolean
  characterCount: number
  archivedCount: number
  itemCount: number
  scannedAt: number
  /** change uniquement quand les fichiers de sauvegarde changent */
  revision: string
  /** STARTUP, SCHEDULED, MANUAL ou CHANGE */
  lastScanTrigger: string | null
  /** minutes entre deux scans automatiques, 0 = désactivé */
  scanIntervalMinutes: number
  /** date du prochain scan automatique (ms), 0 si désactivé */
  nextScanAt: number
  /** expression régulière (insensible à la casse) qui reconnaît les mules par leur nom, vide = pas de mules */
  muleRegex: string
  /** scan en continu actif (jeu lancé) : les sauvegardes écrites par le jeu sont prises en compte aussitôt */
  liveScan?: boolean
  /**
   * mode affiché : celui des réglages, même sans aucune sauvegarde (il manque alors à `gameModes`) ; listes, recherche
   * et compteurs ne portent que sur lui
   */
  gameMode: GameMode
  /** modes qui ont des sauvegardes */
  gameModes: GameMode[]
  /**
   * version des réglages (ceux des sauvegardes compris), augmentée à chaque modification ; repart de 1 au redémarrage
   * du backend
   */
  settingsVersion: number
  /** trouvailles de la collection du mode affiché pas encore vues (0 si elle n'est pas commencée ou est illisible) */
  collectionNovelties: number
}

/** types de partie gérés, dans l'ordre de sortie du jeu (le Classique ne l'est pas : ses sauvegardes sont ignorées) */
export const GAME_KINDS = ['expansion', 'rotw'] as const
export type GameKind = (typeof GAME_KINDS)[number]

/** mode du jeu : type de partie et softcore / hardcore ; les personnages de deux modes n'échangent rien */
export interface GameMode {
  gameKind: GameKind
  hardcore: boolean
}

export interface Settings {
  savesDir: string
  language: Lang
  itemLanguage: Lang
  scanIntervalMinutes: number
  muleRegex: string
  /** scan en continu pendant que le jeu tourne, en secondes, 0 = désactivé */
  liveScanSeconds: number
  /** objets divers (potions, tomes, parchemins, clés, munitions, oreilles, objets de quête) listés, cherchés et comptés */
  showMiscItems: boolean
  /**
   * collections datées utilisées (vrai par défaut) ; coupées, la collection datée en cours est en pause et rien n'y est
   * enregistré
   */
  datedCollections: boolean
  /** most floating item cards open at the same time, at least 1; changed in settings.json only */
  maxFloatingCards: number
  /** niveau des journaux : ce niveau et les plus graves sont écrits ; modifiable sans redémarrage */
  logLevel: LogLevel
  /** mode choisi (type de partie), celui que le statut affiche (`Status.gameMode`) */
  gameKind: GameKind
  /** mode choisi : hardcore ou non */
  hardcore: boolean
  /** mode verrouillé : le backend refuse de changer gameKind / hardcore, l'en-tête n'en montre plus les sélecteurs */
  gameModeLocked: boolean
  /**
   * version des réglages renvoyés ; envoyée par un enregistrement, refusé (SETTINGS_CHANGED) si les réglages ont changé
   * depuis
   */
  settingsVersion: number
}

/** niveaux des journaux, du plus grave au plus détaillé */
export const LOG_LEVELS = ['error', 'warn', 'info', 'debug'] as const
export type LogLevel = (typeof LOG_LEVELS)[number]

/** un événement du journal ; `time` est l'heure locale déjà formatée (2026-12-18 13:20:56.508) */
export interface LogEntry {
  time: string
  level: 'ERROR' | 'WARN' | 'INFO' | 'DEBUG'
  /** catégorie courte : scan, backup, git, move, http, server… */
  category: string
  message: string
  /** lignes de suite de l'événement (sortie d'une commande git…), souvent vide */
  details: string[]
}

/** dernières lignes du journal, de la plus ancienne à la plus récente, et catégories existantes */
export interface LogView {
  entries: LogEntry[]
  categories: string[]
}

/** filtres du journal : niveau minimal et catégorie, chacun facultatif */
export interface LogFilter {
  level?: LogLevel
  category?: string
}

/** instant écrit en texte par le backend : RFC 3339 UTC à trois décimales (2026-01-01T10:15:30.120Z) */
export type ApiInstant = string

/** un scan des sauvegardes (résumé enregistré dans l'historique des scans) */
export interface ScanRun {
  id: number
  startedAt: ApiInstant
  durationMs: number
  /** STARTUP, SCHEDULED, MANUAL, CHANGE ou LIVE */
  triggerType: string
  savesDir: string
  changed: boolean
  writtenFiles: number
  removedFiles: number
  characterCount: number
  stashCount: number
  itemCount: number
  errorCount: number
  /** sauvegardes relues sur disque / reprises du cache d'analyse */
  reparsedFiles: number
  cachedFiles: number
  /** toute la base a été réécrite (autre dossier, autre langue, nouvelle version) */
  fullRewrite: boolean
  /** une ligne par fichier : NEW|MODIFIED|REWRITTEN|REMOVED|ERROR, tabulation, identifiant [, tabulation, message] */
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

/** page d'un historique (du plus récent au plus ancien) */
export interface RunPage<T> {
  items: T[]
  /** nombre total de lignes, toutes pages confondues */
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
  /** personnages du dossier dans le mode affiché */
  characterCount: number
  /** le dossier garde des personnages ou des coffres partagés d'autres modes : il ne peut pas être supprimé */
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
  /** type de partie, null quand la sauvegarde n'a pas pu être lue (le personnage est alors listé dans tous les modes) */
  gameKind: GameKind | null
  saveVersion: number
  lastModified: number
  gold: number
  stashGold: number
  itemCount: number
  files: string[]
  error: string | null
  /** le personnage a un mercenaire */
  hasMercenary: boolean
  /** le personnage a un Cube Horadrique (dans son inventaire ou son coffre personnel) */
  hasCube: boolean
  /** les autres dossiers qui ont un personnage du même nom, sans tenir compte de la casse ('' : les personnages
   *  actifs) ; vide si le nom est unique, et pour les personnages d'une sauvegarde datée */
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
  /** force et dextérité requises (éthéré et sertis comptés), null sans exigence */
  strengthReq: number | null
  dexterityReq: number | null
  /** classe qui seule peut porter l'objet (identifiant comme CharacterInfo.classId, nom dans la langue des objets) */
  requiredClass: { id: number; name: string } | null
  defense: number | null
  durability: number | null
  maxDurability: number | null
  quantity: number | null
  sockets: number
  properties: string[]
  setBonuses: string[]
  socketed: DescribedItem[]
  /** set de l'objet (index de sets.txt) et identifiant de l'objet dans le set, null hors objets de set */
  setKey: string | null
  setItemId: number | null
  /** identifiant de l'unique dans uniqueitems.txt, null hors objets uniques */
  uniqueId: number | null
  /** taille dans l'inventaire, en cases, null si inconnue */
  invWidth: number | null
  invHeight: number | null
  /** variante d'image (charmes, anneaux, amulettes, joyaux), null si l'objet n'en a pas */
  graphic: number | null
  /** emplacements d'équipement (1 à 12) d'un personnage qui acceptent le type de l'objet ; vide s'il ne s'équipe pas */
  equipSlots: number[]
  /** icônes de statistiques choisies par le backend, dans leur ordre d'affichage ; absent quand il n'y en a aucune */
  badges?: ItemStatBadge[]
}

/** statistique représentée par une icône dans les listes d'objets */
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

/** icône d'une statistique d'un objet, indépendante de la langue (le texte reste celui de la propriété) */
export interface ItemStatBadge {
  stat: BadgeStat
  /** indice dans `DescribedItem.properties` de la ligne d'origine, affichée en infobulle */
  property: number
  /** nombre affiché */
  value: number
  /** fin d'une plage (`value`-`max`), dégâts de poison seulement */
  max?: number
  /** classe de l'arbre de compétences (identifiant comme CharacterInfo.classId), skillTab seulement */
  classId?: number
  /** la ligne sans la classe entre parenthèses, skillTab seulement */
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
  /** tous les exemplaires possédés : personnages actifs d'abord */
  owners: SetOwner[]
}

/** exemplaires d'un mot runique sur une même famille de base (arme, armure, heaume, bouclier) */
export interface RunewordInfo {
  name: string
  /** clé de la famille de base, celle de `DescribedItem.category` */
  category: string
  categoryLabel: string
  /** tous les exemplaires possédés : personnages actifs d'abord */
  owners: SetOwner[]
}

export interface SetInfo {
  key: string
  name: string
  members: SetMember[]
}

/** cases d'une grille prises par un objet caché (objet divers non listé : potion, tome, clé…) */
export interface OccupiedCells {
  location: string
  x: number
  y: number
  width: number
  height: number
}

/**
 * objets de l'inventaire d'un même groupe « un seul par inventaire » du jeu (carry1 : Annihilus, Torche de l'Enfer,
 * Fortune de Gheed, charmes « Renewed »…), quand il en a plusieurs : `ItemRecord.id` de la même réponse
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
  folder: string
  archived: boolean
  location: string
  locationLabel: string
  x: number
  y: number
  /** empreinte de l'objet (16 chiffres hexadécimaux, sans les bits de position) : garde du déplacement */
  contentHash: string
  /** objet compact du jeu (runes, gemmes, potions, parchemins, objets de quête…), sans identifiant du jeu */
  compact: boolean
  /** son identifiant du jeu est porté par plusieurs objets (objet dupliqué) */
  duplicateId: boolean
}

/** fiche d'un personnage (`GET /api/character`) */
export interface CharacterDetail {
  character: CharacterInfo
  items: ItemRecord[]
  hiddenCells: OccupiedCells[]
  /**
   * objets cachés de l'inventaire, du coffre personnel, du cube et de l'équipement (carquois) : pour les layouts
   * seulement (dessinés, choisis, déplacés), jamais listés ni comptés ; les cases de ceux des grilles sont aussi dans
   * `hiddenCells`. Vide quand le réglage `showMiscItems` les liste
   */
  hiddenItems: ItemRecord[]
  inventoryCarryConflicts: CarryConflict[]
  stats: CharacterStats
  /** absent sans mercenaire de type et d'expérience connus */
  mercenaryStats: MercenaryStats | null
  /** identité du mercenaire ; absente sans mercenaire ou pour un type inconnu de `hireling.txt` */
  mercenary: MercenaryInfo | null
  /** expérience du personnage ; son niveau est `character.level` */
  experience: CharacterExperience | null
  /** quêtes et points de passage, les 5 actes dans l'ordre ; vide si les sections de la sauvegarde sont illisibles */
  quests: QuestAct[]
  /** arbres de compétences de la classe et compétences données par les objets : onglet Compétences de la fiche */
  skills: SkillTrees
}

/** compétences d'un personnage : les trois arbres de sa classe, puis les compétences des objets hors de sa classe */
export interface SkillTrees {
  /** les trois arbres, dans l'ordre du jeu */
  trees: SkillTree[]
  /** compétences données par les objets hors de la classe, de niveau non nul dans un des jeux d'armes */
  itemSkills: ItemSkillLine[]
  /** bonus de compétences des objets actifs, par jeu d'armes (I, II), triés par le backend : résumé de l'onglet */
  bonuses: [SkillBonus[], SkillBonus[]]
}

/**
 * bonus de compétences d'une source : toutes les compétences, celles de la classe, d'un arbre, d'une compétence de la
 * classe, d'une compétence quelconque (`otherSkill`) ou celles d'un élément de dégâts (`elementSkills`, « +1 aux
 * compétences de Feu » : la statistique `item_elemskill` du jeu)
 */
export interface SkillBonus {
  kind: 'allSkills' | 'classSkills' | 'tree' | 'skill' | 'otherSkill' | 'elementSkills' | 'aura'
  /** niveaux ajoutés, jamais 0 ; aura : son niveau */
  value: number
  /**
   * nom de l'arbre (tree) ou de la compétence (skill, otherSkill, aura), ou texte du jeu sans la valeur (elementSkills :
   * « to Fire Skills »), dans la langue des objets ; null sinon
   */
  target: string | null
  /** source, nommée comme une ligne `SourceLine` : objet, bonus propre d'un objet de set, set complet */
  source: 'item' | 'ownSetBonus' | 'setBonus'
  name: string
  /** setBonus seulement : nombre de pièces portées */
  pieces: number | null
  /** `ItemRecord.id` de l'objet (item, ownSetBonus) ; null pour un set complet */
  itemId: string | null
}

/** un arbre de compétences : son nom (langue de l'interface) et ses compétences, placées dans sa grille de 6 × 3 */
export interface SkillTree {
  name: string
  skills: SkillCell[]
}

/** une compétence d'un arbre */
export interface SkillCell {
  id: number
  /** nom, dans la langue de l'interface */
  name: string
  /** clé de son icône (`skillIcon`) */
  icon: string
  /** ligne (1 à 6) et colonne (1 à 3) de l'arbre */
  row: number
  column: number
  requiredLevel: number
  /** ids des compétences prérequises, du même arbre */
  requires: number[]
  /** points investis */
  base: number
  /** niveau avec objets, par jeu d'armes (I, II) */
  levels: [number, number]
  /** composition de ce niveau, par jeu d'armes ; commence par une ligne `base` quand `base` > 0 */
  sources: [SourceLine[], SourceLine[]]
  /** élément des dégâts de la compétence, nul si elle n'en inflige pas d'élémentaire ni de magiques */
  element: SkillElement | null
}

/** élément des dégâts d'une compétence (classe `damage <élément>` de `style.css`, clé `skills.element.<élément>`) */
export type SkillElement = 'fire' | 'cold' | 'lightning' | 'poison' | 'magic'

/**
 * compétence donnée par les objets hors de la classe, ou aura donnée par un objet (`aura`) : une même compétence peut
 * figurer deux fois, compétence puis aura (lignes triées par id)
 */
export interface ItemSkillLine {
  id: number
  name: string
  icon: string
  /**
   * aura donnée par un objet (statistique `item_aura`) : son niveau est celui écrit sur l'objet, qu'aucun bonus de
   * compétences ne monte
   */
  aura: boolean
  levels: [number, number]
  sources: [SourceLine[], SourceLine[]]
  /** élément des dégâts, comme `SkillCell.element` */
  element: SkillElement | null
}

/** quêtes et points de passage d'un acte : onglet Quêtes et points de passage de la fiche */
export interface QuestAct {
  /** 1 à 5 */
  act: number
  quests: QuestLine[]
  waypoints: WaypointLine[]
}

/** une quête et son état dans chaque difficulté */
export interface QuestLine {
  /** clé stable `a1q1` … `a5q6`, ordre de la sauvegarde */
  id: string
  /** nom dans la langue de l'interface */
  name: string
  /** Normal, Cauchemar, Enfer */
  difficulties: QuestStatus[]
}

export interface QuestStatus {
  state: 'done' | 'started' | 'notStarted'
  /** récompense pas encore prise, null si aucune */
  reward: 'pending' | 'imbue' | 'socket' | 'scroll' | 'personalize' | null
}

/** un point de passage et s'il est activé dans chaque difficulté (Normal, Cauchemar, Enfer) */
export interface WaypointLine {
  name: string
  active: boolean[]
}

/** expérience du personnage : barre de progression vers le niveau suivant de l'onglet Personnage */
export interface CharacterExperience {
  experience: number
  /** expérience au début du niveau actuel */
  levelExperience: number
  /** expérience du niveau suivant ; null au niveau maximum (99) */
  nextLevelExperience: number | null
}

/**
 * aura donnée par les objets du mercenaire (« Aura de Conviction de niveau 12 quand l'objet est équipé »
 * d'Infinity…) ; une même aura donnée par plusieurs objets additionne leurs niveaux
 */
export interface MercenaryAura {
  /** identifiant indépendant de la langue (colonne `skill` de skills.txt), pour son icône */
  skill: string
  /** nom de l'aura, dans la langue des objets */
  name: string
  /** élément de ses dégâts, comme `SkillCell.element` ; nul sans dégâts élémentaires ni magiques */
  element: SkillElement | null
  /** somme des niveaux donnés par les objets */
  level: number
  /** une ligne `item` par objet qui la donne (nom, `itemId`, niveau), dont la somme donne `level` */
  sources: SourceLine[]
}

/** identité et expérience du mercenaire, textes dans la langue de l'interface */
export interface MercenaryInfo {
  name: string
  /** type : Rogue Scout, Desert Mercenary, Iron Wolf, Barbarian… */
  kind: string
  /** acte d'embauche, 1 à 5 */
  act: number
  /** difficulté d'embauche : 1 normal, 2 cauchemar, 3 enfer */
  difficulty: number
  /** variante : nom de sa première compétence (Prayer, Holy Freeze…), vide si aucune */
  variant: string
  /**
   * compétence de la variante, identifiant indépendant de la langue (colonne `skill` de skills.txt : Prayer,
   * Holy Freeze, Cold Arrow…), vide si aucune ; donne son icône
   */
  variantSkill: string
  /** niveau de base de la compétence de variante, sans objets ; 0 sans compétence de variante */
  variantSkillLevel: number
  /** niveau de la compétence de variante avec les objets du mercenaire (+ toutes compétences…) ; 0 sans compétence */
  variantSkillLevelWithItems: number
  /**
   * détail par source du niveau avec objets : la base, puis les objets et bonus de sets, dont la somme donne
   * `variantSkillLevelWithItems` ; [] sans compétence de variante
   */
  variantSkillLevelSources: SourceLine[]
  /** auras données par les objets portés (pas celle de la variante), triées par identifiant ; [] sans aucune */
  auras: MercenaryAura[]
  dead: boolean
  level: number
  experience: number
  /** expérience au début du niveau actuel */
  levelExperience: number
  /** expérience du niveau suivant ; null au niveau maximum */
  nextLevelExperience: number | null
}

/** statistiques d'un porteur, de base ou avec ses objets */
export interface StatValues {
  strength: number
  dexterity: number
  /** null pour le mercenaire */
  vitality: number | null
  energy: number | null
  life: number
  mana: number | null
  stamina: number | null
  /** [normal, cauchemar, enfer], plafonnées */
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
  /** [jeu d'armes I, jeu d'armes II] */
  equipped: StatValues[]
  /** détail des valeurs avec objets, parallèle à `equipped` */
  equippedSources: StatBreakdown[]
  /**
   * objets inutilisables, parallèle à `equipped` : ids (`ItemRecord.id`) des objets portés et des charmes de
   * l'inventaire non comptés avec ce jeu d'armes, leurs conditions n'étant pas remplies (fond rouge, comme en jeu)
   */
  unusableItems: string[][]
}

/** `level` : pour les conditions de ses objets */
export interface MercenaryStats {
  level: number
  base: StatValues
  equipped: StatValues
  equippedSources: StatBreakdown
  /** défense, sans et avec objets ; `sources` s'additionnent en `withItems` */
  defense: { base: number; withItems: number; sources: SourceLine[] }
  /**
   * dégâts avec objets, un type par ligne et seulement ceux qui ne sont pas nuls, dans l'ordre physique, feu, froid,
   * foudre, poison, magie ; [] sans dégâts
   */
  damage: DamageLine[]
  /** ids (`ItemRecord.id`) des objets du mercenaire non comptés, leurs conditions n'étant pas remplies */
  unusableItems: string[]
}

/** type de dégâts, dans l'ordre de l'écran du jeu */
export type DamageKind = 'physical' | 'fire' | 'cold' | 'lightning' | 'poison' | 'magic'

/** dégâts d'un type : minimum, maximum et leur détail par source */
export interface DamageLine {
  kind: DamageKind
  min: number
  max: number
  /** poison seulement : durée en secondes ; null sinon */
  seconds: number | null
  /** lignes dont les `min` et les `max` s'additionnent en `min` et `max` */
  sources: DamageSourceLine[]
}

/** nature d'une ligne du détail des dégâts */
export type DamageSourceKind =
  | 'base'
  | 'item'
  | 'ownSetBonus'
  | 'setBonus'
  | 'percent'
  | 'strength'
  | 'dexterity'
  | 'rounding'

/** part d'une source dans les dégâts d'un type : son minimum et son maximum */
export interface DamageSourceLine {
  kind: DamageSourceKind
  /** nom de l'objet (item, ownSetBonus) ou du set (setBonus), dans la langue des objets ; null sinon */
  name: string | null
  /** setBonus seulement : nombre de pièces portées */
  pieces: number | null
  min: number
  max: number
}

/** nature d'une ligne du détail d'une valeur */
export type SourceKind =
  | 'base'
  | 'quest'
  | 'item'
  | 'ownSetBonus'
  | 'setBonus'
  | 'percent'
  | 'dexterity'
  | 'rounding'
  | 'penalty'
  | 'cap'

/** part d'une source dans une valeur ; les lignes d'une statistique s'additionnent en sa valeur avec objets */
export interface SourceLine {
  kind: SourceKind
  /** nom de l'objet (item, ownSetBonus) ou du set (setBonus), dans la langue des objets ; null sinon */
  name: string | null
  /** setBonus seulement : nombre de pièces portées */
  pieces: number | null
  /** `ItemRecord.id` de l'objet (item, ownSetBonus) ; null sinon */
  itemId: string | null
  value: number
}

/** détail par source de chaque valeur avec objets ; [] pour une valeur absente */
export interface StatBreakdown {
  strength: SourceLine[]
  dexterity: SourceLine[]
  vitality: SourceLine[]
  energy: SourceLine[]
  life: SourceLine[]
  mana: SourceLine[]
  stamina: SourceLine[]
  /** [normal, cauchemar, enfer] */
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
 * ligne de résultats : un objet, ou tous les exemplaires d'un même unique / objet de set / mot runique (celui-ci par
 * famille de base : arme, armure, heaume, bouclier)
 */
export interface ItemGroup {
  /** clé opaque : `unique:<id>`, `set:<id>`, `runeword:<nom normalisé>:<famille>` ou `item:<id>` */
  key: string
  items: ItemRecord[]
}

export interface ItemPage {
  /** nombre d'objets */
  total: number
  /** nombre de lignes (exemplaires d'un même unique / objet de set / mot runique regroupés) */
  entryTotal: number
  page: number
  size: number
  entries: ItemGroup[]
  categories: Facet[]
  qualities: Facet[]
  owners: Facet[]
  /** types de base de la catégorie choisie (petit / grand / géant charme…), vide sans catégorie */
  codes?: Facet[]
}

/** détail d'un coffre partagé (`GET /api/stash`) */
export interface StashDetail {
  /** objets listés */
  items: ItemRecord[]
  /** cases des onglets normaux prises par les objets cachés */
  hiddenCells: OccupiedCells[]
  /** objets cachés des onglets normaux : pour les layouts seulement, jamais listés ni comptés */
  hiddenItems: ItemRecord[]
}

export interface StashInfo {
  id: string
  name: string
  file: string
  /** type de partie, lu dans le nom du fichier (ModernSharedStash… : Reign of the Warlock, SharedStash… : Expansion) */
  gameKind: GameKind
  /** coffre hardcore (« HardCore » dans le nom du fichier) */
  hardcore: boolean
  lastModified: number
  tabCount: number
  itemCount: number
  error: string | null
  /** onglets normaux, vides compris */
  normalTabs: number
  /** coffre moderne : onglets Runes, Gems et Materials */
  materialsTab: boolean
  /** or total des onglets du coffre partagé */
  gold: number
  /** nombre de runes (piles comptées par quantité) */
  runes: number
  /** nombre de gemmes (piles comptées par quantité) */
  gems: number
  /** nombre de matériaux : clés, organes, essences… (piles comptées par quantité) */
  materials: number
  /** nombre d'objets uniques */
  uniques: number
  /** nombre d'objets de set */
  sets: number
  /** nombre de mots runiques */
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

/** destination d'un déplacement d'objet : propriétaire (id d'un personnage ou d'un coffre), place, emplacement, case */
export interface MoveDestination {
  owner: string
  /** clé d'emplacement : inventory, stash, cube, equipped, mercenary, stash-tab-<n> */
  place: string
  /** emplacement d'équipement 1 à 12, pour equipped et mercenary seulement */
  slot?: number
  /** case choisie ; absente : première case libre */
  cell?: { x: number; y: number }
}

/** avertissement d'un aperçu de déplacement, dans cet ordre : n'empêche pas le backend de déplacer */
export interface MoveWarning {
  kind: 'class' | 'level' | 'strength' | 'dexterity'
  /** dans la langue de l'interface */
  message: string
  required: number
  /** valeur effective du personnage (force ou dextérité : avec les bonus de son équipement) */
  actual: number
  /** force ou dextérité de base (sans bonus), montrée dans le message ; `null` pour la classe et le niveau */
  base: number | null
}

/** aperçu (ou résultat) d'un déplacement d'objet : place d'arrivée et empreinte de l'objet */
export interface MovePreview {
  location: string
  locationLabel: string
  x: number
  y: number
  contentHash: string
  warnings: MoveWarning[]
}

/** objet d'un aperçu de série : case (grille) ou emplacement (poupée) choisi, sinon le backend le place */
export interface MoveSeriesItem {
  itemId: string
  cell?: { x: number; y: number }
  slot?: number
}

/** réponse de l'aperçu d'une série, objet par objet dans l'ordre donné : aperçu accepté, ou refus */
export interface MoveSeriesPreview {
  items: { itemId: string; preview: MovePreview | null; error: { code: string; message: string } | null }[]
}

/**
 * clé d'une référence du tampon, donnée par sa vue et renvoyée pour la retirer :
 * `<dossier>/<fichier>|<liste>|<début>-<fin>|<identifiant>|<empreinte>`
 */
export type BufferReference = string

/** objet du tampon retrouvé dans sa sauvegarde, là où il est maintenant */
export interface BufferedItem {
  reference: BufferReference
  /** nom de l'objet, dans la langue des objets au moment de l'ajout */
  name: string
  /** `ItemRecord.id` de l'objet, là où il est maintenant */
  itemId: string
  ownerId: string
  /** "" = actifs */
  folder: string
  location: string
  /** dans la langue de l'interface */
  locationLabel: string
  x: number
  y: number
  /** taille de l'objet en cases d'inventaire, comme `DescribedItem.invWidth` / `invHeight` */
  invWidth: number
  invHeight: number
  /** emplacements d'équipement qui acceptent l'objet, comme `DescribedItem.equipSlots` */
  equipSlots: number[]
  /** empreinte de l'objet, à donner au déplacement */
  contentHash: string
  /** identifiant du jeu en double, comme `ItemRecord.duplicateId` */
  duplicateId: boolean
  /** l'objet décrit, comme `ItemRecord.item` */
  item: DescribedItem
}

/** référence retirée du tampon par cette lecture : objet disparu ou modifié */
export interface RemovedBufferItem {
  name: string
  reason: 'missing' | 'modified'
  /** la raison, dans la langue de l'interface, sans le nom de l'objet */
  message: string
}

/** référence gardée sans vérification : sa sauvegarde ne se lit pas */
export interface UnverifiedBufferItem {
  reference: BufferReference
  name: string
  /** `<dossier>/<fichier>` illisible */
  file: string
}

/** tampon de déplacement, chaque référence recherchée à nouveau dans les sauvegardes */
export interface BufferView {
  entries: BufferedItem[]
  removed: RemovedBufferItem[]
  unverified: UnverifiedBufferItem[]
}

/**
 * objet d'une liste de favoris : l'image de l'objet prise à son ajout (dans la langue des objets de ce moment), pour
 * le montrer même quand il n'est plus dans les sauvegardes, et les objets du dernier scan qui portent son identifiant
 */
export interface FavouriteItem {
  /** identifiant du jeu, 8 chiffres hexadécimaux en minuscules */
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
  /** objets listés qui portent cet identifiant : aucun = introuvable, plusieurs = identifiant en double */
  copies: ItemRecord[]
  /** dernier endroit où un scan l'a trouvé (gardé quand il est introuvable), null tant qu'aucun scan ne l'a trouvé */
  lastSeen: FavouriteLastSeen | null
}

/** dernier endroit où un scan a trouvé un favori : les champs de même nom d'`ItemRecord` */
export interface FavouriteLastSeen {
  ownerType: 'character' | 'stash'
  ownerId: string
  /** nom du propriétaire ; pour un coffre partagé, dans la langue du scan qui l'a vu */
  ownerName: string
  folder: string
  archived: boolean
  /** clé de l'emplacement (`inventory`, `equipped`, `stash-tab-2`…) */
  location: string
  /** case (colonne, ligne), ou numéro de l'emplacement d'équipement dans `x` */
  x: number
  y: number
}

/** liste de favoris nommée, ses objets dans l'ordre de leur ajout */
export interface FavouriteList {
  name: string
  entries: FavouriteItem[]
}

/** listes de favoris, triées par nom sans tenir compte de la casse : la réponse de toutes les routes des favoris */
export interface FavouritesView {
  lists: FavouriteList[]
}

/** réponse de « mettre une liste dans le tampon » : les deux vues, puis les noms des objets selon leur sort */
export interface FavouritesBufferResult {
  favourites: FavouritesView
  buffer: BufferView
  added: string[]
  alreadyInBuffer: string[]
  notFound: string[]
  /** identifiant en double : seul le premier exemplaire est entré dans le tampon */
  firstCopyOnly: string[]
}

/** état de la collection d'un mode : pas commencée, commencée, ou illisible (son fichier ne se lit pas) */
export type CollectionState = 'notStarted' | 'started' | 'unreadable'
/** origine d'une trouvaille : la Chronique du jeu, un scan, ou déjà là au démarrage (reprise de l'existant) */
export type FindOrigin = 'chronicle' | 'scan' | 'foundBefore'
/** état d'une entrée : jamais trouvée, trouvée et vue par le dernier scan, trouvée mais plus vue */
export type EntryState = 'missing' | 'owned' | 'notOwned'

/** collection du mode affiché, pour l'onglet Collection (`GET /api/collection`) ; dates en millisecondes */
export interface CollectionView {
  gameMode: GameMode
  state: CollectionState
  /** null sauf `started` */
  startedAt: number | null
  found: number
  /** entrées du catalogue du mode ; 0 si `unreadable` */
  total: number
  novelties: number
  /** libellé de chaque origine, dans la langue de l'interface */
  originLabels: Record<FindOrigin, string>
  /** uniques, objets de set, runes, mots runiques ; `notStarted` : leur total seul ; `unreadable` : aucune */
  categories: CollectionGroup[]
  /** les 20 trouvailles les plus récentes, la plus récente d'abord */
  lastFinds: RecentFind[]
  /** un point par jour local qui a une trouvaille, le plus ancien d'abord */
  progress: ProgressPoint[]
}

/** catégorie du mur ou l'un de ses sous-groupes, même forme à toute profondeur */
export interface CollectionGroup {
  key: string
  /** dans la langue de l'interface ; nom d'un set dans la langue des objets */
  label: string
  found: number
  total: number
  groups: CollectionGroup[]
  entries: CollectionEntry[]
}

/** ce qu'il y a à trouver : un unique, un objet de set, une rune ou un mot runique */
export interface CollectionEntry {
  /** `unique:<id>`, `set:<id>`, `rune:<code>` ou `runeword:<nom>` */
  key: string
  /** dans la langue des objets */
  name: string
  /** code de la base, pour son image ; null pour un mot runique */
  code: string | null
  category: string | null
  uniqueId: number | null
  setItemId: number | null
  /** codes des runes d'un mot runique, dans l'ordre ; vide sinon */
  runes: string[]
  state: EntryState
  /** null si `missing` */
  find: EntryFind | null
  /** exemplaires du dernier scan ; vide sauf `owned` */
  copies: CollectionCopy[]
}

export interface EntryFind {
  foundAt: number
  origin: FindOrigin
  /** ce qui l'a fait tomber (Chronique), dans la langue des objets ; null sinon */
  source: string | null
  /** pas encore vue */
  novelty: boolean
}

/** exemplaire d'une entrée : les champs de SetOwner, et l'objet qui le sertit s'il est dans une châsse */
export interface CollectionCopy extends SetOwner {
  /** nom de l'objet qui le sertit, dans la langue des objets ; null s'il n'est pas serti */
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
  /** jour local, `YYYY-MM-DD` */
  date: string
  /** entrées trouvées à la fin de ce jour */
  found: number
}

/**
 * copie de la collection du mode affiché gardée par une copie quotidienne (`GET /api/collection/copies`, la plus
 * récente d'abord) ; une copie illisible n'a ni date de début ni trouvailles, et ne se restaure pas
 */
export interface CollectionBackup {
  /** nom du dossier de la copie (`20261216-ROTW`) : la clé de la restauration, jamais affiché */
  day: string
  /** même jour, au format ISO (`2026-12-16`) */
  date: string
  readable: boolean
  /** début de la collection copiée, en millisecondes ; null si la copie est illisible */
  startedAt: number | null
  /** entrées trouvées de la collection copiée ; null si la copie est illisible */
  found: number | null
  /** début de la collection datée gardée par la copie ; null si elle n'en garde pas, ou si elle est illisible */
  datedStartedAt: number | null
  /** la collection datée gardée par la copie est illisible : elle n'est pas remise en place */
  datedUnreadable: boolean
  /** trophées gardés par la copie ; null s'ils sont illisibles */
  trophies: number | null
  /** un trophée de la copie a la date de début de la collection datée en cours : la restaurer finit celle-ci */
  currentWonAsTrophy: boolean
}

/**
 * choix de l'utilisateur entre deux collections datées, à la restauration d'une copie ou à l'import d'un zip : garder
 * celle en cours, ou la remplacer par celle apportée (celle en cours est mise de côté d'abord)
 */
export type DatedChoice = 'keep' | 'replace'

/**
 * ce qu'est devenue la collection datée apportée par une restauration ou un import : aucune à apporter, remise en
 * place, celle en cours gardée (choix), celle en cours remplacée, déjà un trophée, ou illisible
 */
export type DatedOutcome = 'none' | 'restored' | 'kept' | 'replaced' | 'alreadyTrophy' | 'unreadable'

/** collection restaurée depuis une copie (`POST /api/collection/restore`) */
export interface CollectionRestored {
  day: string
  startedAt: number
  found: number
  /** chemin complet du fichier de la collection remplacée, mis de côté ; null si le mode n'en avait pas */
  setAside: string | null
  /** ce qu'est devenue la collection datée de la copie */
  dated: DatedOutcome
  /** chemin complet du fichier de la collection datée en cours, remplacée ou finie, mis de côté ; null sinon */
  datedSetAside: string | null
  /** un trophée de la copie a la date de début de la collection datée en cours : déjà gagnée, elle est finie */
  datedWonAsTrophy: boolean
  /** trophées de la copie ajoutés à ceux du mode */
  trophiesAdded: number
}

/**
 * collection montrée par l'onglet Collection (`which` de `GET /api/collection`) : la globale, la collection datée en
 * cours, ou un trophée nommé par sa date de début (`TrophyEntry.startedAt`)
 */
export type CollectionChoice = { which: 'global' } | { which: 'dated' } | { which: 'trophy'; started: number }

/**
 * état de la collection datée d'un mode : aucune, en cours, en pause (réglage coupé), complète (trophée au prochain
 * scan) ou illisible (elle ne peut que se supprimer)
 */
export type DatedCollectionState = 'none' | 'inProgress' | 'paused' | 'complete' | 'unreadable'

/** collection datée du mode affiché ; dates en millisecondes */
export interface DatedCollectionSummary {
  state: DatedCollectionState
  /** null pour `none` et `unreadable` */
  startedAt: number | null
  /** null sauf `complete` */
  endedAt: number | null
  found: number
}

/** trophée : une collection datée complète, en lecture seule ; dates en millisecondes */
export interface TrophyEntry {
  startedAt: number
  endedAt: number
  found: number
}

/** collection datée du mode affiché et ses trophées (`GET /api/collection/dated`), pour le sélecteur de l'onglet */
export interface DatedCollections {
  /** réglage `datedCollections` ; faux : `dated.state` vaut `none` et `trophies` est vide */
  enabled: boolean
  /** entrées du catalogue du mode : les 100 % d'une collection datée */
  total: number
  dated: DatedCollectionSummary
  /** triés par date de début ; vide s'ils sont illisibles */
  trophies: TrophyEntry[]
  trophiesReadable: boolean
}

/** collection datée supprimée (`DELETE /api/collection/dated`) */
export interface DatedCollectionDeleted {
  /** trouvailles perdues ; null si elle était illisible */
  found: number | null
  /** chemin complet du fichier mis de côté ; null si elle n'avait pas de fichier */
  setAside: string | null
}

/** collection actuelle d'un mode, comparée à celle d'un zip d'import ; début et trouvailles null hors `started` */
export interface CurrentCollection {
  state: 'notStarted' | 'started' | 'unreadable'
  startedAt: number | null
  found: number | null
}

/** collection d'un mode contenue dans un zip d'import */
export interface ImportedCollection {
  mode: GameMode
  /** début, en millisecondes */
  startedAt: number
  found: number
  current: CurrentCollection
}

/** liste de favoris d'un mode contenue dans un zip d'import ; `exists` : elle remplace une liste du même nom */
export interface ImportedFavouriteList {
  mode: GameMode
  name: string
  exists: boolean
}

/** historique contenu dans un zip d'import ; `exists` : il remplace celui de l'application */
export interface ImportedHistory {
  history: 'scans' | 'backups'
  exists: boolean
}

/** contenu d'un zip d'export (`POST /api/data/import/inspect`), rien n'est écrit */
export interface DataImportInspection {
  /** moment de l'export, en millisecondes UTC */
  exportedAt: number
  applicationVersion: string
  /** le zip contient les réglages */
  settings: boolean
  collections: ImportedCollection[]
  favouriteLists: ImportedFavouriteList[]
  histories: ImportedHistory[]
  datedCollections: ImportedDatedCollection[]
  /** un élément par fichier de trophées du zip, dans l'ordre du zip */
  trophies: ImportedTrophies[]
}

/**
 * trophées d'un mode contenus dans un zip d'import : `trophies` ceux du zip, `trophiesAdded` ceux que l'import ajoute
 * (le mode n'a pas de trophée de même date de début ; tous si les trophées du mode sont illisibles)
 */
export interface ImportedTrophies {
  mode: GameMode
  trophies: number
  trophiesAdded: number
}

/**
 * collection datée d'un mode apportée par un zip d'import, ou ce que ses trophées seuls y font, comparée à celle en
 * cours du mode et à ses trophées ; dates en millisecondes
 */
export interface ImportedDatedCollection {
  mode: GameMode
  /** début de la collection datée du zip ; null si le zip n'apporte que des trophées, dont un finit celle en cours */
  startedAt: number | null
  /** début de la collection datée en cours ; null s'il n'y en a pas, ou si elle est illisible */
  currentStartedAt: number | null
  currentUnreadable: boolean
  /** un trophée du mode ou du zip a sa date de début : elle n'est pas remise en place */
  alreadyTrophy: boolean
  /** un trophée du zip a la date de début de la collection datée en cours : déjà gagnée, l'import la finit */
  currentWonAsTrophy: boolean
  /** une autre collection datée est en cours, lisible ou non : l'import demande le choix de l'utilisateur */
  choiceRequired: boolean
}

/** ce qu'un import a fait des collections datées d'un mode */
export interface DatedImported {
  mode: GameMode
  dated: DatedOutcome
  /** chemin complet du fichier de la collection datée en cours, remplacée ou finie, mis de côté ; null sinon */
  setAside: string | null
  /** un trophée du zip a la date de début de la collection datée en cours : déjà gagnée, elle est finie */
  wonAsTrophy: boolean
}

/** ce qu'un import a écrit (`POST /api/data/import`) */
export interface DataImportResult {
  settings: boolean
  collections: number
  favouriteLists: number
  histories: number
  datedCollections: DatedImported[]
  /** un élément par fichier de trophées du zip, dans l'ordre du zip */
  trophies: TrophiesImported[]
}

/** trophées du zip ajoutés à ceux d'un mode par un import ; 0 quand aucun n'était nouveau */
export interface TrophiesImported {
  mode: GameMode
  trophiesAdded: number
}

/** copie quotidienne des sauvegardes, dans le dossier des copies (`GET /api/backup/copies`, la plus récente d'abord) */
export interface BackupCopy {
  /** nom du dossier de la copie (`20261216-ROTW`) : la clé des autres routes de la copie, jamais affichée */
  day: string
  /** même jour, au format ISO (`2026-12-16`) */
  date: string
  characterCount: number
}

/** personnage restauré depuis une copie quotidienne (`POST /api/backup/copies/{day}/restore`) */
export interface RestoreResult {
  name: string
  /** "" = actifs */
  folder: string
  /** un personnage du même nom était à cette place */
  replaced: boolean
  /**
   * chemin complet du dossier où les fichiers remplacés ont été mis de côté, dans le dossier de données de
   * l'application (`C:\Users\player\.d2r-save-manager\set-aside\20261216\Lydia-143012`), null sans remplacement
   */
  setAside: string | null
  /** fichiers restaurés */
  files: string[]
}

/** codes d'erreur du backend : ceux de l'application, puis ceux de la couche HTTP ; la liste suit le contrat openapi.yaml */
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

/** corps de toute réponse d'erreur du backend, application comme couche HTTP */
export interface ApiErrorBody {
  code: ApiErrorCode
  /** dans la langue de l'interface */
  message: string
  /** moment de la réponse */
  timestamp: ApiInstant
}

/** erreur d'un appel : `code` est un ApiErrorCode, ou OFFLINE (backend injoignable, status 0), ou ERROR (corps illisible) */
export class ApiError extends Error {
  constructor(
    public readonly status: number,
    public readonly code: string,
    message: string,
  ) {
    super(message)
  }
}

/** corps d'erreur de l'API : code et message présents (sinon réponse d'un intermédiaire, sans corps exploitable) */
function isApiErrorBody(data: unknown): data is ApiErrorBody {
  const body = data as Partial<ApiErrorBody> | null
  return typeof body?.code === 'string' && typeof body.message === 'string'
}

/** en-têtes et corps d'une requête : rien, un zip (`Blob`) envoyé tel quel, ou des données en JSON */
function payload(body: unknown): Pick<RequestInit, 'headers' | 'body'> {
  if (body === undefined) return { headers: undefined, body: undefined }
  // type forcé : un navigateur peut nommer un zip application/x-zip-compressed, que le backend refuse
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
  // 204 : réponse sans contenu
  if (res.status === 204) return undefined as T
  return (await res.json()) as T
}

const enc = encodeURIComponent

/** paramètres de `GET /api/collection` : aucun pour la collection globale */
function collectionQuery(choice: CollectionChoice): string {
  if (choice.which === 'global') return ''
  return choice.which === 'dated' ? '?which=dated' : `?which=trophy&started=${choice.started}`
}

/** formats d'export de l'inventaire (`GET /api/items/export`) : CSV (zip d'un fichier par feuille), JSON, Excel */
export const EXPORT_FORMATS = ['csv', 'json', 'xlsx'] as const
export type ExportFormat = (typeof EXPORT_FORMATS)[number]

export const api = {
  status: () => request<Status>('GET', '/api/status'),
  rescan: () => request<Status>('POST', '/api/rescan'),
  settings: () => request<Settings>('GET', '/api/settings'),
  saveSettings: (s: Partial<Settings>) => request<Settings>('PUT', '/api/settings', s),
  scans: (page = 0, size = 20) => request<RunPage<ScanRun>>('GET', `/api/scans?page=${page}&size=${size}`),
  backup: () => request<BackupOverview>('GET', '/api/backup'),
  saveBackup: (b: Partial<BackupSettings> & { settingsVersion?: number }) =>
    request<BackupOverview>('PUT', '/api/backup', b),
  runBackup: () => request<BackupOverview>('POST', '/api/backup/run'),
  backupRuns: (page = 0, size = 20) =>
    request<RunPage<BackupRun>>('GET', `/api/backup/runs?page=${page}&size=${size}`),
  /** copies quotidiennes du dossier des copies, la plus récente d'abord */
  backupCopies: () => request<BackupCopy[]>('GET', '/api/backup/copies'),
  /** personnages d'une copie ; `folder` / `archived` donnent leur place dans la copie */
  backupCharacters: (day: string) => request<CharacterInfo[]>('GET', `/api/backup/copies/${enc(day)}/characters`),
  /** fiche d'un personnage d'une copie, en lecture seule */
  backupCharacter: (day: string, folder: string, name: string) =>
    request<CharacterDetail>(
      'GET',
      `/api/backup/copies/${enc(day)}/character?folder=${enc(folder)}&name=${enc(name)}`,
    ),
  /**
   * restaure un personnage d'une copie à sa place ; celui qu'il remplace est mis de côté dans le dossier `set-aside` du
   * dossier de données de l'application
   */
  restoreCharacter: (day: string, folder: string, name: string) =>
    request<RestoreResult>('POST', `/api/backup/copies/${enc(day)}/restore`, { folder, name }),
  /** ouvre le dossier de sauvegarde des réglages dans l'Explorateur Windows */
  openBackupFolder: () => request<void>('POST', '/api/backup/open-folder'),
  /** ouvre le dossier d'une copie datée dans l'Explorateur Windows */
  openBackupCopyFolder: (day: string) => request<void>('POST', `/api/backup/copies/${enc(day)}/open-folder`),
  /** envoie une copie datée à la corbeille de Windows */
  deleteBackupCopy: (day: string) => request<void>('DELETE', `/api/backup/copies/${enc(day)}`),

  folders: () => request<FolderInfo[]>('GET', '/api/folders'),
  createFolder: (name: string) => request<FolderInfo[]>('POST', '/api/folders', { name }),
  renameFolder: (name: string, newName: string, force = false) =>
    request<FolderInfo[]>('PATCH', `/api/folders/${enc(name)}`, { newName, force }),
  deleteFolder: (name: string) => request<FolderInfo[]>('DELETE', `/api/folders/${enc(name)}`),

  characters: () => request<CharacterInfo[]>('GET', '/api/characters'),
  character: (folder: string, name: string) =>
    request<CharacterDetail>('GET', `/api/character?folder=${enc(folder)}&name=${enc(name)}`),
  move: (characters: CharacterRef[], target: string, opts: { createTarget?: boolean; force?: boolean } = {}) =>
    request<{ moved: MoveResult[] }>('POST', '/api/characters/move', { characters, target, ...opts }),

  stashes: () => request<StashInfo[]>('GET', '/api/stashes'),
  stash: (id: string) => request<StashDetail>('GET', `/api/stash?id=${enc(id)}`),

  set: (key: string) => request<SetInfo>('GET', `/api/set?key=${enc(key)}`),

  unique: (id: number) => request<UniqueInfo>('GET', `/api/unique?id=${id}`),
  /** exemplaires d'un mot runique dont la base est de la même famille que `category` */
  runeword: (name: string, category: string) =>
    request<RunewordInfo>('GET', `/api/runeword?name=${enc(name)}&category=${enc(category)}`),

  /** aperçu du déplacement d'un objet : place d'arrivée et avertissements, rien n'est écrit */
  previewItemMove: (itemId: string, destination: MoveDestination) =>
    request<MovePreview>('POST', '/api/items/move/preview', { itemId, destination }),
  /**
   * aperçu d'une série vers la même destination, rien n'est écrit : chaque objet accepté est placé après les
   * précédents, un objet refusé ne prend pas de place
   */
  previewItemMoveSeries: (destination: MoveDestination, items: MoveSeriesItem[]) =>
    request<MoveSeriesPreview>('POST', '/api/items/move/preview-series', { destination, items }),
  /** déplace un objet, refusé s'il a changé depuis la lecture (`contentHash`) */
  moveItem: (itemId: string, contentHash: string, destination: MoveDestination) =>
    request<MovePreview>('POST', '/api/items/move', { itemId, contentHash, destination }),

  /** tampon de déplacement, chaque référence recherchée à nouveau dans les sauvegardes */
  buffer: () => request<BufferView>('GET', '/api/buffer'),
  /** met un objet dans le tampon (permis pendant que le jeu tourne : aucune sauvegarde n'est écrite) */
  addToBuffer: (itemId: string) => request<BufferView>('POST', '/api/buffer', { itemId }),
  /** retire une référence du tampon ; l'objet reste dans sa sauvegarde */
  removeFromBuffer: (reference: BufferReference) =>
    request<BufferView>('POST', '/api/buffer/remove', { reference }),
  /** vide le tampon ; les objets restent dans leurs sauvegardes */
  clearBuffer: () => request<BufferView>('DELETE', '/api/buffer'),

  /** dernières lignes du journal, filtrées par niveau minimal et par catégorie quand ils sont donnés */
  logs: (filter: LogFilter = {}) => {
    const qs = Object.entries(filter)
      .filter(([, v]) => v)
      .map(([k, v]) => `${k}=${enc(v)}`)
      .join('&')
    return request<LogView>('GET', qs ? `/api/logs?${qs}` : '/api/logs')
  },
  /** ouvre le dossier des journaux dans l'Explorateur (204) */
  openLogFolder: () => request<void>('POST', '/api/logs/open-folder'),

  /** listes de favoris, chaque objet recherché dans le dernier scan */
  favourites: () => request<FavouritesView>('GET', '/api/favourites'),
  createFavouriteList: (name: string) => request<FavouritesView>('POST', '/api/favourites', { name }),
  renameFavouriteList: (name: string, newName: string) =>
    request<FavouritesView>('PATCH', `/api/favourites/${enc(name)}`, { newName }),
  deleteFavouriteList: (name: string) => request<FavouritesView>('DELETE', `/api/favourites/${enc(name)}`),
  /**
   * adds an item (`ItemRecord.id`) to a list, at this index of its entries, otherwise at the end; an item already in the
   * list keeps its place
   */
  addFavourite: (list: string, itemId: string, position?: number) =>
    request<FavouritesView>('POST', `/api/favourites/${enc(list)}/items`, { itemId, position }),
  /** retire un objet d'une liste par son identifiant du jeu (`FavouriteItem.id`) */
  removeFavourite: (list: string, id: string) =>
    request<FavouritesView>('DELETE', `/api/favourites/${enc(list)}/items/${enc(id)}`),
  /** ajoute les objets trouvés d'une liste au tampon, sans toucher à la liste */
  favouritesToBuffer: (list: string) =>
    request<FavouritesBufferResult>('POST', `/api/favourites/${enc(list)}/buffer`),

  /** collection du mode affiché : la globale par défaut, sa collection datée ou l'un de ses trophées */
  collection: (choice: CollectionChoice = { which: 'global' }) =>
    request<CollectionView>('GET', `/api/collection${collectionQuery(choice)}`),
  /** collection datée du mode affiché et ses trophées */
  datedCollections: () => request<DatedCollections>('GET', '/api/collection/dated'),
  /** commence la collection datée du mode affiché, maintenant */
  startDatedCollection: () => request<{ startedAt: number }>('POST', '/api/collection/dated'),
  /** supprime la collection datée du mode affiché, après l'avoir mise de côté */
  deleteDatedCollection: () => request<DatedCollectionDeleted>('DELETE', '/api/collection/dated'),
  /** efface les nouveautés de la collection du mode affiché ; renvoie leur nombre */
  markCollectionSeen: () => request<{ seen: number }>('POST', '/api/collection/seen'),
  /** copies de la collection du mode affiché gardées par les copies quotidiennes, la plus récente d'abord */
  collectionCopies: () => request<CollectionBackup[]>('GET', '/api/collection/copies'),
  /**
   * remplace la collection du mode affiché par sa copie du dossier daté `day` ; l'actuelle est mise de côté. `dated` :
   * le choix de l'utilisateur quand la copie garde une autre collection datée que celle en cours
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
  /**
   * URL de téléchargement de tout l'inventaire (sans recherche ni filtre) : on y navigue, sans fetch,
   * et le backend nomme le fichier (Content-Disposition)
   */
  exportUrl: (format: ExportFormat) => `/api/items/export?format=${format}`,

  /** URL de téléchargement du zip des données de l'application : on y navigue, le backend nomme le fichier */
  dataExportUrl: () => '/api/data/export',
  /** ce que contient un zip d'export et ce qu'il remplacerait ; rien n'est écrit */
  inspectDataImport: (zip: Blob) => request<DataImportInspection>('POST', '/api/data/import/inspect', zip),
  /** importe un zip d'export : ses fichiers remplacent ceux de l'application, sans copie de ce qu'ils remplacent */
  importData: (zip: Blob, dated?: DatedChoice) =>
    request<DataImportResult>('POST', dated ? `/api/data/import?dated=${dated}` : '/api/data/import', zip),
}
