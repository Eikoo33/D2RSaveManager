import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, useTemplateRef } from 'vue'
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

  it('does nothing in an ordinary browser, where the page has the height of its content', () => {
    showView({ name: 'card', itemId: 'unique:1', pinned: false })
    const { w, grow } = open()
    grow(300)
    expect(fakeShell).toEqual({
      stopped: false,
      open: true,
      content: 'panel',
      cards: [{ itemId: 'unique:1', pinned: false }],
    })
    w.unmount()
  })
})
