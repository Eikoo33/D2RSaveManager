import type { AuraOption, GameMode } from './api'
import { choiceKey, storeChoice, storedChoice } from './storedChoice'

/**
 * Auras of the items and of the mercenary that count in the values "With skills" of a character, chosen by the user and
 * remembered in the browser, per game mode and per character. An aura is named by its key `<origin>:<skill id>`. The
 * origin is `item`, `mercenary` or `mercenaryItem`. The aura of the character itself is the one of its right button
 * (`skillChoice.ts`).
 */

/** choice of a character; by default every aura counts */
export interface AuraChoice {
  /** keys of the auras that the user switched off */
  off: string[]
}

/** choice remembered for a character, the default when there is none or when it is unreadable */
export function auraChoice(mode: GameMode, characterId: string): AuraChoice {
  const saved = storedChoice(choiceKey('auras', mode, characterId)) as Partial<AuraChoice> | null
  // an older version also stored the own aura of the character (`own`): it is left out
  return isKeys(saved?.off) ? { off: saved.off } : defaultChoice()
}

const defaultChoice = (): AuraChoice => ({ off: [] })

const isKeys = (off: unknown): off is string[] => Array.isArray(off) && off.every((key) => typeof key === 'string')

/** switches an aura on or off */
export function switchAura(mode: GameMode, characterId: string, key: string, on: boolean) {
  const others = auraChoice(mode, characterId).off.filter((k) => k !== key)
  storeChoice(choiceKey('auras', mode, characterId), { off: on ? others : [...others, key] })
}

/** keys of the `available` auras that count; an aura of the choice that is no longer available is ignored */
export function countedAuras(available: string[], choice: AuraChoice): Set<string> {
  return new Set(available.filter((key) => !choice.off.includes(key)))
}

/** the auras of `options` that count, as the backend reads them; without a `choice`, those that it counts by default */
export const chosenAuras = (options: AuraOption[], choice = defaultChoice()) =>
  aurasParameter(
    countedAuras(
      options.map((o) => o.key),
      choice,
    ),
  )

/** the auras that count, as the backend reads them: keys sorted and separated by commas, '' when there is none */
export function aurasParameter(counted: Set<string>): string {
  return [...counted].sort().join(',')
}
