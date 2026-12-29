/** @module-tag unit */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type DescribedItem, type Status } from './api'
import {
  changed,
  closeToast,
  isMule,
  muleRegex,
  openFavourites,
  openOwner,
  qualityClass,
  refreshStatus,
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

describe('mules', () => {
  it('recognises the names of the pattern, whatever the case', () => {
    store.status = status('^(Mule|Toto)')
    expect(isMule('mule3')).toBe(true)
    expect(isMule('TOTOR')).toBe(true)
    expect(isMule('Azula')).toBe(false)
  })

  it('has no mule when the pattern is empty, missing or invalid', () => {
    expect(muleRegex()).toBeNull()
    expect(isMule('Mule')).toBe(false)
    store.status = status('  ')
    expect(muleRegex()).toBeNull()
    store.status = status('(')
    expect(muleRegex()).toBeNull()
    expect(isMule('(')).toBe(false)
  })

  it('keeps the compiled pattern as long as the setting does not change', () => {
    store.status = status('^A')
    const first = muleRegex()
    expect(muleRegex()).toBe(first)
    store.status = status('^B')
    expect(muleRegex()).not.toBe(first)
  })
})

describe('navigation and look', () => {
  it('opens the sheet of the right owner', () => {
    openOwner('stash', 's1', 'i9')
    expect(store.navigate).toEqual({ kind: 'stash', id: 's1', itemId: 'i9' })
    openOwner('character', 'Azula')
    expect(store.navigate).toEqual({ kind: 'character', id: 'Azula', itemId: undefined })
  })

  it('asks for Transfer › Favourites, on the lists of an item or without an item, at each call', () => {
    const item = { id: '1a2b3c4d', item: { name: 'Venom Grip' } as DescribedItem }
    openFavourites(item)
    const first = store.openFavourites
    expect(first).toEqual({ item })
    openFavourites(item)
    expect(store.openFavourites).toEqual({ item })
    expect(store.openFavourites).not.toBe(first)
    openFavourites(item, 'Build')
    expect(store.openFavourites).toEqual({ item, list: 'Build' })
    openFavourites()
    expect(store.openFavourites).toEqual({ item: undefined })
  })

  it('gives the colour of the quality, the one of the runewords first', () => {
    expect(qualityClass('unique', false, 'ring')).toBe('q-unique')
    expect(qualityClass('normal', true, 'tors')).toBe('q-runeword')
  })

  it('gives the runes their orange, by their category, and leaves the gems white', () => {
    expect(qualityClass('normal', false, 'rune')).toBe('q-rune')
    expect(qualityClass('normal', false, 'gem')).toBe('q-normal')
  })
})

describe('notifications', () => {
  beforeEach(() => vi.useFakeTimers())
  afterEach(() => vi.useRealTimers())

  it('shows each notification, then takes it away after its delay', () => {
    toast('copied')
    toast('slow', 'info', 10000)
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([
      ['ok', 'copied'],
      ['info', 'slow'],
    ])
    vi.advanceTimersByTime(4500)
    expect(store.toasts.map((t) => t.text)).toEqual(['slow'])
    vi.advanceTimersByTime(5500)
    expect(store.toasts).toEqual([])
  })

  it('takes nothing away when the notification is already gone', () => {
    toast('a')
    store.toasts.splice(0)
    vi.advanceTimersByTime(4500)
    expect(store.toasts).toEqual([])
  })

  it('keeps a notification without a delay until it is closed', () => {
    toast('long', 'ok', null)
    toast('short')
    vi.advanceTimersByTime(3_600_000)
    expect(store.toasts.map((t) => [t.text, t.closable])).toEqual([['long', true]])
    closeToast(store.toasts[0].id)
    expect(store.toasts).toEqual([])
  })

  it('carries an action, for the same time as the others', () => {
    const run = vi.fn()
    toast('removed', 'ok', 4500, { label: 'Undo', run })
    toast('copied')
    expect(store.toasts.map((t) => t.action?.label)).toEqual(['Undo', undefined])
    vi.advanceTimersByTime(4500)
    expect(store.toasts).toEqual([])
    expect(run).not.toHaveBeenCalled()
  })

  it('shows an error for longer, with its message', () => {
    toastError(new Error('Disk full'))
    toastError('plain text')
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([
      ['error', 'Disk full'],
      ['error', 'plain text'],
    ])
    vi.advanceTimersByTime(6999)
    expect(store.toasts).toHaveLength(2)
    vi.advanceTimersByTime(1)
    expect(store.toasts).toHaveLength(0)
  })
})

describe('status', () => {
  it('loads the status and remembers the language', async () => {
    vi.spyOn(api, 'status').mockResolvedValue(status('^M'))
    store.offline = true
    await refreshStatus()
    expect(store.status?.muleRegex).toBe('^M')
    expect(localStorage.getItem('lang')).toBe('fr')
    expect(store.offline).toBe(false)
  })

  it('goes offline only when the backend cannot be reached', async () => {
    vi.spyOn(api, 'status').mockRejectedValueOnce(new ApiError(0, 'OFFLINE', 'unreachable'))
    await refreshStatus()
    expect(store.offline).toBe(true)
    vi.spyOn(api, 'status').mockRejectedValueOnce(new Error('other'))
    await refreshStatus()
    expect(store.offline).toBe(false)
  })

  it('counts one more revision and loads the status again after a change', () => {
    const spy = vi.spyOn(api, 'status').mockResolvedValue(status(''))
    changed()
    expect(store.revision).toBe(1)
    expect(spy).toHaveBeenCalledOnce()
  })
})
