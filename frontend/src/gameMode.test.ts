import { afterEach, describe, expect, it } from 'vitest'
import type { GameMode, Status } from './api'
import { modeName, noSaveInMode } from './gameMode'
import { store } from './store'

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }
const EXPANSION_HC: GameMode = { gameKind: 'expansion', hardcore: true }

/** statut lu : mode affiché `shown`, modes qui ont des sauvegardes `withSaves` */
const status = (shown: GameMode, withSaves: GameMode[], language: 'en' | 'fr' = 'en') =>
  ({ language, gameMode: shown, gameModes: withSaves }) as Status

afterEach(() => {
  store.status = null
})

describe("nom d'un mode", () => {
  it('donne le type de partie puis softcore ou hardcore, dans la langue de l’interface', () => {
    store.status = status(ROTW, [ROTW])
    expect(modeName(EXPANSION_HC)).toBe('Expansion, Hardcore')
    store.status = status(ROTW, [ROTW], 'fr')
    expect(modeName(ROTW)).toBe('Reign of the Warlock, Softcore')
  })
})

describe('mode affiché sans aucune sauvegarde', () => {
  it('le dit en nommant le mode affiché', () => {
    store.status = status({ gameKind: 'rotw', hardcore: true }, [ROTW, EXPANSION_HC])
    expect(noSaveInMode.value).toBe('No save in Reign of the Warlock, Hardcore.')
    store.status = status(EXPANSION_HC, [ROTW], 'fr')
    expect(noSaveInMode.value).toBe('Aucune sauvegarde en Expansion, Hardcore.')
  })

  it('ne dit rien quand le mode affiché a des sauvegardes', () => {
    store.status = status(EXPANSION_HC, [ROTW, EXPANSION_HC])
    expect(noSaveInMode.value).toBeNull()
  })

  it('ne dit rien tant que le statut n’est pas lu', () => {
    expect(noSaveInMode.value).toBeNull()
  })
})
