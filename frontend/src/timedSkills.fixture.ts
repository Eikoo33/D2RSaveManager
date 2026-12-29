// Shared test data: skills with a duration that a character can have active. Outside the application.
import type { TimedSkillOption } from './api'

/** skill with a duration, not chosen, whose level comes from the weapon set I; `over` replaces the given fields */
export const timedSkill = (skillId: number, name: string, over: Partial<TimedSkillOption> = {}): TimedSkillOption => ({
  skillId,
  name,
  icon: name.toLowerCase().replace(/\s+/g, ''),
  level: 7,
  weaponSet: 1,
  reachesMercenary: false,
  excludes: [],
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
/** skills of a Druid: two shapes that exclude each other, and a skill that asks for one of them */
export const WEREWOLF = timedSkill(223, 'Werewolf', { excludes: [228] })
export const WEREBEAR = timedSkill(228, 'Werebear', { excludes: [223, 232] })
export const FERAL_RAGE = timedSkill(232, 'Feral Rage', { excludes: [228], asksFor: 223 })
