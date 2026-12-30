/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import type { Settings } from './api'
import { config } from './config'
import { useFloatingCards } from './floatingCards'
import { stubResizeObserver } from './resizeObserver.fixture'

/** element that places the cards, when it is not the page */
let origin: Element | null = null
/** window above which the cards open, none by default */
let above: Element | undefined
/** the page never scrolls as a whole */
let still: boolean

/**
 * page of buttons that open a card each, without a bar above the cards; its cards are plain boxes with the buttons and
 * the band of the item card
 */
const Page = defineComponent({
  setup() {
    const opener = (id: string) => document.getElementById(id)
    const floating = useFloatingCards<{ id: string }>({
      origin: () => origin ?? document.querySelector('.page')!,
      anchor: (opened) => opened ?? document.querySelector('.page')!,
      opener,
      above: () => above,
      keep: '.opener',
      still,
    })
    return { ...floating, ids: Array.from({ length: 12 }, (_, i) => `i${i + 1}`) }
  },
  template: `
    <div class="page">
      <button v-for="id in ids" :id="id" :key="id" class="opener" @click="open({ id })" />
      <p class="text" />
      <div
        v-for="card in cards"
        :key="card.item.id"
        class="card-column floating"
        :data-card="card.item.id"
        v-bind="bind(card)"
      >
        <button class="pin" @click="bind(card).onPin()" />
        <button class="chevron" @click="bind(card).onFold()" />
        <button class="cross" @click="bind(card).onClose()" />
      </div>
    </div>`,
})

enableAutoUnmount(afterEach)
beforeEach(() => {
  config.settings = null
  origin = null
  above = undefined
  still = false
})
afterEach(() => {
  config.settings = null
  document.body.replaceChildren()
})

/** page where these cards are opened in this order, those of `pinned` being pinned at once */
async function page(ids: string[] = [], pinned: string[] = []) {
  const w = mount(Page, { attachTo: document.body })
  for (const id of ids) {
    await click(document.getElementById(id)!)
    if (pinned.includes(id)) await pin(id)
  }
  return w
}
/** click of the pointer: the press, the focus that the browser gives or takes, then the click */
async function click(el: Element) {
  el.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
  const target = el.closest<HTMLElement>('button, [tabindex]')
  if (target) target.focus()
  else (document.activeElement as HTMLElement).blur()
  el.dispatchEvent(new MouseEvent('click', { bubbles: true }))
  await flushPromises()
}
const open = (id: string) => click(document.getElementById(id)!)
const card = (id: string) => document.querySelector<HTMLElement>(`[data-card="${id}"]`)!
const pin = (id: string) => click(card(id).querySelector('.pin')!)
const fold = (id: string) => click(card(id).querySelector('.chevron')!)
/** ids of the folded cards: the page gives `folded` to their element */
const folded = () =>
  [...document.querySelectorAll<HTMLElement>('[data-card][folded="true"]')].map((el) => el.dataset.card)
const cross = (id: string) => click(card(id).querySelector('.cross')!)
const outside = () => click(document.querySelector('.text')!)
async function escape() {
  document.activeElement!.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
  await flushPromises()
}
/** ids of the cards, in the order of their opening */
const ids = () => [...document.querySelectorAll<HTMLElement>('[data-card]')].map((el) => el.dataset.card)
/** ids of the cards, from the one drawn above the others to the one under them */
const stack = () =>
  [...document.querySelectorAll<HTMLElement>('[data-card]')]
    .sort((a, b) => Number(b.style.zIndex) - Number(a.style.zIndex))
    .map((el) => el.dataset.card)

describe('floating cards: pin', () => {
  it('replaces the card that is not pinned', async () => {
    await page(['i1', 'i2'])
    expect(ids()).toEqual(['i2'])
  })

  it('keeps a pinned card and opens another one', async () => {
    await page(['i1', 'i2', 'i3'], ['i1', 'i2'])
    expect(ids()).toEqual(['i1', 'i2', 'i3'])
  })

  it('replaces the card that is not pinned, even with the focus on a pinned one', async () => {
    await page(['i1', 'i2'], ['i1'])
    await click(card('i1'))
    await open('i3')
    expect(ids()).toEqual(['i1', 'i3'])
  })

  it('keeps shown an unpinned card: the next item replaces the one opened last', async () => {
    await page(['i1', 'i2'], ['i1'])
    await pin('i1')
    expect(ids()).toEqual(['i1', 'i2'])
    await open('i3')
    expect(ids()).toEqual(['i1', 'i3'])
  })

  it('replaces an unpinned card when the cards opened after it are pinned', async () => {
    await page(['i1', 'i2'], ['i1', 'i2'])
    await pin('i1')
    await open('i3')
    expect(ids()).toEqual(['i2', 'i3'])
  })
})

describe('floating cards: fold', () => {
  it('folds one card alone, and unfolds it', async () => {
    await page(['i1', 'i2'], ['i1'])
    expect(folded()).toEqual([])
    await fold('i1')
    expect(folded()).toEqual(['i1'])
    await fold('i2')
    expect(folded()).toEqual(['i1', 'i2'])
    await fold('i1')
    expect(folded()).toEqual(['i2'])
  })

  it('keeps a card folded when it is pinned, unpinned, moved or behind another one', async () => {
    const w = await page(['i1'])
    await fold('i1')
    await pin('i1')
    await open('i2')
    await click(card('i1'))
    w.vm.cards[0].offset.value = { x: 200, y: 0 }
    await pin('i1')
    expect(folded()).toEqual(['i1'])
  })

  it('keeps a card folded when its item is read again', async () => {
    const w = await page(['i1'])
    await fold('i1')
    w.vm.refresh(({ id }) => ({ id }))
    await flushPromises()
    expect(folded()).toEqual(['i1'])
  })

  it('opens unfolded the card that replaces a folded one, or that opens again after it was closed', async () => {
    await page(['i1'])
    await fold('i1')
    await open('i2')
    expect([ids(), folded()]).toEqual([['i2'], []])
    await fold('i2')
    await cross('i2')
    await open('i2')
    expect([ids(), folded()]).toEqual([['i2'], []])
  })

  it('leaves no trace on a card without a fold, which is never folded', async () => {
    await page(['i1'])
    expect(card('i1').hasAttribute('folded')).toBe(false)
  })
})

describe('floating cards: limit', () => {
  const ALL = Array.from({ length: 11 }, (_, i) => `i${i + 1}`)

  it('closes the oldest of 10 cards, even pinned, when the settings are not read yet', async () => {
    await page(ALL.slice(0, 10), ALL)
    expect(ids()).toEqual(ALL.slice(0, 10))
    await open('i11')
    expect(ids()).toEqual(ALL.slice(1))
  })

  it('takes the number of the settings', async () => {
    config.settings = { maxFloatingCards: 2 } as Settings
    await page(['i1', 'i2', 'i3'], ['i1', 'i2'])
    expect(ids()).toEqual(['i2', 'i3'])
  })
})

describe('floating cards: focus', () => {
  it('draws above the others the card opened last, then the one that is clicked or takes the focus', async () => {
    await page(['i1', 'i2', 'i3'], ['i1', 'i2'])
    expect(stack()).toEqual(['i3', 'i2', 'i1'])
    await click(card('i1'))
    expect(stack()).toEqual(['i1', 'i3', 'i2'])
    card('i2').querySelector<HTMLElement>('.cross')!.focus()
    await flushPromises()
    expect(stack()).toEqual(['i2', 'i1', 'i3'])
  })

  it('brings to the front a card pressed while it already has the focus', async () => {
    const w = await page(['i1'], ['i1'])
    card('i1').focus()
    w.vm.open({ id: 'i2' })
    await flushPromises()
    expect(stack()).toEqual(['i2', 'i1'])
    await click(card('i1'))
    expect(stack()).toEqual(['i1', 'i2'])
  })

  it('opens no second card for an item: its card comes to the front with the focus', async () => {
    await page(['i1', 'i2'], ['i1'])
    await open('i1')
    expect(ids()).toEqual(['i1', 'i2'])
    expect(stack()).toEqual(['i1', 'i2'])
    expect(document.activeElement).toBe(card('i1'))
  })
})

describe('floating cards: closing', () => {
  it('closes with Escape the card that had the focus last, one after the other', async () => {
    await page(['i1', 'i2', 'i3'], ['i1', 'i2'])
    await click(card('i1'))
    await escape()
    expect(ids()).toEqual(['i2', 'i3'])
    expect(document.activeElement!.id).toBe('i1')
    await escape()
    expect(ids()).toEqual(['i2'])
    await escape()
    expect(ids()).toEqual([])
    await escape()
    expect(ids()).toEqual([])
  })

  it('keeps Escape from what listens after the page while it closes a card, without preventing its default', async () => {
    const heard = vi.fn()
    window.addEventListener('keydown', heard)
    await page(['i1'])
    const key = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })
    card('i1').dispatchEvent(key)
    await flushPromises()
    expect([ids(), heard.mock.calls.length, key.defaultPrevented]).toEqual([[], 0, false])
    await escape()
    window.removeEventListener('keydown', heard)
    expect(heard).toHaveBeenCalledOnce()
  })

  it('keeps its cards when Escape has just closed a window, already gone from the page', async () => {
    await page(['i1'])
    const dialog = document.body.appendChild(document.createElement('div'))
    dialog.setAttribute('aria-modal', 'true')
    dialog.tabIndex = -1
    dialog.addEventListener('keydown', () => dialog.remove())
    dialog.focus()
    await escape()
    expect([dialog.isConnected, ids()]).toEqual([false, ['i1']])
    await escape()
    expect(ids()).toEqual([])
  })

  it('keeps its cards while Escape empties a search field, once, without the action of the browser', async () => {
    await page(['i1'])
    const field = document.body.appendChild(document.createElement('input'))
    field.type = 'search'
    field.value = 'ring'
    field.focus()
    const typed = vi.fn()
    field.addEventListener('input', typed)
    const key = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })
    field.dispatchEvent(key)
    await flushPromises()
    expect([ids(), field.value, typed.mock.calls.length, key.defaultPrevented]).toEqual([['i1'], '', 1, true])
    await escape()
    expect(ids()).toEqual([])
  })

  it('leaves Escape alone while its page is out of the document, behind another tab', async () => {
    const w = await page(['i1'])
    const heard = vi.fn()
    window.addEventListener('keydown', heard)
    const el = w.element
    origin = el
    el.remove()
    await escape()
    window.removeEventListener('keydown', heard)
    expect(heard).toHaveBeenCalledOnce()
    document.body.append(el)
    expect(ids()).toEqual(['i1'])
  })

  it('closes with its cross one card alone, even pinned, and gives the focus back to what opened it', async () => {
    await page(['i1', 'i2'], ['i1'])
    await cross('i1')
    expect(ids()).toEqual(['i2'])
    expect(document.activeElement!.id).toBe('i1')
  })

  it('closes with a click outside the cards that are not pinned, and only them', async () => {
    await page(['i1', 'i2', 'i3'], ['i1', 'i2'])
    await pin('i1')
    await outside()
    expect(ids()).toEqual(['i2'])
    expect(document.activeElement!.id).toBe('i3')
  })

  it('leaves the focus where it is for a click outside while every card is pinned', async () => {
    await page(['i1'], ['i1'])
    await outside()
    expect(ids()).toEqual(['i1'])
    expect(document.activeElement).toBe(document.body)
  })
})

describe('floating cards: card with a look of its own', () => {
  // card of a collection entry: no .card-column, and the class of what floats over the page
  const entryCard = async (id: string) => {
    await page([id])
    card(id).className = 'entry-detail floats'
  }

  it('stays open on a click inside it', async () => {
    await entryCard('i1')
    await click(card('i1'))
    expect(ids()).toEqual(['i1'])
  })

  it('closes with Escape pressed inside it, not inside a menu open over it', async () => {
    await entryCard('i1')
    const menu = document.createElement('div')
    menu.className = 'floats'
    menu.tabIndex = -1
    card('i1').append(menu)
    menu.focus()
    await escape()
    expect(ids()).toEqual(['i1'])
    card('i1').focus()
    await escape()
    expect(ids()).toEqual([])
  })
})

describe('floating cards: toast', () => {
  it('closes the front card with Escape pressed in a toast, which has no use for the key', async () => {
    await page(['i1'])
    const toast = document.body.appendChild(document.createElement('div'))
    toast.className = 'toast floats'
    toast.appendChild(document.createElement('button')).focus()
    await escape()
    expect(ids()).toEqual([])
  })
})

describe('floating cards: place', () => {
  const place = (id: string) => [card(id).style.left, card(id).style.top]
  let height: number
  let openerLeft: number
  let openerTop: number

  beforeEach(() => {
    height = 200
    openerLeft = 100
    openerTop = 50
    vi.stubGlobal('innerWidth', 1000)
    vi.stubGlobal('innerHeight', 700)
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
      if (this.matches('.card-column')) return new DOMRect(0, 0, 300, height)
      return this.matches('.opener') ? new DOMRect(openerLeft, openerTop, 40, 40) : new DOMRect()
    })
  })
  afterEach(() => {
    vi.mocked(Element.prototype.getBoundingClientRect).mockRestore()
    vi.unstubAllGlobals()
  })

  it('shifts a card that would open exactly on another one', async () => {
    await page(['i1', 'i2', 'i3'], ['i1', 'i2'])
    expect(['i1', 'i2', 'i3'].map(place)).toEqual([
      ['150px', '50px'],
      ['174px', '74px'],
      ['198px', '98px'],
    ])
  })

  it('takes the place left by a card that has been moved', async () => {
    const w = await page(['i1'], ['i1'])
    w.vm.cards[0].offset.value = { x: 200, y: 0 }
    await open('i2')
    expect(place('i2')).toEqual(['150px', '50px'])
  })
  /** the content of a card changes its height */
  async function grow(id: string, to: number, resized: (el: Element) => void) {
    height = to
    resized(card(id))
    await flushPromises()
  }

  it('goes up when its content makes it pass the bottom of the window', async () => {
    const { resized } = stubResizeObserver()
    openerTop = 450
    await page(['i1'])
    expect(place('i1')).toEqual(['150px', '450px'])
    await grow('i1', 300, resized)
    expect(place('i1')).toEqual(['150px', '400px'])
  })

  it('starts at the top of the window when its content makes it higher than the window', async () => {
    const { resized } = stubResizeObserver()
    openerTop = 450
    await page(['i1'])
    await grow('i1', 900, resized)
    expect(place('i1')).toEqual(['150px', '0px'])
  })

  it('keeps its place when it still fits in the window after its content has changed', async () => {
    const { resized } = stubResizeObserver()
    await page(['i1', 'i2'], ['i1'])
    await grow('i2', 300, resized)
    await grow('i2', 100, resized)
    expect(place('i2')).toEqual(['174px', '74px'])
  })

  it('keeps its place when it is folded, then unfolded', async () => {
    const { resized } = stubResizeObserver()
    openerTop = 450
    await page(['i1'])
    await fold('i1')
    await grow('i1', 100, resized)
    expect(place('i1')).toEqual(['150px', '450px'])
    await fold('i1')
    await grow('i1', 200, resized)
    expect(place('i1')).toEqual(['150px', '450px'])
  })

  it('goes up when it is unfolded in a window made smaller meanwhile', async () => {
    const { resized } = stubResizeObserver()
    openerTop = 450
    await page(['i1'])
    await fold('i1')
    await grow('i1', 100, resized)
    vi.stubGlobal('innerHeight', 600)
    await fold('i1')
    await grow('i1', 200, resized)
    expect(place('i1')).toEqual(['150px', '400px'])
  })

  it('stays beside its item, even out of view, when its tab is left then shown again', async () => {
    const { resized } = stubResizeObserver()
    openerTop = 450
    await page(['i1'])
    // the browser tells a height of 0 when the tab goes away, then the same height as before when it comes back
    vi.stubGlobal('innerHeight', 300)
    await grow('i1', 0, resized)
    await grow('i1', 200, resized)
    expect(place('i1')).toEqual(['150px', '450px'])
  })

  it('leaves the place of a card that has been moved to its move', async () => {
    const { resized } = stubResizeObserver()
    openerTop = 450
    const w = await page(['i1'])
    w.vm.cards[0].offset.value = { x: 0, y: -300 }
    await grow('i1', 300, resized)
    expect(place('i1')).toEqual(['150px', '450px'])
  })

  describe('when the page moves what opens the cards', () => {
    /** the page puts the openers somewhere else, then makes the cards follow */
    async function moveOpeners(w: Awaited<ReturnType<typeof page>>, to: { left?: number; top?: number }) {
      openerLeft = to.left ?? openerLeft
      openerTop = to.top ?? openerTop
      w.vm.follow()
      await flushPromises()
    }

    it('follows its item, on the side that has room, even out of view', async () => {
      const w = await page(['i1'])
      await moveOpeners(w, { left: 800, top: 900 })
      expect(place('i1')).toEqual(['490px', '900px'])
      await moveOpeners(w, { left: 100, top: 50 })
      expect(place('i1')).toEqual(['150px', '50px'])
    })

    it('keeps its height beside its item, without passing the top of the page', async () => {
      openerTop = 650
      const w = await page(['i1'])
      expect(place('i1')).toEqual(['150px', '500px'])
      await moveOpeners(w, { top: 550 })
      expect(place('i1')).toEqual(['150px', '400px'])
      await moveOpeners(w, { top: 50 })
      expect(place('i1')).toEqual(['150px', '0px'])
    })

    it('stays where the user has moved it', async () => {
      const w = await page(['i1'])
      w.vm.cards[0].offset.value = { x: 10, y: 10 }
      await moveOpeners(w, { top: 300 })
      expect(place('i1')).toEqual(['150px', '50px'])
    })

    it('stays while the page does not draw its item, or is itself out of the document', async () => {
      const w = await page(['i1'])
      document.getElementById('i1')!.id = 'gone'
      await moveOpeners(w, { top: 300 })
      expect(place('i1')).toEqual(['150px', '50px'])
      document.getElementById('gone')!.id = 'i1'
      origin = document.createElement('div')
      await moveOpeners(w, { top: 0 })
      expect(place('i1')).toEqual(['150px', '50px'])
    })
  })

  describe('above a window', () => {
    let windowTop: number
    let resized: (el: Element) => void
    const placeAbove = (id: string) => [...place(id), card(id).style.maxHeight]

    /** page whose cards open above a window: its top is at 510 px, that is a floor at 500 px */
    beforeEach(() => {
      resized = stubResizeObserver().resized
      windowTop = 510
      openerTop = 560
      above = document.createElement('div')
      above.getBoundingClientRect = () => new DOMRect(0, windowTop, 1000, 150)
    })
    /** the top of the window moves with its openers, and the card is no higher than the space that it leaves */
    async function moveWindow(w: Awaited<ReturnType<typeof page>>, top: number, id = 'i1') {
      openerTop += top - windowTop
      windowTop = top
      height = Math.min(height, top - 10)
      w.vm.follow()
      await flushPromises()
      resized(card(id))
      await flushPromises()
    }

    it('opens on the floor, and grows upwards only', async () => {
      await page(['i1'])
      expect(placeAbove('i1')).toEqual(['100px', '300px', '500px'])
      // for the shared rules that share this height out among the blocks of the card
      expect(card('i1').style.getPropertyValue('--card-limit')).toBe('500px')
      await grow('i1', 350, resized)
      expect(placeAbove('i1')).toEqual(['100px', '150px', '500px'])
    })

    it('keeps its top when it is folded, and goes up from the floor when it is unfolded', async () => {
      const w = await page(['i1'])
      await fold('i1')
      await grow('i1', 100, resized)
      expect(place('i1')).toEqual(['100px', '300px'])
      await moveWindow(w, 460)
      expect(placeAbove('i1')).toEqual(['100px', '250px', '450px'])
      await fold('i1')
      await grow('i1', 300, resized)
      expect(place('i1')).toEqual(['100px', '150px'])
    })

    it('follows the top of the window, whatever the window scrolls', async () => {
      const w = await page(['i1'])
      openerTop = 900
      openerLeft = 130
      await moveWindow(w, 560)
      expect(placeAbove('i1')).toEqual(['130px', '350px', '550px'])
    })

    it('takes back its height when the space comes back', async () => {
      const w = await page(['i1'])
      await moveWindow(w, 160)
      expect(placeAbove('i1')).toEqual(['100px', '0px', '150px'])
      await moveWindow(w, 510)
      expect(placeAbove('i1')).toEqual(['100px', '350px', '500px'])
      await grow('i1', 200, resized)
      expect(place('i1')).toEqual(['100px', '300px'])
    })
  })

  describe('in a low space of a page that never scrolls', () => {
    let resized: (el: Element) => void
    let windowTop: number
    const short = (id: string) => card(id).getAttribute('short') === 'true'

    /** the cards open above a window, in a space of 300 px, less than the one that a band with its lines asks for */
    beforeEach(() => {
      resized = stubResizeObserver().resized
      still = true
      openerTop = 400
      windowTop = 310
      above = document.createElement('div')
      above.getBoundingClientRect = () => new DOMRect(0, windowTop, 1000, 150)
    })
    /** the space above the window changes, and the height of the card with it */
    async function space(w: Awaited<ReturnType<typeof page>>, to: number, cardHeight = to) {
      windowTop = to + 10
      w.vm.follow()
      await flushPromises()
      await grow('i1', cardHeight, resized)
    }

    it('shortens the band of a card that does not fit, and leaves it to a card that fits', async () => {
      await page(['i1'])
      expect(short('i1')).toBe(false)
      await grow('i1', 300, resized)
      expect(short('i1')).toBe(true)
    })

    it('is short at its opening', async () => {
      height = 300
      await page(['i1'])
      expect(short('i1')).toBe(true)
    })

    it('stays short when its band leaves it lower, and comes down to the window', async () => {
      await page(['i1'])
      vi.mocked(Element.prototype.getBoundingClientRect).mockImplementation(function (this: Element) {
        if (this.matches('.card-column')) return new DOMRect(0, 0, 300, this.hasAttribute('short') ? 220 : height)
        return this.matches('.opener') ? new DOMRect(openerLeft, openerTop, 40, 40) : new DOMRect()
      })
      await grow('i1', 300, resized)
      expect(place('i1')).toEqual(['100px', '80px'])
      resized(card('i1'))
      await flushPromises()
      expect(short('i1')).toBe(true)
      expect(place('i1')).toEqual(['100px', '80px'])
    })

    it('has its whole band again from 420 px', async () => {
      height = 300
      const w = await page(['i1'])
      await space(w, 419)
      expect(short('i1')).toBe(true)
      await space(w, 420)
      expect(short('i1')).toBe(false)
      await space(w, 250)
      expect(short('i1')).toBe(true)
    })

    it('counts the space of the page for a card beside its item, moved or not', async () => {
      above = undefined
      vi.stubGlobal('innerHeight', 350)
      const w = await page(['i1'])
      w.vm.cards[0].offset.value = { x: 5, y: 5 }
      await grow('i1', 350, resized)
      expect(short('i1')).toBe(true)
    })

    it('does not count the height of 0 of a tab that goes away', async () => {
      await page(['i1'])
      windowTop = 0
      await grow('i1', 0, resized)
      expect(short('i1')).toBe(false)
    })

    it('leaves the band whole on a page that scrolls', async () => {
      still = false
      height = 300
      await page(['i1'])
      expect(short('i1')).toBe(false)
    })
  })

  it('stops watching the size of a card that closes', async () => {
    const { isObserved } = stubResizeObserver()
    await page(['i1'])
    const closed = card('i1')
    expect(isObserved(closed)).toBe(true)
    await cross('i1')
    expect(isObserved(closed)).toBe(false)
  })
})
