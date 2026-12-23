import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type DescribedItem,
  type GameMode,
  type ItemGroup,
  type ItemPage,
  type ItemRecord,
  type Status,
} from '../api'
import { overlaySearch } from '../overlaySearch'
import { store } from '../store'
import OverlayPanel from './OverlayPanel.vue'

enableAutoUnmount(afterEach)

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }

const rec = (id: string, over: Partial<ItemRecord> = {}, item: Partial<DescribedItem> = {}) =>
  ({
    id,
    item: {
      name: 'Harlequin Crest',
      baseName: 'Shako',
      code: 'uap',
      category: 'helm',
      quality: 'unique',
      qualityLabel: 'Unique',
      runeword: false,
      ...item,
    },
    ownerType: 'character',
    ownerId: `/${id}`,
    ownerName: id,
    folder: '',
    archived: false,
    locationLabel: 'Inventory',
    ...over,
  }) as ItemRecord

const page = (entries: ItemGroup[], entryTotal = entries.length) => ({ entries, entryTotal }) as ItemPage

const CREST: ItemGroup = { key: 'unique:248', items: ['Eikar', 'Ilda', 'Lydia', 'Totoi', 'Valhara'].map((n) => rec(n)) }
const LORE: ItemGroup = {
  key: 'item:/Azula#3',
  items: [rec('Azula', {}, { name: 'Ornate Shako', quality: 'magic', qualityLabel: 'Magic' })],
}
const BER: ItemGroup = {
  key: 'item:stash#1',
  items: [
    rec(
      'Stash',
      { archived: true, folder: 'Mules', locationLabel: 'Tab 2' },
      { name: 'Ber Rune', baseName: 'Ber Rune', category: 'rune', quality: 'normal', qualityLabel: 'Normal', quantity: 4 },
    ),
  ],
}

const open = async () => {
  const w = mount(OverlayPanel, { attachTo: document.body })
  await flushPromises()
  return w
}
const field = (w: VueWrapper) => w.get<HTMLInputElement>('input')
const type = async (w: VueWrapper, text: string) => {
  await field(w).setValue(text)
  await vi.advanceTimersByTimeAsync(220)
}
const rows = (w: VueWrapper) => w.findAll('[role="option"]')
const names = (w: VueWrapper) => w.findAll('.item-name').map((n) => n.text())

beforeEach(() => {
  vi.useFakeTimers()
  store.status = { language: 'en', itemLanguage: 'en', gameMode: ROTW, gameModes: [ROTW] } as Status
  store.offline = false
  Object.assign(overlaySearch, { q: '', results: null, error: '' })
  vi.spyOn(api, 'items').mockResolvedValue(page([CREST, LORE, BER]))
})

afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

describe('search of the overlay', () => {
  it('gives the keyboard to the field when the panel shows, then each time its window gets it', async () => {
    const w = await open()
    expect(document.activeElement).toBe(field(w).element)
    field(w).element.blur()
    window.dispatchEvent(new Event('focus'))
    expect(document.activeElement).toBe(field(w).element)
    w.unmount()
    window.dispatchEvent(new Event('focus'))
    expect(document.activeElement).toBe(document.body)
  })

  // the browser empties a field of type "search" on Escape, the key that folds the overlay
  it('has a field that Escape does not empty', async () => {
    expect(field(await open()).attributes('type')).toBe('text')
  })

  it('searches the text typed, sorted by name, 220 ms after the last key', async () => {
    const w = await open()
    await field(w).setValue('sha')
    await vi.advanceTimersByTimeAsync(219)
    await field(w).setValue(' shako ')
    await vi.advanceTimersByTimeAsync(219)
    expect(api.items).not.toHaveBeenCalled()
    await vi.advanceTimersByTimeAsync(1)
    expect(vi.mocked(api.items).mock.calls).toEqual([[{ q: 'shako', quality: '', page: 0, size: 50 }]])
    expect(names(w)).toEqual(['Harlequin Crest', 'Ornate Shako', 'Ber Rune ×4'])
  })

  it('writes the quality colour, the base, the copies and the owners in short', async () => {
    const w = await open()
    await type(w, 'shako')
    const [crest, lore, ber] = rows(w)
    expect(crest.get('.item-name').classes()).toContain('q-unique')
    expect(crest.find('.type-icon').exists()).toBe(true)
    expect(crest.get('.base').text()).toBe('Shako · Unique')
    expect(crest.get('.copies').text()).toBe('×5 copies')
    expect(crest.get('.owner').text()).toBe('Eikar, Ilda, Lydia +2')
    expect(crest.find('.place').exists()).toBe(false)
    expect(lore.find('.copies').exists()).toBe(false)
    expect(lore.get('.owner').text()).toBe('Azula')
    expect(lore.get('.place').text()).toBe('Inventory')
    expect(ber.get('.item-name').classes()).toContain('q-rune')
    expect(ber.get('.base').text()).toBe('Normal')
    expect(ber.get('.owner').text()).toBe('Stash (Mules)')
    expect(ber.get('.place').text()).toBe('Tab 2')
  })

  it('writes the owners of two copies without a rest', async () => {
    vi.mocked(api.items).mockResolvedValue(page([{ key: 'unique:1', items: [rec('Eikar'), rec('Ilda')] }]))
    const w = await open()
    await type(w, 'shako')
    expect(rows(w)[0].get('.owner').text()).toBe('Eikar, Ilda')
  })

  it('says how many rows are shown when the search finds more', async () => {
    vi.mocked(api.items).mockResolvedValue(page([CREST, LORE], 312))
    const w = await open()
    await type(w, 'shako')
    expect(w.get('.rows-shown').text()).toBe('2 of 312 rows shown')
    vi.mocked(api.items).mockResolvedValue(page([CREST]))
    await type(w, 'crest')
    expect(w.find('.rows-shown').exists()).toBe(false)
  })

  it('drops a late answer and a late failure', async () => {
    const answers: { resolve: (p: ItemPage) => void; reject: (e: Error) => void }[] = []
    vi.mocked(api.items).mockImplementation(
      () => new Promise((resolve, reject) => answers.push({ resolve, reject })),
    )
    const w = await open()
    await type(w, 'a')
    await type(w, 'ab')
    await type(w, 'abc')
    answers[2].resolve(page([LORE]))
    answers[0].resolve(page([BER]))
    answers[1].reject(new Error('late'))
    await flushPromises()
    expect(names(w)).toEqual(['Ornate Shako'])
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('empties the field by its cross and takes the keyboard back', async () => {
    const w = await open()
    expect(w.find('button[aria-label="Clear the search"]').exists()).toBe(false)
    await type(w, 'shako')
    field(w).element.blur()
    await w.get('button[aria-label="Clear the search"]').trigger('click')
    expect(field(w).element.value).toBe('')
    expect(document.activeElement).toBe(field(w).element)
  })
})

describe('messages in place of the results', () => {
  const HELP = 'Type a name or a property.'

  it('says what to type while the field is blank, and searches nothing', async () => {
    const w = await open()
    expect(w.get('.empty').text()).toBe(HELP)
    await type(w, 'shako')
    expect(w.find('.empty').exists()).toBe(false)
    await type(w, '  ')
    expect(w.get('.empty').text()).toBe(HELP)
    expect(rows(w)).toEqual([])
    expect(api.items).toHaveBeenCalledTimes(1)
  })

  it('says nothing between the first key and the first answer', async () => {
    const w = await open()
    await field(w).setValue('s')
    expect(w.find('.empty').exists()).toBe(false)
  })

  it('says that nothing matches, or that the mode shown has no save', async () => {
    vi.mocked(api.items).mockResolvedValue(page([]))
    const w = await open()
    await type(w, 'zzz')
    expect(w.get('.empty').text()).toBe('No item matches the search.')
    store.status = { ...store.status!, gameModes: [] }
    await flushPromises()
    expect(w.get('.empty').text()).toBe('No save in Reign of the Warlock, Softcore.')
  })

  it('writes the refusal of the backend in place of the old results', async () => {
    const w = await open()
    await type(w, 'shako')
    vi.mocked(api.items).mockRejectedValue(new ApiError(500, 'ERROR', 'Broken index'))
    await type(w, 'crest')
    expect(w.get('.error-text').text()).toBe('Broken index')
    expect(rows(w)).toEqual([])
    expect(w.find('.empty').exists()).toBe(false)
    vi.mocked(api.items).mockResolvedValue(page([LORE]))
    await type(w, 'shako')
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('says that the backend does not answer, then searches again once it does', async () => {
    vi.mocked(api.items).mockRejectedValue(new ApiError(0, 'OFFLINE', 'unreachable'))
    const w = await open()
    await type(w, 'shako')
    expect(w.findAll('.error-text').map((e) => e.text())).toEqual(['Backend unreachable: is it running?'])
    vi.mocked(api.items).mockResolvedValue(page([LORE]))
    // the next reading of the status answers
    store.offline = false
    await flushPromises()
    expect(w.find('.error-text').exists()).toBe(false)
    expect(names(w)).toEqual(['Ornate Shako'])
  })
})
