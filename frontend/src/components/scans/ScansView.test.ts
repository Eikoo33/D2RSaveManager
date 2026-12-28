/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import { api, ApiError, type CharacterInfo, type Status } from '../../api'
import { config } from '../../config'
import { newScans, scans } from '../../scans'
import { SCAN_SETTINGS, scanPage, scanRun, scanStatus } from '../../scans.fixture'
import { store } from '../../store'
import ScansView from './ScansView.vue'

enableAutoUnmount(afterEach)

let read: MockInstance<typeof api.scans>
let characters: MockInstance<typeof api.characters>
let stashes: MockInstance<typeof api.stashes>

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] })
  localStorage.clear()
  Object.assign(scans, newScans())
  store.status = scanStatus()
  store.toasts.splice(0)
  store.revision = 0
  read = vi.spyOn(api, 'scans').mockResolvedValue(scanPage([scanRun(7), scanRun(6)]))
  characters = vi.spyOn(api, 'characters').mockResolvedValue([{ id: '/Azula' } as CharacterInfo])
  stashes = vi.spyOn(api, 'stashes').mockResolvedValue([])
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
/** pages of the history read, without the reading of the last scan alone */
const pages = () => read.mock.calls.filter(([, size]) => size !== 1)
const toasts = () => store.toasts.map((t) => [t.kind, t.text])

/** one period of the periodic reading */
async function fiveSeconds() {
  vi.advanceTimersByTime(5000)
  await flushPromises()
}

describe('page of the Scans tab', () => {
  it('shows the state of the scan above its history, then the settings in a window on their right', async () => {
    const w = await view()
    expect(pages()).toEqual([[0, 20, false]])
    expect(w.findAll('.settings-page > .settings-grid > .window > h2').map((title) => title.text())).toEqual([
      'Scans of the saves',
      'Settings',
    ])
    const blocks = w.findAll('.scan, .intro, .list-title, .filter, .columns, li.history-row, .pager, form')
    expect(blocks.map((e) => e.classes()[0])).toEqual([
      'scan',
      'intro',
      'section-title',
      'filter',
      'columns',
      'history-row',
      'history-row',
      'pager',
      'form',
    ])
  })

  it('scrolls the list of the scans alone: the state, the title and the pager stay visible', async () => {
    const w = await view()
    const body = w.get('.window:not(.settings) > .window-body')
    expect(body.findAll('li.history-row')).toHaveLength(2)
    expect(body.find('.scan, .intro, .list-title, .filter, .columns, .pager').exists()).toBe(false)
    expect(w.find('.window:not(.settings) > .window-foot').exists()).toBe(true)
  })

  it('is translated into French', async () => {
    store.status = scanStatus({ language: 'fr' })
    expect((await view()).findAll('h2').map((title) => title.text())).toEqual(['Scans des sauvegardes', 'Paramétrage'])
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
    expect(pages().at(-1)).toEqual([1, 20, false])
    await w.get('button.scan-now').trigger('click')
    await flushPromises()
    expect(store.revision).toBe(1)
    expect(pages().at(-1)).toEqual([0, 20, false])
    expect(toasts()).toEqual([['info', 'Scan done']])
  })
})

describe('refresh of the history', () => {
  it('keeps the real last scan in the state while the history hides the unchanged scans', async () => {
    const lastAt = (hour: number) => scanRun(9, { startedAt: new Date(2026, 11, 8, hour).toISOString() })
    let last = lastAt(9)
    read.mockImplementation(async (_page, size) => scanPage(size === 1 ? [last] : []))
    const w = await view()
    await w.get('.filter input').setValue(true)
    await flushPromises()
    expect(w.get('.scan .last').text()).toContain('09:00 AM')
    last = lastAt(10)
    await fiveSeconds()
    expect(pages().at(-1)).toEqual([0, 20, true])
    expect(read.mock.calls.filter(([, size]) => size === 1)).toEqual([
      [0, 1],
      [0, 1],
    ])
    expect(w.get('.scan .last').text()).toContain('10:00 AM')
  })

  it('reads the history every 5 s, without an error when the server is stopped, and stops on unmount', async () => {
    const w = await view()
    expect(pages()).toHaveLength(1)
    await w.get('input.num').setValue('40')
    read.mockResolvedValue(scanPage([scanRun(8)]))
    await fiveSeconds()
    expect(pages()).toHaveLength(2)
    expect(w.findAll('li.history-row')).toHaveLength(1)
    read.mockRejectedValue(new ApiError(0, 'OFFLINE', 'offline'))
    await fiveSeconds()
    expect(pages()).toHaveLength(3)
    expect(toasts()).toEqual([])
    expect(w.findAll('li.history-row')).toHaveLength(1)
    // the refresh does not touch the form
    expect(numbers(w)).toEqual(['40', '3'])
    w.unmount()
    vi.advanceTimersByTime(20000)
    expect(pages()).toHaveLength(3)
  })

  it('reads the owners to open on opening and when the saves change, not every 5 s', async () => {
    await view()
    expect(scans.owners).toEqual({ '/Azula': 'character' })
    await fiveSeconds()
    expect(characters).toHaveBeenCalledTimes(1)
    expect(stashes).toHaveBeenCalledTimes(1)
    characters.mockResolvedValue([])
    store.revision++
    await flushPromises()
    expect(characters).toHaveBeenCalledTimes(2)
    expect(stashes).toHaveBeenCalledTimes(2)
    expect(scans.owners).toEqual({})
  })

  it('stops when the tab is hidden and starts again at once when it comes back', async () => {
    const Host = {
      components: { ScansView },
      data: () => ({ show: true }),
      template: '<KeepAlive><ScansView v-if="show" /></KeepAlive>',
    }
    const host = mount(Host)
    await flushPromises()
    expect(pages()).toHaveLength(1)
    const vm = host.vm as unknown as { show: boolean }
    vm.show = false
    await flushPromises()
    vi.advanceTimersByTime(20000)
    expect(pages()).toHaveLength(1)
    vm.show = true
    await flushPromises()
    expect(pages()).toHaveLength(2)
    vi.advanceTimersByTime(5000)
    expect(pages()).toHaveLength(3)
    host.unmount()
    vi.advanceTimersByTime(20000)
    expect(pages()).toHaveLength(3)
  })
})
