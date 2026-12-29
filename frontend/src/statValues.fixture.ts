// Shared test data: statistics of a bearer (character sheets of the tests). Outside the application.
import type {
  AdvancedStatLine,
  CharacterStats,
  DamageLine,
  DetailedValue,
  PassiveChance,
  SourceLine,
  StatBreakdown,
  StatsWithSkills,
  StatValues,
  WeaponStats,
} from './api'

/** statistics of a bearer; `over` replaces the given fields */
export const statValues = (over: Partial<StatValues> = {}): StatValues => ({
  strength: 30,
  dexterity: 20,
  vitality: 25,
  energy: 10,
  life: 55,
  mana: 10,
  stamina: 84,
  resistances: { fire: [0, -40, -100], cold: [0, -40, -100], lightning: [0, -40, -100], poison: [0, -40, -100] },
  maxResistances: { fire: 75, cold: 75, lightning: 75, poison: 75 },
  attackSpeed: 0,
  castRate: 0,
  hitRecovery: 0,
  runWalk: 0,
  blockRate: 0,
  magicFind: 0,
  goldFind: 0,
  damageReduced: 0,
  damageReducedPercent: 0,
  magicDamageReduced: 0,
  ...over,
})

/** breakdown by source without any line; `over` replaces the given fields */
export const breakdown = (over: Partial<StatBreakdown> = {}): StatBreakdown => ({
  strength: [],
  dexterity: [],
  vitality: [],
  energy: [],
  life: [],
  mana: [],
  stamina: [],
  resistances: { fire: [[], [], []], cold: [[], [], []], lightning: [[], [], []], poison: [[], [], []] },
  attackSpeed: [],
  castRate: [],
  hitRecovery: [],
  runWalk: [],
  blockRate: [],
  magicFind: [],
  goldFind: [],
  damageReduced: [],
  damageReducedPercent: [],
  magicDamageReduced: [],
  ...over,
})

/** line of the advanced statistics, given by a single item; `over` replaces the given fields */
export const advancedLine = (over: Partial<AdvancedStatLine> = {}): AdvancedStatLine => ({
  stat: 'item_magicbonus',
  layer: 0,
  text: '74% Better Chance of Getting Magic Items',
  value: 74,
  numbered: true,
  sources: [{ kind: 'item', name: 'Shako', pieces: null, itemId: 'Shako', value: 74 }],
  ...over,
})

/** defence or attack rating that no item changes, without a detail */
export const detailedValue = (base = 0, withItems = base): DetailedValue => ({ base, withItems, sources: [] })

/** line of a passive skill in the detail of a value */
export const skillLine = (name: string, level: number, value: number): SourceLine => ({
  kind: 'skill',
  name,
  pieces: null,
  itemId: null,
  level,
  value,
})

/** line of an item in the detail of a value; its name is its identifier too */
export const itemLine = (name: string, value: number): SourceLine => ({
  kind: 'item',
  name,
  pieces: null,
  itemId: name,
  value,
})

/** chances of the reference character Valhara, an Amazon: two rolls for the critical strike, one for the pierce */
export const CRITICAL_STRIKE: PassiveChance = {
  kind: 'criticalStrike',
  value: 75,
  text: '75% Chance of Critical Strike',
  rolls: [
    { chance: 63, value: 63, sources: [skillLine('Critical Strike', 15, 63)] },
    { chance: 33, value: 12, sources: [itemLine('Highlord’s Wrath', 33)] },
  ],
}
export const PIERCE: PassiveChance = {
  kind: 'pierce',
  value: 98,
  text: '98% Chance to Pierce',
  rolls: [{ chance: 98, value: 98, sources: [skillLine('Pierce', 8, 65), itemLine('Razortail', 33)] }],
}

/** values that the skills change, none here; `over` replaces the given fields */
export const statsWithSkills = (over: Partial<StatsWithSkills> = {}): StatsWithSkills => ({
  life: null,
  mana: null,
  stamina: null,
  resistances: { fire: null, cold: null, lightning: null, poison: null },
  maxResistances: { fire: null, cold: null, lightning: null, poison: null },
  defense: null,
  attackRating: null,
  damage: null,
  advanced: [],
  ...over,
})

const damageLine = (kind: DamageLine['kind'], min: number, max: number): DamageLine => ({
  min,
  max,
  sources: [],
  ...(kind === 'poison' ? { kind, seconds: 4 } : { kind, seconds: null }),
})
/** the two weapons of the reference character Picsou, with the weapon set I: the right hand, then the left one */
export const TWO_WEAPONS: WeaponStats[] = (
  [
    ['Grief', 'grief', 17, 63, [445, 451], [462, 470]],
    ['Phase Blade', 'phase-blade', 12, 33, [45, 51], [62, 70]],
  ] as const
).map(([name, itemId, fireMin, fireMax, items, skills]) => {
  const damage = ([min, max]: readonly [number, number]) => [
    damageLine('physical', min, max),
    damageLine('fire', fireMin, fireMax),
    damageLine('cold', 15, 45),
    damageLine('lightning', 1, 8),
    damageLine('poison', 46, 46),
  ]
  const sources: SourceLine[] = [
    { kind: 'base', name: null, pieces: null, itemId: null, value: 500 },
    { kind: 'item', name: 'Ring', pieces: null, itemId: 'ring', value: 468 },
    skillLine('Blade Mastery', 6, 774),
  ]
  const attackRating = { value: 1742, sources }
  return {
    name,
    itemId,
    attackRating: detailedValue(500, 968),
    damage: damage(items),
    withSkills: { attackRating, damage: damage(skills) },
  }
})

/** statistics of a character without points to spend, same values for the base and the two weapon sets */
export const characterStats = (damage: CharacterStats['damage'] = [[], []]): CharacterStats => ({
  unusedStatPoints: 0,
  unusedSkillPoints: 0,
  base: statValues(),
  equipped: [statValues(), statValues()],
  equippedSources: [breakdown(), breakdown()],
  unusableItems: [[], []],
  defense: [detailedValue(), detailedValue()],
  attackRating: [detailedValue(), detailedValue()],
  damage,
  advanced: [[], []],
  withSkills: [null, null],
  passiveChances: [[], []],
  passiveSkills: [[], []],
  timedSkills: [[], []],
  mercenaryTimedSkills: [],
  skillButtons: [null, null],
})
