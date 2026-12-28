/** @module-tag component */
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick, ref, useTemplateRef } from 'vue'
import { fakeShell, showView } from './overlayFakeShell'
import { usePostedHeight } from './overlayHeight'
import { stubResizeObserver } from './resizeObserver.fixture'

/** surface of the overlay whose height is posted */
const Surface = defineComponent({
  setup() {
    usePostedHeight(useTemplateRef<HTMLElement>('surface'))
    return () => h('section', { ref: 'surface' })
  },
})

/** a surface shown in a window of the overlay, or in an ordinary browser (`postMessage` undefined) */
function open(postMessage?: (message: string) => void) {
  vi.stubGlobal('ipc', postMessage && { postMessage })
  const { resized, isObserved } = stubResizeObserver()
  const w = mount(Surface, { attachTo: document.body })
  const grow = (height: number) => {
    vi.spyOn(w.element, 'getBoundingClientRect').mockReturnValue({ height } as DOMRect)
    resized(w.element)
  }
  return { w, grow, isObserved }
}

afterEach(() => {
  vi.unstubAllGlobals()
  showView({ name: 'band' })
})

describe('height of a surface of the overlay', () => {
  it('is posted to the window at each change, in whole pixels that hide nothing', () => {
    const postMessage = vi.fn()
    const { w, grow } = open(postMessage)
    grow(300)
    grow(412.2)
    grow(412.7)
    expect(postMessage.mock.calls).toEqual([
      ['{"type":"contentHeight","height":300}'],
      ['{"type":"contentHeight","height":413}'],
    ])
    w.unmount()
  })

  it('is not posted while it is 0, which the window refuses', () => {
    const postMessage = vi.fn()
    const { w, grow } = open(postMessage)
    grow(0)
    expect(postMessage).not.toHaveBeenCalled()
    w.unmount()
  })

  it('is no longer watched once the surface is closed', () => {
    const { w, isObserved } = open(vi.fn())
    const surface = w.element
    expect(isObserved(surface)).toBe(true)
    w.unmount()
    expect(isObserved(surface)).toBe(false)
  })

  /** a surface that its window may cap, with a content that shows later, inside a part that scrolls */
  function openCapped(whole: number, shown: number) {
    const postMessage = vi.fn()
    vi.stubGlobal('ipc', { postMessage })
    const { resized, isObserved } = stubResizeObserver()
    const hasContent = ref(false)
    const Capped = defineComponent({
      setup() {
        usePostedHeight(useTemplateRef<HTMLElement>('surface'), [useTemplateRef<HTMLElement>('content')])
        return () => h('section', { ref: 'surface' }, h('div', hasContent.value ? [h('p', { ref: 'content' })] : []))
      },
    })
    const w = mount(Capped, { attachTo: document.body })
    const surface = w.element as HTMLElement
    const part = surface.querySelector('div')!
    const size = { whole, shown }
    vi.spyOn(surface, 'getBoundingClientRect').mockImplementation(() => {
      const isWhole = surface.style.maxHeight === 'none'
      // nothing is left to scroll in the whole surface: the browser puts its parts back at their top
      if (isWhole) part.scrollTop = 0
      return { height: isWhole ? size.whole : size.shown } as DOMRect
    })
    return { w, surface, part, size, hasContent, postMessage, resized, isObserved }
  }

  it('is the whole one when the window cuts it, and leaves the surface as it was', () => {
    const { w, surface, postMessage, resized } = openCapped(900, 400)
    resized(surface)
    expect(postMessage.mock.calls).toEqual([['{"type":"contentHeight","height":900}']])
    expect(surface.style.maxHeight).toBe('')
    w.unmount()
  })

  it('follows a content that grows while the window keeps the size of the surface, and keeps its scroll', async () => {
    const { w, part, size, hasContent, postMessage, resized, isObserved } = openCapped(500, 400)
    hasContent.value = true
    await nextTick()
    part.scrollTop = 30
    resized(part.firstElementChild!)
    size.whole = 640
    resized(part.firstElementChild!)
    expect(postMessage.mock.calls).toEqual([
      ['{"type":"contentHeight","height":500}'],
      ['{"type":"contentHeight","height":640}'],
    ])
    expect(part.scrollTop).toBe(30)
    const content = part.firstElementChild!
    hasContent.value = false
    await nextTick()
    w.unmount()
    expect(isObserved(content)).toBe(false)
  })

  it('does nothing in an ordinary browser, where the page has the height of its content', () => {
    showView({ name: 'card', itemId: 'unique:1', pinned: false })
    const { w, grow } = open()
    grow(300)
    expect(fakeShell).toEqual({
      stopped: false,
      open: true,
      content: 'panel',
      cards: [{ itemId: 'unique:1', pinned: false }],
      copies: null,
    })
    w.unmount()
  })
})
