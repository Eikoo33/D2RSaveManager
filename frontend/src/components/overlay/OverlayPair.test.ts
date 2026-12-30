/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type ItemPage, type ItemRecord, type SetInfo, type Status } from '../../api'
import { panelOpen } from '../../overlayOrders'
import { stubResizeObserver } from '../../resizeObserver.fixture'
import { BEST_RING, copy, LOW_RING, MULE_CREST, OLD_CREST, STORED, WORN } from '../../spare.fixture'
import { store } from '../../store'
import OverlayCard from './OverlayCard.vue'

enableAutoUnmount(afterEach)

/** the saves hold these copies */
const serve = (...items: ItemRecord[]) =>
  vi.spyOn(api, 'items').mockResolvedValue({ entries: [{ key: 'k', items }] } as unknown as ItemPage)

/** the card of the ring to give up, compared with the kept one, unless the test says otherwise */
async function open(over: { copyId?: string; comparedWith?: string; pinned?: boolean } = {}) {
  const props = { itemId: 'unique:122', copyId: 'ring-low', comparedWith: 'spare:ring-best', pinned: false, ...over }
  const w = mount(OverlayCard, { props, attachTo: document.body })
  await flushPromises()
  return w
}
/** the saves have changed */
async function reread(...items: ItemRecord[]) {
  serve(...items)
  store.revision++
  await flushPromises()
}
const texts = (w: Pick<VueWrapper, 'findAll'>, selector: string) => w.findAll(selector).map((e) => e.text())
const card = (w: VueWrapper, i: number) => w.findAll('[role="group"]')[i]
const bands = (w: VueWrapper) => texts(w, '.band > span')

let posted: unknown[]
beforeEach(() => {
  posted = []
  vi.stubGlobal('ipc', { postMessage: (message: string) => posted.push(JSON.parse(message)) })
  store.status = { language: 'en', itemLanguage: 'en', muleRegex: '^Mule' } as Status
  store.offline = false
  vi.spyOn(api, 'buffer').mockResolvedValue({ entries: [], removed: [], unverified: [] })
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
  serve(BEST_RING, LOW_RING)
})
afterEach(() => {
  vi.unstubAllGlobals()
  panelOpen.value = null
})

describe('pair of the overlay', () => {
  it('shows a copy and the kept one side by side, with what differs', async () => {
    const w = await open()
    expect(vi.mocked(api.items).mock.calls).toEqual([[{ key: 'unique:122' }]])
    expect(bands(w)).toEqual(['This one', 'not as good', 'Kept', 'the best one'])
    expect(texts(w, '.compared')).toEqual([
      expect.stringContaining('+59 to Attack Rating ▼ 16'),
      expect.stringContaining('+75 to Attack Rating ▲ 16'),
    ])
  })
})

describe('pair whose copies change', () => {
  const GONE = 'This item is no longer in the saves.'
  const isPair = (w: VueWrapper) => w.find('.overlay-pair').exists()
  const owners = (w: VueWrapper) => texts(w, '.owner')

  it('follows the new values, and stays while they are read', async () => {
    const w = await open({ copyId: 'stored', comparedWith: 'better:worn' })
    await reread(STORED, WORN)
    expect(texts(w, '.compared')[1]).toContain('▲ 39')
    let answer = (_: ItemPage) => {}
    vi.mocked(api.items).mockReturnValue(new Promise((resolve) => (answer = resolve)))
    store.revision++
    await flushPromises()
    expect(texts(w, '.compared')[1]).toContain('▲ 39')
    const lower = copy({ ...WORN }, { defense: 98 })
    answer({ entries: [{ key: 'k', items: [STORED, lower] }] } as unknown as ItemPage)
    await flushPromises()
    expect(texts(w, '.compared')[1]).toContain('▲ 43')
  })

  it.each([undefined, 'spare', 'other:ring-best'])('is the card of the copy alone with %j', async (comparedWith) => {
    const w = await open({ comparedWith })
    expect([isPair(w), owners(w)]).toEqual([false, ['Shared stash']])
  })

  it('leaves the card of the copy when the other one has left the saves, until it is back', async () => {
    const w = await open()
    await reread(LOW_RING)
    expect([isPair(w), owners(w)]).toEqual([false, ['Shared stash']])
    await reread(LOW_RING, BEST_RING)
    expect(isPair(w)).toBe(true)
  })

  it('says that the item is gone when the copy itself has left the saves', async () => {
    const w = await open()
    await reread(BEST_RING)
    expect(isPair(w)).toBe(false)
    expect(w.get('.overlay-content').text()).toBe(GONE)
  })

  it('leaves the card of the copy when the bands are no longer right', async () => {
    const w = await open({ copyId: 'stored', comparedWith: 'better:worn' })
    await reread(STORED, WORN)
    expect(isPair(w)).toBe(true)
    await reread(STORED, copy({ ...WORN, location: 'inventory' }, { defense: 102 }))
    expect([isPair(w), owners(w)]).toEqual([false, ['Shared stash']])
  })

  it('never takes for the other copy the item that gets its number', async () => {
    const numbered = (contentHash: string) => ({ ...BEST_RING, id: '/Lydia#4', contentHash })
    serve(LOW_RING, numbered('aa'))
    const w = await open({ comparedWith: 'spare:/Lydia#4' })
    expect(isPair(w)).toBe(true)
    await reread(LOW_RING, numbered('bb'))
    expect(isPair(w)).toBe(false)
  })

  it('gives the reason of a failed reading', async () => {
    const w = await open()
    vi.mocked(api.items).mockRejectedValue(new Error('Unreadable'))
    store.revision++
    await flushPromises()
    expect(isPair(w)).toBe(false)
    expect(w.get('.overlay-content').text()).toBe('Unreadable')
  })
})

describe('one card for the user', () => {
  const button = (w: VueWrapper, name: string) => w.get(`.tools .${name}`)

  it('is named, and says of which item it is', async () => {
    const pair = (await open()).get('.overlay-pair')
    expect(pair.attributes()).toMatchObject({ 'aria-label': 'Two cards of the same item', 'data-item': 'unique:122' })
  })

  it.each([
    [false, 'pin', 'pinCard'],
    [true, 'pin', 'unpinCard'],
    [false, 'close', 'closeCard'],
  ])('has one set of tools, which asks its window: pinned %s, %s', async (pinned, name, type) => {
    const w = await open({ pinned })
    expect(w.findAll('.tools button').map((b) => b.attributes('aria-label'))).toEqual([
      pinned ? 'Unpin this card' : 'Pin this card',
      'Close',
    ])
    await button(w, name).trigger('click')
    expect(posted).toEqual([{ type }])
  })

  it('is moved by either band', async () => {
    HTMLElement.prototype.setPointerCapture = vi.fn()
    const w = await open()
    for (const band of w.findAll('.band')) await band.trigger('pointerdown', { button: 0 })
    expect(posted).toEqual([{ type: 'grabCard' }, { type: 'grabCard' }])
  })

  it('is bare while the panel is folded: nothing reaches it any more', async () => {
    const w = await open({ pinned: true })
    const isBare = () => w.get('.overlay-pair').classes('bare')
    expect(isBare()).toBe(false)
    panelOpen.value = false
    await flushPromises()
    expect(isBare()).toBe(true)
    expect(bands(w)).toHaveLength(4)
  })

  it('says where each copy is, with the badge of a mule and the folder of an archive', async () => {
    serve(OLD_CREST, MULE_CREST)
    const w = await open({ copyId: 'crest-old', comparedWith: 'spare:crest-mule' })
    expect(bands(w)).toEqual(['This one', 'the same', 'Kept', 'same values'])
    expect([0, 1].map((i) => texts(card(w, i), '.where :is(.owner, .badge, .place)'))).toEqual([
      ['MuleOne', 'Mule', 'Old', expect.any(String)],
      ['MuleTwo', 'Mule', 'Equipped — Head'],
    ])
  })
})

describe('buttons of the copy of the row', () => {
  const withActions = (w: VueWrapper) => [0, 1].map((i) => card(w, i).find('.card-actions').exists())

  it.each([
    ['spare:ring-best', 'ring-low', [LOW_RING, BEST_RING], [true, false]],
    ['better:worn', 'stored', [STORED, WORN], [false, true]],
  ])('are on its card alone, above its rolls: %s', async (comparedWith, copyId, saved, shown) => {
    serve(...saved)
    const w = await open({ copyId, comparedWith })
    expect(withActions(w)).toEqual(shown)
    const add = vi.spyOn(api, 'addToBuffer').mockReturnValue(new Promise(() => {}))
    await w.get('.card-actions .buffer').trigger('click')
    expect(add.mock.calls).toEqual([[copyId]])
  })

  it('open the menu of the favourite lists of this copy, in the card', async () => {
    Element.prototype.scrollIntoView = vi.fn()
    vi.mocked(api.favourites).mockResolvedValue({ lists: [{ name: 'Build', entries: [] }] })
    const w = await open()
    await w.get('.card-actions .favourite').trigger('click')
    await flushPromises()
    expect(card(w, 0).get('.lists-menu').text()).toContain('Build')
  })

  it('leave the pair with the panel, and come back with it', async () => {
    const w = await open({ pinned: true })
    panelOpen.value = false
    await flushPromises()
    expect(w.get('.card-actions').isVisible()).toBe(false)
    panelOpen.value = true
    await flushPromises()
    expect(w.get('.card-actions').isVisible()).toBe(true)
  })
})

describe('window of the pair', () => {
  /** the page tells its window the height of `surface`, once the size of `resizedPart` has changed */
  function measure(w: VueWrapper, resized: (el: Element) => void, height: number, resizedPart: string) {
    const surface = w.get('.overlay-surface').element
    vi.spyOn(surface, 'getBoundingClientRect').mockReturnValue({ height } as DOMRect)
    resized(w.get(resizedPart).element)
  }

  it.each(['.overlay-surface', '.cards'])('receives the height of both cards when %s changes', async (part) => {
    const { resized } = stubResizeObserver()
    const w = await open()
    measure(w, resized, 640, part)
    expect(posted).toEqual([{ type: 'contentHeight', height: 640 }])
  })

  it('receives the one of the card that takes the place of the pair, even the same', async () => {
    const { resized } = stubResizeObserver()
    const w = await open()
    measure(w, resized, 640, '.overlay-surface')
    await reread(LOW_RING)
    measure(w, resized, 640, '.overlay-surface')
    expect(posted).toEqual(Array(2).fill({ type: 'contentHeight', height: 640 }))
  })

  // the window keeps the width of a pair: an empty part would take the clicks of the game
  it('is filled by the card of the copy alone', async () => {
    const isWide = (w: VueWrapper) => w.get('.overlay-surface').classes('wide')
    serve(LOW_RING)
    expect(isWide(await open())).toBe(true)
    expect(isWide(await open({ comparedWith: undefined }))).toBe(false)
  })

  it('does not ask for the pieces of the set while the pair shows', async () => {
    const set = vi.spyOn(api, 'set').mockResolvedValue({ key: '3', name: 'Set', members: [] } as SetInfo)
    const inSet = (one: ItemRecord) => ({ ...one, item: { ...one.item, setKey: '3' } })
    serve(inSet(LOW_RING), inSet(BEST_RING))
    await open()
    expect(set).not.toHaveBeenCalled()
  })
})
