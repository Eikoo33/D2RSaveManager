/** @module-tag component */
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent } from 'vue'
import { usePolling } from './polling'

let load = vi.fn<() => Promise<void>>()
let refresh = vi.fn<() => Promise<void>>()

const Polled = defineComponent({
  setup() {
    usePolling(load, refresh)
    return {}
  },
  template: '<div />',
})
const Host = defineComponent({
  components: { Polled },
  data: () => ({ show: true }),
  template: '<KeepAlive><Polled v-if="show" /></KeepAlive>',
})

describe('usePolling', () => {
  beforeEach(() => {
    vi.useFakeTimers()
    load = vi.fn(() => Promise.resolve())
    refresh = vi.fn(() => Promise.resolve())
  })
  afterEach(() => vi.useRealTimers())

  it('loads on mount, then refreshes every 5 seconds', async () => {
    const w = mount(Polled)
    await flushPromises()
    expect(load).toHaveBeenCalledTimes(1)
    expect(refresh).not.toHaveBeenCalled()
    vi.advanceTimersByTime(4999)
    expect(refresh).not.toHaveBeenCalled()
    vi.advanceTimersByTime(1)
    expect(refresh).toHaveBeenCalledTimes(1)
    vi.advanceTimersByTime(10000)
    expect(refresh).toHaveBeenCalledTimes(3)
    expect(load).toHaveBeenCalledTimes(1)
    w.unmount()
  })

  it('does not refresh as long as the first loading is not finished', async () => {
    let done = () => {}
    load = vi.fn(() => new Promise<void>((resolve) => (done = resolve)))
    const w = mount(Polled)
    await flushPromises()
    vi.advanceTimersByTime(20000)
    expect(refresh).not.toHaveBeenCalled()
    done()
    await flushPromises()
    vi.advanceTimersByTime(5000)
    expect(refresh).toHaveBeenCalledTimes(1)
    w.unmount()
  })

  it('stops when the component disappears', async () => {
    const w = mount(Polled)
    await flushPromises()
    vi.advanceTimersByTime(5000)
    expect(refresh).toHaveBeenCalledTimes(1)
    w.unmount()
    vi.advanceTimersByTime(20000)
    expect(refresh).toHaveBeenCalledTimes(1)
  })

  it('stops when the component is deactivated and refreshes at once when it comes back', async () => {
    const host = mount(Host)
    await flushPromises()
    expect(load).toHaveBeenCalledTimes(1)
    expect(refresh).not.toHaveBeenCalled()
    await host.setData({ show: false })
    vi.advanceTimersByTime(20000)
    expect(refresh).not.toHaveBeenCalled()
    await host.setData({ show: true })
    expect(refresh).toHaveBeenCalledTimes(1)
    vi.advanceTimersByTime(5000)
    expect(refresh).toHaveBeenCalledTimes(2)
    expect(load).toHaveBeenCalledTimes(1)
    host.unmount()
    vi.advanceTimersByTime(20000)
    expect(refresh).toHaveBeenCalledTimes(2)
  })

  it('keeps a single timer when the component comes back after being deactivated during the loading', async () => {
    let done = () => {}
    load = vi.fn(() => new Promise<void>((resolve) => (done = resolve)))
    const host = mount(Host)
    await flushPromises()
    await host.setData({ show: false })
    done()
    await flushPromises()
    await host.setData({ show: true })
    expect(refresh).toHaveBeenCalledTimes(1)
    vi.advanceTimersByTime(5000)
    expect(refresh).toHaveBeenCalledTimes(2)
    host.unmount()
  })
})
