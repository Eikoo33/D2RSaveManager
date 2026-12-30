/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, reactive } from 'vue'
import { justMoved, useHoverCards, type ItemSpot } from './hoverCards'
import { endItemDrag, itemDrag } from './itemDrag'

/** item shown by each row of the page, by the name of the row: two rows can show the same item, a row can show none */
const shown = reactive<Record<string, { id: string; name: string } | undefined>>({})

/** page of two lists of rows, whose hovering opens a card */
const Page = defineComponent({
  setup() {
    const root = () => document.querySelector('.page')!
    const hovering = useHoverCards({
      root,
      describe: (source: string) => shown[source] && { ...shown[source], source },
      openers: (source) => root().querySelectorAll<HTMLElement>(`.${source.split('-')[0]} .row`),
      anchor: '.list',
      keep: '.row',
      idAt: ({ location, contentHash }) => (shown[location]?.name === contentHash ? shown[location].id : undefined),
    })
    return { ...hovering, shown }
  },
  template: `
    <div class="page">
      <div v-for="list in ['left', 'right']" :key="list" :class="list" class="list">
        <button
          v-for="n in 2"
          :key="n"
          class="row"
          :data-row="list + '-' + n"
          :data-item-id="shown[list + '-' + n]?.id"
          @mouseenter="hover(list + '-' + n)"
        />
      </div>
      <div
        v-for="card in cards"
        :key="card.item.key"
        class="card-column"
        :data-card="card.item.id"
        :data-from="card.item.source"
        v-bind="bind(card)"
      >
        {{ card.item.name }}
        <button class="pin" @click="bind(card).onPin()" />
        <button class="cross" @click="bind(card).onClose()" />
      </div>
    </div>`,
})

enableAutoUnmount(afterEach)
afterEach(() => {
  endItemDrag()
  justMoved([])
  for (const row of Object.keys(shown)) delete shown[row]
  document.body.replaceChildren()
})

/** page whose rows show these items */
function page(items: typeof shown) {
  Object.assign(shown, items)
  return mount(Page, { attachTo: document.body })
}
type Page = ReturnType<typeof page>
const hover = (w: Page, row: string) => w.get(`[data-row="${row}"]`).trigger('mouseenter')
const cards = (w: Page) => w.findAll<HTMLElement>('.card-column')
const names = (w: Page) => cards(w).map((c) => c.text())
const pin = (w: Page, i: number) => cards(w)[i].get('.pin').trigger('click')
/** name of the card drawn above the others */
const front = (w: Page) => w.vm.cards.find((c) => c.item.id === w.vm.shownId)?.item.name
/** the mouse moves over this row, or over the page between the lists */
const moveOver = (w: Page, row?: string) => w.get(row ? `[data-row="${row}"]` : '.page').trigger('mousemove')
/** this item in this row, as the page finds it again */
const spot = (row: string, { name }: { name: string }): ItemSpot => ({
  ownerId: 'c1',
  location: row,
  x: 0,
  y: 0,
  contentHash: name,
})

const RING = { id: 'c1:1', name: 'Ring' }
const HELM = { id: 'c1:2', name: 'Helm' }

describe('cards of the hovered items: hovering', () => {
  it('opens the card of the hovered item, in place of the one that is not pinned', async () => {
    const w = page({ 'left-1': RING, 'left-2': HELM })
    await hover(w, 'left-1')
    expect(names(w)).toEqual(['Ring'])
    await hover(w, 'left-2')
    expect(names(w)).toEqual(['Helm'])
  })

  it('brings to the front the card already open, without giving it the focus', async () => {
    const w = page({ 'left-1': RING, 'left-2': HELM })
    await hover(w, 'left-1')
    await pin(w, 0)
    await hover(w, 'left-2')
    expect(front(w)).toBe('Helm')
    await hover(w, 'left-1')
    expect(names(w)).toEqual(['Ring', 'Helm'])
    expect(front(w)).toBe('Ring')
    expect(document.activeElement).toBe(document.body)
  })

  it('closes the card that is not pinned over a row without an item', async () => {
    const w = page({ 'left-1': RING, 'left-2': HELM })
    await hover(w, 'left-1')
    await pin(w, 0)
    await hover(w, 'left-2')
    await hover(w, 'right-1')
    expect(names(w)).toEqual(['Ring'])
  })

  it('changes nothing while an item is dragged', async () => {
    const w = page({ 'left-1': RING, 'left-2': HELM })
    await hover(w, 'left-1')
    itemDrag.item = { id: 'c1:9', width: 1, height: 1, equipSlots: [], stayIn: null }
    await hover(w, 'left-2')
    await hover(w, 'right-1')
    expect(names(w)).toEqual(['Ring'])
  })
})

describe('cards of the hovered items: element that opens a card', () => {
  it('gives the focus back to the row of the item, in the list where it was hovered', async () => {
    const w = page({ 'left-1': RING, 'right-1': HELM, 'right-2': RING })
    await hover(w, 'right-2')
    await cards(w)[0].get('.cross').trigger('click')
    expect((document.activeElement as HTMLElement).dataset.row).toBe('right-2')
  })

  it('places the card beside the anchor around the row, or beside the page without a row', async () => {
    const rect = Element.prototype.getBoundingClientRect
    Element.prototype.getBoundingClientRect = function (this: Element) {
      if (this.matches('.card-column')) return new DOMRect(0, 0, 100, 100)
      return this.matches('.right') ? new DOMRect(200, 60, 100, 100) : new DOMRect()
    }
    try {
      const w = page({ 'right-1': RING })
      await hover(w, 'right-1')
      expect([cards(w)[0].element.style.left, cards(w)[0].element.style.top]).toEqual(['310px', '60px'])
      await cards(w)[0].get('.cross').trigger('click')
      // no longer a row of the page when its card opens
      w.get('[data-row="right-1"]').element.className = ''
      await hover(w, 'right-1')
      expect([cards(w)[0].element.style.left, cards(w)[0].element.style.top]).toEqual(['10px', '0px'])
    } finally {
      Element.prototype.getBoundingClientRect = rect
    }
  })
})

describe('cards of the hovered items: new reading', () => {
  it('shows each item as it is now in the same card, and closes the card of an item that is gone', async () => {
    const w = page({ 'left-1': RING, 'left-2': HELM })
    await hover(w, 'left-1')
    await pin(w, 0)
    await hover(w, 'left-2')
    const card = cards(w)[0].element
    shown['left-1'] = { id: 'c1:7', name: 'Moved ring' }
    shown['left-2'] = undefined
    w.vm.refresh()
    await flushPromises()
    expect(names(w)).toEqual(['Moved ring'])
    expect(cards(w)[0].element).toBe(card)
  })

  it('opens another card for another item that has taken the id of the former one', async () => {
    const w = page({ 'left-1': RING })
    await hover(w, 'left-1')
    const card = cards(w)[0].element
    shown['left-1'] = { ...HELM }
    shown['left-2'] = { ...RING, name: 'Other ring' }
    w.vm.refresh()
    await hover(w, 'left-2')
    expect(names(w)).toEqual(['Other ring'])
    expect(cards(w)[0].element).not.toBe(card)
  })
})

describe('cards of the hovered items: item just moved', () => {
  it('opens no card on it while the pointer stays on it, then opens it when the pointer comes back', async () => {
    const w = page({ 'left-1': RING })
    justMoved([{ to: spot('left-1', RING) }])
    await hover(w, 'left-1')
    await moveOver(w, 'left-1')
    await hover(w, 'left-1')
    expect(names(w)).toEqual([])
    await moveOver(w)
    await hover(w, 'left-1')
    expect(names(w)).toEqual(['Ring'])
  })

  it('opens the card of another item, and forgets the moved one there', async () => {
    const w = page({ 'left-1': RING, 'left-2': HELM })
    justMoved([{ to: spot('left-1', RING) }])
    await hover(w, 'left-2')
    await moveOver(w, 'left-2')
    expect(names(w)).toEqual(['Helm'])
    await hover(w, 'left-1')
    expect(names(w)).toEqual(['Ring'])
  })

  it('waits for the item to be drawn at its new place, even under another id', async () => {
    const w = page({ 'left-1': RING })
    justMoved([{ from: spot('left-1', RING), to: spot('right-1', RING) }])
    // the pointer already waits at the new place
    await moveOver(w, 'right-1')
    shown['left-1'] = undefined
    shown['right-1'] = { ...RING, id: 'c2:5' }
    w.vm.refresh()
    await hover(w, 'right-1')
    expect(names(w)).toEqual([])
    await moveOver(w)
    await hover(w, 'right-1')
    expect(names(w)).toEqual(['Ring'])
  })

  it('counts nothing before the former place is empty: the new place can be read first', async () => {
    const w = page({ 'left-1': RING, 'right-1': RING, 'right-2': HELM })
    justMoved([{ from: spot('left-1', RING), to: spot('right-1', RING) }])
    await moveOver(w, 'right-1')
    await moveOver(w, 'right-2')
    await moveOver(w)
    shown['left-1'] = undefined
    await hover(w, 'right-1')
    expect(names(w)).toEqual([])
  })

  it('opens no card the first time the pointer goes on it, when it has arrived elsewhere', async () => {
    const w = page({ 'left-1': RING })
    justMoved([{ to: spot('left-1', RING) }])
    await moveOver(w)
    await hover(w, 'left-1')
    expect(names(w)).toEqual([])
  })

  it('opens the card of an item that has gone back to its former place since', async () => {
    const w = page({})
    justMoved([{ from: spot('left-1', RING), to: spot('right-1', RING) }])
    await moveOver(w)
    shown['left-1'] = RING
    await hover(w, 'left-1')
    expect(names(w)).toEqual(['Ring'])
  })

  it('leaves the pinned cards open', async () => {
    const w = page({ 'left-1': RING })
    await hover(w, 'left-1')
    await pin(w, 0)
    justMoved([{ to: spot('left-1', RING) }])
    await hover(w, 'left-1')
    expect(names(w)).toEqual(['Ring'])
  })
})

describe('cards of the hovered items: card that closes by itself', () => {
  beforeEach(() => vi.useFakeTimers())
  afterEach(() => vi.useRealTimers())

  /** the pointer goes on this element: the browser fires `mouseover` before `mouseenter` */
  async function pointAt(el: { trigger: (event: string) => Promise<void> }) {
    await el.trigger('mouseover')
    await el.trigger('mouseenter')
  }
  const goOn = (w: Page, row: string) => pointAt(w.get(`[data-row="${row}"]`))
  /** the pointer goes on the empty ground of the page */
  const leave = (w: Page) => pointAt(w.get('.page'))
  async function wait(ms: number) {
    vi.advanceTimersByTime(ms)
    await flushPromises()
  }

  it('closes the card 0.5 second after the pointer has left its item, not before', async () => {
    const w = page({ 'left-1': RING })
    await goOn(w, 'left-1')
    await wait(5000)
    expect(names(w)).toEqual(['Ring'])
    await leave(w)
    await wait(499)
    expect(names(w)).toEqual(['Ring'])
    await wait(1)
    expect(names(w)).toEqual([])
  })

  it('keeps the card when the pointer comes back on its item in time, and counts again at the next leave', async () => {
    const w = page({ 'left-1': RING })
    await goOn(w, 'left-1')
    await leave(w)
    await wait(250)
    await goOn(w, 'left-1')
    await wait(5000)
    expect(names(w)).toEqual(['Ring'])
    await leave(w)
    await wait(499)
    expect(names(w)).toEqual(['Ring'])
    await wait(1)
    expect(names(w)).toEqual([])
  })

  it('counts from the leave, whatever the pointer goes over afterwards', async () => {
    const w = page({ 'left-1': RING })
    await goOn(w, 'left-1')
    await leave(w)
    await wait(250)
    await pointAt(w.get('.right'))
    await wait(250)
    expect(names(w)).toEqual([])
  })

  it('keeps the card while the pointer is on the card itself, and counts from the leave of the card', async () => {
    const w = page({ 'left-1': RING })
    await goOn(w, 'left-1')
    await leave(w)
    await wait(250)
    await pointAt(cards(w)[0].get('.pin'))
    await wait(5000)
    expect(names(w)).toEqual(['Ring'])
    await leave(w)
    await wait(499)
    expect(names(w)).toEqual(['Ring'])
    await wait(1)
    expect(names(w)).toEqual([])
  })

  it('keeps a pinned card, and counts from the moment it is no longer pinned', async () => {
    const w = page({ 'left-1': RING })
    await goOn(w, 'left-1')
    await leave(w)
    await wait(250)
    await pin(w, 0)
    await wait(5000)
    expect(names(w)).toEqual(['Ring'])
    await pin(w, 0)
    await wait(499)
    expect(names(w)).toEqual(['Ring'])
    await wait(1)
    expect(names(w)).toEqual([])
  })

  it('counts when the pointer goes out of the page straight from the item', async () => {
    const w = page({ 'left-1': RING })
    await goOn(w, 'left-1')
    await w.get('.page').trigger('mouseleave')
    await wait(500)
    expect(names(w)).toEqual([])
  })

  it('keeps the card while the keyboard focus is on its item or inside it, and counts afterwards', async () => {
    const w = page({ 'left-1': RING })
    const row = w.get<HTMLElement>('[data-row="left-1"]').element
    row.focus()
    // opened by the focus: the pointer is nowhere
    await hover(w, 'left-1')
    row.focus()
    await wait(5000)
    expect(names(w)).toEqual(['Ring'])
    cards(w)[0].get<HTMLElement>('.cross').element.focus()
    await wait(5000)
    expect(names(w)).toEqual(['Ring'])
    w.get<HTMLElement>('[data-row="right-1"]').element.focus()
    await wait(499)
    expect(names(w)).toEqual(['Ring'])
    await wait(1)
    expect(names(w)).toEqual([])
  })

  it('counts when the focus goes nowhere', async () => {
    const w = page({ 'left-1': RING })
    w.get<HTMLElement>('[data-row="left-1"]').element.focus()
    await hover(w, 'left-1')
    ;(document.activeElement as HTMLElement).blur()
    await wait(500)
    expect(names(w)).toEqual([])
  })

  it('does not count the focus left by a click of the mouse as the one of the keyboard', async () => {
    const w = page({ 'left-1': RING })
    await goOn(w, 'left-1')
    // happy-dom takes any focus for the one of the keyboard: a browser tells them apart
    const row = w.get<HTMLElement>('[data-row="left-1"]').element
    const matches = row.matches.bind(row)
    vi.spyOn(row, 'matches').mockImplementation((selector) => selector !== ':focus-visible' && matches(selector))
    row.focus()
    await leave(w)
    await wait(500)
    expect(document.activeElement).toBe(row)
    expect(names(w)).toEqual([])
  })

  it('leaves the focus where it is', async () => {
    const w = page({ 'left-1': RING })
    await goOn(w, 'left-1')
    await leave(w)
    const field = document.body.appendChild(document.createElement('input'))
    field.focus()
    await wait(500)
    expect(names(w)).toEqual([])
    expect(document.activeElement).toBe(field)
  })

  it('takes the mark of its item away with the card, until another card opens', async () => {
    const w = page({ 'left-1': RING, 'left-2': HELM })
    expect(w.vm.shownId).toBeUndefined()
    await goOn(w, 'left-1')
    expect(w.vm.shownId).toBe(RING.id)
    await leave(w)
    await wait(499)
    expect(w.vm.shownId).toBe(RING.id)
    await wait(1)
    expect(names(w)).toEqual([])
    expect(w.vm.shownId).toBeUndefined()
    await goOn(w, 'left-2')
    expect(w.vm.shownId).toBe(HELM.id)
    await cards(w)[0].get('.cross').trigger('click')
    expect(w.vm.shownId).toBeUndefined()
  })

  it('leaves the mark on the item of the card in front when another card closes behind it', async () => {
    const w = page({ 'left-1': RING, 'left-2': HELM })
    await goOn(w, 'left-1')
    await pin(w, 0)
    await goOn(w, 'left-2')
    await pin(w, 1)
    // the ring is no longer pinned, behind the helm
    await pin(w, 0)
    await wait(500)
    expect(names(w)).toEqual(['Helm'])
    expect(w.vm.shownId).toBe(HELM.id)
  })

  it('gives the mark to the pinned card that stays, or that the user takes by a press or by the focus', async () => {
    const w = page({ 'left-1': RING, 'left-2': HELM })
    await goOn(w, 'left-1')
    await pin(w, 0)
    for (const event of ['mousedown', 'focusin']) {
      await goOn(w, 'left-2')
      expect(w.vm.shownId).toBe(HELM.id)
      await cards(w)[0].trigger(event)
      expect(names(w)).toEqual(['Ring', 'Helm'])
      expect(w.vm.shownId).toBe(RING.id)
    }
    await goOn(w, 'left-2')
    await leave(w)
    await wait(500)
    expect(names(w)).toEqual(['Ring'])
    expect(w.vm.shownId).toBe(RING.id)
  })

  it('keeps the mark on the item read again under another id while its card is open, never after', async () => {
    const w = page({ 'left-1': RING })
    await goOn(w, 'left-1')
    shown['left-1'] = { ...RING, id: 'c1:7' }
    w.vm.refresh()
    expect(w.vm.shownId).toBe('c1:7')
    await leave(w)
    await wait(500)
    w.vm.refresh()
    expect(w.vm.shownId).toBeUndefined()
  })

  it('counts no longer once the page is gone', async () => {
    const w = page({ 'left-1': RING })
    await goOn(w, 'left-1')
    await leave(w)
    expect(vi.getTimerCount()).toBe(1)
    w.unmount()
    expect(vi.getTimerCount()).toBe(0)
  })

  it('counts no longer for a card that has closed otherwise', async () => {
    const w = page({ 'left-1': RING })
    await goOn(w, 'left-1')
    await leave(w)
    // a row without an item closes it
    await goOn(w, 'right-1')
    expect(names(w)).toEqual([])
    expect(vi.getTimerCount()).toBe(0)
  })

  it('counts no longer for a card closed by Escape: the next card is not closed in its place', async () => {
    const w = page({ 'left-1': RING, 'left-2': HELM })
    await goOn(w, 'left-1')
    await leave(w)
    await wait(250)
    // like a tile of the buffer: it cannot take the focus that Escape gives back
    vi.spyOn(w.get<HTMLElement>('[data-row="left-1"]').element, 'focus').mockImplementation(() => {})
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    await flushPromises()
    expect(names(w)).toEqual([])
    expect(w.vm.shownId).toBeUndefined()
    expect(vi.getTimerCount()).toBe(0)
    await goOn(w, 'left-2')
    await leave(w)
    await wait(499)
    expect(names(w)).toEqual(['Helm'])
  })

  describe('page taken away by another tab', () => {
    /** the page in a `KeepAlive` like the one of the application; `visible` false: another tab is shown */
    const Tabs = defineComponent({
      components: { Page },
      props: { visible: { type: Boolean, default: true } },
      template: '<KeepAlive><Page v-if="visible" /></KeepAlive>',
    })
    function tabs(items: typeof shown) {
      Object.assign(shown, items)
      const w = mount(Tabs, { attachTo: document.body })
      return { w, inner: w.getComponent(Page) as unknown as Page }
    }

    it('counts no longer meanwhile, and starts again when the page comes back', async () => {
      const { w, inner } = tabs({ 'left-1': RING })
      await goOn(inner, 'left-1')
      await leave(inner)
      await wait(250)
      await w.setProps({ visible: false })
      await wait(5000)
      await w.setProps({ visible: true })
      await wait(499)
      expect(names(inner)).toEqual(['Ring'])
      await wait(1)
      expect(names(inner)).toEqual([])
    })

    it('forgets where the pointer was: it is on the tabs when the page comes back', async () => {
      const { w, inner } = tabs({ 'left-1': RING })
      await goOn(inner, 'left-1')
      await pointAt(cards(inner)[0])
      await w.setProps({ visible: false })
      await w.setProps({ visible: true })
      await wait(500)
      expect(names(inner)).toEqual([])
    })

    it('does not count either when the items are read again meanwhile', async () => {
      const { w, inner } = tabs({ 'left-1': RING })
      await goOn(inner, 'left-1')
      await w.setProps({ visible: false })
      inner.vm.refresh()
      await flushPromises()
      await wait(5000)
      await w.setProps({ visible: true })
      expect(names(inner)).toEqual(['Ring'])
    })
  })
})
