import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type BackupOverview, type Settings, type Status } from '../api'
import { config } from '../config'
import { newScans, scans } from '../scans'
import { SCAN_SETTINGS, scanPage, scanStatus } from '../scans.fixture'
import { store } from '../store'
import ScanSettings from './ScanSettings.vue'

enableAutoUnmount(afterEach)

beforeEach(() => {
  localStorage.clear()
  Object.assign(scans, newScans())
  store.status = scanStatus()
  store.toasts.splice(0)
  store.revision = 0
  config.settings = SCAN_SETTINGS
  config.version = 4
  vi.spyOn(api, 'settings')
  vi.spyOn(api, 'status').mockImplementation(async () => store.status!)
  vi.spyOn(api, 'scans').mockResolvedValue(scanPage([]))
})

afterEach(() => {
  // the form is filled from the kept configuration: it never reads the settings again
  expect(api.settings).not.toHaveBeenCalled()
})

const view = () => mount(ScanSettings)
type W = ReturnType<typeof view>

const numbers = (w: W) => w.findAll('input.num').map((i) => (i.element as HTMLInputElement).value)
const hints = (w: W) => w.findAll('.line small').map((s) => s.text())
const buttons = (w: W) => w.findAll('.actions button')
const toasts = () => store.toasts.map((t) => [t.kind, t.text])

describe('settings of the scan', () => {
  it('shows the interval of the automatic scan and that of the continuous scan, with their hints', () => {
    const w = view()
    expect(w.findAll('.line').map((l) => l.findAll('span').map((s) => s.text()))).toEqual([
      ['Automatic scan every', 'minutes'],
      ['Continuous scan while the game is running, every', 'seconds'],
    ])
    expect(hints(w)).toEqual([
      '0 = disabled; ⟳ reloads the saves at any time.',
      'A save written by the game is picked up immediately. 0 = disabled.',
    ])
    expect(numbers(w)).toEqual(['15', '3'])
    expect(buttons(w).map((b) => [b.text(), b.attributes('type'), b.attributes('disabled')])).toEqual([
      ['Scan now', 'button', undefined],
      ['Save', 'submit', undefined],
    ])
  })

  it('is translated into French', () => {
    store.status = scanStatus({ language: 'fr' })
    const w = view()
    expect(hints(w)[1]).toBe('Une sauvegarde écrite par le jeu est prise en compte aussitôt. 0 = désactivé.')
    expect(buttons(w).map((b) => b.text())).toEqual(['Scanner maintenant', 'Enregistrer'])
  })

  it('keeps the default settings until the configuration is read, then follows it', async () => {
    config.settings = null
    const w = view()
    expect(numbers(w)).toEqual(['10', '2'])
    expect(toasts()).toEqual([])
    config.settings = SCAN_SETTINGS
    await flushPromises()
    expect(numbers(w)).toEqual(['15', '3'])
  })

  it('keeps an entry in progress when other settings are saved, not when those of the scan change', async () => {
    const w = view()
    await w.get('input.num').setValue('40')
    config.settings = { ...SCAN_SETTINGS, logLevel: 'debug' }
    await flushPromises()
    expect(numbers(w)).toEqual(['40', '3'])
    config.settings = { ...SCAN_SETTINGS, liveScanSeconds: 8 }
    await flushPromises()
    expect(numbers(w)).toEqual(['15', '8'])
  })

  it('saves the settings, takes the values of the server and says so', async () => {
    let resolve!: (s: Settings) => void
    const save = vi.spyOn(api, 'saveSettings').mockReturnValue(new Promise<Settings>((r) => (resolve = r)))
    const w = view()
    const [interval, live] = w.findAll('input.num')
    await interval.setValue('30')
    await live.setValue('')
    await w.get('form').trigger('submit')
    expect(save).toHaveBeenCalledWith({ scanIntervalMinutes: 30, liveScanSeconds: 0, settingsVersion: 4 })
    expect(buttons(w)[1].attributes('disabled')).toBe('')
    const saved = { ...SCAN_SETTINGS, scanIntervalMinutes: 30, liveScanSeconds: 5 }
    resolve(saved)
    await flushPromises()
    expect(numbers(w)).toEqual(['30', '5'])
    // the answer replaces the kept configuration
    expect(config.settings).toEqual(saved)
    expect(api.status).toHaveBeenCalled()
    expect(toasts()).toEqual([['ok', 'Scan settings saved']])
    expect(buttons(w)[1].attributes('disabled')).toBeUndefined()
  })

  it('shows the error of a save and enables the button again', async () => {
    const save = vi.spyOn(api, 'saveSettings').mockRejectedValue(new ApiError(400, 'BAD', 'Invalid interval'))
    const w = view()
    await w.get('input.num').setValue('')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(save).toHaveBeenCalledWith({ scanIntervalMinutes: 0, liveScanSeconds: 3, settingsVersion: 4 })
    expect(toasts()).toEqual([['error', 'Invalid interval']])
    expect(numbers(w)).toEqual(['', '3'])
    expect(buttons(w)[1].attributes('disabled')).toBeUndefined()
  })

  it('settings changed elsewhere: the message is shown, the form takes the settings read again', async () => {
    const message = 'Settings were changed elsewhere since this page read them: they were read again.'
    vi.spyOn(api, 'saveSettings').mockRejectedValue(new ApiError(409, 'SETTINGS_CHANGED', message))
    const w = view()
    // read again: other settings changed, not those of the scan
    vi.mocked(api.settings).mockResolvedValue({ ...SCAN_SETTINGS, muleRegex: '^Mule', settingsVersion: 5 })
    vi.spyOn(api, 'backup').mockResolvedValue({ settingsVersion: 5 } as BackupOverview)
    await w.get('input.num').setValue('30')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(toasts()).toEqual([['error', message]])
    expect(numbers(w)).toEqual(['15', '3'])
    expect(config.version).toBe(5)
    // read again by the kept configuration because of the refusal: the only case where this form has them read again
    vi.mocked(api.settings).mockClear()
  })
})

describe('immediate scan', () => {
  it('disables its button while the saves are read, then says it is done', async () => {
    let resolve!: () => void
    const rescan = vi.spyOn(api, 'rescan').mockReturnValue(new Promise((r) => (resolve = () => r({} as Status))))
    const w = view()
    await buttons(w)[0].trigger('click')
    expect(rescan).toHaveBeenCalledTimes(1)
    expect(buttons(w)[0].attributes('disabled')).toBe('')
    expect(toasts()).toEqual([])
    resolve()
    await flushPromises()
    expect(store.revision).toBe(1)
    expect(toasts()).toEqual([['info', 'Saves reloaded']])
    expect(buttons(w)[0].attributes('disabled')).toBeUndefined()
  })

  it('shows its error and enables the button again', async () => {
    vi.spyOn(api, 'rescan').mockRejectedValue(new Error('Game locked'))
    const w = view()
    await buttons(w)[0].trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([['error', 'Game locked']])
    expect(store.revision).toBe(0)
    expect(buttons(w)[0].attributes('disabled')).toBeUndefined()
  })
})
