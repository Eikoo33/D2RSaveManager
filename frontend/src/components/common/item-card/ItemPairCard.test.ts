/** @module-tag component */
import { mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { FavouriteList, Status } from '../../../api'
import { cardPair } from '../../../cardPair'
import { favourites } from '../../../favourites'
import { BEST_RING, LOW_RING, OLD_CREST, STORED, WORN } from '../../../spare.fixture'
import { store } from '../../../store'
import ItemPairCard from './ItemPairCard.vue'

type Props = Partial<InstanceType<typeof ItemPairCard>['$props']>
const open = (props: Props = {}) =>
  mount(ItemPairCard, { props: { pair: cardPair(LOW_RING, BEST_RING, 'kept'), ...props } })
type Pair = ReturnType<typeof open>
const texts = (w: Pick<Pair, 'findAll'>, selector: string) => w.findAll(selector).map((e) => e.text())
const card = (w: Pair, i: number) => w.findAll('[role="group"]')[i]
/** parts of a card, top to bottom */
const parts = (w: Pair, i: number) => [...card(w, i).element.children].map((el) => el.className.match(/band|description|item-favourite-lists|rolls-panel/)?.[0])

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  favourites.lists = []
})
afterEach(() => vi.restoreAllMocks())

describe('two cards of an item side by side', () => {
  it('are one dialog, with a card per copy, named by its band and its item', () => {
    const w = open()
    expect(w.attributes()).toMatchObject({ role: 'dialog', 'aria-label': 'Two cards of the same item' })
    expect(w.findAll('[role="group"]').map((g) => g.attributes('aria-label'))).toEqual([
      'This one, not as good: Nagelring',
      'Kept, the best one: Nagelring',
    ])
    expect(texts(card(w, 0), '.band > span')).toEqual(['This one', 'not as good'])
    expect(texts(card(w, 1), '.band > span')).toEqual(['Kept', 'the best one'])
    expect([0, 1].map((i) => card(w, i).classes()).map((c) => [c.includes('worse'), c.includes('better')])).toEqual([
      [true, false],
      [false, true],
    ])
  })

  it('has a band without a note for a worn copy, in French too', () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    const w = open({ pair: cardPair(STORED, WORN, 'worn') })
    expect(texts(w, '.band > span')).toEqual(['Porté', 'Celui-ci', 'meilleur'])
    expect(w.findAll('[role="group"]').map((g) => g.attributes('aria-label'))).toEqual([
      'Porté : Harlequin Crest',
      'Celui-ci, meilleur : Harlequin Crest',
    ])
  })

  it('shows on each card where its copy is, its text with what differs, and its rolls', () => {
    const w = open()
    expect(parts(w, 0)).toEqual(['band', 'description', 'rolls-panel'])
    expect(texts(w, '.where .owner')).toEqual(['Shared stash', 'Lydia'])
    expect(texts(w, '.where .item-name')).toEqual(['Nagelring', 'Nagelring'])
    expect(w.findAll('.where > .owner-portrait')).toHaveLength(2)
    expect(w.findAll('.compared').map((line) => line.classes()[1])).toEqual(['worse', 'better'])
    expect(card(w, 0).get('.compared').text()).toContain('+59 to Attack Rating ▼ 16')
    expect(card(w, 1).get('.compared').text()).toContain('+75 to Attack Rating ▲ 16')
  })

  it('shares one set of rows between both cards', () => {
    const pair = cardPair(LOW_RING, BEST_RING, 'kept')
    expect(open({ pair }).get<HTMLElement>('.cards').element.style.getPropertyValue('--rows')).toBe(pair.rows)
  })

  it('has the favourite lists of each copy', () => {
    favourites.lists = [
      { name: 'Build', entries: [{ id: 'r', copies: [{ id: 'ring-best' }] }] },
    ] as unknown as FavouriteList[]
    const w = open()
    expect([parts(w, 0), parts(w, 1)]).toEqual([
      ['band', 'description', 'rolls-panel'],
      ['band', 'description', 'item-favourite-lists', 'rolls-panel'],
    ])
  })

  it.each([
    ['en', ['This one', 'the same', 'Kept', 'same values']],
    ['fr', ['Celui-ci', 'pareil', 'Gardé', 'mêmes valeurs']],
  ])('marks nothing on two copies with the same values (%s)', (language, bands) => {
    store.status = { language, itemLanguage: 'en' } as Status
    const w = open({ pair: cardPair(OLD_CREST, STORED, 'kept') })
    expect(w.find('.compared').exists()).toBe(false)
    expect(texts(w, '.band > span')).toEqual(bands)
  })
})

describe('tools of two cards side by side', () => {
  it('are one set for both cards', async () => {
    const calls: string[] = []
    const w = open({
      onFold: () => calls.push('fold'),
      onPin: () => calls.push('pin'),
      onClose: () => calls.push('close'),
      pinned: true,
    })
    const buttons = w.findAll('.tools button')
    expect(buttons.map((b) => b.attributes('aria-label'))).toEqual(['Fold the card', 'Unpin this card', 'Close'])
    for (const button of buttons) await button.trigger('click')
    expect(calls).toEqual(['fold', 'pin', 'close'])
  })

  it('leave the bands and what tells the items once folded', () => {
    const w = open({ folded: true })
    expect(parts(w, 0)).toEqual(['band', 'description'])
    expect(w.find('.where').exists()).toBe(false)
    expect(card(w, 0).find('.line, .props').exists()).toBe(false)
    expect(w.get<HTMLElement>('.cards').element.style.getPropertyValue('--rows')).not.toContain('[rolls]')
    expect(w.get('.tools button').attributes('aria-expanded')).toBe('false')
  })

  it('leave the lines of both places where there is little height, and nothing else', () => {
    const w = open({ short: true })
    expect(w.find('.where').exists()).toBe(false)
    expect([0, 1].map((i) => parts(w, i))).toEqual(Array(2).fill(['band', 'description', 'rolls-panel']))
    expect(card(w, 0).find('.props').exists()).toBe(true)
    expect(w.findAll('.tools')).toHaveLength(1)
  })

  it.each([0, 1])('move both cards together by the band of the card %i', async (i) => {
    vi.stubGlobal('innerWidth', 1000)
    vi.stubGlobal('innerHeight', 800)
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(100, 100, 610, 400))
    const w = open()
    const band = card(w, i).get('.band')
    await band.trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
    await band.trigger('pointermove', { clientX: 30, clientY: 25 })
    expect(w.classes()).toContain('dragging')
    expect((w.element as HTMLElement).style.transform).toBe('translate(20px, 15px)')
    await band.trigger('pointerup')
    expect(w.classes()).not.toContain('dragging')
    vi.unstubAllGlobals()
  })

  it('stay inside the window when another reading makes the cards higher', async () => {
    vi.stubGlobal('innerHeight', 800)
    const box = vi.spyOn(Element.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 400, 610, 300))
    const offset = ref({ x: 0, y: 100 })
    const w = open({ offset })
    box.mockReturnValue(new DOMRect(0, 400, 610, 500))
    await w.setProps({ pair: cardPair(OLD_CREST, STORED, 'kept') })
    expect(offset.value.y).toBe(0)
    vi.unstubAllGlobals()
  })
})
