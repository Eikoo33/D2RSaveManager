import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type BackupOverview, type Settings, type Status } from '../api'
import { config } from '../config'
import { showView } from '../overlayFakeShell'
import { stubResizeObserver } from '../resizeObserver.fixture'
import { store } from '../store'
import OverlayApp from './OverlayApp.vue'

/** Settings view of the overlay, in its page: the saved values, the ones the user chooses, the refusals. */

enableAutoUnmount(afterEach)

/** settings kept by the backend */
let saved: Settings

type Save = Partial<Settings>
/** saves waiting for the answer of the backend, when it is slow */
let answers: (() => void)[]
const accept = (patch: Save) => (saved = { ...saved, ...patch, settingsVersion: saved.settingsVersion + 1 })

async function open(over: Partial<Settings> = {}) {
  saved = { ...saved, ...over }
  const w = mount(OverlayApp, { attachTo: document.body })
  await flushPromises()
  return w
}

const slider = (w: VueWrapper) => w.get<HTMLInputElement>('input[type="range"]')
const checkbox = (w: VueWrapper) => w.get<HTMLInputElement>('input[type="checkbox"]')
const shownOpacity = (w: VueWrapper) => [slider(w).element.value, w.get('.percent').text()]
const pageOpacity = () => document.documentElement.style.getPropertyValue('--overlay-opacity')

/** moves the slider without releasing it */
async function drag(w: VueWrapper, percent: number) {
  slider(w).element.value = String(percent)
  await slider(w).trigger('input')
}
/** moves the slider, then releases it */
async function choose(w: VueWrapper, percent: number) {
  await drag(w, percent)
  await slider(w).trigger('change')
  await flushPromises()
}
/** the backend answers the oldest save */
async function answer() {
  answers.shift()!()
  await flushPromises()
}

beforeEach(() => {
  localStorage.clear()
  store.status = null
  store.offline = false
  Object.assign(config, { loaded: false, settings: null, backup: null, version: undefined })
  saved = { language: 'en', overlayOpacity: 50, overlayStartWithGame: true, settingsVersion: 1 } as Settings
  answers = []
  location.hash = '#/settings'
  vi.spyOn(api, 'status').mockImplementation(async () => ({ ...saved }) as unknown as Status)
  vi.spyOn(api, 'settings').mockImplementation(async () => saved)
  vi.spyOn(api, 'backup').mockImplementation(
    async () => ({ settingsVersion: saved.settingsVersion }) as BackupOverview,
  )
  vi.spyOn(api, 'saveSettings').mockImplementation(async (patch) => accept(patch))
})

afterEach(() => {
  vi.unstubAllGlobals()
  location.hash = ''
  showView({ name: 'panel' })
  showView({ name: 'band' })
  document.documentElement.removeAttribute('style')
})

describe('saved settings', () => {
  it('shows the opacity, from 10 to 100 %, and the start with the game', async () => {
    const w = await open({ overlayOpacity: 80, overlayStartWithGame: false })
    expect(shownOpacity(w)).toEqual(['80', '80%'])
    expect(slider(w).attributes()).toMatchObject({ min: '10', max: '100', 'aria-valuetext': '80%' })
    expect(w.get(`label[for="${slider(w).attributes('id')}"]`).text()).toBe('Opacity')
    expect(checkbox(w).element.checked).toBe(false)
    expect(checkbox(w).element.closest('label')!.textContent).toBe('Start the overlay with the game')
  })

  it('tells what happens to the overlay when the game closes, whatever the setting', async () => {
    const w = await open()
    const hint = w.get('.field-hint')
    expect(hint.text()).toBe('The application asks the overlay to stop when the game closes, whatever this setting says.')
    expect(checkbox(w).attributes('aria-describedby')).toBe(hint.attributes('id'))
  })

  it('speaks the language of the interface', async () => {
    const w = await open({ language: 'fr' })
    expect(w.get('.overlay-content').text()).toContain('Opacité')
    expect(w.get('label:has(input)').text()).toBe("Lancer l'overlay avec le jeu")
    expect(w.get('.field-hint').text()).toBe(
      "L'application demande à l'overlay de s'arrêter à la fermeture du jeu, quel que soit ce réglage.",
    )
  })

  it('shows no value it has not read: the reason when the backend does not answer', async () => {
    const stopped = new ApiError(0, 'OFFLINE', 'stopped')
    vi.mocked(api.settings).mockRejectedValue(stopped)
    const w = await open()
    expect(w.find('input').exists()).toBe(false)
    expect(w.find('.error-text').exists()).toBe(false)
    w.unmount()
    vi.mocked(api.status).mockRejectedValue(stopped)
    const offline = await open()
    expect(offline.find('input').exists()).toBe(false)
    expect(offline.get('.error-text').text()).toBe('Backend unreachable: is it running?')
  })
})

describe('choice of the user', () => {
  it('changes every surface while the slider moves, saves once it is released', async () => {
    const w = await open()
    await drag(w, 60)
    await drag(w, 70)
    expect(shownOpacity(w)).toEqual(['70', '70%'])
    expect(pageOpacity()).toBe('0.7')
    expect(api.saveSettings).not.toHaveBeenCalled()
    await slider(w).trigger('change')
    await flushPromises()
    expect(vi.mocked(api.saveSettings).mock.calls).toEqual([[{ overlayOpacity: 70, settingsVersion: 1 }]])
    expect(shownOpacity(w)).toEqual(['70', '70%'])
    expect(pageOpacity()).toBe('0.7')
  })

  it('saves the start with the game at the click', async () => {
    const w = await open()
    await checkbox(w).setValue(false)
    await flushPromises()
    expect(vi.mocked(api.saveSettings).mock.calls).toEqual([[{ overlayStartWithGame: false, settingsVersion: 1 }]])
    expect(checkbox(w).element.checked).toBe(false)
  })

  it('then follows a value saved elsewhere', async () => {
    const w = await open()
    await choose(w, 70)
    config.settings = { ...saved, overlayOpacity: 30 }
    await flushPromises()
    expect(shownOpacity(w)).toEqual(['30', '30%'])
  })
})

// each save sends the version of the settings: two at the same time, and the second one would be refused
describe('choices made while a save is running', () => {
  beforeEach(() => {
    vi.mocked(api.saveSettings).mockImplementation(
      (patch) => new Promise((resolve) => answers.push(() => resolve(accept(patch)))),
    )
  })

  it('wait for its answer, then go together, the last values only', async () => {
    const w = await open()
    await choose(w, 60)
    await choose(w, 65)
    await choose(w, 70)
    await checkbox(w).setValue(false)
    expect(api.saveSettings).toHaveBeenCalledTimes(1)
    await answer()
    // the answer of the first save does not move the slider back
    expect(shownOpacity(w)).toEqual(['70', '70%'])
    expect(vi.mocked(api.saveSettings).mock.calls).toEqual([
      [{ overlayOpacity: 60, settingsVersion: 1 }],
      [{ overlayOpacity: 70, overlayStartWithGame: false, settingsVersion: 2 }],
    ])
    await answer()
    expect(api.saveSettings).toHaveBeenCalledTimes(2)
    expect(saved).toMatchObject({ overlayOpacity: 70, overlayStartWithGame: false })
  })
})

describe('refused save', () => {
  it('shows the message of the backend and puts the previous values back', async () => {
    vi.mocked(api.saveSettings).mockRejectedValue(new ApiError(400, 'BAD_REQUEST', 'Refused by the backend'))
    const w = await open()
    await choose(w, 70)
    expect(w.get('.error-text').text()).toBe('Refused by the backend')
    expect(shownOpacity(w)).toEqual(['50', '50%'])
    expect(pageOpacity()).toBe('0.5')
    await checkbox(w).setValue(false)
    await flushPromises()
    expect(checkbox(w).element.checked).toBe(true)
  })

  it('forgets the choices that waited for it: the next save sends its own value only', async () => {
    let refuse = () => {}
    vi.mocked(api.saveSettings).mockImplementationOnce(
      () => new Promise((_, reject) => (refuse = () => reject(new ApiError(400, 'BAD_REQUEST', 'Refused')))),
    )
    const w = await open()
    await choose(w, 70)
    await checkbox(w).setValue(false)
    refuse()
    await flushPromises()
    expect(checkbox(w).element.checked).toBe(true)
    await choose(w, 90)
    expect(api.saveSettings).toHaveBeenLastCalledWith({ overlayOpacity: 90, settingsVersion: 1 })
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('shows the values saved elsewhere when the settings have changed meanwhile', async () => {
    const w = await open()
    saved = { ...saved, overlayOpacity: 30, settingsVersion: 5 }
    vi.mocked(api.saveSettings).mockRejectedValue(new ApiError(409, 'SETTINGS_CHANGED', 'Changed elsewhere'))
    await choose(w, 70)
    expect(w.get('.error-text').text()).toBe('Changed elsewhere')
    expect(shownOpacity(w)).toEqual(['30', '30%'])
    expect(pageOpacity()).toBe('0.3')
  })

  it('leaves the page at the saved opacity when the view closed before the refusal', async () => {
    vi.mocked(api.saveSettings).mockRejectedValue(new ApiError(400, 'BAD_REQUEST', 'Refused'))
    const w = await open()
    await drag(w, 70)
    void slider(w).trigger('change')
    await w.get('button[aria-label="Search"]').trigger('click')
    await flushPromises()
    expect(pageOpacity()).toBe('0.5')
  })
})

describe('window of the settings', () => {
  it('receives the height of the settings', async () => {
    const postMessage = vi.fn()
    vi.stubGlobal('ipc', { postMessage })
    const { resized } = stubResizeObserver()
    const surface = (await open()).get('.overlay-surface').element
    vi.spyOn(surface, 'getBoundingClientRect').mockReturnValue({ height: 230 } as DOMRect)
    resized(surface)
    expect(postMessage.mock.calls).toEqual([['{"type":"contentHeight","height":230}']])
  })
})
