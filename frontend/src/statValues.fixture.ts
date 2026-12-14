// Données de test partagées : statistiques d'un porteur (fiches de personnage des tests). Hors application.
import type { CharacterStats, StatBreakdown, StatValues } from './api'

/** statistiques d'un porteur ; `over` remplace les champs donnés */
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

/** détail par source sans aucune ligne ; `over` remplace les champs donnés */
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

/** statistiques d'un personnage sans points à dépenser, mêmes valeurs pour la base et les deux jeux d'armes */
export const characterStats = (): CharacterStats => ({
  unusedStatPoints: 0,
  unusedSkillPoints: 0,
  base: statValues(),
  equipped: [statValues(), statValues()],
  equippedSources: [breakdown(), breakdown()],
  unusableItems: [[], []],
})
