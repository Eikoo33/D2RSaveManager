import type { AuraOption, GameMode } from './api'

/**
 * Auras that count in the values "With skills" of a character, chosen by the user and remembered in the browser, per
 * game mode and per character. An aura is named by its key `<origin>:<skill id>`. The origin is `own` (the character's
 * own auras, at most one counts) or, for an aura from elsewhere, `item`, `mercenary` or `mercenaryItem`.
 */

/** choice of a character; by default no own aura counts, and every aura from elsewhere does */
export interface AuraChoice {
  /** key of the own aura chosen, null for none */
  own: string | null
  /** keys of the auras from elsewhere that the user switched off */
  off: string[]
}

/** browser key of a character (`CharacterInfo.id`) in a game mode */
const storageKey = (mode: GameMode, characterId: string) =>
  `d2r.auras.${mode.gameKind}.${mode.hardcore ? 'hardcore' : 'softcore'}.${characterId}`

/** choice remembered for a character, the default when there is none or when it is unreadable */
export function auraChoice(mode: GameMode, characterId: string): AuraChoice {
  try {
    const saved = JSON.parse(localStorage.getItem(storageKey(mode, characterId)) ?? 'null')
    if (isAuraChoice(saved)) return saved
  } catch {
    // unreadable value: default
  }
  return defaultChoice()
}

const defaultChoice = (): AuraChoice => ({ own: null, off: [] })

function isAuraChoice(saved: Partial<AuraChoice> | null): saved is AuraChoice {
  const isKey = (key: unknown) => typeof key === 'string'
  return (
    saved !== null &&
    (saved.own === null || isKey(saved.own)) &&
    Array.isArray(saved.off) &&
    saved.off.every(isKey)
  )
}

/** chooses the own aura that counts, in place of the previous one; null for none */
export function chooseOwnAura(mode: GameMode, characterId: string, own: string | null) {
  remember(mode, characterId, { ...auraChoice(mode, characterId), own })
}

/** switches an aura from elsewhere on or off */
export function switchAura(mode: GameMode, characterId: string, key: string, on: boolean) {
  const { own, off } = auraChoice(mode, characterId)
  const others = off.filter((k) => k !== key)
  remember(mode, characterId, { own, off: on ? others : [...others, key] })
}

function remember(mode: GameMode, characterId: string, choice: AuraChoice) {
  localStorage.setItem(storageKey(mode, characterId), JSON.stringify(choice))
}

/** keys of the `available` auras that count; an aura of the choice that is no longer available is ignored */
export function countedAuras(available: string[], choice: AuraChoice): Set<string> {
  return new Set(available.filter((key) => (key.startsWith('own:') ? key === choice.own : !choice.off.includes(key))))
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
