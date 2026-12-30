/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type BufferedItem,
  type BufferView,
  type GameMode,
  type SpareItems,
  type Status,
} from '../../api'
import { page } from '../../favourites.fixture'
import { foundItems } from '../../foundItems'
import { stubIntersectionObserver } from '../../intersectionObserver.fixture'
import { moveBuffer } from '../../moveBuffer'
import { openCopiesList, openedCard, receiveOrder } from '../../overlayOrders'
import { type MulesPart, overlayPanelView } from '../../overlayPanelView'
import { overlaySearch } from '../../overlaySearch'
import { copy, LONG_SPARE, LOW_RING, MULE_CREST, SPARE, STORED, WORN } from '../../spare.fixture'
import { spareCopies, spareSending } from '../../spareCopies'
import { store } from '../../store'
import OverlayPanel from './OverlayPanel.vue'

enableAutoUnmount(afterEach)

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }
const EMPTY: SpareItems = { better: [], spare: [], cells: 0 }
const buffer = (...ids: string[]): BufferView => ({
  entries: ids.map((itemId) => ({ reference: `r-${itemId}`, itemId }) as BufferedItem),
  removed: [],
  unverified: [],
})

let posted: unknown[]
/** opens the panel on a part of the view Mules, the spare copies by default */
async function open(mulesPart: MulesPart = 'spare') {
  Object.assign(overlayPanelView, { tab: 'mules', mulesPart })
  const w = mount(OverlayPanel, { attachTo: document.body })
  await flushPromises()
  posted.length = 0
  return w
}
const click = async (w: Pick<VueWrapper, 'get'>, selector: string) => {
  await w.get(selector).trigger('click')
  await flushPromises()
}
const texts = (w: Pick<VueWrapper, 'findAll'>, selector: string) => w.findAll(selector).map((e) => e.text())
const rows = (w: VueWrapper, list: 'better' | 'spare') => w.findAll(`.${list}-rows .list-row`)
const titles = (w: VueWrapper) => texts(w, '.mules .section-title')
const errors = (w: VueWrapper) => texts(w, '.mules .error-text')
const empty = (w: VueWrapper) => texts(w, '.mules .empty')
const putAll = (w: VueWrapper) => w.get<HTMLButtonElement>('.put-all')
const outcome = (w: VueWrapper) => texts(w, '.spare-outcome p')
const parts = (w: VueWrapper) => w.findAll('.parts button').map((b) => [b.text(), b.attributes('aria-pressed')])
async function answerStatus() {
  store.status = { ...store.status! }
  await flushPromises()
}

beforeEach(() => {
  posted = []
  vi.stubGlobal('ipc', { postMessage: (message: string) => posted.push(JSON.parse(message)) })
  store.status = {
    language: 'en',
    itemLanguage: 'en',
    muleRegex: '^Mule',
    gameMode: ROTW,
    gameModes: [ROTW],
  } as Status
  store.revision++
  store.offline = false
  Object.assign(overlaySearch, { q: '', filter: 'all', results: null, selected: null, error: '' })
  Object.assign(foundItems, { text: '', ids: null, awaited: false, error: null })
  Object.assign(overlayPanelView, { tab: 'search', mulesPart: 'room', size: '2×3' })
  Object.assign(spareCopies, { lists: null, error: null })
  Object.assign(spareSending, { running: false, outcome: null })
  Object.assign(moveBuffer, { entries: [], unverified: [], notices: [], loadError: null })
  openCopiesList.value = null
  openedCard.value = null
  vi.spyOn(api, 'spare').mockResolvedValue(SPARE)
  vi.spyOn(api, 'buffer').mockResolvedValue(buffer())
  // the search behind the view follows the text too
  vi.spyOn(api, 'items').mockResolvedValue({ ...page([]), entries: [] })
  vi.spyOn(api, 'catalogue').mockResolvedValue([])
  vi.spyOn(api, 'characters').mockResolvedValue([])
  vi.spyOn(api, 'itemIds').mockResolvedValue([])
})
afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
})

describe('parts of the view Mules', () => {
  it('are the free room, the spare copies and the better ones, one at a time; the field keeps the keyboard', async () => {
    overlayPanelView.tab = 'mules'
    const w = mount(OverlayPanel, { attachTo: document.body })
    await flushPromises()
    expect(parts(w)).toEqual([
      ['Free room', 'true'],
      ['Not as good or the same', 'false'],
      ['Upgrades', 'false'],
    ])
    expect(w.get('.parts').attributes('aria-label')).toBe('Mules')
    expect(api.spare).not.toHaveBeenCalled()
    await click(w, '.parts button:nth-child(2)')
    expect(parts(w).map(([, pressed]) => pressed)).toEqual(['false', 'true', 'false'])
    expect([rows(w, 'spare').length, rows(w, 'better').length]).toEqual([2, 0])
    expect(w.find('.sizes').exists()).toBe(false)
    await click(w, '.parts button:nth-child(3)')
    expect(parts(w).map(([, pressed]) => pressed)).toEqual(['false', 'false', 'true'])
    expect([rows(w, 'spare').length, rows(w, 'better').length]).toEqual([0, 1])
    expect(document.activeElement).toBe(w.get('input').element)
  })

  it('share one reading of the copies, made again when the saves change', async () => {
    const w = await open()
    await click(w, '.parts button:nth-child(3)')
    await click(w, '.parts button:nth-child(2)')
    await click(w, '.parts button:nth-child(3)')
    expect(api.spare).toHaveBeenCalledTimes(1)
    store.revision++
    await flushPromises()
    expect(api.spare).toHaveBeenCalledTimes(2)
  })

  it.each<[MulesPart, number]>([
    ['spare', 1],
    ['better', 2],
  ])('stay as they were when the panel opens again: %s', async (part, i) => {
    const first = await open(part)
    first.unmount()
    const w = mount(OverlayPanel)
    await flushPromises()
    expect(parts(w)[i][1]).toBe('true')
  })

  it.each([
    ['/spare', 'Not as good or the same'],
    ['/room', 'Free room'],
    ['/room 2x4', 'Free room'],
  ])('open by their command: %s', async (command, part) => {
    overlayPanelView.mulesPart = part === 'Free room' ? 'spare' : 'room'
    const w = mount(OverlayPanel, { attachTo: document.body })
    await w.get('input').setValue(command)
    await w.get('input').trigger('keydown', { key: 'Enter' })
    await flushPromises()
    expect(w.get('[role="tab"][aria-selected="true"]').text()).toBe('Mules')
    expect(texts(w, '.parts [aria-pressed="true"]')).toEqual([part])
    expect(w.get<HTMLInputElement>('input').element.value).toBe('')
    expect(document.activeElement).toBe(w.get('input').element)
  })
})

describe('spare copies in the overlay', () => {
  it('are explained in a sentence, whatever is found', async () => {
    const HELP =
      'These copies take up room: you keep one that is as good or better. The application moves and deletes nothing by itself.'
    vi.mocked(api.spare).mockResolvedValue(EMPTY)
    const w = await open()
    expect(w.get('.mules .note').text()).toBe(HELP)
    vi.mocked(api.spare).mockResolvedValue(SPARE)
    store.revision++
    await flushPromises()
    expect(w.get('.mules .note').text()).toBe(HELP)
  })

  it('come under their title, which gives the cells to free, and stay alone', async () => {
    const w = await open()
    expect(titles(w)).toEqual(['Not as good or the same: 5 cells to free'])
    // the title and its button stay above the rows, which alone scroll
    expect(w.find('.rows .put-all').exists()).toBe(false)
    expect(rows(w, 'better')).toHaveLength(0)
  })

  it('say where they are, their cells, and why they are spare', async () => {
    const [crest, ring] = rows(await open(), 'spare')
    expect(texts(crest, '.owner, .badge, .place, .cells')).toEqual([
      'MuleOne',
      'Mule',
      'Old',
      'Personal stash',
      '4 cells',
    ])
    expect(texts(crest, '.spare-values > *')).toEqual(['Kept', 'same values Shared stash · Tab 1'])
    expect(ring.get('.cells').text()).toBe('1 cell')
    expect(texts(ring, '.spare-values > *')).toEqual([
      'This one',
      '+59 to Attack Rating',
      'Kept',
      '+75 to Attack Rating Lydia · Personal stash',
    ])
    // without the colours of the two cards of the application
    const tones = ring.findAll('.spare-values > *').map((e) => e.classes())
    expect(tones).toEqual([['worse'], ['worse'], ['better'], ['better']])
    // the overlay opens the sheet of no owner
    expect(ring.find('[role="link"]').exists()).toBe(false)
  })

  it('have a title without a number when they take no cell, and still go in the buffer together', async () => {
    const spare = [{ copy: MULE_CREST, kept: STORED, cells: 0 }]
    vi.mocked(api.spare).mockResolvedValue({ better: [], spare, cells: 0 })
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(buffer('crest-mule'))
    const w = await open()
    expect(titles(w)).toEqual(['Not as good or the same'])
    await click(w, '.put-all')
    expect(add.mock.calls).toEqual([['crest-mule']])
    expect(outcome(w)).toEqual(['1 item put in the buffer.'])
    store.status = { ...store.status!, language: 'fr' }
    await flushPromises()
    expect(titles(w)).toEqual(['Moins bons ou pareils'])
  })

  // the empty place keeps the owners and the buttons aligned from row to row
  it('leave the place of the cells empty for a copy worn by a mule', async () => {
    const spare = [{ copy: MULE_CREST, kept: STORED, cells: 0 }, SPARE.spare[1]]
    vi.mocked(api.spare).mockResolvedValue({ better: [], spare, cells: 1 })
    const w = await open()
    const [crest] = rows(w, 'spare')
    expect(texts(crest, '.owner, .badge, .place')).toEqual(['MuleTwo', 'Mule', 'Equipped — Head'])
    expect(rows(w, 'spare').map((r) => texts(r, '.end .cells'))).toEqual([[''], ['1 cell']])
    expect(crest.find('.end .cells + .buffer-toggle').exists()).toBe(true)
  })

  it('open the two cards of the row, closed by a second click', async () => {
    const w = await open()
    await rows(w, 'spare')[1].get('.copy').trigger('click')
    expect(rows(w, 'spare').map((r) => r.get('.copy').attributes('aria-current'))).toEqual([undefined, 'true'])
    await rows(w, 'spare')[1].get('.copy').trigger('click')
    expect(posted).toEqual([
      { type: 'openCard', itemId: 'unique:122', copy: 'ring-low', with: 'spare:ring-best' },
      { type: 'closeCards' },
    ])
    expect(document.activeElement).toBe(w.get('input').element)
  })

  it('say that there is nothing to sort out, once they are read', async () => {
    let answer = (_: SpareItems) => {}
    vi.mocked(api.spare).mockReturnValue(new Promise((resolve) => (answer = resolve)))
    const w = await open()
    expect(empty(w)).toEqual(['Loading…'])
    answer(EMPTY)
    await flushPromises()
    expect(empty(w)).toEqual(['Nothing to sort out: every copy is worth keeping.'])
    expect(titles(w)).toEqual([])
    expect(w.find('.put-all').exists()).toBe(false)
  })

  it('say that the game mode has no save', async () => {
    vi.mocked(api.spare).mockResolvedValue(EMPTY)
    store.status = { ...store.status!, gameModes: [] }
    const w = await open()
    expect(empty(w)).toEqual(['No save in Reign of the Warlock, Softcore.'])
    expect(titles(w)).toEqual([])
  })

  it('stay under the reason of a failed reading, and never say that they are empty', async () => {
    vi.mocked(api.spare).mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'Unreadable'))
    const w = await open()
    expect(errors(w)).toEqual(['Unreadable'])
    expect(empty(w)).toEqual([])
    await answerStatus()
    expect(errors(w)).toEqual([])
    store.offline = true
    await flushPromises()
    expect(errors(w)).toEqual(['Backend unreachable: is it running?'])
    expect(rows(w, 'spare')).toHaveLength(2)
  })
})

describe('stored copies better than a worn one, in the overlay', () => {
  it('are explained in a sentence of their own, whatever is found', async () => {
    const HELP = 'Stored copies that are better than the one worn by a character or a mercenary.'
    const w = await open('better')
    expect(w.get('.mules .note').text()).toBe(HELP)
    vi.mocked(api.spare).mockResolvedValue(EMPTY)
    store.revision++
    await flushPromises()
    expect(w.get('.mules .note').text()).toBe(HELP)
    expect(empty(w)).toEqual(['No upgrade: no stored copy is better than the one worn.'])
  })

  it('say where they are, and what they are compared with', async () => {
    const [better] = rows(await open('better'), 'better')
    expect(better.get('.item-name').text()).toBe('Harlequin Crest')
    expect(texts(better, '.where > *')).toEqual(['Shared stash', 'Tab 1'])
    expect(texts(better, '.spare-values > *')).toEqual([
      'Worn',
      'Defense: 102 Eikar · Equipped — Head',
      'This one',
      'Defense: 141',
    ])
    expect(better.find('.cells').exists()).toBe(false)
  })

  it('can be worn by a mule', async () => {
    vi.mocked(api.spare).mockResolvedValue({ ...EMPTY, better: [{ worn: WORN, stored: MULE_CREST }] })
    const [better] = rows(await open('better'), 'better')
    expect(texts(better, '.where .owner, .where .badge, .where .place')).toEqual([
      'MuleTwo',
      'Mule',
      'Equipped — Head',
    ])
  })

  it('open the two cards of the row, and have no other button', async () => {
    const w = await open('better')
    expect(w.findAll('.better-rows button')).toHaveLength(1)
    expect(w.find('.put-all').exists()).toBe(false)
    await click(w, '.better-rows .copy')
    expect(posted).toEqual([{ type: 'openCard', itemId: 'unique:248', copy: 'stored', with: 'better:worn' }])
  })

  it('are marked alone, even when the same copy is better than two worn ones, until their pair closes', async () => {
    const second = { worn: copy({ ...WORN, id: 'worn-too' }, { defense: 110 }), stored: STORED }
    vi.mocked(api.spare).mockResolvedValue({ ...EMPTY, better: [...SPARE.better, second] })
    const w = await open('better')
    const marked = () => rows(w, 'better').map((r) => r.get('.copy').attributes('aria-current'))
    await rows(w, 'better')[1].get('.copy').trigger('click')
    expect(marked()).toEqual([undefined, 'true'])
    const closed = { type: 'cardClosed', itemId: 'unique:248', copy: 'stored' } as const
    receiveOrder({ type: 'cardClosed', itemId: 'unique:248' })
    receiveOrder({ ...closed, with: 'better:worn' })
    await flushPromises()
    expect(marked()).toEqual([undefined, 'true'])
    receiveOrder({ ...closed, with: 'better:worn-too' })
    await flushPromises()
    expect(marked()).toEqual([undefined, undefined])
  })

  it('load, then stay under the reason of a failed reading', async () => {
    let fail = (_: Error) => {}
    vi.mocked(api.spare).mockReturnValueOnce(new Promise((_, reject) => (fail = reject)))
    const w = await open('better')
    expect(empty(w)).toEqual(['Loading…'])
    fail(new ApiError(500, 'IO_ERROR', 'Unreadable'))
    await flushPromises()
    expect([errors(w), empty(w)]).toEqual([['Unreadable'], []])
    await answerStatus()
    store.offline = true
    await flushPromises()
    expect(errors(w)).toEqual(['Backend unreachable: is it running?'])
    expect(rows(w, 'better')).toHaveLength(1)
  })

  it('say that the game mode has no save', async () => {
    vi.mocked(api.spare).mockResolvedValue(EMPTY)
    store.status = { ...store.status!, gameModes: [] }
    expect(empty(await open('better'))).toEqual(['No save in Reign of the Warlock, Softcore.'])
  })
})

describe('buffer, from the spare copies of the overlay', () => {
  const toggle = (w: VueWrapper, i: number) => rows(w, 'spare')[i].get('.buffer-toggle')

  it('takes the copy of a row, or gives it back', async () => {
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(buffer('ring-low'))
    const remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(buffer())
    const w = await open()
    await toggle(w, 1).trigger('click')
    await flushPromises()
    expect(add.mock.calls).toEqual([['ring-low']])
    expect(toggle(w, 1).attributes()).toMatchObject({ 'aria-pressed': 'true', title: 'Remove from the buffer' })
    await toggle(w, 1).trigger('click')
    expect(remove.mock.calls).toEqual([['r-ring-low']])
    expect(posted).toEqual([])
    expect(document.activeElement).toBe(w.get('input').element)
  })

  // the page of the overlay shows no toast
  it('gives the reason of a refusal in red, above the rows', async () => {
    vi.spyOn(api, 'addToBuffer').mockRejectedValue(new Error('The item has changed.'))
    const w = await open()
    await toggle(w, 0).trigger('click')
    await flushPromises()
    expect(errors(w)).toEqual(['Harlequin Crest: The item has changed.'])
  })

  it('follows what the application or a card changes', async () => {
    const w = await open()
    expect(toggle(w, 0).attributes('aria-pressed')).toBe('false')
    vi.mocked(api.buffer).mockResolvedValue(buffer('crest-old'))
    await answerStatus()
    expect(toggle(w, 0).attributes('aria-pressed')).toBe('true')
    expect(api.spare).toHaveBeenCalledTimes(1)
  })

  it('takes them all with one button, disabled meanwhile, then tells the result until it is closed', async () => {
    let answer = (_: BufferView) => {}
    vi.spyOn(api, 'addToBuffer')
      .mockReturnValueOnce(new Promise((resolve) => (answer = resolve)))
      .mockRejectedValueOnce(new Error('The item has changed.'))
    const w = await open()
    expect(putAll(w).text()).toBe('Put all in the buffer')
    await click(w, '.put-all')
    expect([putAll(w).text(), putAll(w).element.disabled]).toEqual(['Putting in the buffer…', true])
    expect(outcome(w)).toEqual([])
    answer(buffer('crest-old'))
    await flushPromises()
    expect(putAll(w).element.disabled).toBe(false)
    expect(outcome(w)).toEqual([
      '1 item put in the buffer.',
      'Not put in the buffer: Nagelring. The item has changed.',
    ])
    await click(w, '.spare-outcome [aria-label="Close the message"]')
    expect(w.find('.spare-outcome').exists()).toBe(false)
  })
})

describe('filter of the spare copies and of the better ones', () => {
  const type = async (w: VueWrapper, text: string) => {
    vi.useFakeTimers()
    await w.get('input').setValue(text)
    await vi.advanceTimersByTimeAsync(220)
  }

  it('keeps the rows found, with their cells and the button for them alone', async () => {
    vi.mocked(api.itemIds).mockResolvedValue([LOW_RING.id])
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(buffer('ring-low'))
    const w = await open()
    await type(w, 'nagel')
    expect(vi.mocked(api.itemIds).mock.calls).toEqual([['nagel']])
    expect(rows(w, 'spare').map((r) => r.get('.item-name').text())).toEqual(['Nagelring'])
    expect(titles(w)).toEqual(['Not as good or the same: 1 cell to free'])
    expect(putAll(w).text()).toBe('Put 1 copy in the buffer')
    await click(w, '.put-all')
    expect(add.mock.calls).toEqual([['ring-low']])
    await click(w, 'button[aria-label="Clear the search"]')
    expect(rows(w, 'spare')).toHaveLength(2)
    expect(putAll(w).text()).toBe('Put all in the buffer')
  })

  it('searches the stored copy of a better pair, and goes on in the next part', async () => {
    vi.mocked(api.itemIds).mockResolvedValue([WORN.id])
    const w = await open('better')
    await type(w, 'shako')
    expect(rows(w, 'better')).toHaveLength(0)
    expect(empty(w)).toEqual(['No item matches the search.'])
    await click(w, '.parts button:nth-child(2)')
    expect(rows(w, 'spare')).toHaveLength(0)
    expect(empty(w)).toEqual(['No item matches the search.'])
    expect(w.find('.put-all').exists()).toBe(false)
    expect(api.itemIds).toHaveBeenCalledTimes(1)
    vi.mocked(api.itemIds).mockResolvedValue([STORED.id])
    store.revision++
    await flushPromises()
    await click(w, '.parts button:nth-child(3)')
    expect(rows(w, 'better')).toHaveLength(1)
  })

  it('waits for its first answer when the part opens with a text, then starts its rows from the top', async () => {
    let answer = (_: string[]) => {}
    vi.mocked(api.itemIds).mockReturnValue(new Promise((resolve) => (answer = resolve)))
    overlaySearch.q = 'shako'
    const w = await open()
    expect([rows(w, 'spare').length, empty(w)]).toEqual([0, ['Loading…']])
    answer(['crest-old', 'ring-low'])
    await flushPromises()
    const list = w.get('.spare-rows').element
    vi.mocked(api.itemIds).mockResolvedValue(['crest-old'])
    await type(w, 'crest')
    expect(rows(w, 'spare')).toHaveLength(1)
    // another element: its scroll starts again
    expect(w.get('.spare-rows').element).not.toBe(list)
  })

  it.each<MulesPart>(['spare', 'better'])('keeps the rows under the reason of a failure: %s', async (part) => {
    vi.mocked(api.itemIds).mockRejectedValue(new Error('Unreadable'))
    const w = await open(part)
    const before = rows(w, part as 'spare').length
    await type(w, 'shako')
    expect(errors(w)).toEqual(['Unreadable'])
    expect(rows(w, part as 'spare')).toHaveLength(before)
  })
})

describe('long lists of the view Mules', () => {
  let end: ReturnType<typeof stubIntersectionObserver>
  beforeEach(() => {
    end = stubIntersectionObserver()
    vi.mocked(api.spare).mockResolvedValue(LONG_SPARE)
  })
  /** the player comes near the last row drawn */
  async function goDown() {
    end.seen()
    await flushPromises()
  }

  it.each(['spare', 'better'] as const)('draw their first rows, then more on the way down: %s', async (part) => {
    const w = await open(part)
    expect(rows(w, part)).toHaveLength(20)
    await goDown()
    expect(rows(w, part)).toHaveLength(40)
    await goDown()
    expect(rows(w, part)).toHaveLength(50)
    expect(w.findAll(`.${part}-rows > li`)).toHaveLength(50)
  })

  it('count and send every row, drawn or not', async () => {
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(buffer())
    const w = await open()
    expect(titles(w)).toEqual(['Not as good or the same: 200 cells to free'])
    await click(w, '.put-all')
    expect(add.mock.calls.map(([id]) => id)).toEqual(LONG_SPARE.spare.map(({ copy: { id } }) => id))
    expect(outcome(w)).toEqual(['50 items put in the buffer.'])
  })

  it('keep the rows drawn, the chosen one and their place when the saves change', async () => {
    const w = await open()
    await goDown()
    await rows(w, 'spare')[30].get('.copy').trigger('click')
    const list = w.get('.spare-rows').element
    list.scrollTop = 900
    store.revision++
    await flushPromises()
    expect(rows(w, 'spare')).toHaveLength(40)
    expect(rows(w, 'spare')[30].get('.copy').attributes('aria-current')).toBe('true')
    expect(w.get('.spare-rows').element).toBe(list)
    expect(list.scrollTop).toBe(900)
  })

  it('start again from their first rows for another text', async () => {
    vi.useFakeTimers()
    vi.mocked(api.itemIds).mockResolvedValue(LONG_SPARE.spare.map(({ copy: { id } }) => id))
    const w = await open()
    await goDown()
    await w.get('input').setValue('shako')
    await vi.advanceTimersByTimeAsync(220)
    expect(putAll(w).text()).toBe('Put these 50 in the buffer')
    expect(rows(w, 'spare')).toHaveLength(20)
  })
})

describe('spare copies of the overlay in French', () => {
  it('have their texts', async () => {
    store.status = { ...store.status!, language: 'fr', itemLanguage: 'fr' }
    vi.mocked(api.spare).mockResolvedValue({ ...SPARE, spare: [{ copy: copy({ id: 'x' }), kept: STORED, cells: 1 }] })
    const w = await open()
    expect(parts(w).map(([name]) => name)).toEqual(['Place libre', 'Moins bons ou pareils', 'Améliorations'])
    expect(w.get('.mules .note').text()).toBe(
      "Ces exemplaires prennent de la place : vous en gardez un aussi bon ou meilleur. L'application ne déplace et ne supprime rien d'elle-même.",
    )
    expect(titles(w)).toEqual(['Moins bons ou pareils : 1 case à libérer'])
    expect(texts(w, '.spare-values dt')).toEqual(['Gardé'])
    expect(texts(w, '.spare-rows dd')).toEqual(['mêmes valeurs Shared stash · Tab 1'])
    expect(w.get('.cells').text()).toBe('1 case')
    expect(putAll(w).text()).toBe('Tout mettre dans le tampon')
    await click(w, '.parts button:nth-child(3)')
    expect(w.get('.mules .note').text()).toBe('Des exemplaires rangés qui sont meilleurs que celui porté par un personnage ou un mercenaire.')
    expect(texts(w, '.spare-values dt')).toEqual(['Porté', 'Celui-ci'])
  })
})
