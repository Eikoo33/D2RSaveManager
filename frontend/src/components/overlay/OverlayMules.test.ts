/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type CharacterDetail,
  type CharacterInfo,
  type GameMode,
  type ItemRecord,
  type Status,
} from '../../api'
import { page } from '../../favourites.fixture'
import { muleRooms } from '../../muleRooms'
import { overlayPanelView } from '../../overlayPanelView'
import { overlaySearch } from '../../overlaySearch'
import { store } from '../../store'
import OverlayPanel from './OverlayPanel.vue'

enableAutoUnmount(afterEach)

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }

const character = (name: string, folder = '', over: Partial<CharacterInfo> = {}) =>
  ({ id: `${folder}/${name}`, name, folder, archived: folder !== '', error: null, ...over }) as CharacterInfo
/** item of `w` × `h` cells, in the inventory or in the personal stash */
const item = (location: string, x: number, y: number, w: number, h: number) =>
  ({ location, x, y, item: { invWidth: w, invHeight: h } }) as ItemRecord
const sheet = (...items: ItemRecord[]) => ({ items, hiddenCells: [] }) as unknown as CharacterDetail
const FULL_STASH = item('stash', 0, 0, 10, 10)
/** 3 cells left in the inventory, one above the other: no item 2 cells wide fits */
const NARROW = sheet(FULL_STASH, item('inventory', 1, 0, 9, 4), item('inventory', 0, 3, 1, 1))
/** the last 4 columns of the inventory are free: two items of 2×3 */
const TWO_LEFT = sheet(FULL_STASH, item('inventory', 0, 0, 6, 4))
/** the last 2 columns are free: one item of 2×3 */
const ONE_LEFT = sheet(FULL_STASH, item('inventory', 0, 0, 8, 4))

/** requests that a test leaves without an answer: the module would wait for them during the next one */
let unanswered: (() => void)[]
/** sheet of each character, by its id */
let sheets: Record<string, CharacterDetail | Error>
const asked = () => vi.mocked(api.character).mock.calls.map(([folder, name]) => `${folder}/${name}`)

async function open() {
  overlayPanelView.tab = 'mules'
  const w = mount(OverlayPanel, { attachTo: document.body })
  await flushPromises()
  return w
}
const click = async (w: VueWrapper, selector: string) => {
  await w.get(selector).trigger('click')
  await flushPromises()
}
const sizes = (w: VueWrapper) => w.findAll('.sizes button')
const chosenSize = (w: VueWrapper) => w.findAll('.sizes [aria-pressed="true"]').map((b) => b.text())
const choose = async (w: VueWrapper, size: string) => {
  await sizes(w)
    .find((b) => b.text() === size)!
    .trigger('click')
  await flushPromises()
}
const rows = (w: VueWrapper) => w.findAll('.mule-row')
const names = (w: VueWrapper) => rows(w).map((r) => r.get('.name').text())
const texts = (w: VueWrapper, selector: string) => w.findAll(selector).map((e) => e.text())
/** what stands above the rows: the sentence before the names of the two grids */
const help = (w: VueWrapper) => w.get('.heads span').text()
const isLoading = (w: VueWrapper) => w.text().includes('Loading…')
async function newRevision() {
  store.revision++
  await flushPromises()
}
/** the backend answers its status, which the page reads regularly */
async function answerStatus() {
  store.status = { ...store.status! }
  await flushPromises()
}

afterEach(async () => {
  for (const drop of unanswered) drop()
  await flushPromises()
})
beforeEach(() => {
  unanswered = []
  // each test starts from saves that no view has read
  store.revision++
  Object.assign(muleRooms, { characters: null, error: null })
  muleRooms.rooms.clear()
  store.status = {
    language: 'en',
    itemLanguage: 'en',
    muleRegex: '^Mule',
    gameMode: ROTW,
    gameModes: [ROTW],
  } as Status
  store.offline = false
  Object.assign(overlaySearch, { q: '', filter: 'all', results: null, selected: null, error: '' })
  Object.assign(overlayPanelView, { tab: 'search', mulesPart: 'room', size: '2×3' })
  sheets = { '/MuleOne': ONE_LEFT, '/MuleNone': NARROW, 'Old/MuleTwo': TWO_LEFT }
  // the search behind the view follows the text too
  vi.spyOn(api, 'items').mockResolvedValue({ ...page([]), entries: [] })
  vi.spyOn(api, 'catalogue').mockResolvedValue([])
  vi.spyOn(api, 'characters').mockResolvedValue([
    character('Eikar'),
    character('MuleNone'),
    character('MuleOne'),
    character('MuleTwo', 'Old'),
  ])
  vi.spyOn(api, 'character').mockImplementation(async (folder, name) => {
    const answer = sheets[`${folder}/${name}`]
    if (answer instanceof Error) throw answer
    return answer
  })
})

describe('free room of the mules', () => {
  it('offers the seven sizes, each with its shape, 2×3 at first', async () => {
    const w = await open()
    expect(w.get('.section-title').text()).toBe('Which mule can take an item of this size?')
    expect(sizes(w).map((b) => [b.text(), b.findAll('.cell').length])).toEqual([
      ['1×1', 1],
      ['1×2', 2],
      ['1×3', 3],
      ['2×1', 2],
      ['2×2', 4],
      ['2×3', 6],
      ['2×4', 8],
    ])
    expect(chosenSize(w)).toEqual(['2×3'])
  })

  it('shows the mules of every folder, the most room first, then the ones without room', async () => {
    const w = await open()
    expect(asked().sort()).toEqual(['/MuleNone', '/MuleOne', 'Old/MuleTwo'])
    expect(rows(w).map((r) => r.findAll('.name, .badge, .takes, .free').map((e) => e.text()))).toEqual([
      ['MuleTwo', 'Old', 'Takes 2 more of 2×3', '16 free cells out of 140'],
      ['MuleOne', 'Takes 1 more of 2×3', '8 free cells out of 140'],
      ['MuleNone', 'No room for this size', '3 free cells out of 140'],
    ])
    expect(rows(w).map((r) => r.classes('full'))).toEqual([false, false, true])
    expect(texts(w, '.heads span')).toEqual(['Most room first. Green: where it fits', 'Inventory', 'Personal stash'])
    expect(isLoading(w)).toBe(false)
  })

  it('draws the inventory and the stash of a mule: the taken cells, and where the size fits', async () => {
    const w = await open()
    const [inventory, stash] = rows(w)[1].findAll('svg.room-grid')
    expect(inventory.attributes('aria-label')).toBe('Inventory: 8 free cells out of 40')
    expect(stash.attributes('aria-label')).toBe('Personal stash: 0 free cells out of 100')
    const cells = (svg: typeof inventory) => svg.get('.taken').attributes('d')!.split('M').length - 1
    expect([inventory, stash].map(cells)).toEqual([32, 100])
    expect([inventory, stash].map((svg) => svg.findAll('.spot').length)).toEqual([1, 0])
    const [x, y, width, height] = ['x', 'y', 'width', 'height'].map((a) => inventory.get('.spot').attributes(a))
    // from the 9th column and the first line, 2 cells wide and 3 high
    expect([x, y, width, height]).toEqual(['64.5', '0.5', '16', '24'])
  })

  it('counts the cells of the hidden items as taken', async () => {
    const hiddenCells = [{ location: 'inventory' as const, x: 9, y: 1, width: 1, height: 2 }]
    sheets['/MuleOne'] = { ...ONE_LEFT, hiddenCells } as CharacterDetail
    const w = await open()
    expect(names(w)).toEqual(['MuleTwo', 'MuleNone', 'MuleOne'])
    expect(rows(w)[2].get('.free').text()).toBe('6 free cells out of 140')
  })

  it('sorts again for another size, without reading a sheet again', async () => {
    const w = await open()
    await choose(w, '1×3')
    expect(chosenSize(w)).toEqual(['1×3'])
    expect(texts(w, '.takes')).toEqual(['Takes 4 more of 1×3', 'Takes 2 more of 1×3', 'Takes 1 more of 1×3'])
    expect(asked()).toHaveLength(3)
  })

  it('keeps mules with the same room by name, then by folder', async () => {
    const list = [character('MuleB', 'Z'), character('muleC'), character('MuleB', 'A'), character('MuleA')]
    vi.mocked(api.characters).mockResolvedValue(list)
    sheets = Object.fromEntries(list.map(({ id }) => [id, ONE_LEFT]))
    const w = await open()
    expect(rows(w).map((r) => r.findAll('.name, .badge').map((e) => e.text()))).toEqual([
      ['MuleA'],
      ['MuleB', 'A'],
      ['MuleB', 'Z'],
      ['muleC'],
    ])
  })

  it('says that no mule has the room, above the rows', async () => {
    const w = await open()
    await choose(w, '2×4')
    expect(names(w)[0]).toBe('MuleTwo')
    expect(help(w)).toBe('Most room first. Green: where it fits')
    sheets = { '/MuleOne': NARROW, '/MuleNone': NARROW, 'Old/MuleTwo': NARROW }
    await newRevision()
    expect(help(w)).toBe('No mule has room for a 2×4 item.')
    expect(rows(w)).toHaveLength(3)
  })

  it('says how to have a mule when no character is one, or that the mode has no save', async () => {
    vi.mocked(api.characters).mockResolvedValue([character('Eikar')])
    const w = await open()
    expect(texts(w, '.mules .empty')).toEqual([
      'No character is a mule. The setting “Mule pattern” of the application chooses them by their name.',
    ])
    expect(w.find('.heads').exists()).toBe(false)
    store.status = { ...store.status!, gameModes: [] }
    await flushPromises()
    expect(texts(w, '.mules .empty')).toEqual(['No save in Reign of the Warlock, Softcore.'])
  })

  it('reads a character that a new setting makes a mule', async () => {
    const w = await open()
    sheets['/Eikar'] = TWO_LEFT
    store.status = { ...store.status!, muleRegex: '^(Mule|Eikar)' }
    await flushPromises()
    expect(names(w)).toEqual(['Eikar', 'MuleTwo', 'MuleOne', 'MuleNone'])
    expect(asked()).toHaveLength(4)
  })

  it('does nothing at a click on a mule, and leaves the keyboard to the field', async () => {
    const posted = vi.fn()
    vi.stubGlobal('ipc', { postMessage: posted })
    const w = await open()
    posted.mockClear()
    await rows(w)[0].trigger('click')
    expect(rows(w)[0].findAll('button, [tabindex]')).toEqual([])
    expect(posted).not.toHaveBeenCalled()
    await choose(w, '1×1')
    expect(document.activeElement).toBe(w.get('input').element)
    const press = new MouseEvent('mousedown', { bubbles: true, cancelable: true })
    sizes(w)[0].element.dispatchEvent(press)
    expect(press.defaultPrevented).toBe(true)
    vi.unstubAllGlobals()
  })

  it('has its texts in French', async () => {
    store.status = { ...store.status!, language: 'fr' }
    const w = await open()
    expect(w.get('.section-title').text()).toBe('Quelle mule peut prendre un objet de cette taille ?')
    expect(texts(w, '.takes')).toEqual([
      'Peut prendre encore 2 objets 2×3',
      'Peut prendre encore 1 objet 2×3',
      'Pas de place pour cette taille',
    ])
    expect(texts(w, '.heads span')).toEqual([
      "Le plus de place d'abord. En vert : où il tient",
      'Inventaire',
      'Coffre personnel',
    ])
  })
})

describe('filter of the mules', () => {
  const filter = async (w: VueWrapper, text: string) => {
    await w.get('input').setValue(text)
    await flushPromises()
  }

  it('keeps those whose name holds the text, at once and without a request', async () => {
    const itemIds = vi.spyOn(api, 'itemIds')
    const w = await open()
    await filter(w, 'two')
    expect(names(w)).toEqual(['MuleTwo'])
    await filter(w, 'NONE')
    expect(names(w)).toEqual(['MuleNone'])
    // the other mules may have the room
    expect(help(w)).toBe('Most room first. Green: where it fits')
    await click(w, 'button[aria-label="Clear the search"]')
    expect(names(w)).toEqual(['MuleTwo', 'MuleOne', 'MuleNone'])
    expect(itemIds).not.toHaveBeenCalled()
  })

  it('says that no character matches, not that there is no mule', async () => {
    const w = await open()
    await filter(w, 'zzz')
    expect(texts(w, '.mules .empty')).toEqual(['No character matches.'])
    expect(w.find('.heads').exists()).toBe(false)
  })

  it('is not the text of a command', async () => {
    overlaySearch.q = '/one'
    expect(names(await open())).toHaveLength(3)
  })
})

describe('command /room', () => {
  async function run(w: VueWrapper, text: string) {
    await w.get('input').setValue(text)
    await w.get('input').trigger('keydown', { key: 'Enter' })
    await flushPromises()
  }
  const openTab = (w: VueWrapper) => w.get('[role="tab"][aria-selected="true"]').text()
  const refusal = (w: VueWrapper) => texts(w, '.refused')

  it.each([
    ['/room 2x4', '2×4'],
    ['/ROOM 1X3', '1×3'],
    ['/room 2×1', '2×1'],
    [' /room   1 x  2 ', '1×2'],
    ['/room', '2×3'],
  ])('opens the tab with the size: %s', async (text, size) => {
    const w = await open()
    await run(w, text)
    expect(openTab(w)).toBe('Mules')
    expect(chosenSize(w)).toEqual([size])
    expect(w.get<HTMLInputElement>('input').element.value).toBe('')
    expect(document.activeElement).toBe(w.get('input').element)
  })

  it('without a size, opens the tab with the last one used', async () => {
    const w = await open()
    await choose(w, '1×1')
    await run(w, '/room')
    expect(chosenSize(w)).toEqual(['1×1'])
    await run(w, '/room 2x2')
    await run(w, '/room')
    expect(chosenSize(w)).toEqual(['2×2'])
  })

  it.each(['5x5', '3x2', '2x', 'big'])('says that a size is unknown and lists the seven ones: %s', async (size) => {
    const w = await open()
    await run(w, `/room ${size}`)
    expect(refusal(w)).toEqual([`Unknown size: ${size}. Choose among 1×1, 1×2, 1×3, 2×1, 2×2, 2×3, 2×4.`])
    expect(openTab(w)).toBe('Search')
    expect(w.get<HTMLInputElement>('input').element.value).toBe(`/room ${size}`)
    await w.get('input').setValue('/room 2x2')
    expect(refusal(w)).toEqual([])
    expect(overlayPanelView.size).toBe('2×3')
  })

  it('says it in French, at a click too', async () => {
    store.status = { ...store.status!, language: 'fr' }
    const w = await open()
    await w.get('input').setValue('/room 5x5')
    await click(w, '.command-line')
    expect(refusal(w)).toEqual([
      'Taille inconnue : 5x5. Choisissez parmi 1×1, 1×2, 1×3, 2×1, 2×2, 2×3, 2×4.',
    ])
  })
})

describe('reading of the sheets of the mules', () => {
  /** gives the answer of each sheet by hand, in any order */
  function byHand() {
    const waiting: { id: string; answer: (d: CharacterDetail) => Promise<void> }[] = []
    vi.mocked(api.character).mockImplementation(
      (folder, name) =>
        new Promise((resolve, reject) => {
          unanswered.push(() => reject(new Error('dropped')))
          waiting.push({
            id: `${folder}/${name}`,
            async answer(detail) {
              resolve(detail)
              await flushPromises()
            },
          })
        }),
    )
    return waiting
  }
  const many = (n: number) => Array.from({ length: n }, (_, i) => character(`Mule${i}`))

  it('says that the list is awaited', async () => {
    vi.mocked(api.characters).mockReturnValue(
      new Promise((_, reject) => unanswered.push(() => reject(new Error('dropped')))),
    )
    const w = await open()
    expect(isLoading(w)).toBe(true)
    expect(w.find('.mules .empty').exists()).toBe(false)
  })

  it('asks for four sheets at a time, and shows each mule as soon as it is read', async () => {
    vi.mocked(api.characters).mockResolvedValue(many(6))
    const waiting = byHand()
    const w = await open()
    expect(asked()).toEqual(['/Mule0', '/Mule1', '/Mule2', '/Mule3'])
    expect(isLoading(w)).toBe(true)
    await waiting[2].answer(NARROW)
    expect(names(w)).toEqual(['Mule2'])
    // no mule has room yet, but some are still to come
    expect(help(w)).toBe('Loading…')
    expect(asked().slice(4)).toEqual(['/Mule4'])
    await waiting[0].answer(ONE_LEFT)
    expect(names(w)).toEqual(['Mule0', 'Mule2'])
    for (const { answer } of [waiting[1], waiting[3], waiting[4], waiting[5]]) await answer(NARROW)
    expect(rows(w)).toHaveLength(6)
    expect(asked()).toHaveLength(6)
    expect(isLoading(w)).toBe(false)
  })

  it('reads nothing while another tab shows, and goes on where it was', async () => {
    vi.mocked(api.characters).mockResolvedValue(many(6))
    const waiting = byHand()
    const w = await open()
    await click(w, '[role="tab"]')
    await waiting[0].answer(TWO_LEFT)
    await answerStatus()
    expect(asked()).toHaveLength(4)
    overlayPanelView.tab = 'mules'
    await flushPromises()
    expect(names(w)).toEqual(['Mule0'])
    expect(asked()).toEqual(['/Mule0', '/Mule1', '/Mule2', '/Mule3', '/Mule4'])
    await click(w, '[role="tab"]')
    await newRevision()
    expect(asked()).toHaveLength(5)
    expect(api.characters).toHaveBeenCalledTimes(1)
  })

  it('asks for nothing again when the panel reopens, and keeps the size', async () => {
    const first = await open()
    await choose(first, '2×2')
    const shown = first.get('.mules').html()
    first.unmount()
    const w = await open()
    expect(w.get('.mules').html()).toBe(shown)
    expect(chosenSize(w)).toEqual(['2×2'])
    await answerStatus()
    expect(asked()).toHaveLength(3)
    expect(api.characters).toHaveBeenCalledTimes(1)
  })

  it('reads the sheets again when the saves change, under the rows already there', async () => {
    const w = await open()
    const waiting = byHand()
    await newRevision()
    expect(names(w)).toEqual(['MuleTwo', 'MuleOne', 'MuleNone'])
    expect(isLoading(w)).toBe(false)
    expect(waiting.map(({ id }) => id)).toEqual(['/MuleNone', '/MuleOne', 'Old/MuleTwo'])
    await waiting[2].answer(NARROW)
    expect(names(w)).toEqual(['MuleOne', 'MuleNone', 'MuleTwo'])
  })

  it('drops the late answer of the former saves, and reads the sheet again', async () => {
    vi.mocked(api.characters).mockResolvedValue([character('MuleOne')])
    const waiting = byHand()
    const w = await open()
    await newRevision()
    expect(waiting).toHaveLength(1)
    await waiting[0].answer(NARROW)
    expect(rows(w)).toEqual([])
    expect(waiting).toHaveLength(2)
    await waiting[1].answer(ONE_LEFT)
    expect(texts(w, '.takes')).toEqual(['Takes 1 more of 2×3'])
  })

  it('drops the late list of the former saves, answer or failure, and reads it again', async () => {
    const lists: { answer: (list: CharacterInfo[]) => void; fail: (e: Error) => void }[] = []
    vi.mocked(api.characters).mockImplementation(
      () => new Promise((answer, fail) => lists.push({ answer, fail })),
    )
    const w = await open()
    await newRevision()
    expect(lists).toHaveLength(1)
    lists[0].answer([character('MuleNone')])
    await flushPromises()
    expect(rows(w)).toEqual([])
    await newRevision()
    lists[1].fail(new Error('late'))
    await flushPromises()
    expect(w.find('.mules .error-text').exists()).toBe(false)
    lists[2].answer([character('MuleOne')])
    await flushPromises()
    expect(names(w)).toEqual(['MuleOne'])
  })

  it('gives the reason of a sheet that fails in its row, after the others, and reads it again', async () => {
    sheets['Old/MuleTwo'] = new ApiError(500, 'IO_ERROR', 'Unreadable')
    const w = await open()
    expect(names(w)).toEqual(['MuleOne', 'MuleNone', 'MuleTwo'])
    expect(rows(w)[2].get('.error-text').text()).toBe('Unreadable')
    expect(rows(w)[2].find('svg.room-grid').exists()).toBe(false)
    // this mule may have the room
    await choose(w, '2×4')
    sheets['/MuleOne'] = NARROW
    await newRevision()
    expect(help(w)).toBe('Most room first. Green: where it fits')
    await choose(w, '2×3')
    sheets['/MuleOne'] = ONE_LEFT
    await newRevision()
    expect(isLoading(w)).toBe(false)
    sheets['Old/MuleTwo'] = TWO_LEFT
    await answerStatus()
    expect(names(w)).toEqual(['MuleTwo', 'MuleOne', 'MuleNone'])
    expect(asked()).toHaveLength(10)
  })

  // its sheet has no item: it would look empty
  it('gives the reason of a save that cannot be read, without asking for its sheet', async () => {
    vi.mocked(api.characters).mockResolvedValue([
      character('MuleBroken', '', { error: 'Unknown format' }),
      character('MuleOne'),
    ])
    const w = await open()
    expect(names(w)).toEqual(['MuleOne', 'MuleBroken'])
    expect(rows(w)[1].get('.error-text').text()).toBe('Unknown format')
    expect(asked()).toEqual(['/MuleOne'])
  })

  it('gives the reason of a list that fails, and reads it again at the next status', async () => {
    vi.mocked(api.characters).mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'Unreadable'))
    const w = await open()
    expect(texts(w, '.mules .error-text')).toEqual(['Unreadable'])
    expect(isLoading(w)).toBe(false)
    expect(w.find('.mules .empty').exists()).toBe(false)
    await answerStatus()
    expect(texts(w, '.mules .error-text')).toEqual([])
    expect(rows(w)).toHaveLength(3)
  })

  it('says that the backend does not answer, and keeps the rows', async () => {
    const w = await open()
    store.offline = true
    await flushPromises()
    expect(texts(w, '.mules .error-text')).toEqual(['Backend unreachable: is it running?'])
    expect(rows(w)).toHaveLength(3)
  })
})
