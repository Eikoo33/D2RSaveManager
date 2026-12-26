// Shared test data: statistics of a bearer (character sheets of the tests). Outside the application.
import type { AdvancedStatLine, CharacterStats, DetailedValue, StatBreakdown, StatValues } from './api'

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
})
