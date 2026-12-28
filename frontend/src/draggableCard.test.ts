/** @module-tag component */
import { mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, ref } from 'vue'
import { useDraggableCard } from './draggableCard'
import { stubResizeObserver } from './resizeObserver.fixture'

/** floating card of 300 × 200 px whose place in the page is (500, 100), in a window of 1000 × 700 px */
const Host = defineComponent({
  props: { floating: { type: Boolean, default: true } },
  setup(props) {
    const card = ref<HTMLElement | null>(null)
    return { card, ...useDraggableCard(card, () => props.floating) }
  },
  template: `
    <div ref="card" class="card" :class="{ dragging }" :style="style">
      <div class="band" @pointerdown="startDrag">
        <span class="text" /><button /><a /><span class="owner" role="link"><i /></span>
      </div>
    </div>`,
})

const size = { width: 300, height: 200 }

function mountCard(props = {}) {
  const w = mount(Host, { props, attachTo: document.body })
  const el = w.get<HTMLElement>('.card').element
  // what a browser measures: the place in the page, then the translation
  el.getBoundingClientRect = () => {
    const [, x, y] = /translate\((.+)px, (.+)px\)/.exec(el.style.transform) ?? [0, 0, 0]
    const zoom = el.currentCSSZoom || 1
    return new DOMRect(500 + Number(x) * zoom, 100 + Number(y) * zoom, size.width, size.height)
  }
  return w
}
type Card = ReturnType<typeof mountCard>

const down = (w: Card, selector = '.band .text', over = {}) =>
  w.get(selector).trigger('pointerdown', { button: 0, pointerId: 7, clientX: 600, clientY: 110, ...over })
const move = (w: Card, clientX: number, clientY: number) =>
  w.get('.band').trigger('pointermove', { pointerId: 7, clientX, clientY })
const moved = (w: Card) => w.get<HTMLElement>('.card').element.style.transform

let card: Card | undefined
const open = (props = {}) => (card = mountCard(props))

beforeEach(() => {
  size.height = 200
  vi.stubGlobal('innerWidth', 1000)
  vi.stubGlobal('innerHeight', 700)
})
afterEach(() => {
  card?.unmount()
  vi.unstubAllGlobals()
  vi.restoreAllMocks()
})

describe('floating card moved by its top band', () => {
  it('stays in its place until its band is pressed and moved', async () => {
    const w = open()
    await move(w, 650, 150)
    expect(moved(w)).toBe('')
    await down(w)
    expect(moved(w)).toBe('')
    expect(w.get('.card').classes()).toContain('dragging')
  })

  it('follows the pointer, which the band captures, until it is released', async () => {
    const w = open()
    const capture = vi.spyOn(w.get('.band').element, 'setPointerCapture').mockReturnValue()
    await down(w)
    expect(capture).toHaveBeenCalledWith(7)
    await move(w, 650, 150)
    expect(moved(w)).toBe('translate(50px, 40px)')
    await w.get('.band').trigger('pointerup')
    expect(w.get('.card').classes()).not.toContain('dragging')
    await move(w, 700, 300)
    expect(moved(w)).toBe('translate(50px, 40px)')
  })

  it('stops following when the browser takes the pointer back', async () => {
    const w = open()
    await down(w)
    await w.get('.band').trigger('pointercancel')
    await move(w, 650, 150)
    expect(moved(w)).toBe('')
    expect(w.get('.card').classes()).not.toContain('dragging')
  })

  it('starts again from its last place', async () => {
    const w = open()
    await down(w)
    await move(w, 650, 150)
    await w.get('.band').trigger('pointerup')
    await down(w, '.band', { clientX: 650, clientY: 150 })
    await move(w, 640, 145)
    expect(moved(w)).toBe('translate(40px, 35px)')
  })

  it.each([
    ['left and the top', -900, -900, 'translate(-500px, -100px)'],
    ['right and the bottom', 9000, 9000, 'translate(200px, 400px)'],
  ])('stops at the %s of the window', async (_, x, y, place) => {
    const w = open()
    await down(w)
    await move(w, x, y)
    expect(moved(w)).toBe(place)
  })

  it('keeps the band of a card taller than the window in view', async () => {
    size.height = 900
    const w = open()
    await down(w)
    await move(w, 600, 9000)
    expect(moved(w)).toBe('translate(0px, -100px)')
  })

  it('stops at the edges of the part of the page that scrolls, which would cut its band', async () => {
    const w = open()
    const scroller = w.get<HTMLElement>('.card').element.parentElement!
    scroller.style.overflow = 'auto'
    scroller.getBoundingClientRect = () => new DOMRect(50, 80, 850, 900)
    await down(w)
    await move(w, -900, -900)
    expect(moved(w)).toBe('translate(-450px, -20px)')
    await move(w, 9000, 9000)
    // on the right the edge of that part, at the bottom the one of the window, which is higher
    expect(moved(w)).toBe('translate(100px, 400px)')
  })

  it('comes back inside a window made smaller, once it has been moved', async () => {
    const w = open()
    await down(w)
    await move(w, 9000, 9000)
    vi.stubGlobal('innerWidth', 900)
    vi.stubGlobal('innerHeight', 650)
    window.dispatchEvent(new Event('resize'))
    await w.vm.$nextTick()
    expect(moved(w)).toBe('translate(100px, 350px)')
  })

  it('leaves a card that was never moved to its page when the window changes', async () => {
    const w = open()
    vi.stubGlobal('innerWidth', 400)
    window.dispatchEvent(new Event('resize'))
    await w.vm.$nextTick()
    expect(moved(w)).toBe('')
  })

  it('comes back inside the window when its content makes it higher, once it has been moved', async () => {
    const { resized } = stubResizeObserver()
    const w = open()
    await down(w)
    await move(w, 600, 9000)
    expect(moved(w)).toBe('translate(0px, 400px)')
    size.height = 350
    resized(w.get('.card').element)
    await w.vm.$nextTick()
    expect(moved(w)).toBe('translate(0px, 250px)')
  })

  it('keeps the place where it has been moved when it still fits in the window after growing', async () => {
    const { resized } = stubResizeObserver()
    const w = open()
    await down(w)
    await move(w, 650, 150)
    size.height = 350
    resized(w.get('.card').element)
    await w.vm.$nextTick()
    expect(moved(w)).toBe('translate(50px, 40px)')
  })

  it('stops watching the size of the card when it closes', () => {
    const { isObserved } = stubResizeObserver()
    const w = open()
    const el = w.get('.card').element
    expect(isObserved(el)).toBe(true)
    w.unmount()
    expect(isObserved(el)).toBe(false)
  })

  it('stops listening to the window when the card closes', () => {
    const removed = vi.spyOn(window, 'removeEventListener')
    open().unmount()
    expect(removed).toHaveBeenCalledWith('resize', expect.any(Function))
  })

  it('follows the pointer in a page enlarged by a zoom, whose translation counts fewer pixels', async () => {
    const w = open()
    Object.defineProperty(w.get('.card').element, 'currentCSSZoom', { value: 2 })
    await down(w)
    await move(w, 650, 150)
    expect(moved(w)).toBe('translate(25px, 20px)')
  })

  it('stops at the edges of the window in a page enlarged by a zoom', async () => {
    const w = open()
    Object.defineProperty(w.get('.card').element, 'currentCSSZoom', { value: 2 })
    await down(w)
    // 200 px and 400 px of the window are left on the right and below: half as many pixels of the page
    await move(w, 9000, 9000)
    expect(moved(w)).toBe('translate(100px, 200px)')
    vi.stubGlobal('innerWidth', 900)
    window.dispatchEvent(new Event('resize'))
    await w.vm.$nextTick()
    expect(moved(w)).toBe('translate(50px, 200px)')
  })

  it.each(['button', 'a', '.owner i'])('leaves the press on a control of the band (%s) to it', async (control) => {
    const w = open()
    await down(w, `.band ${control}`)
    expect(w.get('.card').classes()).not.toContain('dragging')
  })

  it('ignores the other buttons of the mouse', async () => {
    const w = open()
    await down(w, '.band', { button: 2 })
    expect(w.get('.card').classes()).not.toContain('dragging')
  })

  it('does not move a card docked in its page', async () => {
    const w = open({ floating: false })
    await down(w)
    await move(w, 650, 150)
    expect(w.get('.card').classes()).not.toContain('dragging')
    expect(moved(w)).toBe('')
  })
})
