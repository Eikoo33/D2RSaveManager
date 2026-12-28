/** @module-tag unit */
import { beforeEach, describe, expect, it } from 'vitest'
import type { GameMode } from './api'
import { rememberOwner, shownOwner } from './shownOwners'

const SOFTCORE: GameMode = { gameKind: 'rotw', hardcore: false }
const HARDCORE: GameMode = { gameKind: 'rotw', hardcore: true }
const EXPANSION: GameMode = { gameKind: 'expansion', hardcore: false }

beforeEach(() => localStorage.clear())

describe('owners shown in the Transfer tab', () => {
  it('has no owner on either side until one is remembered', () => {
    expect([shownOwner(SOFTCORE, 'left'), shownOwner(SOFTCORE, 'right')]).toEqual(['', ''])
  })

  it('remembers the owner of each side, for the game mode it was chosen in only', () => {
    rememberOwner(SOFTCORE, 'left', '/Eikar')
    rememberOwner(SOFTCORE, 'right', '/MuleItemV')
    rememberOwner(HARDCORE, 'left', '/Lydia')
    const sides = (mode: GameMode) => [shownOwner(mode, 'left'), shownOwner(mode, 'right')]
    expect(sides(SOFTCORE)).toEqual(['/Eikar', '/MuleItemV'])
    expect(sides(HARDCORE)).toEqual(['/Lydia', ''])
    expect(sides(EXPANSION)).toEqual(['', ''])
  })

  it('keeps the last owner chosen, or none when the side is emptied', () => {
    rememberOwner(SOFTCORE, 'left', '/Eikar')
    rememberOwner(SOFTCORE, 'left', '/Lydia')
    expect(shownOwner(SOFTCORE, 'left')).toBe('/Lydia')
    rememberOwner(SOFTCORE, 'left', '')
    expect(shownOwner(SOFTCORE, 'left')).toBe('')
  })

  it('keeps the owners in the browser, one key per game mode and per side', () => {
    rememberOwner(SOFTCORE, 'left', '/Eikar')
    rememberOwner(HARDCORE, 'right', '/Lydia')
    expect({ ...localStorage }).toEqual({
      'd2r.shownOwner.rotw.softcore.left': '/Eikar',
      'd2r.shownOwner.rotw.hardcore.right': '/Lydia',
    })
  })
})
