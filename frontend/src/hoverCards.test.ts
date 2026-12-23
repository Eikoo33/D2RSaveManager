import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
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
const front = (w: Page) => w.vm.front?.item.name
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
