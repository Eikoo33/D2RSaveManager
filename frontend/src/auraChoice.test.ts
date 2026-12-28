/** @module-tag unit */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { GameMode } from './api'
import { auraChoice, aurasParameter, chooseOwnAura, countedAuras, switchAura } from './auraChoice'

const SOFTCORE: GameMode = { gameKind: 'rotw', hardcore: false }
const HARDCORE: GameMode = { gameKind: 'rotw', hardcore: true }
const EXPANSION: GameMode = { gameKind: 'expansion', hardcore: false }

beforeEach(() => localStorage.clear())
afterEach(() => vi.unstubAllGlobals())

describe('auras chosen for a character', () => {
  it('has no own aura and no aura switched off until a choice is remembered', () => {
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ own: null, off: [] })
  })

  it('remembers one own aura at most, the last chosen, or none once it is cleared', () => {
    chooseOwnAura(SOFTCORE, '/Eikar', 'own:113')
    chooseOwnAura(SOFTCORE, '/Eikar', 'own:98')
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ own: 'own:98', off: [] })
    chooseOwnAura(SOFTCORE, '/Eikar', null)
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ own: null, off: [] })
  })

  it('keeps the choice of a character for itself, in the game mode it was made in only', () => {
    chooseOwnAura(SOFTCORE, '/Eikar', 'own:113')
    expect(auraChoice(SOFTCORE, '/Lydia').own).toBeNull()
    expect(auraChoice(HARDCORE, '/Eikar').own).toBeNull()
    expect(auraChoice(EXPANSION, '/Eikar').own).toBeNull()
  })

  it('switches the auras from elsewhere off and on again one by one, beside the own aura', () => {
    switchAura(SOFTCORE, '/Eikar', 'mercenary:98', false)
    chooseOwnAura(SOFTCORE, '/Eikar', 'own:113')
    switchAura(SOFTCORE, '/Eikar', 'item:123', false)
    switchAura(SOFTCORE, '/Eikar', 'item:123', false)
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ own: 'own:113', off: ['mercenary:98', 'item:123'] })
    switchAura(SOFTCORE, '/Eikar', 'mercenary:98', true)
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ own: 'own:113', off: ['item:123'] })
  })

  it('keeps the choice in the browser, one key per game mode and per character', () => {
    chooseOwnAura(SOFTCORE, '/Eikar', 'own:113')
    switchAura(HARDCORE, 'Archive/Lydia', 'mercenary:98', false)
    expect({ ...localStorage }).toEqual({
      'd2r.auras.rotw.softcore./Eikar': '{"own":"own:113","off":[]}',
      'd2r.auras.rotw.hardcore.Archive/Lydia': '{"own":null,"off":["mercenary:98"]}',
    })
  })

  it.each([
    ['text that is not JSON', '{own'],
    ['null', 'null'],
    ['no field', '{}'],
    ['an own aura that is not a key', '{"own":113,"off":[]}'],
    ['switched off auras that are not a list', '{"own":"own:113","off":"item:123"}'],
    ['a switched off aura that is not a key', '{"own":"own:113","off":["item:123",98]}'],
  ])('starts again from the default when the stored value is malformed: %s', (_, stored) => {
    localStorage.setItem('d2r.auras.rotw.softcore./Eikar', stored)
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ own: null, off: [] })
    switchAura(SOFTCORE, '/Eikar', 'mercenary:98', false)
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ own: null, off: ['mercenary:98'] })
  })

  it('has the default choice when the storage of the browser cannot be read', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('storage refused')
      },
    })
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ own: null, off: [] })
  })
})

describe('auras that count', () => {
  const AVAILABLE = ['own:113', 'own:98', 'item:123', 'mercenary:98', 'mercenaryItem:123']

  it('counts every aura from elsewhere and no own aura by default', () => {
    expect(countedAuras(AVAILABLE, { own: null, off: [] })).toEqual(
      new Set(['item:123', 'mercenary:98', 'mercenaryItem:123']),
    )
  })

  it('counts the own aura chosen, and not the auras switched off', () => {
    expect(countedAuras(AVAILABLE, { own: 'own:98', off: ['mercenary:98', 'item:123'] })).toEqual(
      new Set(['own:98', 'mercenaryItem:123']),
    )
  })

  it('ignores the auras of the choice that are no longer available', () => {
    expect(countedAuras(['own:98', 'item:123'], { own: 'own:113', off: ['mercenary:98'] })).toEqual(
      new Set(['item:123']),
    )
  })

  it('writes the auras that count for the backend, in the same order whatever the order of the options', () => {
    const written = (available: string[]) => aurasParameter(countedAuras(available, { own: 'own:98', off: [] }))
    expect(written(AVAILABLE)).toBe('item:123,mercenary:98,mercenaryItem:123,own:98')
    expect(written([...AVAILABLE].reverse())).toBe('item:123,mercenary:98,mercenaryItem:123,own:98')
  })

  it('writes an empty text when no aura counts', () => {
    expect(aurasParameter(countedAuras(['own:113'], { own: null, off: [] }))).toBe('')
  })
})
