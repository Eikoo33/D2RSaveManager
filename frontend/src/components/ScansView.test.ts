import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import { api, ApiError, type Status } from '../api'
import { config } from '../config'
import { newScans, scans } from '../scans'
import { SCAN_SETTINGS, scanPage, scanRun, scanStatus } from '../scans.fixture'
import { store } from '../store'
import ScansView from './ScansView.vue'

enableAutoUnmount(afterEach)

let read: MockInstance<typeof api.scans>

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] })
  localStorage.clear()
  Object.assign(scans, newScans())
  store.status = scanStatus()
  store.toasts.splice(0)
  store.revision = 0
  read = vi.spyOn(api, 'scans').mockResolvedValue(scanPage([scanRun(7), scanRun(6)]))
  config.settings = SCAN_SETTINGS
  config.version = 4
  vi.spyOn(api, 'settings')
  vi.spyOn(api, 'status').mockImplementation(async () => store.status!)
})

afterEach(() => {
  vi.useRealTimers()
  // the form is filled from the kept configuration: the tab never reads the settings again
  expect(api.settings).not.toHaveBeenCalled()
})

async function view() {
  const w = mount(ScansView)
  await flushPromises()
  return w
}
type W = Awaited<ReturnType<typeof view>>

const numbers = (w: W) => w.findAll('input.num').map((i) => (i.element as HTMLInputElement).value)
const toasts = () => store.toasts.map((t) => [t.kind, t.text])

/** one period of the periodic reading */
async function fiveSeconds() {
  vi.advanceTimersByTime(5000)
  await flushPromises()
}

describe('page of the Scans tab', () => {
  it('shows the state of the scan, the settings, then the history with its pager, in one window', async () => {
    const w = await view()
    expect(read).toHaveBeenCalledExactlyOnceWith(0, 20)
    expect(w.get('h2').text()).toBe('Scans of the saves')
    expect(w.findAll('.state-line, form, .list-title, li.run, .pager').map((e) => e.classes()[0])).toEqual([
      'state-line',
      'state-line',
      'form',
      'section-title',
      'run',
      'run',
      'pager',
    ])
  })

  it('is translated into French', async () => {
    store.status = scanStatus({ language: 'fr' })
    expect((await view()).get('h2').text()).toBe('Scans des sauvegardes')
  })

  it('shows the error of reading the history on opening', async () => {
    read.mockRejectedValue(new Error('History unreadable'))
    const w = await view()
    expect(toasts()).toEqual([['error', 'History unreadable']])
    expect(numbers(w)).toEqual(['15', '3'])
  })

  it('goes back to the first page of the history after an immediate scan', async () => {
    vi.spyOn(api, 'rescan').mockResolvedValue({} as Status)
    read.mockResolvedValue(scanPage([scanRun(1)], 45))
    const w = await view()
    await w.get('.pager button[title="Next page"]').trigger('click')
    await flushPromises()
    expect(read).toHaveBeenLastCalledWith(1, 20)
    await w.get('.actions button').trigger('click')
    await flushPromises()
    expect(store.revision).toBe(1)
    expect(read).toHaveBeenLastCalledWith(0, 20)
    expect(toasts()).toEqual([['info', 'Saves reloaded']])
  })
})

describe('refresh of the history', () => {
  it('reads the history every 5 s, without an error when the server is stopped, and stops on unmount', async () => {
    const w = await view()
    expect(read).toHaveBeenCalledTimes(1)
    await w.get('input.num').setValue('40')
    read.mockResolvedValue(scanPage([scanRun(8)]))
    await fiveSeconds()
    expect(read).toHaveBeenCalledTimes(2)
    expect(w.findAll('li.run')).toHaveLength(1)
    read.mockRejectedValue(new ApiError(0, 'OFFLINE', 'offline'))
    await fiveSeconds()
    expect(read).toHaveBeenCalledTimes(3)
    expect(toasts()).toEqual([])
    expect(w.findAll('li.run')).toHaveLength(1)
    // the refresh does not touch the form
    expect(numbers(w)).toEqual(['40', '3'])
    w.unmount()
    vi.advanceTimersByTime(20000)
    expect(read).toHaveBeenCalledTimes(3)
  })

  it('stops when the tab is hidden and starts again at once when it comes back', async () => {
    const Host = {
      components: { ScansView },
      data: () => ({ show: true }),
      template: '<KeepAlive><ScansView v-if="show" /></KeepAlive>',
    }
    const host = mount(Host)
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(1)
    const vm = host.vm as unknown as { show: boolean }
    vm.show = false
    await flushPromises()
    vi.advanceTimersByTime(20000)
    expect(read).toHaveBeenCalledTimes(1)
    vm.show = true
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
    vi.advanceTimersByTime(5000)
    expect(read).toHaveBeenCalledTimes(3)
    host.unmount()
    vi.advanceTimersByTime(20000)
    expect(read).toHaveBeenCalledTimes(3)
  })
})
