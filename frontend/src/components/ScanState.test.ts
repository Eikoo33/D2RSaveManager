import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type Status } from '../api'
import { newScans, scans } from '../scans'
import { scanPage, scanStatus } from '../scans.fixture'
import { store } from '../store'
import ScanState from './ScanState.vue'

enableAutoUnmount(afterEach)

beforeEach(() => {
  localStorage.clear()
  Object.assign(scans, newScans())
  store.status = scanStatus()
  store.toasts.splice(0)
  store.revision = 0
  vi.spyOn(api, 'status').mockImplementation(async () => store.status!)
  vi.spyOn(api, 'scans').mockResolvedValue(scanPage([]))
})

const lines = () =>
  mount(ScanState)
    .findAll('.state-line')
    .map((s) => s.text())

const scanButton = (w: VueWrapper) => w.get('button.scan-now')
const toasts = () => store.toasts.map((t) => [t.kind, t.text])

describe('state of the scan', () => {
  it('gives the last scan and the next automatic one, after what a scan does', () => {
    expect(mount(ScanState).get('.intro').text()).toBe(
      'A scan reads the saves and keeps them in memory; its summary is recorded in the scan history. '
        + 'Only the date and size of the files are read as long as nothing changes.',
    )
    expect(scanButton(mount(ScanState)).text()).toBe('Scan now')
    expect(lines()).toEqual(['Last scan: 12/07/2026, 03:04 PM', 'next automatic scan: 12/07/2026, 03:14 PM'])
  })

  it('is translated into French, the automatic scan being disabled', () => {
    store.status = scanStatus({ language: 'fr', nextScanAt: 0 })
    expect(mount(ScanState).get('.intro').text()).toBe(
      'Un scan lit les sauvegardes et les garde en mémoire ; son résumé est enregistré dans l\'historique des scans. '
        + 'Tant que rien ne change, seules la date et la taille des fichiers sont lues.',
    )
    expect(scanButton(mount(ScanState)).text()).toBe('Scanner maintenant')
    expect(lines()).toEqual(['Dernier scan : 07/12/2026 15:04', 'scan automatique désactivé'])
  })

  it('tells the continuous scan while the game is running', () => {
    store.status = scanStatus({ liveScan: true })
    expect(lines()).toEqual([
      'Last scan: 12/07/2026, 03:04 PM',
      'continuous scan: the game is running, saved files are picked up immediately',
    ])
  })

  it('shows no state until the status is known', () => {
    store.status = null
    expect(lines()).toEqual([])
  })
})

describe('immediate scan', () => {
  it('disables its button while the saves are read, then says it is done', async () => {
    let resolve!: () => void
    const rescan = vi.spyOn(api, 'rescan').mockReturnValue(new Promise((r) => (resolve = () => r({} as Status))))
    const w = mount(ScanState)
    await scanButton(w).trigger('click')
    expect(rescan).toHaveBeenCalledTimes(1)
    expect(scanButton(w).attributes('disabled')).toBe('')
    expect(toasts()).toEqual([])
    resolve()
    await flushPromises()
    expect(store.revision).toBe(1)
    expect(toasts()).toEqual([['info', 'Saves reloaded']])
    expect(scanButton(w).attributes('disabled')).toBeUndefined()
  })

  it('shows its error and enables the button again', async () => {
    vi.spyOn(api, 'rescan').mockRejectedValue(new Error('Game locked'))
    const w = mount(ScanState)
    await scanButton(w).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Game locked']])
    expect(store.revision).toBe(0)
    expect(scanButton(w).attributes('disabled')).toBeUndefined()
  })
})
