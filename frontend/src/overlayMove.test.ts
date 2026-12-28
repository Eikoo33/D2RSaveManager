/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api } from './api'
import OverlayCard from './components/overlay/OverlayCard.vue'

/** Card of the overlay moved by its head: the page tells the distances, its window moves. */

enableAutoUnmount(afterEach)

let posted: unknown[]
let w: ReturnType<typeof openCard>

const openCard = () =>
  mount(OverlayCard, { props: { itemId: 'unique:248', copyId: '1', pinned: false }, attachTo: document.body })
const head = () => w.get<HTMLElement>('.overlay-head')

/** press at the point (900, 100) of the screen */
const press = (selector = '.overlay-head h2', over = {}) =>
  w.get(selector).trigger('pointerdown', { button: 0, pointerId: 7, screenX: 900, screenY: 100, ...over })
/** the pointer goes to a point of the screen; its place in the window does not change, since the window follows it */
const pointAt = (screenX: number, screenY: number) =>
  head().trigger('pointermove', { pointerId: 7, screenX, screenY, clientX: 40, clientY: 20 })

beforeEach(() => {
  posted = []
  vi.stubGlobal('ipc', { postMessage: (message: string) => posted.push(JSON.parse(message)) })
  // the head has its title while the item is awaited
  vi.spyOn(api, 'items').mockReturnValue(new Promise(() => {}))
  w = openCard()
})
afterEach(() => vi.unstubAllGlobals())

describe('card of the overlay moved by its head', () => {
  it('shows by its head that it can be moved', () => {
    expect(head().classes()).toContain('grip')
  })

  it('is grabbed at the press, then gives the distance from that point, whole and in both directions', async () => {
    await press()
    expect(posted).toEqual([{ type: 'grabCard' }])
    await pointAt(912.4, 130.6)
    await pointAt(850, 95)
    expect(posted.slice(1)).toEqual([
      { type: 'moveCard', x: 12, y: 31 },
      { type: 'moveCard', x: -50, y: -5 },
    ])
  })

  // the window that moves under a still pointer makes the browser tell a move too
  it('says nothing when the distance has not changed', async () => {
    await press()
    await pointAt(900.2, 99.8)
    await pointAt(901, 100)
    await pointAt(901.3, 100.1)
    await pointAt(901, 102)
    await pointAt(900, 100)
    expect(posted.slice(1)).toEqual([
      { type: 'moveCard', x: 1, y: 0 },
      { type: 'moveCard', x: 1, y: 2 },
      { type: 'moveCard', x: 0, y: 0 },
    ])
  })

  it('keeps the pointer when it leaves the head', async () => {
    const capture = vi.spyOn(head().element, 'setPointerCapture')
    await press()
    expect(capture.mock.calls).toEqual([[7]])
  })

  it.each(['pointerup', 'pointercancel', 'lostpointercapture'])('stops on %s, without a message', async (end) => {
    await press()
    await head().trigger(end, { pointerId: 7 })
    await pointAt(950, 150)
    expect(posted).toEqual([{ type: 'grabCard' }])
  })

  it('starts each move from its own press', async () => {
    await press()
    await pointAt(910, 100)
    await head().trigger('pointerup', { pointerId: 7 })
    await press('.overlay-head h2', { screenX: 910 })
    await pointAt(915, 100)
    expect(posted.slice(2)).toEqual([{ type: 'grabCard' }, { type: 'moveCard', x: 5, y: 0 }])
  })

  it('does not follow a pointer that has not pressed the head', async () => {
    await pointAt(950, 150)
    expect(posted).toEqual([])
  })

  it.each([
    ['a button of the head', '.overlay-head .close', {}],
    ['the drawing of a button', '.overlay-head .pin svg', {}],
    ['the content of the card', '.overlay-content p', {}],
    ['the right button of the mouse', '.overlay-head h2', { button: 2 }],
  ])('is not grabbed by %s', async (_, selector, over) => {
    await press(selector, over)
    await pointAt(950, 150)
    expect(posted).toEqual([])
  })
})
