/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type Status } from '../../api'
import { newScans, scans } from '../../scans'
import { scanPage, scanRun, scanStatus } from '../../scans.fixture'
import { store } from '../../store'
import ButtonIcon from '../common/ButtonIcon.vue'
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

const scanButton = (w: VueWrapper) => w.get('button.scan-now')
const toasts = () => store.toasts.map((t) => [t.kind, t.text])
const text = (e: { text(): string }) => e.text().replace(/\s+/g, ' ')

/** lines of the block on the last scan: date and trigger, result, next scan */
const lines = () => mount(ScanState).findAll('.state > p').map(text)

describe('state of the scan', () => {
  it('gives the last scan with its trigger, what it read, and the next automatic one', () => {
    scans.last = scanRun(1, { triggerType: 'SCHEDULED' })
    expect(lines()).toEqual([
      'Last scan: 12/07/2026, 03:04 PM Automatic',
      '3 characters · 1 stash · 1,234 items',
      'next automatic scan: 12/07/2026, 03:14 PM',
    ])
    const w = mount(ScanState)
    expect(w.get('.badge').classes()).toEqual(['badge', 'trigger-badge', 'scheduled'])
    expect(w.get('.scan').classes()).toEqual(['scan'])
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('tells the unreadable files first, in red, and marks the block', () => {
    scans.last = scanRun(1, { errorCount: 2 })
    expect(lines()[1]).toBe('⚠ 2 unreadable files · 3 characters · 1 stash · 1,234 items')
    const w = mount(ScanState)
    expect(w.get('.error-text').text()).toBe('⚠ 2 unreadable files')
    expect(w.get('.scan').classes()).toEqual(['scan', 'error'])
  })

  it('says what a scan does under the block, and what the button does', () => {
    const w = mount(ScanState)
    expect(w.get('.scan + .intro').text()).toBe(
      'A scan reads the saves and keeps them in memory; its summary is recorded in the scan history. '
        + 'Only the date and size of the files are read as long as nothing changes.',
    )
    expect(scanButton(w).text()).toBe('Scan now')
    expect(scanButton(w).getComponent(ButtonIcon).props('name')).toBe('refresh')
    expect(scanButton(w).classes()).toContain('primary')
    expect(w.get('.scan-now + .field-hint').text()).toBe('Reads the saves at once.')
  })

  it('is translated into French, the automatic scan being disabled', () => {
    store.status = scanStatus({ language: 'fr', nextScanAt: 0 })
    scans.last = scanRun(1, { errorCount: 1 })
    expect(lines()).toEqual([
      'Dernier scan : 07/12/2026 15:04 Manuel',
      '⚠ 1 fichier illisible · 3 personnages · 1 coffre · 1 234 objets',
      'scan automatique désactivé',
    ])
    const w = mount(ScanState)
    expect(w.get('.intro').text()).toBe(
      'Un scan lit les sauvegardes et les garde en mémoire ; son résumé est enregistré dans l\'historique des scans. '
        + 'Tant que rien ne change, seules la date et la taille des fichiers sont lues.',
    )
    expect(scanButton(w).text()).toBe('Scanner maintenant')
    expect(w.get('.scan-now + .field-hint').text()).toBe('Lit les sauvegardes tout de suite.')
  })

  it('tells the continuous scan while the game is running', () => {
    store.status = scanStatus({ liveScan: true })
    expect(lines().at(-1)).toBe('continuous scan: the game is running, saved files are picked up immediately')
  })

  it('takes the date and the trigger of the status until the history is read', () => {
    store.status = scanStatus({ lastScanTrigger: 'STARTUP' })
    expect(lines()).toEqual([
      'Last scan: 12/07/2026, 03:04 PM Startup',
      'next automatic scan: 12/07/2026, 03:14 PM',
    ])
  })

  it('gives no trigger while none is known', () => {
    store.status = scanStatus({ lastScanTrigger: null })
    expect(lines()[0]).toBe('Last scan: 12/07/2026, 03:04 PM')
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
    expect(toasts()).toEqual([['info', 'Scan done']])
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
