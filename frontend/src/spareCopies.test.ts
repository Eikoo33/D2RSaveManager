/** @module-tag unit */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, KeepAlive, ref } from 'vue'
import { api, type BufferedItem, type BufferView, type SpareItems, type Status } from './api'
import { foundItems } from './foundItems'
import { moveBuffer } from './moveBuffer'
import { BEST_RING, copy, LOW_RING, OLD_CREST, SPARE, STORED, WORN } from './spare.fixture'
import {
  differentValues,
  followSpareCopies,
  outcomeLines,
  shownBetter,
  shownSpare,
  spareCopies,
  spareSending,
  spareTitle,
  spareToBuffer,
  toBufferText,
} from './spareCopies'
import { store } from './store'

enableAutoUnmount(afterEach)

const EMPTY: SpareItems = { better: [], spare: [], cells: 0 }
const buffer = (...ids: string[]): BufferView => ({
  entries: ids.map((itemId) => ({ reference: `r-${itemId}`, itemId }) as BufferedItem),
  removed: [],
  unverified: [],
})

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en', muleRegex: '^Mule' } as Status
  store.revision++
  Object.assign(spareCopies, { lists: null, error: null })
  Object.assign(spareSending, { running: false, outcome: null })
  Object.assign(foundItems, { text: '', ids: null, awaited: false, error: null })
  Object.assign(moveBuffer, { entries: [], unverified: [], notices: [], loadError: null })
  vi.spyOn(api, 'spare').mockResolvedValue(SPARE)
})

describe('values that differ between two copies', () => {
  it('are the defense when the item has no roll', () => {
    expect(differentValues(WORN, STORED)).toEqual([['Defense: 102'], ['Defense: 141']])
  })

  it('are the lines of the rolls that differ, not the ones that are the same', () => {
    expect(differentValues(LOW_RING, BEST_RING)).toEqual([['+59 to Attack Rating'], ['+75 to Attack Rating']])
  })

  it('are none for two equal copies', () => {
    expect(differentValues(OLD_CREST, STORED)).toEqual([[], []])
  })

  it('leave out what the game does not pick, and the number of sockets', () => {
    const sockets = (n: number) => ({ place: 'sockets', value: n, min: 1, max: 3, inRange: true }) as const
    const one = copy({}, { properties: ['50% Magic Find'], rolls: [sockets(1)] })
    const other = copy({}, { properties: ['74% Magic Find'], rolls: [sockets(3)] })
    expect(differentValues(one, other)).toEqual([[], []])
  })

  it('write once a line that shows two rolls', () => {
    const eye = (min: number, max: number) =>
      copy(
        {},
        {
          defense: null,
          properties: [`Adds ${min}-${max} Cold Damage`],
          rolls: [
            { place: 'properties', line: 0, value: min, min: 1, max: 2, inRange: true },
            { place: 'properties', line: 0, value: max, min: 3, max: 5, inRange: true },
          ],
        },
      )
    expect(differentValues(eye(1, 4), eye(2, 5))).toEqual([['Adds 1-4 Cold Damage'], ['Adds 2-5 Cold Damage']])
  })

  // the backend compares the item without what its sockets add; its card shows both together
  it('give the value without the sockets when they change the line of a filled item', () => {
    const jewel = copy({}).item
    const visage = (shown: number, value: number, over: object) =>
      copy(
        {},
        {
          defense: null,
          properties: [`+${shown} to Strength`],
          rolls: [{ place: 'properties', line: 0, value, min: 25, max: 30, inRange: true }],
          ...over,
        },
      )
    const best = visage(30, 30, {})
    const shown = (over: object, line = 35) => differentValues(visage(line, 26, over), best)[0]
    expect(shown({ socketed: [jewel] })).toEqual(['+35 to Strength (26 without its socketed items)'])
    expect(shown({ socketed: [jewel] }, 26)).toEqual(['+26 to Strength'])
    expect(shown({ socketed: [jewel], runeword: true })).toEqual(['+35 to Strength'])
    store.status = { ...store.status!, itemLanguage: 'fr' }
    expect(shown({ socketed: [jewel] })).toEqual(['+35 to Strength (26 sans ses objets sertis)'])
  })
})

describe('reading of the spare copies', () => {
  const View = defineComponent({ setup: () => (followSpareCopies(), () => h('p')) })
  const open = async () => {
    const w = mount(View)
    await flushPromises()
    return w
  }
  /** an answer of the API given by hand */
  function late() {
    let answer = (_: SpareItems) => {}
    let fail = (_: Error) => {}
    vi.mocked(api.spare).mockReturnValueOnce(new Promise((resolve, reject) => ([answer, fail] = [resolve, reject])))
    return { answer: (value: SpareItems) => answer(value), fail: (e: Error) => fail(e) }
  }

  it('starts when a view shows them, and again when the saves or the pattern of the mules change', async () => {
    expect(api.spare).not.toHaveBeenCalled()
    await open()
    expect(spareCopies.lists).toEqual(SPARE)
    store.status = { ...store.status! }
    await flushPromises()
    expect(api.spare).toHaveBeenCalledTimes(1)
    vi.mocked(api.spare).mockResolvedValue(EMPTY)
    store.revision++
    await flushPromises()
    expect(spareCopies.lists).toEqual(EMPTY)
    store.status = { ...store.status!, muleRegex: '^Toto' }
    await flushPromises()
    expect(api.spare).toHaveBeenCalledTimes(3)
  })

  it('waits for a view to show them again, and reads nothing twice', async () => {
    const first = await open()
    first.unmount()
    await open()
    expect(api.spare).toHaveBeenCalledTimes(1)
  })

  it('stops while the view is kept behind another one', async () => {
    const shown = ref(true)
    mount(() => h(KeepAlive, () => (shown.value ? h(View) : h('i'))))
    await flushPromises()
    shown.value = false
    await flushPromises()
    store.revision++
    await flushPromises()
    expect(api.spare).toHaveBeenCalledTimes(1)
    shown.value = true
    await flushPromises()
    expect(api.spare).toHaveBeenCalledTimes(2)
  })

  it('drops the answer or the failure of an older reading', async () => {
    const [older, failing] = [late(), late()]
    await open()
    store.revision++
    await flushPromises()
    store.revision++
    await flushPromises()
    expect(spareCopies.lists).toEqual(SPARE)
    older.answer(EMPTY)
    failing.fail(new Error('late'))
    await flushPromises()
    expect(spareCopies).toEqual({ lists: SPARE, error: null })
  })

  it('keeps what it has read and the reason of a failure, and tries again at the next status', async () => {
    await open()
    vi.mocked(api.spare).mockRejectedValueOnce(new Error('Unreadable'))
    store.revision++
    await flushPromises()
    expect(spareCopies).toEqual({ lists: SPARE, error: 'Unreadable' })
    store.status = { ...store.status! }
    await flushPromises()
    expect(spareCopies.error).toBeNull()
    expect(api.spare).toHaveBeenCalledTimes(3)
  })
})

describe('filter of the spare copies', () => {
  const filter = (...ids: string[]) => Object.assign(foundItems, { text: 'x', ids: new Set(ids) })

  it('keeps the copies found: the spare one, and the stored one of a better pair, not the other of the two', () => {
    expect([shownSpare.value, shownBetter.value]).toEqual([[], []])
    spareCopies.lists = SPARE
    expect([shownSpare.value, shownBetter.value]).toEqual([SPARE.spare, SPARE.better])
    filter(LOW_RING.id, WORN.id)
    expect([shownSpare.value, shownBetter.value]).toEqual([[SPARE.spare[1]], []])
    filter(BEST_RING.id, STORED.id)
    expect([shownSpare.value, shownBetter.value]).toEqual([[], SPARE.better])
  })

  it('gives the title the cells of the rows shown', () => {
    spareCopies.lists = SPARE
    expect(spareTitle()).toBe('Not as good or the same: 5 cells to free')
    filter(LOW_RING.id)
    expect(spareTitle()).toBe('Not as good or the same: 1 cell to free')
    filter()
    expect(spareTitle()).toBe('Not as good or the same')
  })

  it('gives the button the number of rows that it sends', async () => {
    spareCopies.lists = SPARE
    expect(toBufferText()).toBe('Put all in the buffer')
    filter(OLD_CREST.id, LOW_RING.id)
    expect(toBufferText()).toBe('Put these 2 in the buffer')
    filter(LOW_RING.id)
    expect(toBufferText()).toBe('Put 1 copy in the buffer')
    store.status = { ...store.status!, language: 'fr' }
    expect(toBufferText()).toBe('Mettre 1 exemplaire dans le tampon')
    filter(OLD_CREST.id, LOW_RING.id)
    expect(toBufferText()).toBe('Mettre ces 2 dans le tampon')
    // nothing to send: the button is disabled or hidden
    filter()
    expect(toBufferText()).toBe('Tout mettre dans le tampon')
    spareSending.running = true
    expect(toBufferText()).toBe('Mise dans le tampon…')
  })

  it('sends the rows shown at the click alone, even when the filter changes meanwhile', async () => {
    const [a, b, c] = ['a', 'b', 'c'].map((id) => ({ copy: copy({ id }), kept: STORED, cells: 4 }))
    spareCopies.lists = { ...EMPTY, spare: [a, b, c] }
    filter('a', 'c')
    const add = vi.spyOn(api, 'addToBuffer').mockImplementation(async (id) => {
      filter('b')
      return buffer(id)
    })
    await spareToBuffer()
    expect(add.mock.calls).toEqual([['a'], ['c']])
    expect(outcomeLines(spareSending.outcome!).map(({ text }) => text)).toEqual(['2 items put in the buffer.'])
  })
})

describe('every spare copy in the buffer', () => {
  const rows = (...copies: (typeof STORED)[]) => ({
    ...EMPTY,
    spare: copies.map((c) => ({ copy: c, kept: STORED, cells: 4 })),
  })
  const texts = () => outcomeLines(spareSending.outcome!).map(({ kind, text }) => [kind, text])

  it('goes in one after the other, but for the copies already there', async () => {
    spareCopies.lists = rows(copy({ id: 'a' }), copy({ id: 'b' }), copy({ id: 'c' }))
    moveBuffer.entries = buffer('b').entries
    let answer = (_: BufferView) => {}
    const add = vi.spyOn(api, 'addToBuffer').mockReturnValueOnce(new Promise((resolve) => (answer = resolve)))
    add.mockResolvedValueOnce(buffer('b', 'a', 'c'))
    const sent = spareToBuffer()
    await flushPromises()
    expect(spareSending).toEqual({ running: true, outcome: null })
    expect(add.mock.calls).toEqual([['a']])
    answer(buffer('b', 'a'))
    await sent
    expect(add.mock.calls).toEqual([['a'], ['c']])
    expect(moveBuffer.entries).toHaveLength(3)
    expect(spareSending.running).toBe(false)
    expect(texts()).toEqual([
      ['added', '2 items put in the buffer.'],
      ['already', '1 item was already in the buffer.'],
    ])
  })

  it('goes on after a refusal, and tells each reason once with the names', async () => {
    const named = (id: string, name: string, over = {}) => copy({ id, ...over }, { name })
    spareCopies.lists = rows(
      named('a', 'Magefist'),
      named('b', 'Goblin Toe'),
      named('c', 'Nagelring'),
      named('d', 'Dwarf Star', { compact: true }),
    )
    const add = vi.spyOn(api, 'addToBuffer').mockRejectedValue(new Error('The item has changed.'))
    add.mockRejectedValueOnce(new Error('The item is gone.'))
    await spareToBuffer()
    expect(add).toHaveBeenCalledTimes(3)
    expect(texts()).toEqual([
      ['refused', 'Not put in the buffer: Magefist. The item is gone.'],
      ['refused', 'Not put in the buffer: Goblin Toe, Nagelring. The item has changed.'],
      ['refused', 'Not put in the buffer: Dwarf Star. The buffer does not take it.'],
    ])
    store.status = { ...store.status!, language: 'fr' }
    await spareToBuffer()
    expect(texts()[1]).toEqual(['refused', 'Pas mis dans le tampon : Dwarf Star. Le tampon ne le prend pas.'])
  })

  // its id may name another item, and the copy that made it spare may be gone
  it('leaves out a copy that a new reading no longer gives as spare', async () => {
    const [a, b, c, d] = ['a', 'b', 'c', 'd'].map((id) => copy({ id }))
    spareCopies.lists = rows(a, b, c, d)
    const add = vi.spyOn(api, 'addToBuffer').mockImplementation(async (id) => {
      spareCopies.lists = rows(a, { ...b, contentHash: 'another item' }, d)
      return buffer(id)
    })
    await spareToBuffer()
    expect(add.mock.calls).toEqual([['a'], ['d']])
    expect(texts()).toEqual([
      ['added', '2 items put in the buffer.'],
      ['gone', 'Changed meanwhile, left where they are: Harlequin Crest, Harlequin Crest.'],
    ])
  })

  it('has its counts in French', () => {
    store.status = { ...store.status!, language: 'fr' }
    const count = (added: number, already: number) =>
      outcomeLines({ added, already, gone: [], refused: new Map() }).map(({ text }) => text)
    expect(count(1, 3)).toEqual(['1 objet mis dans le tampon.', '3 objets étaient déjà dans le tampon.'])
    expect(count(0, 0)).toEqual([])
  })
})
