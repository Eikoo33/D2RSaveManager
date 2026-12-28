/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type BackupOverview, type GameMode, type Settings, type Status } from '../../api'
import { store } from '../../store'
import { config } from '../../config'
import GameModePicker from './GameModePicker.vue'

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }

/** status read: mode shown `mode`, interface in English */
const status = (mode: GameMode = ROTW, language: 'en' | 'fr' = 'en') =>
  ({ language, gameMode: mode, gameModes: [mode] }) as Status

/** selectors mounted on the mode shown `mode`, settings read (mode not locked by default) */
async function open(mode: GameMode = ROTW) {
  store.status = status(mode)
  const w = mount(GameModePicker)
  await flushPromises()
  return w
}
type Wrapper = Awaited<ReturnType<typeof open>>

const kindSelect = (w: Wrapper) => w.get('select.kind')
const hardcoreSelect = (w: Wrapper) => w.get('select.hardcore')
const switchButton = (w: Wrapper) => w.get('button')
const options = (w: Wrapper, selector: string) =>
  w.get(selector).findAll('option').map((o) => [o.attributes('value'), o.text()])

enableAutoUnmount(afterEach)

/** settings kept: the language stays the one of the saved settings, nothing is read again */
const SETTINGS = { language: 'en', gameModeLocked: false, settingsVersion: 2 } as Settings
let settings: ReturnType<typeof vi.spyOn>
beforeEach(() => {
  store.toasts.splice(0)
  store.revision = 0
  config.settings = SETTINGS
  config.version = 2
  settings = vi.spyOn(api, 'settings')
})
afterEach(() => {
  // the selector never reads the settings from the backend: it follows the kept configuration
  expect(settings).not.toHaveBeenCalled()
})

describe('selectors of the mode', () => {
  it('offer the two supported kinds of game and softcore / hardcore, with an accessible label', async () => {
    const w = await open()
    expect(options(w, 'select.kind')).toEqual([
      ['expansion', 'Expansion'],
      ['rotw', 'Reign of the Warlock'],
    ])
    expect(options(w, 'select.hardcore')).toEqual([
      ['false', 'Softcore'],
      ['true', 'Hardcore'],
    ])
    expect(kindSelect(w).attributes('aria-label')).toBe('Kind of game')
    expect(hardcoreSelect(w).attributes('aria-label')).toBe('Softcore or hardcore')
  })

  it('show them in French', async () => {
    const w = await open()
    store.status = status(ROTW, 'fr')
    await flushPromises()
    expect(options(w, 'select.kind').map(([, text]) => text)).toEqual(['Expansion', 'Reign of the Warlock'])
    expect(options(w, 'select.hardcore').map(([, text]) => text)).toEqual(['Softcore', 'Hardcore'])
    expect(kindSelect(w).attributes('aria-label')).toBe('Type de partie')
    expect(hardcoreSelect(w).attributes('aria-label')).toBe('Softcore ou hardcore')
    expect(switchButton(w).text()).toBe('Basculer')
  })

  it('start from the mode shown, with a framed Switch button disabled until the choice changes', async () => {
    const w = await open({ gameKind: 'expansion', hardcore: true })
    expect((kindSelect(w).element as HTMLSelectElement).value).toBe('expansion')
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('true')
    expect(switchButton(w).text()).toBe('Switch')
    expect(switchButton(w).classes()).toContain('small')
    expect(switchButton(w).classes()).not.toContain('ghost')
    expect(switchButton(w).attributes('title')).toBe('Show the saves of the mode chosen')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
  })

  it('enable the button as soon as one of the choices differs from the mode shown, and save nothing', async () => {
    const save = vi.spyOn(api, 'saveSettings')
    const w = await open()
    await kindSelect(w).setValue('expansion')
    expect(switchButton(w).attributes('disabled')).toBeUndefined()
    await kindSelect(w).setValue('rotw')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
    await hardcoreSelect(w).setValue('true')
    expect(switchButton(w).attributes('disabled')).toBeUndefined()
    await flushPromises()
    expect(save).not.toHaveBeenCalled()
    expect(store.revision).toBe(0)
  })
})

describe('switch', () => {
  it('saves the chosen mode, and only it, then reloads the whole application', async () => {
    let done!: (s: Settings) => void
    const backup = vi.spyOn(api, 'backup')
    const save = vi.spyOn(api, 'saveSettings').mockReturnValue(new Promise((r) => (done = r)))
    const expansionHc: GameMode = { gameKind: 'expansion', hardcore: true }
    vi.spyOn(api, 'status').mockResolvedValue(status(expansionHc))
    const w = await open()
    await kindSelect(w).setValue('expansion')
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    expect(save).toHaveBeenCalledWith({ gameKind: 'expansion', hardcore: true, settingsVersion: 2 })
    // switch in progress: the button stays disabled
    expect(switchButton(w).attributes('disabled')).toBeDefined()
    const saved = { ...SETTINGS, gameKind: 'expansion', hardcore: true } as Settings
    done(saved)
    await flushPromises()
    // the answer of the save replaces the kept configuration; same language: nothing else is read again
    expect(config.settings).toEqual(saved)
    expect(backup).not.toHaveBeenCalled()
    expect(store.status!.gameMode).toEqual(expansionHc)
    expect(store.revision).toBe(1)
    expect((kindSelect(w).element as HTMLSelectElement).value).toBe('expansion')
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('true')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
    expect(store.toasts).toEqual([])
  })

  it('sends the value rotw for Reign of the Warlock', async () => {
    const save = vi.spyOn(api, 'saveSettings').mockResolvedValue(SETTINGS)
    vi.spyOn(api, 'status').mockResolvedValue(status(ROTW))
    const w = await open({ gameKind: 'expansion', hardcore: false })
    await kindSelect(w).setValue('rotw')
    const select = kindSelect(w).element as HTMLSelectElement
    expect(select.options[select.selectedIndex].text).toBe('Reign of the Warlock')
    await switchButton(w).trigger('click')
    expect(save).toHaveBeenCalledWith({ gameKind: 'rotw', hardcore: false, settingsVersion: 2 })
  })

  it('mode shown after the switch other than the one asked for: follows it and says which one is shown', async () => {
    vi.spyOn(api, 'saveSettings').mockResolvedValue(SETTINGS)
    // the backend keeps another mode than the one asked for (e.g. an older backend): the status is authoritative
    vi.spyOn(api, 'status').mockResolvedValue(status(ROTW))
    const w = await open()
    await kindSelect(w).setValue('expansion')
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    await flushPromises()
    expect((kindSelect(w).element as HTMLSelectElement).value).toBe('rotw')
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('false')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([
      ['info', 'Expansion, Hardcore could not be shown: Reign of the Warlock, Softcore is shown instead.'],
    ])
    expect(store.revision).toBe(1)
  })

  it('says it in French', async () => {
    vi.spyOn(api, 'saveSettings').mockResolvedValue(SETTINGS)
    vi.spyOn(api, 'status').mockResolvedValue(status(ROTW, 'fr'))
    const w = await open()
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => t.text)).toEqual([
      "Reign of the Warlock, Hardcore n'a pas pu être affiché : Reign of the Warlock, Softcore est affiché à la place.",
    ])
  })

  it('shows the mode asked for even without a save, without a message', async () => {
    vi.spyOn(api, 'saveSettings').mockResolvedValue(SETTINGS)
    const rotwHc: GameMode = { gameKind: 'rotw', hardcore: true }
    // the mode asked for has no save: it is shown all the same, absent from the modes that have some
    vi.spyOn(api, 'status').mockResolvedValue({ ...status(rotwHc), gameModes: [ROTW] })
    const w = await open()
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    await flushPromises()
    expect(store.status!.gameMode).toEqual(rotwHc)
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('true')
    expect(store.toasts).toEqual([])
  })

  it('keeps the choice and the mode shown when the save fails', async () => {
    vi.spyOn(api, 'saveSettings').mockRejectedValue(new Error('Backend injoignable'))
    const refresh = vi.spyOn(api, 'status')
    const w = await open()
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Backend injoignable']])
    expect(refresh).not.toHaveBeenCalled()
    expect(store.revision).toBe(0)
    expect(store.status!.gameMode).toEqual(ROTW)
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('true')
    expect(switchButton(w).attributes('disabled')).toBeUndefined()
  })

  it('settings changed elsewhere: shows the message, the selectors start again from the mode shown', async () => {
    const message = 'Settings were changed elsewhere since this page read them: they were read again.'
    vi.spyOn(api, 'saveSettings').mockRejectedValue(new ApiError(409, 'SETTINGS_CHANGED', message))
    const w = await open()
    settings.mockResolvedValue({ ...SETTINGS, settingsVersion: 3 })
    vi.spyOn(api, 'backup').mockResolvedValue({ settingsVersion: 3 } as BackupOverview)
    await kindSelect(w).setValue('expansion')
    await hardcoreSelect(w).setValue('true')
    await switchButton(w).trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', message]])
    expect((kindSelect(w).element as HTMLSelectElement).value).toBe('rotw')
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('false')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
    expect(config.version).toBe(3)
    expect(store.revision).toBe(0)
    // read again by the kept configuration after the refusal: the only case where the selector causes it
    settings.mockClear()
  })

  it('follows the mode shown when the status changes (read again by the timer)', async () => {
    const w = await open()
    store.status = status({ gameKind: 'expansion', hardcore: true })
    await flushPromises()
    expect((kindSelect(w).element as HTMLSelectElement).value).toBe('expansion')
    expect((hardcoreSelect(w).element as HTMLSelectElement).value).toBe('true')
    expect(switchButton(w).attributes('disabled')).toBeDefined()
  })
})

describe('locked mode (setting)', () => {
  it('shows neither the selectors nor the button while the mode is locked', async () => {
    config.settings = { ...SETTINGS, gameModeLocked: true }
    const w = await open()
    expect(w.find('select').exists()).toBe(false)
    expect(w.find('button').exists()).toBe(false)
  })

  it('does not show them while the configuration is not read', async () => {
    config.settings = null
    const w = await open()
    expect(w.find('select').exists()).toBe(false)
    config.settings = SETTINGS
    await flushPromises()
    expect(w.find('select.kind').exists()).toBe(true)
  })

  it('follows the lock of the kept configuration (saved settings), without reading anything again', async () => {
    config.settings = { ...SETTINGS, gameModeLocked: true }
    const w = await open()
    config.settings = SETTINGS
    store.revision++
    await flushPromises()
    expect(w.find('select.kind').exists()).toBe(true)
    config.settings = { ...SETTINGS, gameModeLocked: true }
    await flushPromises()
    expect(w.find('select').exists()).toBe(false)
  })
})
