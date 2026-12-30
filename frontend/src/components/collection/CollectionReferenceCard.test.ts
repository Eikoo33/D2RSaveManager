/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { api, type CollectionEntry, type ReferenceItem, type Status } from '../../api'
import { referenceItem, REFUSALS, SET_WEAPON } from '../../referenceItem.fixture'
import { store } from '../../store'
import CollectionReferenceCard from './CollectionReferenceCard.vue'
import ReferenceItemText from '../common/item-card/ReferenceItemText.vue'

/** missing entry of the wall: a unique, except what `over` changes */
const entry = (over: Partial<CollectionEntry> = {}): CollectionEntry => ({
  key: 'unique:154',
  name: 'Bloodletter',
  code: 'gld',
  category: 'weap',
  uniqueId: 154,
  setItemId: null,
  runes: [],
  state: 'missing',
  find: null,
  copies: [],
  ...over,
})

const mountCard = (e = entry()) => mount(CollectionReferenceCard, { props: { entry: e } })

enableAutoUnmount(afterEach)
afterEach(() => {
  vi.unstubAllGlobals()
})

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  store.revision = 1
})

interface Answer {
  resolve: (item: ReferenceItem) => void
  reject: (error: Error) => void
}
/** answers of the backend that the test gives when it wants, one per request */
function pendingAnswers() {
  const answers: Answer[] = []
  vi.spyOn(api, 'reference').mockImplementation(
    () => new Promise((resolve, reject) => answers.push({ resolve, reject })),
  )
  return answers
}

describe('card of a missing entry of the collection', () => {
  it.each([
    ['unique:154', referenceItem()],
    ['set:75', SET_WEAPON],
  ])('reads the item of the entry in the game tables and shows its text (%s)', async (key, item) => {
    const reference = vi.spyOn(api, 'reference').mockResolvedValue(item)
    const w = mountCard(entry({ key }))
    await flushPromises()
    expect(reference.mock.calls).toEqual([[key]])
    expect(w.getComponent(ReferenceItemText).props('item')).toEqual(item)
    // the text has the name already
    expect(w.findAll('.name').map((name) => name.text())).toEqual([item.name])
    expect(w.find('.loading').exists()).toBe(false)
  })

  it('shows the name of the entry, in the colour of its quality, and that it is loading, until the answer', () => {
    pendingAnswers()
    const w = mountCard(entry({ key: 'set:75', name: 'Stone Crusher' }))
    expect(w.get('.name').text()).toBe('Stone Crusher')
    expect(w.get('.name').classes()).toContain('q-set')
    expect(w.get('.loading').text()).toBe('Loading…')
    expect(w.findComponent(ReferenceItemText).exists()).toBe(false)
  })

  it('shows the message of a failed reading under the name', async () => {
    vi.spyOn(api, 'reference').mockRejectedValue(new Error('No such item'))
    const w = mountCard()
    await flushPromises()
    expect(w.get('.name').text()).toBe('Bloodletter')
    expect(w.get('.error-text').text()).toBe('No such item')
    expect(w.find('.loading').exists()).toBe(false)
  })

  it.each(REFUSALS)('shows the message of the backend when it refuses the key (%i %s: %s)', async (...refusal) => {
    const [status, code, message] = refusal
    vi.stubGlobal('fetch', async () => Response.json({ code, message, timestamp: 0 }, { status }))
    const w = mountCard(entry({ key: 'unique:9999' }))
    await flushPromises()
    expect(w.get('.name').text()).toBe('Bloodletter')
    expect(w.get('.error-text').text()).toBe(message)
    expect(w.findComponent(ReferenceItemText).exists()).toBe(false)
  })

  it('reads the item again when the saves are read again: the language of the items may have changed', async () => {
    const answers = pendingAnswers()
    const w = mountCard()
    answers[0].resolve(referenceItem())
    await flushPromises()
    store.revision = 2
    await flushPromises()
    // the text stays until the next one
    expect(w.getComponent(ReferenceItemText).props('item').name).toBe('Bloodletter')
    answers[1].resolve(referenceItem({ name: 'Saigneur' }))
    await flushPromises()
    expect(w.getComponent(ReferenceItemText).props('item').name).toBe('Saigneur')
  })

  it('replaces the text by the message when a later reading fails', async () => {
    const answers = pendingAnswers()
    const w = mountCard()
    answers[0].resolve(referenceItem())
    await flushPromises()
    store.revision = 2
    await flushPromises()
    answers[1].reject(new Error('No answer'))
    await flushPromises()
    expect(w.findComponent(ReferenceItemText).exists()).toBe(false)
    expect(w.get('.name').text()).toBe('Bloodletter')
    expect(w.get('.error-text').text()).toBe('No answer')
  })

  it('shows the item again when a reading succeeds after a failure', async () => {
    const answers = pendingAnswers()
    const w = mountCard()
    answers[0].reject(new Error('No answer'))
    await flushPromises()
    store.revision = 2
    await flushPromises()
    answers[1].resolve(referenceItem())
    await flushPromises()
    expect(w.find('.error-text').exists()).toBe(false)
    expect(w.findComponent(ReferenceItemText).exists()).toBe(true)
  })

  it.each([
    ['answer', (a: Answer) => a.resolve(referenceItem({ name: 'Old' }))],
    ['failure', (a: Answer) => a.reject(new Error('Old'))],
  ])('drops the late %s of a former reading', async (_what, end) => {
    const answers = pendingAnswers()
    const w = mountCard()
    store.revision = 2
    await flushPromises()
    answers[1].resolve(referenceItem({ name: 'New' }))
    end(answers[0])
    await flushPromises()
    expect(w.getComponent(ReferenceItemText).props('item').name).toBe('New')
  })

  it('tells in its band that the entry is missing, in the language of the interface', () => {
    pendingAnswers()
    expect(mountCard().get('.head .state').text()).toBe('Missing')
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    expect(mountCard().get('.head .state').text()).toBe('Manquant')
  })

  it('is a floating dialog named after the entry, that closes with its ✕ and moves by its band', async () => {
    pendingAnswers()
    const w = mountCard()
    const card = w.get<HTMLElement>('.entry-detail')
    expect(card.classes()).toEqual(['entry-detail', 'floats'])
    expect([card.attributes('role'), card.attributes('aria-label')]).toEqual(['dialog', 'Bloodletter'])
    expect(card.attributes('tabindex')).toBe('-1')
    await w.get('button.close').trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
    expect(w.get('.head').classes()).toContain('grip')
    await w.get('.head').trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
    await w.get('.head').trigger('pointermove', { clientX: 30, clientY: 25 })
    expect(card.element.style.transform).toBe('translate(20px, 15px)')
    expect(card.classes()).toContain('dragging')
  })

  it('has a pin when its page can pin it, and keeps the move its page gives', async () => {
    pendingAnswers()
    expect(mountCard().find('button.pin').exists()).toBe(false)
    const onPin = vi.fn()
    const props = { entry: entry(), onPin, pinned: true, offset: ref({ x: 5, y: 6 }) }
    const w = mount(CollectionReferenceCard, { props })
    expect(w.get<HTMLElement>('.entry-detail').element.style.transform).toBe('translate(5px, 6px)')
    expect(w.get('button.pin').attributes('aria-pressed')).toBe('true')
    await w.get('button.pin').trigger('click')
    expect(onPin).toHaveBeenCalledOnce()
  })
})
