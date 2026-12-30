/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import { api, ApiError, type CatalogueMatch, type ItemPage, type ReferenceItem, type Status } from '../../api'
import { panelOpen } from '../../overlayOrders'
import { referenceItem, REFUSALS } from '../../referenceItem.fixture'
import { stubResizeObserver } from '../../resizeObserver.fixture'
import { store } from '../../store'
import OverlayReferenceCard from './OverlayReferenceCard.vue'

enableAutoUnmount(afterEach)

const BLOODLETTER = 'reference:unique:154'
/** answer of the search for one key: the row of its copies, or nothing without a copy */
const found = (count: number) =>
  ({ entries: count ? [{ key: 'k', items: Array(count).fill({ id: '1' }) }] : [] }) as unknown as ItemPage

/** answer of the search of the catalogue for the name of the item, and for another item of the same name */
const named = (copyCount: number, socketedCount: number) =>
  [
    { key: 'unique:9', copyCount: 3, socketedCount: 3 },
    { key: 'unique:154', copyCount, socketedCount },
  ] as CatalogueMatch[]

let reference: MockInstance<typeof api.reference>
let items: MockInstance<typeof api.items>
let catalogue: MockInstance<typeof api.catalogue>
let posted: unknown[]

async function open(itemId = BLOODLETTER, pinned = false) {
  const w = mount(OverlayReferenceCard, { props: { itemId, pinned }, attachTo: document.body })
  await flushPromises()
  return w
}
const content = (w: VueWrapper) => w.get('.overlay-content').text()
const button = (w: VueWrapper, name: string) => w.get(`.overlay-head .${name}`)
async function answerStatus() {
  store.status = { ...store.status! }
  await flushPromises()
}
async function reread() {
  store.revision++
  await flushPromises()
}

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en', muleRegex: '^Mule' } as Status
  posted = []
  vi.stubGlobal('ipc', { postMessage: (message: string) => posted.push(JSON.parse(message)) })
  reference = vi.spyOn(api, 'reference').mockResolvedValue(referenceItem())
  items = vi.spyOn(api, 'items').mockResolvedValue(found(0))
  catalogue = vi.spyOn(api, 'catalogue').mockResolvedValue(named(0, 0))
})
afterEach(() => {
  panelOpen.value = null
  vi.unstubAllGlobals()
})

describe('reference card of an item without a copy to show', () => {
  it('describes the item asked by the key of its entry, with its name in the head', async () => {
    const w = await open()
    expect(reference.mock.calls).toEqual([['unique:154']])
    expect(w.get('.overlay-surface').attributes('aria-label')).toBe('Item card')
    expect(w.get('.overlay-head .item-name').text()).toBe('Bloodletter')
    expect(w.get('.overlay-head .item-name').classes()).toContain('q-unique')
    expect(w.get('.tooltip').text()).toContain('Gladius')
  })

  it.each([
    ['en', 'No copy in the saves.'],
    ['fr', 'Aucun exemplaire dans les sauvegardes.'],
  ])('says that the saves hold no copy, without a number, a tab nor a button for a copy (%s)', async (lang, text) => {
    store.status = { ...store.status!, language: lang } as Status
    const w = await open()
    expect(items.mock.calls).toEqual([[{ key: 'unique:154' }]])
    expect(w.get('.no-copy').text()).toBe(text)
    expect(w.findAll('.overlay-content button')).toHaveLength(0)
  })

  it.each([
    ['en', 'Only socketed in another item.'],
    ['fr', 'Seulement serti dans un autre objet.'],
  ])('says that the only copies are in a socket (%s)', async (lang, text) => {
    store.status = { ...store.status!, language: lang } as Status
    catalogue.mockResolvedValue(named(1, 1))
    const w = await open()
    expect(catalogue.mock.calls).toEqual([['"Bloodletter"']])
    expect(w.get('.no-copy').text()).toBe(text)
  })

  it('says it at the next revision when a copy goes into a socket, and nothing when one is out of it', async () => {
    const w = await open()
    catalogue.mockResolvedValue(named(1, 1))
    await reread()
    expect(w.get('.no-copy').text()).toBe('Only socketed in another item.')
    catalogue.mockResolvedValue(named(2, 1))
    items.mockResolvedValue(found(1))
    await reread()
    expect(w.find('.no-copy').exists()).toBe(false)
  })

  it('says nothing before it knows whether a copy is in a socket, and drops a late answer', async () => {
    const answers: ((matches: CatalogueMatch[]) => void)[] = []
    catalogue.mockImplementation(() => new Promise((resolve) => answers.push(resolve)))
    const w = await open()
    expect(w.get('.tooltip').text()).toContain('Bloodletter')
    expect(w.find('.no-copy').exists()).toBe(false)
    await reread()
    answers[1](named(1, 1))
    await flushPromises()
    answers[0](named(0, 0))
    await flushPromises()
    expect(w.get('.no-copy').text()).toBe('Only socketed in another item.')
    // another item: nothing is known of it yet
    await w.setProps({ itemId: 'reference:unique:9' })
    await flushPromises()
    expect(w.find('.no-copy').exists()).toBe(false)
  })

  it('no longer says it once the saves hold a copy: a pinned card stays while the item is found', async () => {
    const w = await open(BLOODLETTER, true)
    items.mockResolvedValue(found(1))
    await reread()
    expect(w.find('.no-copy').exists()).toBe(false)
    expect(w.get('.tooltip').text()).toContain('Bloodletter')
  })

  it('has no last line when the first reading of the copies fails, and keeps it when a later one does', async () => {
    items.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const w = await open()
    expect(w.find('.no-copy').exists()).toBe(false)
    items.mockResolvedValue(found(0))
    await answerStatus()
    expect(w.find('.no-copy').exists()).toBe(true)
    items.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    await reread()
    expect(w.find('.no-copy').exists()).toBe(true)
    items.mockResolvedValue(found(1))
    await answerStatus()
    expect(w.find('.no-copy').exists()).toBe(false)
  })

  it('asks its window to pin, to unpin and to close it', async () => {
    const w = await open()
    await button(w, 'pin').trigger('click')
    await w.setProps({ pinned: true })
    await button(w, 'pin').trigger('click')
    await button(w, 'close').trigger('click')
    expect(posted).toEqual([{ type: 'pinCard' }, { type: 'unpinCard' }, { type: 'closeCard' }])
  })

  it('is moved by its head', async () => {
    const w = await open()
    const head = w.get('.overlay-head')
    expect(head.classes()).toContain('grip')
    head.element.setPointerCapture = vi.fn()
    await head.trigger('pointerdown', { button: 0, pointerId: 1 })
    expect(posted).toEqual([{ type: 'grabCard' }])
  })

  it('has neither a button nor a grip while the panel is folded', async () => {
    panelOpen.value = false
    const w = await open()
    expect(w.get('.overlay-surface').classes()).toContain('bare')
  })
})

describe('reading of a reference card', () => {
  it('waits for the answer under the title of a card', async () => {
    reference.mockReturnValue(new Promise(() => {}))
    const w = await open()
    expect(w.get('h2').text()).toBe('Item card')
    expect(content(w)).toBe('Loading…')
  })

  it('gives the reason of a failure, then the item at the next status, and asks nothing more', async () => {
    reference.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const w = await open()
    expect(w.get('.overlay-content .error-text').text()).toBe('Backend unreachable')
    expect(content(w)).toBe('Backend unreachable')
    reference.mockResolvedValue(referenceItem())
    await answerStatus()
    expect(w.find('.error-text').exists()).toBe(false)
    expect(w.get('.tooltip').text()).toContain('Bloodletter')
    await answerStatus()
    expect(reference).toHaveBeenCalledTimes(2)
  })

  it.each(REFUSALS)('shows the message of the backend when it refuses the key (%i %s: %s)', async (...refusal) => {
    const [status, code, message] = refusal
    reference.mockRestore()
    vi.stubGlobal('fetch', async () => Response.json({ code, message, timestamp: 0 }, { status }))
    const w = await open('reference:unique:9999')
    expect(w.get('h2').text()).toBe('Item card')
    expect(w.get('.overlay-content .error-text').text()).toBe(message)
    expect(content(w)).toBe(message)
  })

  it('keeps the name of the item in the head when a later reading fails, and gives the reason under it', async () => {
    const w = await open()
    reference.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    await reread()
    expect(w.get('.overlay-head .item-name').text()).toBe('Bloodletter')
    expect(content(w)).toBe('Backend unreachable')
  })

  // the language of the items changes with a scan
  it('reads the item again at each revision, and keeps it in view meanwhile', async () => {
    const w = await open()
    let answer!: (item: ReferenceItem) => void
    reference.mockReturnValue(new Promise((resolve) => (answer = resolve)))
    await reread()
    expect(w.get('.overlay-head .item-name').text()).toBe('Bloodletter')
    answer(referenceItem({ name: 'Saigneur' }))
    await flushPromises()
    expect(w.get('.overlay-head .item-name').text()).toBe('Saigneur')
  })

  it('leaves the former item as soon as it takes another one, and drops its late answers', async () => {
    const answers: { resolve: (item: ReferenceItem) => void; reject: (e: Error) => void }[] = []
    reference.mockImplementation(() => new Promise((resolve, reject) => answers.push({ resolve, reject })))
    const w = await open()
    await reread()
    await w.setProps({ itemId: 'reference:set:75' })
    expect(reference).toHaveBeenLastCalledWith('set:75')
    answers[0].resolve(referenceItem())
    answers[1].reject(new Error('late'))
    await flushPromises()
    expect(content(w)).toBe('Loading…')
    answers[2].resolve(referenceItem({ name: 'Stone Crusher', quality: 'set' }))
    await flushPromises()
    expect(w.get('.overlay-head .item-name').text()).toBe('Stone Crusher')
    await w.setProps({ itemId: BLOODLETTER })
    expect(content(w)).toBe('Loading…')
  })
})

it('gives its height to its window, again when its text changes', async () => {
  const { resized } = stubResizeObserver()
  const w = await open()
  const surface = w.get('.overlay-surface').element
  const height = vi.spyOn(surface, 'getBoundingClientRect').mockReturnValue({ height: 240 } as DOMRect)
  resized(surface)
  height.mockReturnValue({ height: 700 } as DOMRect)
  resized(w.get('.tooltip').element)
  expect(posted).toEqual([
    { type: 'contentHeight', height: 240 },
    { type: 'contentHeight', height: 700 },
  ])
})
