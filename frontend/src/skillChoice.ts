import type { GameMode, Shape, SheetChoice } from './api'
import { choiceKey, storeChoice, storedChoice } from './storedChoice'

/**
 * Skills of the two buttons of a character chosen by the user, with the shape of a Druid and Holy Shield, and the
 * attack skill of its mercenary, remembered in the browser per game mode and per character. Only what the user changed
 * is kept: a button left alone follows the save, and the mercenary has its default skill.
 */

/** skill of a button with the weapon set I or II */
const BUTTONS = ['leftSkill1', 'rightSkill1', 'leftSkill2', 'rightSkill2'] as const
export type SkillButtonKey = (typeof BUTTONS)[number]

/** choice of a character, as the request of its sheet takes it; by default, nothing is chosen */
export type SkillChoice = Omit<SheetChoice, 'auras'>

/** choice remembered for a character, the default when there is none or when it is unreadable */
export function skillChoice(mode: GameMode, characterId: string): SkillChoice {
  const saved = storedChoice(choiceKey('skills', mode, characterId))
  if (!isSkillChoice(saved)) return {}
  // these fields only: the choice goes as it is into the request
  const { leftSkill1, rightSkill1, leftSkill2, rightSkill2, shape, holyShield, mercenarySkill } = saved
  return { leftSkill1, rightSkill1, leftSkill2, rightSkill2, shape, holyShield, mercenarySkill }
}

/** the backend refuses the whole sheet for a value that it cannot read: each one is checked */
function isSkillChoice(saved: unknown): saved is SkillChoice {
  if (!(saved instanceof Object)) return false
  const choice = saved as SkillChoice
  return (
    [...BUTTONS, 'mercenarySkill' as const].every(
      (skill) => choice[skill] === undefined || Number.isInteger(choice[skill]),
    ) &&
    [undefined, 'werewolf', 'werebear'].includes(choice.shape) &&
    [undefined, true, false].includes(choice.holyShield)
  )
}

/** chooses the skill of a button; the one that it holds in the save (`savedSkillId`) leaves the button to the save */
export function chooseSkill(
  mode: GameMode,
  characterId: string,
  button: SkillButtonKey,
  skillId: number,
  savedSkillId: number,
) {
  change(mode, characterId, { [button]: skillId === savedSkillId ? undefined : skillId })
}

/** chooses the shape of a Druid for the skills that it can use in both */
export function chooseShape(mode: GameMode, characterId: string, shape: Shape) {
  change(mode, characterId, { shape })
}

/** makes Holy Shield count or not */
export function switchHolyShield(mode: GameMode, characterId: string, on: boolean) {
  change(mode, characterId, { holyShield: on || undefined })
}

/** chooses the attack skill of the mercenary; the one it has by default (`defaultSkillId`) is not kept */
export function chooseMercenarySkill(mode: GameMode, characterId: string, skillId: number, defaultSkillId: number) {
  change(mode, characterId, { mercenarySkill: skillId === defaultSkillId ? undefined : skillId })
}

/** whether a button was changed: there is then something to forget (`backToSavedSkills`) */
export const hasChosenSkills = (choice: SkillChoice) => BUTTONS.some((button) => choice[button] !== undefined)

/** gives the buttons of both weapon sets back to the save; the shape, Holy Shield and the mercenary stay */
export function backToSavedSkills(mode: GameMode, characterId: string) {
  change(mode, characterId, Object.fromEntries(BUTTONS.map((button) => [button, undefined])))
}

/** remembers what changes in the choice; a field that becomes undefined is forgotten */
function change(mode: GameMode, characterId: string, changed: SkillChoice) {
  storeChoice(choiceKey('skills', mode, characterId), { ...skillChoice(mode, characterId), ...changed })
}
