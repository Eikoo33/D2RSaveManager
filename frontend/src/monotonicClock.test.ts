import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick } from 'vue'
import { monotonic } from './monotonicClock.fixture'

/** A button inside a block: both listen to the click, as a row and its button do. */
const Nested = defineComponent({
  emits: ['inner', 'outer'],
  setup: (_, { emit }) => () =>
    h('div', { onClick: () => emit('outer') }, [h('button', { onClick: () => emit('inner') })]),
})

/** The part of the wrapper of the button that a test clicks with. */
type Button = { element: HTMLButtonElement; trigger: (event: string) => Promise<void> }

/** The clock of the machine, which a test sets back. */
let machine = 0

/** Mounts `Nested`, sets the clock of the machine back, then clicks: the listeners that heard the click. */
async function heardAfterStepBack(now: () => number, click: (button: Button) => unknown) {
  machine = 10_000
  vi.spyOn(Date, 'now').mockImplementation(now)
  const w = mount(Nested)
  // Vue keeps the time of a mount until the next microtask
  await nextTick()
  machine -= 700
  await click(w.get('button'))
  return Object.keys(w.emitted()).filter((name) => name !== 'click')
}

const trigger = (button: Button) => button.trigger('click')
const native = (button: Button) => button.element.click()

describe('a clock set back between a mount and a click', { tags: ['component'] }, () => {
  it('loses the click when nothing guards the clock', async () => {
    expect(await heardAfterStepBack(() => machine, trigger)).toEqual([])
    expect(await heardAfterStepBack(() => machine, native)).toEqual(['inner'])
  })

  it('loses no click with the guard', async () => {
    expect(await heardAfterStepBack(monotonic(() => machine), trigger)).toEqual(['inner', 'outer'])
    expect(await heardAfterStepBack(monotonic(() => machine), native)).toEqual(['inner', 'outer'])
  })
})

describe('the guarded clock', { tags: ['unit'] }, () => {
  /** Sets the clock of the machine to `time` and gives what the guarded clock answers. */
  function guardedReader() {
    const now = monotonic(() => machine)
    return (time: number) => {
      machine = time
      return now()
    }
  }

  it('gives the time of the machine as long as it moves forward', () => {
    const read = guardedReader()
    expect([read(100), read(100), read(130)]).toEqual([100, 100, 130])
  })

  it('moves one millisecond forward on a step back, then follows the machine again', () => {
    const read = guardedReader()
    expect([read(1000), read(300), read(300), read(350), read(200), read(210)]).toEqual([
      1000, 1001, 1001, 1051, 1052, 1062,
    ])
  })

  it('is installed in every test file by the set-up of Vitest', () => {
    expect(String(Date.now)).not.toContain('[native code]')
  })

  describe('with the fake timers', () => {
    afterEach(() => vi.useRealTimers())

    it.each([
      ['every timer', () => vi.useFakeTimers()],
      ['the date alone', () => vi.useFakeTimers({ toFake: ['Date'] })],
      ['no timer', () => {}],
    ])('lets a test choose any time, even an earlier one: %s faked', (_, fake) => {
      const guarded = Date.now
      const before = Date.now()
      fake()
      vi.setSystemTime(5000)
      expect(Date.now()).toBe(5000)
      vi.setSystemTime(1000)
      expect(Date.now()).toBe(1000)

      vi.useRealTimers()
      expect(Date.now).toBe(guarded)
      expect(Date.now()).toBeGreaterThanOrEqual(before)
    })

    it('starts the fake clock at the guarded time and moves it with the timers', () => {
      vi.spyOn(Date, 'now').mockReturnValue(7000)
      vi.useFakeTimers()
      expect(Date.now()).toBe(7000)
      vi.advanceTimersByTime(250)
      expect(Date.now()).toBe(7250)
    })
  })
})
