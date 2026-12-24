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
const press = (w: VueWrapper, key: string) => field(w).trigger('keydown', { key })
const chosen = (w: VueWrapper) => w.findAll('[aria-selected="true"]').map((r) => r.get('.item-name').text())
/** the panel runs in its window: returns the messages it posts */
function nativeShell() {
  const posted: unknown[] = []
  vi.stubGlobal('ipc', { postMessage: (message: string) => posted.push(JSON.parse(message)) })
  return posted
}
const names = (w: VueWrapper) => w.findAll('.item-name').map((n) => n.text())

beforeEach(() => {
  vi.useFakeTimers()
  store.status = { language: 'en', itemLanguage: 'en', gameMode: ROTW, gameModes: [ROTW] } as Status
  store.offline = false
  Object.assign(overlaySearch, { q: '', filter: 'all', results: null, selected: null, error: '' })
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
    expect(vi.mocked(api.items).mock.calls).toEqual([[{ q: 'shako', quality: '', category: '', page: 0, size: 50 }]])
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

describe('quick filters', () => {
  const chips = (w: VueWrapper) => w.findAll('.filters button')
  const pressed = (w: VueWrapper) => chips(w).filter((c) => c.attributes('aria-pressed') === 'true').map((c) => c.text())
  const qualities = () => vi.mocked(api.items).mock.calls.map(([query]) => query.quality)

  it('offers them in order, All first and chosen', async () => {
    const w = await open()
    expect(chips(w).map((c) => c.text())).toEqual(['All', 'Unique', 'Set', 'Runeword', 'Magic and rare', 'Bases'])
    expect(pressed(w)).toEqual(['All'])
  })

  // like the qualities of the Items tab, and the one written on each row
  it('writes the qualities in the language of the items', async () => {
    store.status = { ...store.status!, itemLanguage: 'fr' }
    const w = await open()
    expect(chips(w).map((c) => c.text())).toEqual([
      'All',
      'Unique',
      'Ensemble',
      'Mot runique',
      'Magique et rare',
      'Bases',
    ])
  })

  it.each([
    [1, 'unique'],
    [2, 'set'],
    [3, 'runeword'],
  ])('filter %i asks the quality "%s" at once and gives the keyboard back to the field', async (i, quality) => {
    const w = await open()
    await type(w, 'shako')
    ;(chips(w)[i].element as HTMLElement).focus()
    await chips(w)[i].trigger('click')
    expect(qualities()).toEqual(['', quality])
    expect(pressed(w)).toEqual([chips(w)[i].text()])
    expect(document.activeElement).toBe(field(w).element)
    await chips(w)[0].trigger('click')
    expect(qualities()).toEqual(['', quality, ''])
  })

  it('"Magic and rare" searches the two qualities and mixes their rows by name', async () => {
    const DOOM: ItemGroup = { key: 'item:r1', items: [rec('Ilda', {}, { name: 'Doom Casque', quality: 'rare' })] }
    const VIPER: ItemGroup = { key: 'item:r2', items: [rec('Ilda', {}, { name: 'Viper Shell', quality: 'rare' })] }
    vi.mocked(api.items).mockImplementation(async ({ quality }) =>
      quality === 'rare' ? page([DOOM, VIPER], 60) : page([LORE], 30),
    )
    const w = await open()
    await chips(w)[4].trigger('click')
    expect(api.items).not.toHaveBeenCalled()
    await type(w, 'shako')
    expect(qualities()).toEqual(['rare', 'magic'])
    expect(names(w)).toEqual(['Doom Casque', 'Ornate Shako', 'Viper Shell'])
    expect(w.get('.rows-shown').text()).toBe('3 of 90 rows shown')
  })

  // the quality "normal" is also the one of the runes and of the gems
  it('"Bases" searches the weapons and the pieces of armour that are not magic', async () => {
    const w = await open()
    await type(w, 'shako')
    vi.mocked(api.items).mockClear().mockResolvedValue(page([]))
    await chips(w)[5].trigger('click')
    await flushPromises()
    const asked = vi.mocked(api.items).mock.calls.map(([{ quality, category }]) => `${quality} ${category}`)
    const types = ['weap', 'tors', 'helm', 'shld', 'glov', 'boot', 'belt']
    expect(asked).toEqual(['superior', 'normal', 'inferior'].flatMap((q) => types.map((type) => `${q} ${type}`)))
  })

  it('shows the first 50 rows by name of a filter that makes several searches', async () => {
    const some = (letter: string) =>
      Array.from({ length: 30 }, (_, i): ItemGroup => {
        const name = `${letter}${String(i).padStart(2, '0')}`
        return { key: `item:${name}`, items: [rec(name, {}, { name })] }
      })
    vi.mocked(api.items).mockImplementation(async ({ quality }) => page(some(quality === 'rare' ? 'B' : 'a')))
    const w = await open()
    await chips(w)[4].trigger('click')
    await type(w, 'shako')
    expect(names(w)).toHaveLength(50)
    expect(names(w)[0]).toBe('a00')
    expect(names(w).at(-1)).toBe('B19')
    expect(w.get('.rows-shown').text()).toBe('50 of 60 rows shown')
  })
})

describe('choice of a result', () => {
  it('moves with the arrows, from the first row to the last one, and scrolls to the row', async () => {
    const scroll = vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    const w = await open()
    await type(w, 'shako')
    expect(chosen(w)).toEqual([])
    expect(field(w).attributes('aria-activedescendant')).toBeUndefined()
    await press(w, 'ArrowDown')
    expect(chosen(w)).toEqual(['Harlequin Crest'])
    expect(field(w).attributes('aria-activedescendant')).toBe(rows(w)[0].attributes('id'))
    await press(w, 'ArrowDown')
    await press(w, 'ArrowDown')
    await press(w, 'ArrowDown')
    expect(chosen(w)).toEqual(['Ber Rune ×4'])
    expect((scroll.mock.contexts.at(-1) as Element).textContent).toContain('Ber Rune')
    await press(w, 'ArrowUp')
    expect(chosen(w)).toEqual(['Ornate Shako'])
  })

  it('opens the card of the chosen row on Enter, by the key of its group', async () => {
    const posted = nativeShell()
    const w = await open()
    await type(w, 'shako')
    await press(w, 'Enter')
    expect(posted).toEqual([])
    await press(w, 'ArrowDown')
    expect(posted).toEqual([])
    await press(w, 'Enter')
    expect(posted).toEqual([{ type: 'openCard', itemId: 'unique:248' }])
  })

  it('opens the card of the row clicked, which becomes the chosen one, and the field keeps the keyboard', async () => {
    const posted = nativeShell()
    const w = await open()
    await type(w, 'shako')
    const down = new MouseEvent('mousedown', { cancelable: true, bubbles: true })
    rows(w)[1].element.dispatchEvent(down)
    expect(down.defaultPrevented).toBe(true)
    await rows(w)[1].trigger('click')
    expect(posted).toEqual([{ type: 'openCard', itemId: 'item:/Azula#3' }])
    expect(chosen(w)).toEqual(['Ornate Shako'])
  })

  it('leaves the row that the new results no longer hold', async () => {
    const posted = nativeShell()
    const w = await open()
    await type(w, 'shako')
    await press(w, 'ArrowDown')
    vi.mocked(api.items).mockResolvedValue(page([LORE]))
    await type(w, 'ornate')
    expect(chosen(w)).toEqual([])
    await press(w, 'Enter')
    expect(posted).toEqual([])
  })
})

describe('data that changes, panel that closes', () => {
  it('searches again when the saves change, and keeps the text, the filter and the choice', async () => {
    const w = await open()
    await type(w, 'shako')
    await w.findAll('.filters button')[1].trigger('click')
    await press(w, 'ArrowDown')
    const newCrest: ItemGroup = { key: CREST.key, items: [rec('Aaron'), ...CREST.items] }
    vi.mocked(api.items).mockResolvedValue(page([BER, newCrest]))
    store.revision++
    await flushPromises()
    expect(vi.mocked(api.items).mock.lastCall).toEqual([{ q: 'shako', quality: 'unique', category: '', page: 0, size: 50 }])
    expect(chosen(w)).toEqual(['Harlequin Crest'])
    expect(rows(w)[1].get('.copies').text()).toBe('×6 copies')
    expect(field(w).element.value).toBe('shako')
  })

  it('shows its text, its filter and its results again when it reopens, read again', async () => {
    const w = await open()
    await type(w, 'shako')
    await w.findAll('.filters button')[2].trigger('click')
    await flushPromises()
    w.unmount()
    vi.mocked(api.items).mockReturnValue(new Promise(() => {}))
    const again = await open()
    expect(field(again).element.value).toBe('shako')
    expect(again.get('.filters [aria-pressed="true"]').text()).toBe('Set')
    expect(names(again)).toEqual(['Harlequin Crest', 'Ornate Shako', 'Ber Rune ×4'])
    expect(api.items).toHaveBeenCalledTimes(3)
  })
})

describe('time of the data', () => {
  const read = (scannedAt: number) => (store.status = { ...store.status!, scannedAt })
  const time = (w: VueWrapper) => w.find('.read-at')

  it('says at what time the saves were read, with the day when it is not today', async () => {
    vi.setSystemTime(new Date(2026, 11, 24, 22, 0))
    const w = await open()
    expect(time(w).exists()).toBe(false)
    read(new Date(2026, 11, 24, 21, 14).getTime())
    await flushPromises()
    expect(time(w).text()).toBe('Saves read at 09:14 PM')
    read(new Date(2026, 11, 23, 21, 14).getTime())
    await flushPromises()
    expect(time(w).text()).toBe('Saves read on 12/23/2026, 09:14 PM')
  })

  it('says it in the language of the interface', async () => {
    vi.setSystemTime(new Date(2026, 11, 24, 22, 0))
    store.status = { ...store.status!, language: 'fr' }
    read(new Date(2026, 11, 24, 21, 14).getTime())
    expect(time(await open()).text()).toBe('Sauvegardes lues à 21:14')
  })
})
