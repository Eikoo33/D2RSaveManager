/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type BackupOverview,
  type BackupRun,
  type CatalogueMatch,
  type DescribedItem,
  type GameMode,
  type ItemGroup,
  type ItemPage,
  type ItemRecord,
  type Status,
} from '../../api'
import { overlayBackup, overlayScan } from '../../overlayCommands'
import { recentSearches } from '../../overlayRecent'
import { openCopiesList, openedCard, receiveOrder } from '../../overlayOrders'
import { overlayPanelView } from '../../overlayPanelView'
import { overlaySearch } from '../../overlaySearch'
import { stubResizeObserver } from '../../resizeObserver.fixture'
import { store } from '../../store'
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

const CREST: ItemGroup = {
  key: 'unique:248',
  catalogueKey: 'unique:248',
  items: ['Eikar', 'Ilda', 'Lydia', 'Totoi', 'Valhara'].map((n) => rec(n)),
}
const LORE: ItemGroup = {
  key: 'item:/Azula#3',
  catalogueKey: null,
  items: [rec('Azula', {}, { name: 'Ornate Shako', quality: 'magic', qualityLabel: 'Magic' })],
}
const BER: ItemGroup = {
  key: 'item:stash#1',
  catalogueKey: 'rune:r30',
  items: [
    rec(
      'Stash',
      { archived: true, folder: 'Mules', locationLabel: 'Tab 2' },
      {
        name: 'Ber Rune',
        baseName: 'Ber Rune',
        category: 'rune',
        quality: 'normal',
        qualityLabel: 'Normal',
        quantity: 4,
      },
    ),
  ],
}

const entry = (key: string, name: string, over: Partial<CatalogueMatch> = {}): CatalogueMatch => ({
  key,
  kind: 'unique',
  name,
  baseName: 'Grand Charm',
  code: 'cm3',
  category: 'char',
  uniqueId: null,
  setItemId: null,
  runes: [],
  state: 'owned',
  copyCount: 5,
  socketedCount: 0,
  ...over,
})
const HARLEQUIN = entry('unique:248', 'Harlequin Crest', { baseName: 'Shako', code: 'uap', category: 'helm' })
const JALAL = entry('unique:249', "Jalal's Mane", { baseName: 'Totemic Mask', state: 'missing', copyCount: 0 })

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
const chosen = (w: VueWrapper) => w.findAll('[role="option"][aria-selected="true"]').map((r) => r.get('.item-name').text())
/** the panel runs in its window: returns the messages it posts */
function nativeShell() {
  const posted: unknown[] = []
  vi.stubGlobal('ipc', { postMessage: (message: string) => posted.push(JSON.parse(message)) })
  return posted
}
/** the backend answers its status, which the page reads regularly */
async function answerStatus() {
  store.status = { ...store.status! }
  await flushPromises()
}
const names = (w: VueWrapper) => w.findAll('.item-name').map((n) => n.text())

beforeEach(() => {
  vi.useFakeTimers()
  store.status = { language: 'en', itemLanguage: 'en', gameMode: ROTW, gameModes: [ROTW] } as Status
  store.offline = false
  Object.assign(overlaySearch, { q: '', filter: 'all', results: null, selected: null, error: '' })
  Object.assign(overlaySearch, { catalogue: [], catalogueError: '' })
  Object.assign(overlayPanelView, { tab: 'search', part: 'favourites', list: null })
  recentSearches.value = []
  openCopiesList.value = null
  openedCard.value = null
  for (const asked of [overlayBackup, overlayScan]) Object.assign(asked, { running: false, answer: null, refusal: null })
  vi.spyOn(api, 'items').mockResolvedValue(page([CREST, LORE, BER]))
  vi.spyOn(api, 'catalogue').mockResolvedValue([])
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
  vi.spyOn(api, 'buffer').mockResolvedValue({ entries: [], removed: [], unverified: [] })
  vi.spyOn(api, 'characters').mockResolvedValue([])
  vi.spyOn(api, 'stashes').mockResolvedValue([])
  vi.spyOn(api, 'itemIds').mockResolvedValue([])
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
    expect(vi.mocked(api.items).mock.calls).toEqual([[{ q: 'shako', page: 0, size: 100 }]])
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
    vi.mocked(api.items).mockResolvedValue(page([{ ...CREST, items: [rec('Eikar'), rec('Ilda')] }]))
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

describe('entries of the catalogue among the results', () => {
  const answers = (w: VueWrapper) => w.findAll('.entry')

  it('are asked with the text of the search, once with it', async () => {
    const w = await open()
    await field(w).setValue(' shako ')
    await vi.advanceTimersByTimeAsync(219)
    expect(api.catalogue).not.toHaveBeenCalled()
    await vi.advanceTimersByTimeAsync(1)
    expect(vi.mocked(api.catalogue).mock.calls).toEqual([['shako']])
  })

  it('say whether the player owns them, and whether the Collection found them once', async () => {
    vi.mocked(api.catalogue).mockResolvedValue([
      entry('unique:359', "Gheed's Fortune"),
      entry('unique:424', "Protector's Stone", { baseName: 'Jewel', copyCount: 3, socketedCount: 1 }),
      entry('unique:418', "Gheed's Wager", { baseName: 'Troll Belt', state: 'notOwned', copyCount: 0 }),
      JALAL,
      entry('unique:1', 'The Gnasher', { baseName: 'Hand Axe', state: null, copyCount: 1 }),
    ])
    const w = await open()
    await type(w, 'g')
    expect(answers(w).map((a) => a.findAll('.item-name, .base, .count, .collection').map((e) => e.text()))).toEqual([
      ["Gheed's Fortune", 'Grand Charm', '5 copies', 'Collection: already found'],
      ["Protector's Stone", 'Jewel', '3 copies, 1 of them socketed', 'Collection: already found'],
      ['The Gnasher', 'Hand Axe', '1 copy'],
      ["Gheed's Wager", 'Troll Belt', '0 copies', 'Collection: already found'],
      ["Jalal's Mane", 'Totemic Mask', '0 copies', 'Collection: never found'],
    ])
    expect(answers(w).map((a) => a.get('.count').classes().includes('none'))).toEqual([false, false, false, true, true])
  })

  // an exclusion alone names nearly the whole catalogue
  it.each([
    ['-magic', 0],
    ['-magic -"faster run/walk"', 0],
    ['jah|-zod', 0],
    ['ring -magic', 1],
    ['"mal rune"', 1],
    ['two-handed', 1],
  ])('are asked only for a text that names something: %s', async (text, asked) => {
    const w = await open()
    await type(w, text)
    expect(api.items).toHaveBeenCalledTimes(1)
    expect(api.catalogue).toHaveBeenCalledTimes(asked)
  })

  it.each([
    ['All', ['unique:248', 'set:13', 'runeword:fortitude', 'rune:r31']],
    ['Unique', ['unique:248']],
    ['Set', ['set:13']],
    ['Runeword', ['runeword:fortitude']],
    ['Magic and rare', []],
    ['Bases', []],
  ])('follow the quick filter "%s"', async (filter, keys) => {
    const matches = [
      entry('unique:248', 'unique:248'),
      entry('set:13', 'set:13', { kind: 'setItem' }),
      entry('runeword:fortitude', 'runeword:fortitude', { kind: 'runeword', runes: ['r01', 'r12'] }),
      entry('rune:r31', 'rune:r31', { kind: 'rune' }),
    ]
    vi.mocked(api.items).mockResolvedValue(page([LORE]))
    vi.mocked(api.catalogue).mockResolvedValue(matches)
    const w = await open()
    await type(w, 'x')
    await w.findAll('.filters button').find((b) => b.text() === filter)!.trigger('click')
    await flushPromises()
    expect(answers(w).map((a) => a.get('.item-name').text())).toEqual(keys)
  })

  it.each([
    [5, 5, []],
    [6, 5, ['and 1 more']],
    [12, 5, ['and 7 more']],
  ])('show at most 5 lines, then how many are left: %i entries', async (total, lines, rest) => {
    const matches = Array.from({ length: total }, (_, i) => entry(`unique:${i}`, `Entry ${i}`))
    vi.mocked(api.catalogue).mockResolvedValue(matches)
    const w = await open()
    await type(w, 'entry')
    expect(answers(w)).toHaveLength(lines)
    expect(w.findAll('.answers .more').map((m) => m.text())).toEqual(rest)
  })

  it.each([
    [
      'a rune, on its first place',
      entry('rune:r30', 'Ber Rune', { kind: 'rune', baseName: 'Ber Rune', code: 'r30' }),
      { itemId: 'item:stash#1', copy: 'Stash' },
    ],
    [
      'a runeword, on its first base',
      entry('runeword:spirit', 'Spirit', { kind: 'runeword', baseName: null, code: null, runes: ['r07', 'r10'] }),
      { itemId: 'runeword:spirit:shld', copy: 'b' },
    ],
  ])('open the card of the first of their rows at a click: %s', async (_, match, card) => {
    const posted = nativeShell()
    vi.mocked(api.items).mockResolvedValue(
      page([
        { key: 'runeword:spiritual:weap', catalogueKey: 'runeword:spiritual', items: [rec('a')] },
        { key: 'runeword:spirit:shld', catalogueKey: 'runeword:spirit', items: [rec('b')] },
        { key: 'runeword:spirit:weap', catalogueKey: 'runeword:spirit', items: [rec('c')] },
        { key: 'item:x', catalogueKey: null, items: [rec('d')] },
        { ...BER, items: [rec('Stash')] },
        { ...BER, key: 'item:/Azula#7', items: [rec('Azula')] },
      ]),
    )
    vi.mocked(api.catalogue).mockResolvedValue([match])
    const w = await open()
    await type(w, 'text')
    expect(answers(w)[0].classes()).toContain('opens')
    await answers(w)[0].trigger('click')
    expect(posted).toEqual([{ type: 'openCard', ...card }])
    expect(overlaySearch.selected).toBe(card.itemId)
    expect(recentSearches.value).toEqual(['text'])
  })

  it('open the list of the copies of the first of their rows at a click, when it has several ones', async () => {
    const posted = nativeShell()
    const spirit = (family: string, ...ids: string[]): ItemGroup => ({
      key: `runeword:spirit:${family}`,
      catalogueKey: 'runeword:spirit',
      items: ids.map((id) => rec(id)),
    })
    vi.mocked(api.items).mockResolvedValue(page([spirit('shld', 'a', 'b'), spirit('weap', 'c')]))
    vi.mocked(api.catalogue).mockResolvedValue([entry('runeword:spirit', 'Spirit', { kind: 'runeword', runes: [] })])
    const w = await open()
    await type(w, 'spirit')
    await answers(w)[0].trigger('click')
    expect(posted).toEqual([
      { type: 'openCopies', itemId: 'runeword:spirit:shld?q=spirit' },
      { type: 'openCard', itemId: 'runeword:spirit:shld', copy: 'a' },
    ])
  })

  it.each([
    ['a rune never found', entry('rune:r33', 'Zod Rune', { kind: 'rune', state: 'missing', copyCount: 0 })],
    ['a runeword never found', entry('runeword:pride', 'Pride', { kind: 'runeword', state: 'missing', copyCount: 0 })],
    ['a rune whose copies the text leaves out', entry('rune:r31', 'Jah Rune', { kind: 'rune' })],
  ])('do nothing at a click without a row: %s', async (_, match) => {
    const posted = nativeShell()
    vi.mocked(api.catalogue).mockResolvedValue([match])
    const w = await open()
    await type(w, 'text')
    expect(answers(w)[0].classes()).not.toContain('opens')
    expect(answers(w)[0].attributes('role')).not.toBe('option')
    await answers(w)[0].trigger('click')
    expect(posted).toEqual([])
    expect(recentSearches.value).toEqual([])
  })

  it('draw the runes of a runeword, and do not repeat the name of a rune', async () => {
    vi.mocked(api.items).mockResolvedValue(page([]))
    vi.mocked(api.catalogue).mockResolvedValue([
      entry('runeword:steel', 'Steel', { kind: 'runeword', baseName: null, code: null, runes: ['r03', 'r01'] }),
      entry('rune:r30', 'Ber Rune', { kind: 'rune', baseName: 'Ber Rune', code: 'r30' }),
    ])
    const w = await open()
    await type(w, 'text')
    expect(answers(w).map((a) => a.findAll('.pic img').length)).toEqual([2, 1])
    expect(answers(w).map((a) => a.find('.base').exists())).toEqual([false, false])
  })

  it('do not hide the results when they cannot be read, and are asked again at the next status', async () => {
    vi.mocked(api.catalogue).mockRejectedValue(new ApiError(500, 'INTERNAL_ERROR', 'Unexpected error'))
    const w = await open()
    await type(w, 'shako')
    expect(w.findAll('.error-text').map((e) => e.text())).toEqual(['Unexpected error'])
    expect(names(w)).toEqual(['Harlequin Crest', 'Ornate Shako', 'Ber Rune ×4'])
    vi.mocked(api.catalogue).mockResolvedValue([JALAL])
    await answerStatus()
    expect(w.find('.error-text').exists()).toBe(false)
    expect(answers(w)).toHaveLength(1)
  })

  it('stay when only the results cannot be read', async () => {
    vi.mocked(api.items).mockRejectedValue(new ApiError(500, 'INTERNAL_ERROR', 'Broken index'))
    vi.mocked(api.catalogue).mockResolvedValue([HARLEQUIN])
    const w = await open()
    await type(w, 'shako')
    expect(w.get('.error-text').text()).toBe('Broken index')
    expect(answers(w)).toHaveLength(1)
    expect(w.get('.results').isVisible()).toBe(true)
  })

  it('come back into view when the text changes', async () => {
    vi.mocked(api.catalogue).mockResolvedValue([HARLEQUIN])
    const w = await open()
    await type(w, 'sha')
    w.get('.results').element.scrollTop = 200
    await type(w, 'shako')
    expect(w.get('.results').element.scrollTop).toBe(0)
  })

  it('take the place of "No item matches", but not of the message of a mode without a save', async () => {
    vi.mocked(api.items).mockResolvedValue(page([]))
    vi.mocked(api.catalogue).mockResolvedValue([JALAL])
    const w = await open()
    await type(w, 'jalal')
    expect(w.find('.empty').exists()).toBe(false)
    expect(answers(w)).toHaveLength(1)
    store.status = { ...store.status!, gameModes: [] }
    await flushPromises()
    expect(w.get('.empty').text()).toBe('No save in Reign of the Warlock, Softcore.')
  })
})

/** what the panel sends for the row `Harlequin Crest`, whose first copy is the one of the first owner */
const OPEN_LIST = { type: 'openCopies', itemId: 'unique:248?q=shako' }
const FIRST_CARD = { type: 'openCard', itemId: 'unique:248', copy: CREST.items[0].id }

// one letter finds hundreds of rows: those of the items that it names may be after the 100 that the answer holds
describe('search that finds more rows than its answer holds', () => {
  const GNASHER = entry('unique:1', 'The Gnasher', { baseName: 'Hand Axe', copyCount: 2 })
  const SPIRIT = entry('runeword:spirit', 'Spirit', { kind: 'runeword', baseName: null, code: null, copyCount: 1 })
  const row = (key: string, catalogueKey: string, ...ids: string[]) => ({
    key,
    catalogueKey,
    items: ids.map((id) => rec(id, {}, { name: catalogueKey === 'unique:1' ? 'The Gnasher' : 'Spirit' })),
  })
  const GNASHER_ROW = row('unique:1', 'unique:1', 'TotoXV', 'MuleItemI')
  const SPIRIT_ROW = row('runeword:spirit:shld', 'runeword:spirit', 'Azula')
  /** the answer to the text holds the first of 713 rows, the one to a name the rows of this name */
  function answerRows(named: Record<string, ItemGroup[] | Error>) {
    vi.mocked(api.items).mockImplementation(({ q }) => {
      const answer = Object.entries(named).find(([name]) => String(q).startsWith(`"${name}"`))?.[1]
      if (answer instanceof Error) return Promise.reject(answer)
      return Promise.resolve(answer ? page(answer) : page([LORE], 713))
    })
  }

  it('shows the rows of the owned items it names first, like any row, with their owners and their list', async () => {
    const posted = nativeShell()
    vi.mocked(api.catalogue).mockResolvedValue([GNASHER, SPIRIT])
    // the text of a name is in other items too
    answerRows({ 'The Gnasher': [CREST, GNASHER_ROW], Spirit: [SPIRIT_ROW] })
    const w = await open()
    await w.findAll('.chip')[1].trigger('click')
    vi.mocked(api.items).mockClear()
    vi.mocked(api.catalogue).mockResolvedValue([GNASHER])
    await type(w, ' g ')
    expect(vi.mocked(api.items).mock.calls).toEqual([
      [{ q: 'g', quality: 'unique', page: 0, size: 100 }],
      [{ q: '"The Gnasher" g', quality: 'unique', page: 0, size: 100 }],
    ])
    expect(names(w)).toEqual(['The Gnasher', 'Ornate Shako'])
    expect(w.findAll('.entry')).toHaveLength(0)
    expect(rows(w)[0].get('button').text()).toBe('2 copies')
    expect(rows(w)[0].text()).toContain('TotoXV, MuleItemI')
    expect(w.get('.rows-shown').text()).toBe('2 of 713 rows shown')
    await rows(w)[0].trigger('click')
    expect(posted).toEqual([
      { type: 'openCopies', itemId: 'unique:1?q=g' },
      { type: 'openCard', itemId: 'unique:1', copy: 'TotoXV' },
    ])
  })

  it('reads the rows of 5 names at most, and never shows a dead line for the other ones', async () => {
    const others = Array.from({ length: 6 }, (_, i) => entry(`unique:${i + 10}`, `Item ${i}`))
    vi.mocked(api.catalogue).mockResolvedValue([SPIRIT, ...others, JALAL])
    answerRows({ Spirit: [SPIRIT_ROW], 'Item 0': new ApiError(500, 'INTERNAL_ERROR', 'Broken'), 'Item 1': [] })
    const w = await open()
    await type(w, 'i')
    expect(api.items).toHaveBeenCalledTimes(6)
    expect(names(w)).toEqual(['Spirit', 'Ornate Shako', "Jalal's Mane"])
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('forgets the rows of a name that come after a new search', async () => {
    let answerLate!: (page: ItemPage) => void
    vi.mocked(api.catalogue).mockResolvedValueOnce([GNASHER])
    vi.mocked(api.items)
      .mockResolvedValueOnce(page([LORE], 713))
      .mockReturnValueOnce(new Promise((resolve) => (answerLate = resolve)))
      .mockResolvedValue(page([CREST]))
    const w = await open()
    await type(w, 'g')
    await type(w, 'crest')
    answerLate(page([GNASHER_ROW]))
    await flushPromises()
    expect(names(w)).toEqual(['Harlequin Crest'])
  })

  it.each([
    ['its row is there', GNASHER, [GNASHER_ROW, LORE], 713, 0],
    ['its copies are all in a socket', { ...GNASHER, socketedCount: 2 }, [LORE], 713, 1],
    ['the player has no copy', { ...GNASHER, copyCount: 0 }, [LORE], 713, 1],
    ['the answer holds every row', GNASHER, [LORE], 1, 1],
  ])('asks nothing more for an entry when %s', async (_, match, found, total, entryLines) => {
    vi.mocked(api.catalogue).mockResolvedValue([match])
    vi.mocked(api.items).mockResolvedValue(page(found, total))
    const w = await open()
    await type(w, 'g')
    expect(api.items).toHaveBeenCalledTimes(1)
    expect(w.findAll('.entry')).toHaveLength(entryLines)
  })
})

describe('number of copies of a row', () => {
  let posted: unknown[]
  beforeEach(() => {
    posted = []
    vi.stubGlobal('ipc', { postMessage: (message: string) => posted.push(JSON.parse(message)) })
  })
  /** the search finds these rows; what the panel posted before is forgotten */
  async function openOn(...groups: ItemGroup[]) {
    vi.spyOn(api, 'items').mockResolvedValue(page(groups))
    const w = await open()
    await type(w, 'shako')
    posted.length = 0
    return w
  }

  it.each([
    ['the row alone', [], '×5 copies'],
    [
      'with the answer of its entry',
      [{ ...HARLEQUIN, copyCount: 6, socketedCount: 1 }],
      '6 copies, 1 of them socketed',
    ],
  ])('asks for their list and the card of the first one, once, and chooses the row: %s', async (_, entries, text) => {
    vi.spyOn(api, 'catalogue').mockResolvedValue(entries)
    const w = await openOn(CREST, LORE)
    const count = rows(w)[0].get('button')
    expect(count.text()).toBe(text)
    expect(count.attributes()).toMatchObject({ title: 'List of the copies', 'aria-expanded': 'false' })
    await count.trigger('click')
    expect(posted).toEqual([OPEN_LIST, FIRST_CARD])
    expect(chosen(w)).toEqual(['Harlequin Crest'])
    expect(recentSearches.value).toEqual(['shako'])
  })

  it('is marked while the window shows the list of this row, until the window says that it closed', async () => {
    const other = { ...CREST, key: 'unique:7', catalogueKey: 'unique:7' }
    const w = await openOn(CREST, other)
    const marked = () => rows(w).map((r) => r.get('button').attributes('aria-expanded'))
    await rows(w)[0].get('button').trigger('click')
    expect(marked()).toEqual(['true', 'false'])
    await rows(w)[1].get('button').trigger('click')
    receiveOrder({ type: 'copiesClosed', itemId: 'unique:248?q=shako' })
    await flushPromises()
    expect(marked()).toEqual(['false', 'true'])
    // the same row again: the window closes its list, and says it
    await rows(w)[1].get('button').trigger('click')
    receiveOrder({ type: 'copiesClosed', itemId: 'unique:7?q=shako' })
    await flushPromises()
    expect(marked()).toEqual(['false', 'false'])
    // the card of the first copy goes with the list
    const other7 = { type: 'openCopies', itemId: 'unique:7?q=shako' }
    expect(posted).toEqual([
      OPEN_LIST,
      FIRST_CARD,
      other7,
      { ...FIRST_CARD, itemId: 'unique:7' },
      other7,
      { type: 'closeCards' },
    ])
  })

  it('gives the search to the list as the panel sends it, without its outer spaces', async () => {
    const w = await openOn(CREST)
    await type(w, '  "shako" -mule  ')
    await rows(w)[0].get('button').trigger('click')
    expect(vi.mocked(api.items).mock.lastCall![0]).toMatchObject({ q: '"shako" -mule' })
    expect(posted).toEqual([{ type: 'openCopies', itemId: 'unique:248?q="shako" -mule' }, FIRST_CARD])
  })

  // the list has a line for each copy that the search finds, and none for a copy set in a socket
  it.each([
    ['every copy', 5, 5, 0, '5 copies'],
    ['every copy, but the ones in a socket', 5, 6, 1, '6 copies, 1 of them socketed'],
    ['some of the copies', 2, 5, 0, '2 copies'],
    ['some of the copies, and none of the ones in a socket', 2, 6, 1, '2 copies'],
  ])('counts on the row of an entry what its list shows, when the search finds %s', async (_, found, ...counts) => {
    const [copyCount, socketedCount, text] = counts
    vi.spyOn(api, 'catalogue').mockResolvedValue([{ ...HARLEQUIN, copyCount, socketedCount }])
    const w = await openOn({ ...CREST, items: CREST.items.slice(0, found) })
    expect(rows(w)[0].get('button').text()).toBe(text)
    expect(rows(w)[0].get('.collection').text()).toBe('Collection: already found')
  })

  // the list would show the copies of the former search beside the rows of the new one
  it.each<[string, (w: VueWrapper) => Promise<unknown>]>([
    ['another text', (w) => field(w).setValue('shako -mule')],
    ['an emptied field', (w) => w.get('.search-field button').trigger('click')],
    ['a quick filter', (w) => w.findAll('.chip')[2].trigger('click')],
  ])('closes the list as soon as the search changes: %s', async (_, change) => {
    const w = await openOn(CREST)
    await rows(w)[0].get('button').trigger('click')
    posted.length = 0
    await change(w)
    expect(posted).toEqual([{ type: 'closeCopies' }])
    // the next key is for the panel, even before the window says that the list has closed
    await press(w, 'ArrowDown')
    expect(posted).toHaveLength(1)
  })

  // the rows stay those of the former text until the answer, but the list already reads the copies of the new one
  it.each<[string, ItemRecord[], object[], string | null]>([
    ['another first copy, whose card the list opens', CREST.items.slice(1), [], 'unique:248?q=shako -mule'],
    ['no copy any more', [], [{ type: 'closeCopies' }], null],
  ])('follows the text typed just before the row was chosen, when the search finds %s', async (_, items, ...after) => {
    const [sent, list] = after
    const w = await openOn(CREST)
    vi.mocked(api.items).mockResolvedValue(page(items.length ? [LORE, { ...CREST, items }] : [LORE]))
    await field(w).setValue('shako -mule')
    await rows(w)[0].trigger('click')
    expect(posted).toEqual([{ type: 'openCopies', itemId: 'unique:248?q=shako -mule' }, FIRST_CARD])
    posted.length = 0
    await vi.advanceTimersByTimeAsync(220)
    expect(posted).toEqual(sent)
    expect(openCopiesList.value).toBe(list)
  })

  it.each<[string, (w: VueWrapper) => Promise<unknown>]>([
    ['a space more after the text', (w) => field(w).setValue('shako ')],
    [
      'new saves, where a copy is gone',
      (w) => {
        vi.mocked(api.items).mockResolvedValue(page([{ ...CREST, items: CREST.items.slice(1) }]))
        store.revision++
        return flushPromises().then(() => expect(rows(w)[0].get('button').text()).toBe('×4 copies'))
      },
    ],
  ])('keeps the list open while the search stays the same: %s', async (_, change) => {
    const w = await openOn(CREST)
    await rows(w)[0].get('button').trigger('click')
    posted.length = 0
    await change(w)
    expect(posted).toEqual([])
    expect(rows(w)[0].get('button').attributes('aria-expanded')).toBe('true')
  })

  // the settings take the place of the search, which alone gives the arrows and Enter to the list
  it('closes the list when the panel leaves the search', async () => {
    const w = await openOn(CREST)
    await rows(w)[0].trigger('click')
    posted.length = 0
    w.unmount()
    expect(posted).toEqual([{ type: 'closeCopies' }])
    expect(openCopiesList.value).toBeNull()
  })

  it.each([
    ['a row with a single copy', 'Ornate Shako', { type: 'openCard', itemId: 'unique:7', copy: 'Lydia' }],
    ['an entry without a copy', "Jalal's Mane", { type: 'openCard', itemId: 'reference:unique:249' }],
  ])('closes the list of a row when another line opens its card: %s', async (_, name, card) => {
    vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    vi.spyOn(api, 'catalogue').mockResolvedValue([JALAL])
    const w = await openOn(CREST, { ...LORE, key: 'unique:7', items: [rec('Lydia', {}, { name: 'Ornate Shako' })] })
    await rows(w)[0].trigger('click')
    posted.length = 0
    await rows(w)
      .find((r) => r.get('.item-name').text() === name)!
      .trigger('click')
    expect(posted).toEqual([{ type: 'closeCopies' }, card])
    // the arrows are for the rows again, from the line clicked
    await press(w, 'ArrowUp')
    expect(posted).toHaveLength(2)
    expect(chosen(w)).not.toEqual([name])
  })

  it('asks to close no list when none is open', async () => {
    const w = await openOn(CREST)
    await type(w, 'crest')
    expect(posted).toEqual([])
  })

  it('has no list for a single copy, nor on the line of an entry with several rows', async () => {
    const single = { ...CREST, items: [rec('Eikar')] }
    vi.spyOn(api, 'catalogue').mockResolvedValue([HARLEQUIN])
    const w = await openOn(single, LORE)
    expect(rows(w)[0].get('.count').text()).toBe('5 copies')
    expect(w.findAll('.results button')).toHaveLength(0)
    vi.mocked(api.items).mockResolvedValue(page([single, { ...single, key: 'other' }]))
    await type(w, 'crest')
    expect(w.get('.total .count').text()).toBe('5 copies')
    expect(w.findAll('.results button')).toHaveLength(0)
  })

  it('does what the rest of the row does: a click opens the list and a card, the next one closes both', async () => {
    const w = await openOn(CREST)
    await rows(w)[0].get('.owner').trigger('click')
    expect(chosen(w)).toEqual(['Harlequin Crest'])
    expect(rows(w)[0].get('button').attributes('aria-expanded')).toBe('true')
    await rows(w)[0].get('button').trigger('click')
    expect(posted).toEqual([OPEN_LIST, FIRST_CARD, OPEN_LIST, { type: 'closeCards' }])
  })
})

describe('keyboard while the list of the copies is open', () => {
  /** the arrows choose the first row, and Enter opens the list of its copies */
  async function openList() {
    vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    const posted = nativeShell()
    const w = await open()
    await type(w, 'shako')
    await press(w, 'ArrowDown')
    await press(w, 'Enter')
    expect(posted).toEqual([OPEN_LIST, FIRST_CARD])
    expect(recentSearches.value).toEqual(['shako'])
    posted.length = 0
    return { w, posted }
  }

  it('gives the arrows and Enter to the list, and leaves the chosen row and the text as they are', async () => {
    const { w, posted } = await openList()
    for (const key of ['ArrowDown', 'ArrowUp', 'Enter']) {
      const typed = new KeyboardEvent('keydown', { key, cancelable: true })
      field(w).element.dispatchEvent(typed)
      expect(typed.defaultPrevented).toBe(true)
    }
    expect(posted).toEqual([{ type: 'nextCopy' }, { type: 'previousCopy' }, { type: 'chooseCopy' }])
    expect(chosen(w)).toEqual(['Harlequin Crest'])
  })

  // Enter held down on the row would otherwise open the list, then the card of its first copy
  it('repeats the arrows held down, but not Enter', async () => {
    const { w, posted } = await openList()
    await field(w).trigger('keydown', { key: 'ArrowDown', repeat: true })
    await field(w).trigger('keydown', { key: 'Enter', repeat: true })
    expect(posted).toEqual([{ type: 'nextCopy' }])
  })

  it('leaves the other keys to the field', async () => {
    const { w, posted } = await openList()
    await press(w, 'a')
    await press(w, 'ArrowLeft')
    expect(posted).toEqual([])
  })

  it('goes through the results again, from the row of the list, once the list has closed', async () => {
    const { w, posted } = await openList()
    receiveOrder({ type: 'copiesClosed', itemId: 'unique:248?q=shako' })
    await press(w, 'ArrowDown')
    expect(chosen(w)).toEqual(['Ornate Shako'])
    expect(posted).toEqual([])
  })
})

describe('entry of the catalogue whose copies make one result', () => {
  const lines = (w: VueWrapper) => w.findAll('.entry').map((a) => a.get('.item-name').text())

  it('has no line of its own', async () => {
    vi.mocked(api.catalogue).mockResolvedValue([HARLEQUIN, JALAL])
    const w = await open()
    await type(w, 'a')
    expect(lines(w)).toEqual(["Jalal's Mane"])
    const results = w.findAll('.result').map((r) => r.get('.item-name').text())
    expect(results).toEqual(['Harlequin Crest', 'Ornate Shako', 'Ber Rune ×4'])
  })

  it('writes on its row the copies, once, with those in a socket, and the state of the Collection', async () => {
    vi.mocked(api.catalogue).mockResolvedValue([{ ...HARLEQUIN, copyCount: 6, socketedCount: 1 }])
    const w = await open()
    await type(w, 'harle')
    const [crest, lore] = rows(w)
    expect(crest.findAll('.item-name, .base, .owner, .copies, .count, .collection').map((e) => e.text())).toEqual([
      'Harlequin Crest',
      'Shako · Unique',
      'Eikar, Ilda, Lydia +2',
      '6 copies, 1 of them socketed',
      'Collection: already found',
    ])
    expect(lore.find('.count').exists()).toBe(false)
  })

  // the end of the row already counts the runes of the stack
  it('does not repeat the quantity of a stack of runes', async () => {
    const ber = entry('rune:r30', 'Ber Rune', { kind: 'rune', baseName: 'Ber Rune', code: 'r30', copyCount: 4 })
    vi.mocked(api.items).mockResolvedValue(
      page([{ ...BER, items: [rec('Stash', {}, BER.items[0].item)] }]),
    )
    vi.mocked(api.catalogue).mockResolvedValue([ber])
    const w = await open()
    await type(w, 'ber')
    expect(names(w)).toEqual(['Ber Rune'])
    expect(rows(w)[0].get('.count').text()).toBe('4 copies')
    expect(rows(w)[0].get('.place').text()).toBe('Inventory')
  })

  it('opens the card of the copy found at a click or on Enter, when the search leaves out the other ones', async () => {
    const posted = nativeShell()
    vi.mocked(api.items).mockResolvedValue(page([{ ...CREST, items: [rec('Lydia')] }]))
    vi.mocked(api.catalogue).mockResolvedValue([HARLEQUIN])
    const w = await open()
    await type(w, 'harle')
    await rows(w)[0].trigger('click')
    // unlike a second click, Enter never closes the card
    await press(w, 'Enter')
    expect(posted).toEqual(Array(2).fill({ type: 'openCard', itemId: 'unique:248', copy: 'Lydia' }))
    expect(field(w).attributes('aria-activedescendant')).toBe(rows(w)[0].attributes('id'))
  })

  it('closes the card of its only copy at a second click, then opens it again', async () => {
    const posted = nativeShell()
    vi.mocked(api.items).mockResolvedValue(page([{ ...CREST, items: [rec('Lydia')] }]))
    const w = await open()
    await type(w, 'harle')
    // a row chosen by the arrows has no card yet
    await press(w, 'ArrowDown')
    for (let i = 0; i < 3; i++) await rows(w)[0].trigger('click')
    const card = { type: 'openCard', itemId: 'unique:248', copy: 'Lydia' }
    expect(posted).toEqual([card, { type: 'closeCards' }, card])
    // the card may close elsewhere: by its ✕, or with a fold
    receiveOrder({ type: 'cardClosed', itemId: 'unique:7' })
    receiveOrder({ type: 'cardClosed', itemId: 'unique:248' })
    await rows(w)[0].trigger('click')
    expect(posted.slice(3)).toEqual([card])
  })

  it('opens the card of the copy found, not closes the one of another copy or line', async () => {
    const posted = nativeShell()
    const single = (id: string) => page([{ ...CREST, items: [rec(id)] }])
    vi.mocked(api.items).mockResolvedValue(single('Lydia'))
    vi.mocked(api.catalogue).mockResolvedValue([JALAL])
    const w = await open()
    await type(w, 'harle')
    await rows(w)[0].trigger('click')
    await rows(w)[1].trigger('click')
    await rows(w)[0].trigger('click')
    vi.mocked(api.items).mockResolvedValue(single('Ilda'))
    await type(w, 'crest')
    await rows(w)[0].trigger('click')
    expect(posted.map((message) => (message as { copy?: string }).copy)).toEqual(['Lydia', undefined, 'Lydia', 'Ilda'])
  })

  it.each([
    ['one family of bases', ['weap'], [], ['1 copy']],
    ['two families of bases', ['shld', 'weap'], ['Spirit'], []],
  ])('is a runeword only when all its copies are in one family: %s', async (_, families, lineNames, counts) => {
    const spirit = entry('runeword:spirit', 'Spirit', { kind: 'runeword', baseName: null, code: null, copyCount: 1 })
    vi.mocked(api.items).mockResolvedValue(
      page(
        families.map((family) => ({
          key: `runeword:spirit:${family}`,
          catalogueKey: 'runeword:spirit',
          items: [rec(family)],
        })),
      ),
    )
    vi.mocked(api.catalogue).mockResolvedValue([spirit])
    const w = await open()
    await type(w, 'spirit')
    expect(lines(w)).toEqual(lineNames)
    expect(w.findAll('[role="option"] .count').map((c) => c.text())).toEqual(counts)
  })

  it('does not count among the 5 lines, nor among those left', async () => {
    const others = Array.from({ length: 6 }, (_, i) => entry(`unique:${i}`, `Entry ${i}`))
    vi.mocked(api.catalogue).mockResolvedValue([HARLEQUIN, ...others])
    const w = await open()
    await type(w, 'text')
    expect(lines(w)).toEqual(['Entry 0', 'Entry 1', 'Entry 2', 'Entry 3', 'Entry 4'])
    expect(w.get('.answers .more').text()).toBe('and 1 more')
  })
})

describe('line of a unique or set item without a row', () => {
  const ZOD = entry('rune:r33', 'Zod Rune', { kind: 'rune', state: 'missing', copyCount: 0 })
  const CRUSHER = entry('set:75', 'Stone Crusher', { kind: 'setItem', state: 'missing', copyCount: 0 })
  /** the search names these entries, under the rows `Harlequin Crest` and `Ornate Shako` */
  async function openOn(...entries: CatalogueMatch[]) {
    vi.mocked(api.items).mockResolvedValue(page([CREST, LORE]))
    vi.mocked(api.catalogue).mockResolvedValue(entries)
    const w = await open()
    await type(w, 'text')
    return w
  }
  const line = (w: VueWrapper, name: string) => w.findAll('.entry').find((a) => a.get('.item-name').text() === name)!
  const active = (w: VueWrapper) => {
    const id = field(w).attributes('aria-activedescendant')
    return id && w.get(`[role="listbox"] [id="${id}"] .item-name`).text()
  }
  beforeEach(() => {
    vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
  })

  it.each([
    ['a unique never found', JALAL, 'reference:unique:249'],
    ['a set item never found', CRUSHER, 'reference:set:75'],
    ['a unique found once', { ...JALAL, state: 'notOwned' as const }, 'reference:unique:249'],
    ['a unique, while the Collection is not started', { ...JALAL, state: null }, 'reference:unique:249'],
    ['a unique only in a socket', { ...JALAL, copyCount: 1, socketedCount: 1 }, 'reference:unique:249'],
    ['a set item whose copies the text leaves out', { ...CRUSHER, copyCount: 2 }, 'reference:set:75'],
  ])('opens its reference card at a click, and becomes the chosen line: %s', async (_, match, itemId) => {
    const posted = nativeShell()
    const w = await openOn(match)
    await line(w, match.name).trigger('click')
    expect(posted).toEqual([{ type: 'openCard', itemId }])
    expect(chosen(w)).toEqual([match.name])
    expect(recentSearches.value).toEqual(['text'])
  })

  it('closes its card at a second click, then opens it again; Enter never closes it', async () => {
    const posted = nativeShell()
    const w = await openOn(JALAL, CRUSHER)
    const click = (name: string) => line(w, name).trigger('click')
    await click("Jalal's Mane")
    await click("Jalal's Mane")
    await click("Jalal's Mane")
    await press(w, 'Enter')
    // another line opens its own card
    await click('Stone Crusher')
    const [jalal, crusher] = ['unique:249', 'set:75'].map((key) => ({ type: 'openCard', itemId: `reference:${key}` }))
    expect(posted).toEqual([jalal, { type: 'closeCards' }, jalal, jalal, crusher])
  })

  it('is reached by the arrows after the results, in the order shown, without the runes', async () => {
    const posted = nativeShell()
    const w = await openOn(JALAL, ZOD, CRUSHER)
    const reached = []
    for (let i = 0; i < 5; i++) {
      await press(w, 'ArrowDown')
      reached.push(active(w))
    }
    expect(reached).toEqual(['Harlequin Crest', 'Ornate Shako', "Jalal's Mane", 'Stone Crusher', 'Stone Crusher'])
    expect(chosen(w)).toEqual(['Stone Crusher'])
    await press(w, 'Enter')
    expect(posted).toEqual([{ type: 'openCard', itemId: 'reference:set:75' }])
    expect(line(w, 'Zod Rune').attributes('role')).toBe('presentation')
  })

  it('is reached by the arrows before the results when the player owns the item', async () => {
    const BER = entry('rune:r30', 'Ber Rune', { kind: 'rune' })
    const w = await openOn(ZOD, JALAL, BER, { ...CRUSHER, copyCount: 1 })
    const reached = []
    for (let i = 0; i < 4; i++) {
      await press(w, 'ArrowDown')
      reached.push(active(w))
      expect(chosen(w)).toEqual([active(w)])
    }
    expect(reached).toEqual(['Stone Crusher', 'Harlequin Crest', 'Ornate Shako', "Jalal's Mane"])
    expect(line(w, 'Ber Rune').attributes('role')).toBe('presentation')
  })

  it('is reached by the arrows when the search finds no item', async () => {
    const w = await openOn(JALAL)
    vi.mocked(api.items).mockResolvedValue(page([]))
    await type(w, 'jalal')
    expect(field(w).attributes('aria-expanded')).toBe('true')
    await press(w, 'ArrowDown')
    expect(active(w)).toBe("Jalal's Mane")
  })

  it('stays chosen when the saves change, until its card closes', async () => {
    const w = await openOn(JALAL)
    await line(w, "Jalal's Mane").trigger('click')
    store.revision++
    await flushPromises()
    expect(chosen(w)).toEqual(["Jalal's Mane"])
    receiveOrder({ type: 'cardClosed', itemId: 'reference:unique:249' })
    await flushPromises()
    expect(chosen(w)).toEqual([])
  })

  it('stays chosen through a failed reading of the entries', async () => {
    const w = await openOn(JALAL)
    await line(w, "Jalal's Mane").trigger('click')
    vi.mocked(api.catalogue).mockRejectedValueOnce(new ApiError(500, 'INTERNAL_ERROR', 'Broken catalogue'))
    store.revision++
    await flushPromises()
    expect(w.findAll('.entry')).toHaveLength(0)
    await answerStatus()
    expect(chosen(w)).toEqual(["Jalal's Mane"])
  })

  it('is no longer chosen once it leaves the lines shown, even when it comes back', async () => {
    const w = await openOn(JALAL)
    await line(w, "Jalal's Mane").trigger('click')
    expect(chosen(w)).toEqual(["Jalal's Mane"])
    // five entries take the five lines before it
    const others = Array.from({ length: 5 }, (_, i) => entry(`unique:${i}`, `Entry ${i}`, { copyCount: 0 }))
    vi.mocked(api.catalogue).mockResolvedValue([...others, JALAL])
    await type(w, 'texts')
    vi.mocked(api.catalogue).mockResolvedValue([JALAL])
    await type(w, 'text')
    expect(line(w, "Jalal's Mane").exists()).toBe(true)
    expect(chosen(w)).toEqual([])
  })
})

describe('link between an entry of the catalogue and its results', () => {
  const lines = (w: VueWrapper) => w.findAll('.entry').map((a) => a.get('.item-name').text())

  it.each<[string, CatalogueMatch['kind'], string, string]>([
    ['a unique', 'unique', 'unique:248', 'unique:248'],
    ['a set item', 'setItem', 'set:13', 'set:13'],
    ['a rune, whose result has the key of the item', 'rune', 'rune:r31', 'item:stash#1'],
    ['a runeword', 'runeword', 'runeword:pride', 'runeword:pride:weap'],
    ['a runeword with a French name', 'runeword', 'runeword:pride', 'runeword:fierte:weap'],
  ])('is the key of the entry that the result carries: %s', async (_, kind, catalogueKey, key) => {
    vi.mocked(api.items).mockResolvedValue(page([{ key, catalogueKey, items: [rec('Ilda')] }]))
    vi.mocked(api.catalogue).mockResolvedValue([entry(catalogueKey, 'Entry', { kind, copyCount: 1 })])
    const w = await open()
    await type(w, 'text')
    expect(lines(w)).toEqual([])
    expect(rows(w).map((r) => r.get('.count').text())).toEqual(['1 copy'])
  })

  // such as a sunder charm of the Expansion in Reign of the Warlock
  it('is missing for a unique that the catalogue does not hold: its result has no answer', async () => {
    vi.mocked(api.items).mockResolvedValue(page([{ key: 'unique:401', catalogueKey: null, items: [rec('Ilda')] }]))
    vi.mocked(api.catalogue).mockResolvedValue([JALAL])
    const w = await open()
    await type(w, 'text')
    expect(lines(w)).toEqual(["Jalal's Mane"])
    expect(rows(w)[0].find('.count').exists()).toBe(false)
  })
})

describe('order of the lines and of the results', () => {
  const SPIRITS: ItemGroup[] = ['weap', 'shld'].map((family) => ({
    key: `runeword:spirit:${family}`,
    catalogueKey: 'runeword:spirit',
    items: [rec(family, {}, { name: 'Spirit', quality: 'normal', runeword: true })],
  }))
  const SPIRIT = entry('runeword:spirit', 'Spirit', { kind: 'runeword', baseName: null, code: null, copyCount: 2 })
  const SOCKETED = entry('unique:424', "Protector's Stone", { copyCount: 1, socketedCount: 1 })
  /** the lines and the results, from top to bottom */
  const shown = (w: VueWrapper) =>
    w.findAll('.entry, .result, .more').map((l) => {
      const name = l.find('.item-name')
      return `${l.classes()[0]} ${(name.exists() ? name : l).text()}`
    })

  it('puts what the player owns first, even in a socket, then the entries without a copy', async () => {
    vi.mocked(api.items).mockResolvedValue(page([LORE, CREST]))
    vi.mocked(api.catalogue).mockResolvedValue([JALAL, HARLEQUIN, SOCKETED])
    const w = await open()
    await type(w, 'a')
    expect(shown(w)).toEqual([
      "entry Protector's Stone",
      'result Ornate Shako',
      'result Harlequin Crest',
      "entry Jalal's Mane",
    ])
  })

  it('puts the line of an entry just above its several results, which the arrows alone go through', async () => {
    vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    vi.mocked(api.items).mockResolvedValue(page([LORE, ...SPIRITS, CREST]))
    vi.mocked(api.catalogue).mockResolvedValue([SPIRIT, HARLEQUIN])
    const w = await open()
    await type(w, 'a')
    expect(shown(w)).toEqual([
      'result Ornate Shako',
      'entry Spirit',
      'result Spirit',
      'result Spirit',
      'result Harlequin Crest',
    ])
    expect(w.get('[role="listbox"] .entry').attributes('role')).toBe('presentation')
    const reached = []
    for (const row of rows(w)) {
      await press(w, 'ArrowDown')
      expect(field(w).attributes('aria-activedescendant')).toBe(row.attributes('id'))
      reached.push(overlaySearch.selected)
    }
    expect(reached).toEqual(['item:/Azula#3', 'runeword:spirit:weap', 'runeword:spirit:shld', 'unique:248'])
  })

  it('keeps the 5 lines for what the player owns first, and ends with how many are left', async () => {
    const missing = Array.from({ length: 6 }, (_, i) => entry(`unique:${i}`, `Entry ${i}`, { copyCount: 0 }))
    vi.mocked(api.items).mockResolvedValue(page(SPIRITS))
    vi.mocked(api.catalogue).mockResolvedValue([...missing, SPIRIT, SOCKETED])
    const w = await open()
    await type(w, 'a')
    expect(shown(w)).toEqual([
      "entry Protector's Stone",
      'entry Spirit',
      'result Spirit',
      'result Spirit',
      'entry Entry 0',
      'entry Entry 1',
      'entry Entry 2',
      'more and 3 more',
    ])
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

  // the backend can stop and start again between two readings of the status: nothing then tells that it was away
  it.each([
    ['does not answer', new ApiError(0, 'OFFLINE', 'Backend unreachable: is it running?')],
    ['refuses the search', new ApiError(500, 'INTERNAL_ERROR', 'Unexpected error')],
  ])('gives the reason when the backend %s, then searches again at each status until it finds', async (_, reason) => {
    vi.mocked(api.items).mockRejectedValue(reason)
    const w = await open()
    await type(w, 'shako')
    await answerStatus()
    expect(api.items).toHaveBeenCalledTimes(2)
    expect(w.findAll('.error-text').map((e) => e.text())).toEqual([reason.message])
    vi.mocked(api.items).mockResolvedValue(page([LORE]))
    await answerStatus()
    expect(w.find('.error-text').exists()).toBe(false)
    expect(names(w)).toEqual(['Ornate Shako'])
    await answerStatus()
    expect(api.items).toHaveBeenCalledTimes(3)
  })

  it('leaves the reason of a failed search once the field is emptied', async () => {
    vi.mocked(api.items).mockRejectedValue(new ApiError(500, 'INTERNAL_ERROR', 'Unexpected error'))
    const w = await open()
    await type(w, 'shako')
    expect(w.get('.error-text').text()).toBe('Unexpected error')
    await type(w, '')
    expect(w.find('.error-text').exists()).toBe(false)
    expect(w.get('.empty').text()).toBe(HELP)
  })

  it.each(['', '  '])('leaves the reason of a failed search as soon as the field holds only "%s"', async (blank) => {
    vi.mocked(api.items).mockRejectedValue(new ApiError(500, 'INTERNAL_ERROR', 'Unexpected error'))
    const w = await open()
    await type(w, 'shako')
    await field(w).setValue(blank)
    expect(w.find('.error-text').exists()).toBe(false)
    expect(w.get('.empty').text()).toBe(HELP)
  })

  it('leaves the rows as soon as the field is emptied, and drops the search that was to start', async () => {
    const w = await open()
    await type(w, 'shako')
    await field(w).setValue('crest')
    await field(w).setValue('')
    expect(rows(w)).toEqual([])
    await vi.advanceTimersByTimeAsync(220)
    expect(api.items).toHaveBeenCalledTimes(1)
  })

  it('keeps the rows under the message when only the status gets no answer', async () => {
    const w = await open()
    await type(w, 'shako')
    store.offline = true
    await flushPromises()
    expect(w.get('.error-text').text()).toBe('Backend unreachable: is it running?')
    expect(names(w)).toEqual(['Harlequin Crest', 'Ornate Shako', 'Ber Rune ×4'])
    expect(w.get('.results').isVisible()).toBe(true)
    expect(api.items).toHaveBeenCalledTimes(1)
  })
})

describe('quick filters', () => {
  const chips = (w: VueWrapper) => w.findAll('.filters button')
  const pressed = (w: VueWrapper) => w.findAll('.filters [aria-pressed="true"]').map((c) => c.text())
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
    expect(qualities()).toEqual([undefined, quality])
    expect(pressed(w)).toEqual([chips(w)[i].text()])
    expect(document.activeElement).toBe(field(w).element)
    await chips(w)[0].trigger('click')
    expect(qualities()).toEqual([undefined, quality, undefined])
  })

  // the quality "normal" is also the one of the runes and of the gems: a base has the type of a weapon or of an armour
  it.each([
    [4, 'Magic and rare', { quality: 'rare,magic' }],
    [5, 'Bases', { quality: 'superior,normal,inferior', category: 'weap,tors,helm,shld,glov,boot,belt' }],
  ])('filter %i, "%s", makes one search, sorted by quality, whose rows keep their order', async (i, _, asked) => {
    const w = await open()
    await type(w, 'shako')
    vi.mocked(api.items).mockClear().mockResolvedValue(page([LORE, CREST, BER], 247))
    await chips(w)[i].trigger('click')
    await flushPromises()
    expect(vi.mocked(api.items).mock.calls).toEqual([[{ q: 'shako', ...asked, sort: 'quality', page: 0, size: 100 }]])
    expect(names(w)).toEqual(['Ornate Shako', 'Harlequin Crest', 'Ber Rune ×4'])
    expect(w.get('.rows-shown').text()).toBe('3 of 247 rows shown')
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

  it('opens the card of the chosen row on Enter, by the key of its group and by its copy', async () => {
    const posted = nativeShell()
    vi.mocked(api.items).mockResolvedValue(page([LORE, CREST]))
    const w = await open()
    await type(w, 'shako')
    await press(w, 'Enter')
    expect(posted).toEqual([])
    await press(w, 'ArrowDown')
    expect(posted).toEqual([])
    await press(w, 'Enter')
    expect(posted).toEqual([{ type: 'openCard', itemId: 'item:/Azula#3', copy: 'Azula' }])
  })

  it('opens the card of the row clicked, which becomes the chosen one, and the field keeps the keyboard', async () => {
    const posted = nativeShell()
    const w = await open()
    await type(w, 'shako')
    const down = new MouseEvent('mousedown', { cancelable: true, bubbles: true })
    rows(w)[1].element.dispatchEvent(down)
    expect(down.defaultPrevented).toBe(true)
    await rows(w)[1].trigger('click')
    expect(posted).toEqual([{ type: 'openCard', itemId: 'item:/Azula#3', copy: 'Azula' }])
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

describe('chosen row that leaves the results', () => {
  /** chooses the first row, gives other results by `leave`, then the first ones again */
  async function comeBack(leave: (w: VueWrapper) => Promise<void>) {
    const w = await open()
    await type(w, 'shako')
    await press(w, 'ArrowDown')
    expect(chosen(w)).toEqual(['Harlequin Crest'])
    await leave(w)
    vi.mocked(api.items).mockResolvedValue(page([CREST, LORE, BER]))
    await type(w, 'shako')
    expect(names(w)).toHaveLength(3)
    return w
  }

  it('is no longer chosen when it comes back after results without it', async () => {
    const posted = nativeShell()
    const w = await comeBack(async (w) => {
      vi.mocked(api.items).mockResolvedValue(page([LORE]))
      await type(w, 'ornate')
    })
    expect(chosen(w)).toEqual([])
    await press(w, 'Enter')
    expect(posted).toEqual([])
  })

  it('is no longer chosen when it comes back after an emptied field', async () => {
    expect(chosen(await comeBack((w) => type(w, '')))).toEqual([])
  })

  it('is still chosen after a search that failed', async () => {
    const w = await comeBack(async (w) => {
      vi.mocked(api.items).mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
      await type(w, 'shako ')
    })
    expect(chosen(w)).toEqual(['Harlequin Crest'])
  })
})

describe('recent searches', () => {
  const texts = (w: VueWrapper) => rows(w).map((r) => r.text())
  const selected = (w: VueWrapper) => w.findAll('[role="option"][aria-selected="true"]').map((r) => r.text())

  it('takes the place of the help while the field is blank, the newest first', async () => {
    recentSearches.value = ['faster cast', 'shako']
    const w = await open()
    expect(w.find('.empty').exists()).toBe(false)
    expect(w.get('.section-title').text()).toBe('Recent searches')
    expect(texts(w)).toEqual(['faster cast', 'shako'])
    expect(w.get('[role="listbox"]').attributes('aria-label')).toBe('Recent searches')
    await field(w).setValue('s')
    expect(w.find('.section-title').exists()).toBe(false)
    expect(rows(w)).toEqual([])
    await vi.advanceTimersByTimeAsync(220)
    expect(names(w)).toHaveLength(3)
    expect(w.get('[role="listbox"]').attributes('aria-label')).toBe('Items')
  })

  it('has no title as long as nothing was searched', async () => {
    expect((await open()).find('.section-title').exists()).toBe(false)
  })

  it('keeps a text when Enter is pressed or when a card opens, not at each key', async () => {
    const w = await open()
    await type(w, 'sha')
    await type(w, 'shako')
    expect(recentSearches.value).toEqual([])
    await press(w, 'ArrowDown')
    expect(recentSearches.value).toEqual([])
    await press(w, 'Enter')
    expect(recentSearches.value).toEqual(['shako'])
    await type(w, ' ornate ')
    await rows(w)[1].trigger('click')
    expect(recentSearches.value).toEqual(['ornate', 'shako'])
    await type(w, 'tyrael')
    await press(w, 'Enter')
    expect(recentSearches.value).toEqual(['tyrael', 'ornate', 'shako'])
  })

  it('keeps nothing when Enter is pressed in a blank field', async () => {
    const posted = nativeShell()
    const w = await open()
    await field(w).setValue('  ')
    await press(w, 'Enter')
    expect(recentSearches.value).toEqual([])
    expect(w.find('.refused').exists()).toBe(false)
    expect(posted).toEqual([])
  })

  it('searches the one clicked among all the items, in one request, and puts it at the top', async () => {
    const posted = nativeShell()
    recentSearches.value = ['faster cast', 'shako']
    overlaySearch.filter = 'set'
    const w = await open()
    await rows(w)[1].trigger('click')
    await vi.advanceTimersByTimeAsync(220)
    expect(field(w).element.value).toBe('shako')
    expect(w.get('.filters [aria-pressed="true"]').text()).toBe('All')
    expect(vi.mocked(api.items).mock.calls).toEqual([[{ q: 'shako', page: 0, size: 100 }]])
    expect(names(w)).toHaveLength(3)
    expect(recentSearches.value).toEqual(['shako', 'faster cast'])
    expect(posted).toEqual([])
  })

  it('is chosen with the arrows and Enter; the results then have no chosen row', async () => {
    const scroll = vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    recentSearches.value = ['faster cast', 'shako', 'tyrael']
    const w = await open()
    expect(selected(w)).toEqual([])
    await press(w, 'ArrowDown')
    expect(selected(w)).toEqual(['faster cast'])
    await press(w, 'ArrowDown')
    expect(selected(w)).toEqual(['shako'])
    expect(field(w).attributes('aria-expanded')).toBe('true')
    expect(field(w).attributes('aria-activedescendant')).toBe(rows(w)[1].attributes('id'))
    expect((scroll.mock.contexts.at(-1) as Element).textContent).toContain('shako')
    await press(w, 'Enter')
    await vi.advanceTimersByTimeAsync(220)
    expect(names(w)).toHaveLength(3)
    expect(chosen(w)).toEqual([])
    await type(w, '')
    expect(selected(w)).toEqual([])
  })

  it('stays under the message when the backend does not answer', async () => {
    recentSearches.value = ['shako']
    store.offline = true
    const w = await open()
    expect(w.get('.error-text').text()).toBe('Backend unreachable: is it running?')
    expect(texts(w)).toEqual(['shako'])
  })

  it('has its title in the language of the interface', async () => {
    store.status = { ...store.status!, language: 'fr' }
    recentSearches.value = ['shako']
    expect((await open()).get('.section-title').text()).toBe('Recherches récentes')
  })
})

describe('commands', () => {
  const commands = (w: VueWrapper) => rows(w).map((r) => r.get('.command').text())
  const greyed = (w: VueWrapper) => w.findAll('[aria-disabled="true"]').map((r) => r.get('.command').text())
  const selected = (w: VueWrapper) => w.findAll('[role="option"][aria-selected="true"]').map((r) => r.get('.command').text())
  const NOT_YET = 'This command is not available yet.'

  it('are listed with what they do as soon as "/" is typed; the ones to come are greyed, after the others', async () => {
    const w = await open()
    await type(w, '/')
    expect(rows(w).map((r) => r.findAll('span').map((s) => s.text()))).toEqual([
      ['/fold', 'Fold the overlay', 'Enter'],
      ['/backup', 'Back up the saves now', ''],
      ['/room', 'Find a mule with room for an item: /room 2x3', ''],
      ['/spare', 'List the copies that are not as good or the same', ''],
      ['/scan', 'Read the saves again now', ''],
      ['/settings', 'Open the settings of the overlay', ''],
      ['/close', 'Close the cards that are not pinned', ''],
      ['/quit', 'Stop the overlay', ''],
      ['/buffer', 'List the items put in the buffer', ''],
      ['/fav', 'Open your favourite lists', ''],
      ['/run', 'Count one more run', 'soon'],
      ['/cube', 'List the runes you can upgrade', 'soon'],
      ['/goals', 'Open your goals', 'soon'],
      ['/char', 'Show the resistances, speeds and quests of a character', 'soon'],
      ['/rw', 'List the runewords you can make with your runes', 'soon'],
      ['/grail', 'Show what the Collection still misses', 'soon'],
      ['/sets', 'Show the owned and missing pieces of a set', 'soon'],
      ['/last', 'Show the last finds seen by the scans', 'soon'],
    ])
    expect(greyed(w)).toEqual(commands(w).slice(10))
    expect(w.get('.section-title').text()).toBe('Commands')
    expect(w.get('[role="listbox"]').attributes('aria-label')).toBe('Commands')
    expect(w.find('.filters').exists()).toBe(false)
  })

  it('are never sent to the search of items', async () => {
    const w = await open()
    await type(w, 'shako')
    vi.mocked(api.items).mockClear()
    await field(w).setValue(' /fol')
    expect(commands(w)).toEqual(['/fold'])
    expect(overlaySearch.results).toBeNull()
    await vi.advanceTimersByTimeAsync(220)
    store.revision++
    await flushPromises()
    w.unmount()
    await open()
    expect(api.items).not.toHaveBeenCalled()
  })

  it.each([
    ['/b', ['/backup', '/buffer']],
    ['/R', ['/room', '/run', '/rw']],
    ['/room 2x3', ['/room']],
  ])('that start with the word typed are listed: "%s"', async (text, listed) => {
    const w = await open()
    await type(w, text)
    expect(commands(w)).toEqual(listed)
  })

  it('has a short message for an unknown one', async () => {
    const posted = nativeShell()
    const w = await open()
    await type(w, '/zzz')
    expect(rows(w)).toEqual([])
    expect(w.find('.section-title').exists()).toBe(false)
    expect(w.get('.empty').text()).toBe('No command with this name. Type / alone to see them all.')
    await press(w, 'Enter')
    expect(w.find('.refused').exists()).toBe(false)
    expect(w.get('.empty').text()).toBe('No command with this name. Type / alone to see them all.')
    expect(posted).toEqual([])
  })

  // a backup can push to git: it never starts without its name or the arrows
  it('only folds the overlay on "/" then Enter', async () => {
    vi.spyOn(api, 'runBackup')
    const posted = nativeShell()
    const w = await open()
    await type(w, '/')
    expect(selected(w)).toEqual(['/fold'])
    await press(w, 'Enter')
    expect(posted).toEqual([{ type: 'fold' }])
    expect(api.runBackup).not.toHaveBeenCalled()
    expect(field(w).element.value).toBe('')
    expect(recentSearches.value).toEqual([])
  })

  it('are chosen with the arrows, which skip the greyed ones', async () => {
    vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    const posted = nativeShell()
    const w = await open()
    await type(w, '/')
    for (let n = 0; n < 11; n++) await press(w, 'ArrowDown')
    expect(selected(w)).toEqual(['/fav'])
    expect(field(w).attributes('aria-activedescendant')).toBe(rows(w)[9].attributes('id'))
    expect(rows(w)[9].text()).toContain('Enter')
    for (let n = 0; n < 3; n++) await press(w, 'ArrowUp')
    expect(selected(w)).toEqual(['/close'])
    await press(w, 'ArrowUp')
    await press(w, 'Enter')
    expect(posted).toEqual([{ type: 'openSettings' }])
  })

  it.each([
    ['/sett', 'openSettings'],
    ['/c', 'closeCards'],
    ['/close', 'closeCards'],
    ['/quit', 'quit'],
    [' /QUIT ', 'quit'],
  ])('asks the window with %s: %s', async (text, message) => {
    const posted = nativeShell()
    const w = await open()
    await type(w, text)
    await press(w, 'Enter')
    expect(posted).toEqual([{ type: message }])
    expect(field(w).element.value).toBe('')
  })

  // it stops the overlay: a slip of the keyboard must not run it
  it.each(['/q', '/qui'])('does not stop the overlay on "%s" then Enter, and says nothing', async (text) => {
    const posted = nativeShell()
    const w = await open()
    await type(w, text)
    expect(commands(w)).toEqual(['/quit'])
    expect(selected(w)).toEqual([])
    await press(w, 'Enter')
    expect(posted).toEqual([])
    expect(field(w).element.value).toBe(text)
    expect(w.find('.refused').exists()).toBe(false)
  })

  it.each<[string, (w: VueWrapper) => Promise<void>]>([
    ['with the arrow then Enter', (w) => press(w, 'ArrowDown').then(() => press(w, 'Enter'))],
    ['with a click', (w) => rows(w)[0].trigger('click')],
  ])('stops the overlay on "/q" once /quit is chosen %s', async (_, choose) => {
    vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    const posted = nativeShell()
    const w = await open()
    await type(w, '/q')
    await choose(w)
    expect(posted).toEqual([{ type: 'quit' }])
  })

  it('opens the settings on "/set" then Enter, not the sets, which are not available yet', async () => {
    const posted = nativeShell()
    const w = await open()
    await type(w, '/set')
    expect(commands(w)).toEqual(['/settings', '/sets'])
    expect(selected(w)).toEqual(['/settings'])
    await press(w, 'Enter')
    expect(posted).toEqual([{ type: 'openSettings' }])
  })

  it('runs nothing on "/sets" then Enter, and says that it is not available yet', async () => {
    const posted = nativeShell()
    const w = await open()
    await type(w, '/sets')
    expect(commands(w)).toEqual(['/sets'])
    expect(selected(w)).toEqual([])
    await press(w, 'Enter')
    expect(w.get('.refused').text()).toBe(NOT_YET)
    expect(posted).toEqual([])
  })

  it.each(['/close', '/backup', '/scan'])('leaves an empty field and no chosen row after %s', async (text) => {
    vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    vi.spyOn(api, 'runBackup').mockReturnValue(new Promise(() => {}))
    vi.spyOn(api, 'rescan').mockReturnValue(new Promise(() => {}))
    nativeShell()
    const w = await open()
    await type(w, 'shako')
    await rows(w)[1].trigger('click')
    await type(w, text)
    await press(w, 'Enter')
    await flushPromises()
    expect(field(w).element.value).toBe('')
    expect(w.findAll('[role="option"][aria-selected="true"]')).toHaveLength(0)
    expect(overlaySearch.selected).toBeNull()
    await type(w, 'shako')
    expect(chosen(w)).toEqual([])
  })

  it('shows its list from the top, whatever the scroll of the results', async () => {
    const w = await open()
    await type(w, 'shako')
    w.get('.results').element.scrollTop = 200
    await type(w, '/')
    expect(w.get('.results').element.scrollTop).toBe(0)
  })

  it('chooses the first one that works again when the text changes', async () => {
    vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    const w = await open()
    await type(w, '/')
    await press(w, 'ArrowDown')
    await type(w, '/ ')
    expect(selected(w)).toEqual(['/fold'])
  })

  it('does nothing at a click on a greyed one', async () => {
    const posted = nativeShell()
    const w = await open()
    await type(w, '/')
    await rows(w)[10].trigger('click')
    expect(field(w).element.value).toBe('/')
    expect(selected(w)).toEqual(['/fold'])
    expect(posted).toEqual([])
  })

  it('says that a greyed one is not available yet on Enter, until the text changes', async () => {
    const posted = nativeShell()
    const w = await open()
    await type(w, '/run')
    expect(selected(w)).toEqual([])
    expect(w.find('.refused').exists()).toBe(false)
    await press(w, 'Enter')
    expect(w.get('.refused').text()).toBe(NOT_YET)
    expect(commands(w)).toEqual(['/run'])
    expect(field(w).element.value).toBe('/run')
    expect(posted).toEqual([])
    expect(recentSearches.value).toEqual([])
    await type(w, '/ru')
    expect(w.find('.refused').exists()).toBe(false)
  })

  it('are announced under a blank field, in the language of the interface', async () => {
    const w = await open()
    expect(w.get('.command-hint').text()).toBe('Type / for the commands.')
    store.status = { ...store.status!, language: 'fr' }
    await type(w, '/')
    expect(w.find('.command-hint').exists()).toBe(false)
    expect(rows(w)[10].text()).toContain('bientôt')
    expect(rows(w)[1].text()).toContain('Faire un backup maintenant')
    expect(rows(w)[7].findAll('span')[1].text()).toBe("Arrêter l'overlay")
    expect(w.get('.section-title').text()).toBe('Commandes')
  })
})

describe('commands that open a part of the view Lists', () => {
  it.each([
    ['/buffer', 'Move buffer'],
    ['/fav', 'Favourites'],
  ])('%s empties the field and shows it: %s', async (command, part) => {
    const w = await open()
    await type(w, command)
    await press(w, 'Enter')
    await flushPromises()
    expect(field(w).element.value).toBe('')
    expect(w.findAll('.parts [aria-pressed="true"]').map((b) => b.text())).toEqual([part])
    expect(document.activeElement).toBe(field(w).element)
    // the other part, then the same command again
    await w.get('.parts [aria-pressed="false"]').trigger('click')
    await type(w, command)
    expect(w.find('.parts').exists()).toBe(false)
    await rows(w)[0].trigger('click')
    expect(w.findAll('.parts [aria-pressed="true"]').map((b) => b.text())).toEqual([part])
  })
})

describe('command /backup', () => {
  const report = (w: VueWrapper) => w.find('.report')
  const run = (over: Partial<BackupRun> = {}) =>
    ({
      lastRun: {
        startedAt: new Date(2026, 11, 26, 21, 14).toISOString(),
        copiedFiles: 3,
        unchangedFiles: 9,
        error: null,
        gitStatus: null,
        gitMessage: null,
        ...over,
      },
    }) as BackupOverview
  async function backUp(w: VueWrapper) {
    await type(w, '/backup')
    await press(w, 'Enter')
    await flushPromises()
  }

  it('backs up once, empties the field, and says that the backup runs, then its result', async () => {
    let answer!: (o: BackupOverview) => void
    vi.spyOn(api, 'runBackup').mockReturnValue(new Promise((resolve) => (answer = resolve)))
    const w = await open()
    expect(report(w).exists()).toBe(false)
    await backUp(w)
    expect(field(w).element.value).toBe('')
    expect(report(w).text()).toBe('Backup in progress…')
    await type(w, '/b')
    await rows(w)[0].trigger('click')
    expect(api.runBackup).toHaveBeenCalledTimes(1)
    answer(run())
    await flushPromises()
    expect(report(w).text()).toBe('Backed up at 09:14 PM: 3 files copied.')
    expect(recentSearches.value).toEqual([])
  })

  it.each([
    [1, 'Backed up at 09:14 PM: 1 file copied.'],
    [0, 'Backed up at 09:14 PM: no change.'],
  ])('says it when %i file was copied', async (copiedFiles, text) => {
    vi.spyOn(api, 'runBackup').mockResolvedValue(run({ copiedFiles }))
    const w = await open()
    await backUp(w)
    expect(report(w).text()).toBe(text)
    expect(report(w).find('.error-text').exists()).toBe(false)
  })

  it('gives the refusal of the backend, in red, and can be asked again', async () => {
    vi.spyOn(api, 'runBackup').mockRejectedValue(new ApiError(409, 'BACKUP_RUNNING', 'A backup is already running'))
    const w = await open()
    await backUp(w)
    expect(report(w).text()).toBe('A backup is already running')
    expect(report(w).find('.error-text').exists()).toBe(true)
    vi.mocked(api.runBackup).mockResolvedValue(run())
    await backUp(w)
    expect(report(w).text()).toBe('Backed up at 09:14 PM: 3 files copied.')
  })

  it('gives the reason of a backup that failed, in red and alone', async () => {
    vi.spyOn(api, 'runBackup').mockResolvedValue(run({ error: 'Disk full' }))
    const w = await open()
    await backUp(w)
    expect(report(w).text()).toBe('Disk full')
    expect(report(w).find('.error-text').exists()).toBe(true)
  })

  it('gives the reason of git under the copy done', async () => {
    vi.spyOn(api, 'runBackup').mockResolvedValue(run({ gitStatus: 'ERROR', gitMessage: 'push refused' }))
    const w = await open()
    await backUp(w)
    expect(report(w).get('p:not(.error-text)').text()).toBe('Backed up at 09:14 PM: 3 files copied.')
    expect(report(w).get('.error-text').text()).toBe('push refused')
  })

  it('keeps its result when the panel shows again, until a text is typed', async () => {
    vi.spyOn(api, 'runBackup').mockResolvedValue(run())
    const w = await open()
    await backUp(w)
    w.unmount()
    const again = await open()
    expect(report(again).exists()).toBe(true)
    await field(again).setValue('s')
    expect(report(again).exists()).toBe(false)
  })
})

describe('command /scan', () => {
  const report = (w: VueWrapper) => w.find('.report')
  const read = () => ({ ...store.status!, scannedAt: new Date(2026, 11, 26, 21, 14).getTime() })
  async function scan(w: VueWrapper) {
    await type(w, '/scan')
    await press(w, 'Enter')
    await flushPromises()
  }

  it('reads the saves again once, says that the scan runs, then that it is done, and shows the new data', async () => {
    vi.spyOn(api, 'status').mockImplementation(async () => read())
    let answer!: (s: Status) => void
    vi.spyOn(api, 'rescan').mockReturnValue(new Promise((resolve) => (answer = resolve)))
    const w = await open()
    await scan(w)
    expect(field(w).element.value).toBe('')
    expect(report(w).text()).toBe('Scan in progress…')
    await scan(w)
    expect(api.rescan).toHaveBeenCalledTimes(1)
    const { revision } = store
    answer(read())
    await flushPromises()
    expect(report(w).text()).toBe('Scan done at 09:14 PM.')
    expect(store.revision).toBe(revision + 1)
    expect(w.get('.read-at').text()).toContain('09:14 PM')
  })

  it('gives the refusal or the failure of the scan, in red, without new data', async () => {
    vi.spyOn(api, 'rescan').mockRejectedValue(new ApiError(500, 'SCAN_FAILED', 'Saves folder not found'))
    const w = await open()
    const { revision } = store
    await scan(w)
    expect(report(w).get('.error-text').text()).toBe('Saves folder not found')
    expect(store.revision).toBe(revision)
  })

  it('takes the place of the result of the last backup', async () => {
    vi.spyOn(api, 'runBackup').mockRejectedValue(new ApiError(409, 'BACKUP_RUNNING', 'A backup is already running'))
    vi.spyOn(api, 'rescan').mockReturnValue(new Promise(() => {}))
    const w = await open()
    await type(w, '/backup')
    await press(w, 'Enter')
    await flushPromises()
    expect(report(w).text()).toBe('A backup is already running')
    await scan(w)
    expect(report(w).text()).toBe('Scan in progress…')
  })
})

describe('data that changes, panel that closes', () => {
  it('searches again when the saves change, and keeps the text, the filter and the choice', async () => {
    const w = await open()
    await type(w, 'shako')
    await w.findAll('.filters button')[1].trigger('click')
    await press(w, 'ArrowDown')
    const newCrest: ItemGroup = { ...CREST, items: [rec('Aaron'), ...CREST.items] }
    vi.mocked(api.items).mockResolvedValue(page([BER, newCrest]))
    store.revision++
    await flushPromises()
    expect(vi.mocked(api.items).mock.lastCall).toEqual([{ q: 'shako', quality: 'unique', page: 0, size: 100 }])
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

describe('window of the panel', () => {
  it('receives the height of the search', async () => {
    const posted = nativeShell()
    const { resized } = stubResizeObserver()
    const surface = (await open()).get('.overlay-surface').element
    vi.spyOn(surface, 'getBoundingClientRect').mockReturnValue({ height: 412.2 } as DOMRect)
    resized(surface)
    expect(posted).toEqual([{ type: 'contentHeight', height: 413 }])
  })
})

describe('tabs of the panel', () => {
  const tabs = (w: VueWrapper) => w.findAll('[role="tab"]')
  const openTab = (w: VueWrapper) => w.findAll('[role="tab"][aria-selected="true"]').map((tab) => tab.text())
  const pressTab = (w: VueWrapper, key: string) => w.get('[role="tab"][aria-selected="true"]').trigger('keydown', { key })
  const isSearchShown = (w: VueWrapper) => w.get('.results').isVisible()

  it('are the search, open first, the mules and the lists, in a list of tabs with a name', async () => {
    const w = await open()
    expect(tabs(w).map((tab) => tab.text())).toEqual(['Search', 'Mules', 'Lists'])
    expect(openTab(w)).toEqual(['Search'])
    expect(w.find('[role="tablist"]').attributes('aria-label')).toBe('Views')
  })

  it('show their view at a click, alone, and the field keeps the keyboard and its text', async () => {
    const w = await open()
    await type(w, 'shako')
    field(w).element.blur()
    await tabs(w)[2].trigger('click')
    expect(openTab(w)).toEqual(['Lists'])
    expect(isSearchShown(w)).toBe(false)
    expect(w.find('.lists').exists()).toBe(true)
    expect(w.get('.overlay-surface').attributes('aria-label')).toBe('Lists')
    expect(document.activeElement).toBe(field(w).element)
    expect(field(w).element.value).toBe('shako')
    await tabs(w)[0].trigger('click')
    expect(isSearchShown(w)).toBe(true)
    expect(w.find('.lists').exists()).toBe(false)
    expect(names(w)).toEqual(['Harlequin Crest', 'Ornate Shako', 'Ber Rune ×4'])
  })

  it('stay when the text changes or is emptied by the cross: the text filters the view', async () => {
    const w = await open()
    await type(w, 'shako')
    await tabs(w)[2].trigger('click')
    await type(w, 'shak')
    expect(openTab(w)).toEqual(['Lists'])
    await w.get('button[aria-label="Clear the search"]').trigger('click')
    expect(openTab(w)).toEqual(['Lists'])
    expect(field(w).element.value).toBe('')
    expect(document.activeElement).toBe(field(w).element)
  })

  it.each(['/', '  /ro'])('go to the search, which lists the commands, as soon as the text is "%s"', async (text) => {
    const w = await open()
    await tabs(w)[1].trigger('click')
    await field(w).setValue(text)
    expect(openTab(w)).toEqual(['Search'])
    expect(w.get('.results').text()).toContain('/room')
  })

  it('say in the field what the text filters', async () => {
    vi.spyOn(api, 'spare').mockResolvedValue({ better: [], spare: [], cells: 0 })
    const w = await open()
    const texts = () => [field(w).attributes('placeholder'), field(w).attributes('aria-label')]
    const partsOf = async (tab: number) => {
      await tabs(w)[tab].trigger('click')
      const found: (string | undefined)[][] = []
      for (const part of w.findAll('.parts button')) {
        await part.trigger('click')
        found.push(texts())
      }
      return found
    }
    const both = (...all: string[]) => all.map((text) => [text, text])
    expect(texts()).toEqual(['Search an item, a property…', 'Search'])
    expect(await partsOf(1)).toEqual(
      both('Filter the mules by name…', 'Filter the not as good or the same…', 'Filter the upgrades…'),
    )
    expect(await partsOf(2)).toEqual(both('Filter the favourites…', 'Filter the move buffer…'))
    store.status = { ...store.status!, language: 'fr' }
    expect(await partsOf(1)).toEqual(
      both('Filtrer les mules par nom…', 'Filtrer les moins bons ou pareils…', 'Filtrer les améliorations…'),
    )
    expect(await partsOf(2)).toEqual(both('Filtrer les favoris…', 'Filtrer le tampon…'))
  })

  it('are chosen with the side arrows, Home and End, which leave the keyboard on the tab', async () => {
    const w = await open()
    const chosenBy = async (key: string) => {
      await pressTab(w, key)
      expect(document.activeElement?.textContent?.trim()).toBe(openTab(w)[0])
      const reached = tabs(w).filter((tab) => tab.attributes('tabindex') === '0')
      expect(reached.map((tab) => tab.text())).toEqual(openTab(w))
      return openTab(w)[0]
    }
    expect(await chosenBy('ArrowRight')).toBe('Mules')
    expect(await chosenBy('ArrowRight')).toBe('Lists')
    expect(await chosenBy('ArrowRight')).toBe('Search')
    expect(await chosenBy('ArrowLeft')).toBe('Lists')
    expect(await chosenBy('Home')).toBe('Search')
    expect(await chosenBy('End')).toBe('Lists')
  })

  it('leave the other keys alone, and the side arrows to the field', async () => {
    vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(() => {})
    const w = await open()
    await type(w, 'shako')
    const down = new KeyboardEvent('keydown', { key: 'ArrowDown', cancelable: true, bubbles: true })
    tabs(w)[0].element.dispatchEvent(down)
    expect(down.defaultPrevented).toBe(false)
    await press(w, 'ArrowRight')
    expect(openTab(w)).toEqual(['Search'])
    await press(w, 'ArrowDown')
    expect(chosen(w)).toEqual(['Harlequin Crest'])
  })

  it('take from the field the keys of the search while another view shows', async () => {
    const posted = nativeShell()
    recentSearches.value = ['shako']
    const w = await open()
    await tabs(w)[2].trigger('click')
    posted.length = 0
    await press(w, 'ArrowDown')
    await press(w, 'Enter')
    expect(field(w).element.value).toBe('')
    expect(posted).toEqual([])
    expect(field(w).attributes('aria-expanded')).toBe('false')
    await tabs(w)[0].trigger('click')
    expect(w.findAll('[role="option"][aria-selected="true"]')).toEqual([])
    await press(w, 'ArrowDown')
    expect(field(w).attributes('aria-activedescendant')).toBe('overlay-line-0')
    await tabs(w)[2].trigger('click')
    expect(field(w).attributes('aria-activedescendant')).toBeUndefined()
  })

  it('close the list of the copies when the search is left', async () => {
    const posted = nativeShell()
    const w = await open()
    await type(w, 'shako')
    await rows(w)[0].trigger('click')
    posted.length = 0
    await tabs(w)[2].trigger('click')
    expect(posted).toEqual([{ type: 'closeCopies' }])
    expect(openCopiesList.value).toBeNull()
  })

  it('show the same view again when the panel reopens', async () => {
    const w = await open()
    await tabs(w)[2].trigger('click')
    w.unmount()
    expect(openTab(await open())).toEqual(['Lists'])
  })

  it('post the height of the view shown', async () => {
    const posted = nativeShell()
    const { resized } = stubResizeObserver()
    const w = await open()
    const surface = w.get('.overlay-surface').element
    const height = vi.spyOn(surface, 'getBoundingClientRect').mockReturnValue({ height: 412 } as DOMRect)
    resized(surface)
    await tabs(w)[2].trigger('click')
    height.mockReturnValue({ height: 233.5 } as DOMRect)
    resized(surface)
    expect(posted).toEqual([
      { type: 'contentHeight', height: 412 },
      { type: 'contentHeight', height: 234 },
    ])
  })

  it('keep the time of the data at the foot, and leave the number of rows to the search', async () => {
    store.status = { ...store.status!, scannedAt: Date.now() }
    vi.mocked(api.items).mockResolvedValue(page([CREST], 312))
    const w = await open()
    await type(w, 'shako')
    expect(w.find('.rows-shown').exists()).toBe(true)
    await tabs(w)[2].trigger('click')
    expect(w.find('.rows-shown').exists()).toBe(false)
    expect(w.find('.read-at').exists()).toBe(true)
  })

  it('are in the language of the interface', async () => {
    store.status = { ...store.status!, language: 'fr' }
    const w = await open()
    expect(tabs(w).map((tab) => tab.text())).toEqual(['Recherche', 'Mules', 'Listes'])
    expect(w.get('[role="tablist"]').attributes('aria-label')).toBe('Vues')
  })
})
