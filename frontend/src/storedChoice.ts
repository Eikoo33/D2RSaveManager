import type { GameMode } from './api'

/**
 * Choices made on the sheet of a character and remembered in the browser, per game mode and per character:
 * `auraChoice.ts`, `skillChoice.ts` and `timedSkillChoice.ts`.
 */

/** whose active skills a choice holds: those of the character, or those that the items of its mercenary cast */
export type TimedSkillsOf = 'timedSkills' | 'mercenaryTimedSkills'

/** browser key of a choice for a character (`CharacterInfo.id`) in a game mode */
export const choiceKey = (what: 'auras' | 'skills' | TimedSkillsOf, mode: GameMode, characterId: string) =>
  `d2r.${what}.${mode.gameKind}.${mode.hardcore ? 'hardcore' : 'softcore'}.${characterId}`

/** value stored under a key, whose shape is still to check; null when there is none or when it cannot be read */
export function storedChoice(key: string): unknown {
  try {
    return JSON.parse(localStorage.getItem(key) ?? 'null')
  } catch {
    return null
  }
}

export function storeChoice(key: string, choice: object) {
  localStorage.setItem(key, JSON.stringify(choice))
}
