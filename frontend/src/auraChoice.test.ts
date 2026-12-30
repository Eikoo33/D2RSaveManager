/** @module-tag unit */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { GameMode } from './api'
import { auraChoice, aurasParameter, countedAuras, switchAura } from './auraChoice'

const SOFTCORE: GameMode = { gameKind: 'rotw', hardcore: false }
const HARDCORE: GameMode = { gameKind: 'rotw', hardcore: true }
const EXPANSION: GameMode = { gameKind: 'expansion', hardcore: false }

beforeEach(() => localStorage.clear())
afterEach(() => vi.unstubAllGlobals())

describe('auras chosen for a character', () => {
  it('has no aura switched off until a choice is remembered', () => {
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ off: [] })
  })

  it('switches the auras off and on again one by one', () => {
    switchAura(SOFTCORE, '/Eikar', 'mercenary:98', false)
    switchAura(SOFTCORE, '/Eikar', 'item:123', false)
    switchAura(SOFTCORE, '/Eikar', 'item:123', false)
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ off: ['mercenary:98', 'item:123'] })
    switchAura(SOFTCORE, '/Eikar', 'mercenary:98', true)
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ off: ['item:123'] })
  })

  it('keeps the choice of a character for itself, in the game mode it was made in only', () => {
    switchAura(SOFTCORE, '/Eikar', 'mercenary:98', false)
    expect(auraChoice(SOFTCORE, '/Lydia').off).toEqual([])
    expect(auraChoice(HARDCORE, '/Eikar').off).toEqual([])
    expect(auraChoice(EXPANSION, '/Eikar').off).toEqual([])
  })

  it('keeps the choice in the browser, one key per game mode and per character', () => {
    switchAura(SOFTCORE, '/Eikar', 'item:123', false)
    switchAura(HARDCORE, 'Archive/Lydia', 'mercenary:98', false)
    expect({ ...localStorage }).toEqual({
      'd2r.auras.rotw.softcore./Eikar': '{"off":["item:123"]}',
      'd2r.auras.rotw.hardcore.Archive/Lydia': '{"off":["mercenary:98"]}',
    })
  })

  it('reads the choice of an older version, without the own aura that it also kept', () => {
    localStorage.setItem('d2r.auras.rotw.softcore./Eikar', '{"own":"own:113","off":["item:123"]}')
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ off: ['item:123'] })
    switchAura(SOFTCORE, '/Eikar', 'mercenary:98', false)
    expect(localStorage.getItem('d2r.auras.rotw.softcore./Eikar')).toBe('{"off":["item:123","mercenary:98"]}')
  })

  it.each([
    ['text that is not JSON', '{off'],
    ['null', 'null'],
    ['no field', '{}'],
    ['switched off auras that are not a list', '{"off":"item:123"}'],
    ['a switched off aura that is not a key', '{"off":["item:123",98]}'],
  ])('starts again from the default when the stored value is malformed: %s', (_, stored) => {
    localStorage.setItem('d2r.auras.rotw.softcore./Eikar', stored)
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ off: [] })
    switchAura(SOFTCORE, '/Eikar', 'mercenary:98', false)
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ off: ['mercenary:98'] })
  })

  it('has the default choice when the storage of the browser cannot be read', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('storage refused')
      },
    })
    expect(auraChoice(SOFTCORE, '/Eikar')).toEqual({ off: [] })
  })
})

describe('auras that count', () => {
  const AVAILABLE = ['item:123', 'mercenary:98', 'mercenaryItem:123']

  it('counts every aura by default', () => {
    expect(countedAuras(AVAILABLE, { off: [] })).toEqual(new Set(AVAILABLE))
  })

  it('does not count the auras switched off', () => {
    expect(countedAuras(AVAILABLE, { off: ['mercenary:98', 'item:123'] })).toEqual(new Set(['mercenaryItem:123']))
  })

  it('ignores the auras of the choice that are no longer available', () => {
    expect(countedAuras(['item:123'], { off: ['mercenary:98'] })).toEqual(new Set(['item:123']))
  })

  it('writes the auras that count for the backend, in the same order whatever the order of the options', () => {
    const written = (available: string[]) => aurasParameter(countedAuras(available, { off: [] }))
    expect(written(AVAILABLE)).toBe('item:123,mercenary:98,mercenaryItem:123')
    expect(written([...AVAILABLE].reverse())).toBe('item:123,mercenary:98,mercenaryItem:123')
  })

  it('writes an empty text when no aura counts', () => {
    expect(aurasParameter(countedAuras([], { off: [] }))).toBe('')
  })
})
