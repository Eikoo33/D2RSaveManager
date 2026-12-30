/** @module-tag component */
import { enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import { stubIntersectionObserver } from '../../../intersectionObserver.fixture'
import GrowingRows from './GrowingRows.vue'

enableAutoUnmount(afterEach)

let end: ReturnType<typeof stubIntersectionObserver>
beforeEach(() => (end = stubIntersectionObserver()))
afterEach(() => vi.unstubAllGlobals())

const numbers = (length: number) => Array.from({ length }, (_, i) => i)
const open = (length: number) =>
  mount(GrowingRows<number>, {
    props: { rows: numbers(length) },
    slots: { default: ({ shown }: { shown: number[] }) => shown.join(' ') },
  })
type List = ReturnType<typeof open>
const shown = (w: List) => w.text().split(' ').filter(Boolean).map(Number)
/** the end of the rows drawn comes near the part in view, or leaves it */
async function reach(isIntersecting = true) {
  end.seen(isIntersecting)
  await nextTick()
}

describe('rows of a long list', () => {
  it('are the first ones, then more each time their end comes near', async () => {
    const w = open(50)
    await nextTick()
    expect(shown(w)).toEqual(numbers(20))
    await reach()
    expect(shown(w)).toEqual(numbers(40))
    // the end can still be near: it is looked at again after each growth
    await reach()
    expect(shown(w)).toEqual(numbers(50))
  })

  it('stay as they are while their end is far', async () => {
    const w = open(50)
    await nextTick()
    await reach(false)
    expect(shown(w)).toHaveLength(20)
  })

  it.each([0, 20])('are all there at once when there are %i, without anything after them', async (length) => {
    const w = open(length)
    await nextTick()
    expect(shown(w)).toHaveLength(length)
    expect(w.find('li').exists()).toBe(false)
    expect(end.observers()).toBe(0)
  })

  it('have an end that a screen reader does not read, gone with the last row', async () => {
    const w = open(30)
    await nextTick()
    expect(w.get('li').attributes('aria-hidden')).toBe('true')
    await reach()
    expect(w.find('li').exists()).toBe(false)
    expect(end.observers()).toBe(0)
  })

  it('keep their number when the list is read again', async () => {
    const w = open(50)
    await nextTick()
    await reach()
    await w.setProps({ rows: numbers(100).map((n) => n + 1000) })
    expect(shown(w)).toHaveLength(40)
    expect(shown(w)[0]).toBe(1000)
  })

  it('are no longer watched once the list has closed', async () => {
    const w = open(50)
    await nextTick()
    expect(end.observers()).toBe(1)
    w.unmount()
    expect(end.observers()).toBe(0)
  })
})
