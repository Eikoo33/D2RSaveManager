/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type BackupOverview, type Settings } from '../../api'
import { config } from '../../config'
import { SCAN_SETTINGS, scanStatus } from '../../scans.fixture'
import { store } from '../../store'
import ScanSettings from './ScanSettings.vue'

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = scanStatus()
  store.toasts.splice(0)
  config.settings = SCAN_SETTINGS
  config.version = 4
  vi.spyOn(api, 'settings')
  vi.spyOn(api, 'status').mockImplementation(async () => store.status!)
})

afterEach(() => {
  // the form is filled from the kept configuration: it never reads the settings again
  expect(api.settings).not.toHaveBeenCalled()
})

const view = () => mount(ScanSettings)
type W = ReturnType<typeof view>

const numbers = (w: W) => w.findAll('input.num').map((i) => (i.element as HTMLInputElement).value)
const hints = (w: W) => w.findAll('.form-field > .field-hint').map((s) => s.text())
const save = (w: W) => w.get<HTMLButtonElement>('.window-foot button')
/** texts of the foot, under the settings that scroll */
const foot = (w: W) => w.findAll('.window-foot > *').map((e) => e.text())
const toasts = () => store.toasts.map((t) => [t.kind, t.text])

describe('settings of the scan', () => {
  it('shows the interval of the automatic scan and that of the continuous scan, with their hints', () => {
    const w = view()
    expect(w.findAll('.form-field > .field-label').map((l) => l.text())).toEqual([
      'Automatic scan every',
      'Continuous scan while the game is running, every',
    ])
    expect(w.findAll('.form-field .num + span').map((unit) => unit.text())).toEqual(['minutes', 'seconds'])
    expect(hints(w)).toEqual([
      '0 = disabled. “Scan now” works at any time.',
      'A save written by the game is picked up immediately. 0 = disabled.',
    ])
    expect(numbers(w)).toEqual(['15', '3'])
  })

  it('is translated into French', async () => {
    store.status = scanStatus({ language: 'fr' })
    const w = view()
    expect(hints(w)[0]).toBe('0 = désactivé. « Scanner maintenant » reste possible à tout moment.')
    expect(hints(w)[1]).toBe('Une sauvegarde écrite par le jeu est prise en compte aussitôt. 0 = désactivé.')
    expect(foot(w)).toEqual(['Enregistrer'])
    await w.get('input.num').setValue('40')
    expect(foot(w)).toEqual(['Modifications non enregistrées', 'Enregistrer'])
  })

  it('has nothing to save until a setting changes, then says so', async () => {
    const w = view()
    expect(foot(w)).toEqual(['Save'])
    expect(save(w).element.disabled).toBe(true)
    await w.get('input.num').setValue('40')
    expect(foot(w)).toEqual(['Changes not saved', 'Save'])
    expect(w.get('.window-foot .unsaved').text()).toBe('Changes not saved')
    expect(save(w).element.disabled).toBe(false)
    await w.get('input.num').setValue('15')
    expect(foot(w)).toEqual(['Save'])
    expect(save(w).element.disabled).toBe(true)
  })

  it('has nothing to save until the configuration is read', async () => {
    config.settings = null
    const w = view()
    await w.get('input.num').setValue('40')
    expect(foot(w)).toEqual(['Save'])
    expect(save(w).element.disabled).toBe(true)
  })

  it('saves its form from the foot of the window', () => {
    const w = mount(ScanSettings, { attachTo: document.body })
    expect(save(w).attributes('type')).toBe('submit')
    expect(save(w).element.form).toBe(w.get('form').element)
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
    const request = vi.spyOn(api, 'saveSettings').mockReturnValue(new Promise<Settings>((r) => (resolve = r)))
    const w = view()
    const [interval, live] = w.findAll('input.num')
    await interval.setValue('30')
    await live.setValue('')
    await w.get('form').trigger('submit')
    expect(request).toHaveBeenCalledWith({ scanIntervalMinutes: 30, liveScanSeconds: 0, settingsVersion: 4 })
    expect(save(w).element.disabled).toBe(true)
    const saved = { ...SCAN_SETTINGS, scanIntervalMinutes: 30, liveScanSeconds: 5 }
    resolve(saved)
    await flushPromises()
    expect(numbers(w)).toEqual(['30', '5'])
    // the answer replaces the kept configuration
    expect(config.settings).toEqual(saved)
    expect(api.status).toHaveBeenCalled()
    expect(toasts()).toEqual([['ok', 'Scan settings saved']])
    // the values of the server are the saved ones
    expect(foot(w)).toEqual(['Save'])
    expect(save(w).element.disabled).toBe(true)
  })

  it('shows the error of a save and enables the button again', async () => {
    const request = vi.spyOn(api, 'saveSettings').mockRejectedValue(new ApiError(400, 'BAD', 'Invalid interval'))
    const w = view()
    await w.get('input.num').setValue('')
    await w.get('form').trigger('submit')
    await flushPromises()
    expect(request).toHaveBeenCalledWith({ scanIntervalMinutes: 0, liveScanSeconds: 3, settingsVersion: 4 })
    expect(toasts()).toEqual([['error', 'Invalid interval']])
    expect(numbers(w)).toEqual(['', '3'])
    expect(save(w).element.disabled).toBe(false)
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
    expect(foot(w)).toEqual(['Save'])
    expect(config.version).toBe(5)
    // read again by the kept configuration because of the refusal: the only case where this form has them read again
    vi.mocked(api.settings).mockClear()
  })
})
