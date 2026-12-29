import { ref } from 'vue'
import type { GameMode, TimedSkillOption } from './api'
import { choiceKey, storeChoice, storedChoice } from './storedChoice'

/**
 * Skills with a duration that the user says are active on a character, such as Battle Orders, remembered in the
 * browser per game mode and per character: their identifiers. A skill that the sheet does not offer at the moment stays
 * in the choice (Holy Shield, while the weapon set shown has no shield): the backend ignores it.
 */

/** one more after each change: what shows the choice then reads it again */
const changes = ref(0)

/** skills chosen for a character; none when there is no choice or when it is unreadable */
export function timedSkillChoice(mode: GameMode, characterId: string): number[] {
  void changes.value
  const saved = storedChoice(choiceKey('timedSkills', mode, characterId))
  return Array.isArray(saved) && saved.every(Number.isInteger) ? saved : []
}

/** makes a skill active or not; the chosen skills that cannot be active with it are left */
export function switchTimedSkill(
  mode: GameMode,
  characterId: string,
  { skillId, excludes }: Pick<TimedSkillOption, 'skillId' | 'excludes'>,
  on: boolean,
) {
  const left = on ? [skillId, ...excludes] : [skillId]
  const others = timedSkillChoice(mode, characterId).filter((id) => !left.includes(id))
  store(mode, characterId, on ? [...others, skillId] : others)
}

/** no skill is active any more */
export const forgetTimedSkills = (mode: GameMode, characterId: string) => store(mode, characterId, [])

function store(mode: GameMode, characterId: string, skillIds: number[]) {
  storeChoice(choiceKey('timedSkills', mode, characterId), skillIds)
  changes.value++
}

/** the active skills, as the backend reads them; undefined, so not in the request, when there is none */
export const timedSkillsParameter = (skillIds: number[]) => skillIds.join(',') || undefined
