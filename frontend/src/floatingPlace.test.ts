/** @module-tag unit */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { floatingPlace, measureFloating, raisedPlace } from './floatingPlace'

const box = (left: number, top: number, width: number, height: number) => new DOMRect(left, top, width, height)

/** card of 300 × 400 px in a room of 1000 × 700 px whose corner is (20, 50), beside a grid of 200 px */
const open = (over = {}) =>
  floatingPlace({
    anchor: box(400, 120, 200, 200),
    card: { width: 300, height: 400 },
    room: box(20, 50, 1000, 700),
    gap: 10,
    ...over,
  })

describe('opening place of a floating card beside its anchor', () => {
  it('opens on the right of the anchor, level with its top', () => {
    expect(open()).toEqual({ left: '610px', top: '120px' })
  })

  it('still opens on the right when the card just touches the edge of the room', () => {
    expect(open({ anchor: box(510, 120, 200, 200) }).left).toBe('720px')
  })

  it('opens on the left of the anchor when the right is too narrow', () => {
    expect(open({ anchor: box(511, 120, 200, 200) }).left).toBe('201px')
  })

  it.each([
    ['anchor as wide as the room', box(20, 120, 1000, 200), '20px'],
    ['anchor scrolled out on the left', box(-500, 120, 200, 200), '20px'],
    ['anchor scrolled out on the right', box(1400, 120, 200, 200), '720px'],
  ])('stays between the sides of the room: %s', (_, anchor, left) => {
    expect(open({ anchor }).left).toBe(left)
  })

  it('shows the left edge of a card wider than the room', () => {
    expect(open({ card: { width: 1200, height: 400 } }).left).toBe('20px')
  })

  it('moves up when it would pass the bottom of the room', () => {
    expect(open({ anchor: box(400, 600, 200, 200) }).top).toBe('350px')
  })

  it.each([
    ['the top of the room', undefined, '50px'],
    ['the ceiling', 240, '240px'],
    ['the top of the room when the ceiling is higher', 30, '50px'],
  ])('never opens above %s', (_, ceiling, top) => {
    expect(open({ anchor: box(400, 10, 200, 20), ceiling }).top).toBe(top)
  })

  it.each([
    ['the top of the room', undefined, '50px'],
    ['the ceiling', 240, '240px'],
  ])('starts a card too high for the room at %s and lets it pass the bottom', (_, ceiling, top) => {
    expect(open({ card: { width: 300, height: 900 }, ceiling }).top).toBe(top)
  })
})

describe('opening place of a floating card above a window', () => {
  /** the same card, above a window whose top leaves it down to 600 px; its anchor is a tile of this window */
  const above = (over = {}) => open({ anchor: box(400, 660, 220, 60), floor: 600, ...over })

  it('opens level with the left of its anchor, its bottom on the floor', () => {
    expect(above()).toEqual({ left: '400px', top: '200px', maxHeight: '550px' })
  })

  it.each([
    ['right', 900, '720px'],
    ['left', -80, '20px'],
  ])('stays in the room when its anchor passes the %s', (_, left, expected) => {
    expect(above({ anchor: box(left, 660, 220, 60) }).left).toBe(expected)
  })

  it('is no higher than the space between the ceiling and the floor', () => {
    const place = above({ card: { width: 300, height: 900 }, ceiling: 90 })
    expect(place).toEqual({ left: '400px', top: '90px', maxHeight: '510px' })
  })

  it('stops at the bottom of the room when the floor is lower', () => {
    expect(above({ floor: 800 })).toEqual({ left: '400px', top: '350px', maxHeight: '700px' })
  })

  it('leaves the place of another card, without passing the floor', () => {
    expect(above({ taken: [above()] })).toEqual({ left: '424px', top: '176px', maxHeight: '550px' })
  })
})

describe('opening place of a floating card whose place is taken', () => {
  const RIGHT = { left: '610px', top: '120px' }

  it('opens 24 px further down and right, so that the band of the card under it stays in view', () => {
    expect(open({ taken: [RIGHT] })).toEqual({ left: '634px', top: '144px' })
  })

  it('goes on until a free place, whatever the order of the cards', () => {
    expect(open({ taken: [{ left: '634px', top: '144px' }, RIGHT] })).toEqual({ left: '658px', top: '168px' })
  })

  it('counts two places less than a pixel apart as the same', () => {
    expect(open({ taken: [{ left: '610.4px', top: '119.8px' }] })).toEqual({ left: '634px', top: '144px' })
  })

  it.each([
    ['only level with it', { left: '300px', top: '120px' }],
    ['only above it', { left: '610px', top: '60px' }],
  ])('keeps its place beside a card that is %s', (_, other) => {
    expect(open({ taken: [other] })).toEqual(RIGHT)
  })

  it('goes left and up where the room ends on the right and at the bottom', () => {
    const corner = { anchor: box(510, 600, 200, 200) }
    expect(open(corner)).toEqual({ left: '720px', top: '350px' })
    expect(open({ ...corner, taken: [open(corner)] })).toEqual({ left: '696px', top: '326px' })
  })

  it('goes sideways only when it is as high as the room', () => {
    const high = { card: { width: 300, height: 900 } }
    expect(open({ ...high, taken: [open(high)] })).toEqual({ left: '634px', top: '50px' })
  })

  it('covers the other card when the room has no other place', () => {
    const full = { card: { width: 1200, height: 900 } }
    expect(open({ ...full, taken: [open(full)] })).toEqual({ left: '20px', top: '50px' })
  })
})

describe('measures of a floating card read in the page', () => {
  /** element that a browser would measure at this place of the window */
  function placed(parent: Element, left: number, top: number, width: number, height: number) {
    const el = parent.appendChild(document.createElement('div'))
    el.getBoundingClientRect = () => box(left, top, width, height)
    return el
  }
  /** sheet at (100, 50) in a window of 1000 × 700 px, with its bar, the anchor and the card */
  function sheet(zoom?: number) {
    const origin = placed(document.body, 100, 50, 800, 600)
    const card = placed(origin, 0, 0, 200, 300)
    if (zoom) Object.defineProperty(card, 'currentCSSZoom', { value: zoom })
    return { origin, card, anchor: placed(origin, 300, 250, 100, 60), bar: placed(origin, 100, 150, 800, 40) }
  }

  beforeEach(() => {
    vi.stubGlobal('innerWidth', 1000)
    vi.stubGlobal('innerHeight', 700)
  })
  afterEach(() => {
    vi.unstubAllGlobals()
    document.body.replaceChildren()
  })

  it('counts from the element that places the card, the ceiling being the top of the bar', () => {
    const { card, anchor, origin, bar } = sheet()
    expect(measureFloating(card, anchor, origin, bar)).toEqual({
      anchor: { left: 200, top: 200, right: 300, bottom: 260 },
      card: { width: 200, height: 300 },
      room: { left: -100, top: -50, right: 900, bottom: 650 },
      ceiling: 100,
    })
  })

  it('has no ceiling without a bar', () => {
    const { card, anchor, origin } = sheet()
    expect(measureFloating(card, anchor, origin).ceiling).toBeUndefined()
  })

  it('has a floor just above the window over which the card opens', () => {
    const { card, anchor, origin, bar } = sheet()
    const under = placed(origin, 100, 450, 800, 200)
    expect(measureFloating(card, anchor, origin, bar, under).floor).toBe(390)
    expect(measureFloating(card, anchor, origin, bar).floor).toBeUndefined()
    const zoomed = sheet(2)
    expect(measureFloating(zoomed.card, zoomed.anchor, zoomed.origin, zoomed.bar, under).floor).toBe(190)
  })

  it('takes the room where the card can be moved: what scrolls around it limits it', () => {
    const { card, anchor, origin } = sheet()
    origin.style.overflow = 'auto'
    expect(measureFloating(card, anchor, origin).room).toEqual({ left: 0, top: 0, right: 800, bottom: 600 })
  })

  it('counts inside the border of the element that places the card, and with what it has scrolled', () => {
    const { card, anchor, origin } = sheet()
    Object.defineProperties(origin, { clientLeft: { value: 4 }, clientTop: { value: 3 } })
    origin.scrollLeft = 20
    origin.scrollTop = 50
    expect(measureFloating(card, anchor, origin).anchor).toEqual({ left: 216, top: 247, right: 316, bottom: 307 })
  })

  it('counts the pixels of an enlarged page, as the move of the card does', () => {
    const { card, anchor, origin, bar } = sheet(2)
    const measures = measureFloating(card, anchor, origin, bar)
    expect(measures).toEqual({
      anchor: { left: 100, top: 100, right: 150, bottom: 130 },
      card: { width: 100, height: 150 },
      room: { left: -50, top: -25, right: 450, bottom: 325 },
      ceiling: 50,
    })
    // in the window: 100 + 160 × 2 = 420 px, that is the right of the anchor (400 px) and the enlarged gap
    expect(floatingPlace({ ...measures, gap: 10 })).toEqual({ left: '160px', top: '100px' })
  })
})

describe('place of an open card whose height changes', () => {
  const room = { left: 0, top: 20, right: 1000, bottom: 700 }
  const raised = (height: number, ceiling?: number) =>
    raisedPlace({ left: '150px', top: '450px' }, { card: { width: 300, height }, room, ceiling })

  it.each([
    ['stays while its bottom is in the room', 250, undefined, '450px'],
    ['goes up just enough to show its bottom', 300, undefined, '400px'],
    ['stops at the top of the room', 900, undefined, '20px'],
    ['stops at the ceiling', 900, 60, '60px'],
  ])('%s', (_, height, ceiling, top) => {
    expect(raised(height, ceiling)).toEqual({ left: '150px', top })
  })

  it('goes up from the floor, and takes the height that it leaves', () => {
    const measures = { card: { width: 300, height: 300 }, room, floor: 600 }
    expect(raisedPlace({ left: '150px', top: '450px' }, measures)).toEqual({
      left: '150px',
      top: '300px',
      maxHeight: '580px',
    })
  })
})
