import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type GameKind, type Status } from './api'
import {
  changed,
  isMule,
  muleRegex,
  openFavourites,
  openOwner,
  qualityClass,
  refreshStatus,
  sharedStashShown,
  store,
  toast,
  toastError,
} from './store'

function status(muleRegex: string): Status {
  return { muleRegex, language: 'fr' } as Status
}

beforeEach(() => {
  store.status = null
  store.offline = false
  store.revision = 0
  store.toasts.splice(0)
  store.navigate = null
  store.openFavourites = null
})

describe('coffre partagé du mode affiché', () => {
  it('existe en Expansion et en Reign of the Warlock, softcore ou hardcore, pas en Classique', () => {
    const shown = (gameKind: GameKind, hardcore = false) => {
      store.status = { gameMode: { gameKind, hardcore } } as Status
      return sharedStashShown()
    }
    expect([shown('warlock'), shown('expansion', true), shown('classic'), shown('classic', true)]).toEqual([
      true,
      true,
      false,
      false,
    ])
  })

  it('est montré tant que le statut (et son mode) est inconnu', () => {
    store.status = null
    expect(sharedStashShown()).toBe(true)
    store.status = { language: 'en' } as Status
    expect(sharedStashShown()).toBe(true)
  })
})

describe('mules', () => {
  it('reconnaît les noms du motif, sans tenir compte de la casse', () => {
    store.status = status('^(Mule|Toto)')
    expect(isMule('mule3')).toBe(true)
    expect(isMule('TOTOR')).toBe(true)
    expect(isMule('Azula')).toBe(false)
  })

  it("n'a aucune mule si le motif est vide, absent ou invalide", () => {
    expect(muleRegex()).toBeNull()
    expect(isMule('Mule')).toBe(false)
    store.status = status('  ')
    expect(muleRegex()).toBeNull()
    store.status = status('(')
    expect(muleRegex()).toBeNull()
    expect(isMule('(')).toBe(false)
  })

  it('garde le motif compilé tant que le réglage ne change pas', () => {
    store.status = status('^A')
    const first = muleRegex()
    expect(muleRegex()).toBe(first)
    store.status = status('^B')
    expect(muleRegex()).not.toBe(first)
  })
})

describe('navigation et apparence', () => {
  it('ouvre la fiche du bon propriétaire', () => {
    openOwner('stash', 's1', 'i9')
    expect(store.navigate).toEqual({ kind: 'stash', id: 's1', itemId: 'i9' })
    openOwner('character', 'Azula')
    expect(store.navigate).toEqual({ kind: 'character', id: 'Azula', itemId: undefined })
  })

  it("demande l'ouverture de Transfert › Favoris, sur les listes d'un objet ou sans objet, à chaque appel", () => {
    openFavourites('1a2b3c4d')
    const first = store.openFavourites
    expect(first).toEqual({ itemId: '1a2b3c4d' })
    openFavourites('1a2b3c4d')
    expect(store.openFavourites).toEqual({ itemId: '1a2b3c4d' })
    expect(store.openFavourites).not.toBe(first)
    openFavourites()
    expect(store.openFavourites).toEqual({ itemId: undefined })
  })

  it('donne la couleur de la qualité, celle des mots runiques en priorité', () => {
    expect(qualityClass('unique', false)).toBe('q-unique')
    expect(qualityClass('normal', true)).toBe('q-runeword')
  })
})

describe('notifications', () => {
  beforeEach(() => vi.useFakeTimers())
  afterEach(() => vi.useRealTimers())

  it('affiche puis retire chaque notification après son délai', () => {
    toast('copié')
    toast('lent', 'info', 10000)
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([
      ['ok', 'copié'],
      ['info', 'lent'],
    ])
    vi.advanceTimersByTime(4500)
    expect(store.toasts.map((t) => t.text)).toEqual(['lent'])
    vi.advanceTimersByTime(5500)
    expect(store.toasts).toEqual([])
  })

  it('ne retire rien si la notification a déjà disparu', () => {
    toast('a')
    store.toasts.splice(0)
    vi.advanceTimersByTime(4500)
    expect(store.toasts).toEqual([])
  })

  it('affiche une erreur plus longtemps, avec son message', () => {
    toastError(new Error('Disque plein'))
    toastError('texte brut')
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([
      ['error', 'Disque plein'],
      ['error', 'texte brut'],
    ])
    vi.advanceTimersByTime(6999)
    expect(store.toasts).toHaveLength(2)
    vi.advanceTimersByTime(1)
    expect(store.toasts).toHaveLength(0)
  })
})

describe('statut', () => {
  it('charge le statut et retient la langue', async () => {
    vi.spyOn(api, 'status').mockResolvedValue(status('^M'))
    store.offline = true
    await refreshStatus()
    expect(store.status?.muleRegex).toBe('^M')
    expect(localStorage.getItem('lang')).toBe('fr')
    expect(store.offline).toBe(false)
  })

  it('passe hors ligne seulement si le backend est injoignable', async () => {
    vi.spyOn(api, 'status').mockRejectedValueOnce(new ApiError(0, 'OFFLINE', 'injoignable'))
    await refreshStatus()
    expect(store.offline).toBe(true)
    vi.spyOn(api, 'status').mockRejectedValueOnce(new Error('autre'))
    await refreshStatus()
    expect(store.offline).toBe(false)
  })

  it('après une modification, incrémente la révision et recharge le statut', () => {
    const spy = vi.spyOn(api, 'status').mockResolvedValue(status(''))
    changed()
    expect(store.revision).toBe(1)
    expect(spy).toHaveBeenCalledOnce()
  })
})
