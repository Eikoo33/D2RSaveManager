import { ref } from 'vue'
import type { GameMode, TimedSkillOption } from './api'
import { choiceKey, storeChoice, storedChoice, type TimedSkillsOf } from './storedChoice'

/**
 * Skills with a duration that the user says are active on a character, such as Battle Orders, remembered in the
 * browser per game mode and per character: their identifiers (`TimedSkillOption.id`), which tell the skill of the
 * character from the same one of an item. A skill that the sheet does not offer at the moment stays in the choice (Holy
 * Shield, while the weapon set shown has no shield): the backend ignores it. The skills that the items of the mercenary
 * cast are a choice of their own (`mercenaryTimedSkills`).
 */

/** one more after each change: what shows the choice then reads it again */
const changes = ref(0)

/** identifier of a skill; an older choice holds the number of the skill, which is the identifier of the own one */
const isId = (saved: unknown) => /^\d+i?$/.test(String(saved))

/** skills chosen for a character; none when there is no choice or when it is unreadable */
export function timedSkillChoice(mode: GameMode, characterId: string, what: TimedSkillsOf = 'timedSkills'): string[] {
  void changes.value
  const saved = storedChoice(choiceKey(what, mode, characterId))
  return Array.isArray(saved) && saved.every(isId) ? saved.map(String) : []
}

/** makes a skill active or not; the chosen skills that cannot be active with it are left */
export function switchTimedSkill(
  mode: GameMode,
  characterId: string,
  { id, excludes }: Pick<TimedSkillOption, 'id' | 'excludes'>,
  on: boolean,
  what: TimedSkillsOf = 'timedSkills',
) {
  const left = on ? [id, ...excludes] : [id]
  const others = timedSkillChoice(mode, characterId, what).filter((other) => !left.includes(other))
  store(what, mode, characterId, on ? [...others, id] : others)
}

/** no skill of the character is active any more */
export const forgetTimedSkills = (mode: GameMode, characterId: string) =>
  store('timedSkills', mode, characterId, [])

function store(what: TimedSkillsOf, mode: GameMode, characterId: string, ids: string[]) {
  storeChoice(choiceKey(what, mode, characterId), ids)
  changes.value++
}

/** the active skills, as the backend reads them; undefined, so not in the request, when there is none */
export const timedSkillsParameter = (ids: string[]) => ids.join(',') || undefined

/** a skill, with the skills that ask for it: a shape and what is done in it */
export interface SkillBranch {
  option: TimedSkillOption
  dependents: TimedSkillOption[]
}

/**
 * The skills offered, in groups of which a single skill can be active, in the order of the list. A skill that nothing
 * offered excludes is alone in its group. The skills that exclude each other all exclude the same ones. The skill of an
 * item comes right after the same one of the character.
 */
export function timedSkillGroups(options: TimedSkillOption[]): SkillBranch[][] {
  const own = options.filter((o) => !options.some(({ id }) => id === o.asksFor))
  const groups = own.map((o) => own.filter((other) => other === o || o.excludes.includes(other.id)))
  const place = (o: TimedSkillOption) => own.findIndex(({ skillId }) => skillId === o.skillId)
  return groups
    .filter(([first], i) => first === own[i])
    .map((group) =>
      group
        .sort((a, b) => place(a) - place(b))
        .map((option) => ({ option, dependents: options.filter((o) => o.asksFor === option.id) })),
    )
}
