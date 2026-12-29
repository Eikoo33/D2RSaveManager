// Shared test data: skills with a duration that a character can have active. Outside the application.
import type { TimedSkillOption } from './api'

/** skill with a duration, not chosen, whose level comes from the weapon set I; `over` replaces the given fields */
export const timedSkill = (skillId: number, name: string, over: Partial<TimedSkillOption> = {}): TimedSkillOption => ({
  id: String(skillId),
  skillId,
  name,
  icon: name.toLowerCase().replace(/\s+/g, ''),
  level: 7,
  item: null,
  weaponSet: 1,
  reachesMercenary: false,
  excludes: [],
  group: null,
  asksFor: null,
  chosen: false,
  active: false,
  ...over,
})

/** skills of the reference character Picsou, a Barbarian: the weapon set II gives their level */
export const SHOUT = timedSkill(138, 'Shout', { level: 13, weaponSet: 2, reachesMercenary: true })
export const CONCENTRATE = timedSkill(144, 'Concentrate', { level: 8, weaponSet: 2 })
export const BATTLE_ORDERS = timedSkill(149, 'Battle Orders', { level: 32, weaponSet: 2, reachesMercenary: true })
/** skill of a Sorceress, which gives its colour to the damages that count it */
export const ENCHANT = timedSkill(52, 'Enchant')
/** cold armours of a Sorceress, which exclude each other */
export const FROZEN_ARMOR = timedSkill(40, 'Frozen Armor', { excludes: ['50', '60'], group: 1 })
export const SHIVER_ARMOR = timedSkill(50, 'Shiver Armor', { excludes: ['40', '60'], group: 1 })
export const CHILLING_ARMOR = timedSkill(60, 'Chilling Armor', { excludes: ['40', '50'], group: 1 })
/** Chilling Armor as Fortitude casts it, for a character without the skill */
export const FORTITUDE_ARMOR = timedSkill(60, 'Chilling Armor', {
  id: '60i',
  level: 15,
  group: 1,
  item: { name: 'Fortitude', trigger: 'struck', chance: 20 },
})
/** Venom and Fade as Treachery casts them */
export const TREACHERY_VENOM = timedSkill(278, 'Venom', {
  id: '278i',
  level: 15,
  item: { name: 'Treachery', trigger: 'striking', chance: 25 },
})
export const TREACHERY_FADE = timedSkill(267, 'Fade', {
  id: '267i',
  level: 15,
  group: 2,
  item: { name: 'Treachery', trigger: 'struck', chance: 5 },
})
/** skills of a Druid: two shapes that exclude each other, and for each one a skill that asks for it */
export const WEREWOLF = timedSkill(223, 'Werewolf', { excludes: ['228', '233'], group: 3 })
export const WEREBEAR = timedSkill(228, 'Werebear', { excludes: ['223', '232'], group: 3 })
export const FERAL_RAGE = timedSkill(232, 'Feral Rage', { excludes: ['228', '233'], group: 3, asksFor: '223' })
export const MAUL = timedSkill(233, 'Maul', { excludes: ['223', '232'], group: 3, asksFor: '228' })

/** a skill of the character and the same one of an item, offered together: they exclude each other too */
export const bothSources = (own: TimedSkillOption, item: TimedSkillOption): TimedSkillOption[] => [
  { ...own, excludes: [...own.excludes, item.id] },
  { ...item, excludes: [...own.excludes, own.id] },
]
