/** @module-tag unit */
import { afterEach, describe, expect, it } from 'vitest'
import type { GameMode, Status } from './api'
import { modeName, noSaveInMode } from './gameMode'
import { store } from './store'

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }
const EXPANSION_HC: GameMode = { gameKind: 'expansion', hardcore: true }

/** status read: mode shown `shown`, modes that have saves `withSaves` */
const status = (shown: GameMode, withSaves: GameMode[], language: 'en' | 'fr' = 'en') =>
  ({ language, gameMode: shown, gameModes: withSaves }) as Status

afterEach(() => {
  store.status = null
})

describe('name of a mode', () => {
  it('gives the kind of game then softcore or hardcore, in the language of the interface', () => {
    store.status = status(ROTW, [ROTW])
    expect(modeName(EXPANSION_HC)).toBe('Expansion, Hardcore')
    store.status = status(ROTW, [ROTW], 'fr')
    expect(modeName(ROTW)).toBe('Reign of the Warlock, Softcore')
  })
})

describe('mode shown without any save', () => {
  it('says so and names the mode shown', () => {
    store.status = status({ gameKind: 'rotw', hardcore: true }, [ROTW, EXPANSION_HC])
    expect(noSaveInMode.value).toBe('No save in Reign of the Warlock, Hardcore.')
    store.status = status(EXPANSION_HC, [ROTW], 'fr')
    expect(noSaveInMode.value).toBe('Aucune sauvegarde en Expansion, Hardcore.')
  })

  it('says nothing when the mode shown has saves', () => {
    store.status = status(EXPANSION_HC, [ROTW, EXPANSION_HC])
    expect(noSaveInMode.value).toBeNull()
  })

  it('says nothing as long as the status is not read', () => {
    expect(noSaveInMode.value).toBeNull()
  })
})
