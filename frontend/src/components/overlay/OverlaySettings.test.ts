/** @module-tag integration */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type BackupOverview, type Settings, type Status } from '../../api'
import { config } from '../../config'
import { showView } from '../../overlayFakeShell'
import { shortcutState } from '../../overlayShortcut'
import { stubResizeObserver } from '../../resizeObserver.fixture'
import { store } from '../../store'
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
  saved = {
    language: 'en',
    overlayOpacity: 50,
    overlayStartWithGame: true,
    overlayPlace: 'centre',
    overlayShortcut: 'Ctrl+Space',
    settingsVersion: 1,
  } as Settings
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

  it('tells what happens to the overlay when the game closes', async () => {
    const w = await open()
    const hint = w.get('.field-hint')
    expect(hint.text()).toBe('The overlay stops when the game closes.')
    expect(checkbox(w).attributes('aria-describedby')).toBe(hint.attributes('id'))
  })

  it('speaks the language of the interface', async () => {
    const w = await open({ language: 'fr' })
    expect(w.get('.overlay-content').text()).toContain('Opacité')
    expect(w.get('label:has(input)').text()).toBe("Lancer l'overlay avec le jeu")
    expect(w.get('.field-hint').text()).toBe("L'overlay s'arrête à la fermeture du jeu.")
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

  // the overlay reads its settings again at this message: before the answer, it would read the former ones
  it('tells the overlay each saved change, once the backend has answered, whichever setting it is', async () => {
    vi.mocked(api.saveSettings).mockImplementation(
      (patch) => new Promise((resolve) => answers.push(() => resolve(accept(patch)))),
    )
    const told: string[] = []
    vi.stubGlobal('ipc', { postMessage: (message: string) => told.push(message) })
    const savings = () => told.filter((message) => message === '{"type":"settingsSaved"}').length
    const w = await open()
    await choose(w, 70)
    await checkbox(w).setValue(false)
    expect(savings()).toBe(0)
    await answer()
    expect(savings()).toBe(1)
    await answer()
    expect(savings()).toBe(2)
  })

  it('then follows a value saved elsewhere', async () => {
    const w = await open()
    await choose(w, 70)
    config.settings = { ...saved, overlayOpacity: 30 }
    await flushPromises()
    expect(shownOpacity(w)).toEqual(['30', '30%'])
  })
})

// the other windows learn a saved opacity from their polling alone, several seconds later
describe('opacity told to the other windows', () => {
  /** opacities that the page tells its window, in their order */
  function toldOpacities() {
    const told: number[] = []
    vi.stubGlobal('ipc', {
      postMessage: (text: string) => {
        const message = JSON.parse(text) as { type: string; percent: number }
        if (message.type === 'opacity') told.push(message.percent)
      },
    })
    return told
  }

  it('is each one that the slider shows, once, without one more save', async () => {
    const told = toldOpacities()
    const w = await open()
    await drag(w, 60)
    await choose(w, 70)
    expect(told).toEqual([60, 70])
    expect(api.saveSettings).toHaveBeenCalledTimes(1)
    w.unmount()
    expect(told).toEqual([60, 70])
  })

  it('is the saved one again when the save is refused', async () => {
    vi.mocked(api.saveSettings).mockRejectedValue(new ApiError(400, 'BAD_REQUEST', 'Refused'))
    const told = toldOpacities()
    await choose(await open(), 70)
    expect(told).toEqual([70, 50])
  })

  it('is the saved one again when the view closes before the slider is released', async () => {
    const told = toldOpacities()
    const w = await open()
    await drag(w, 70)
    w.unmount()
    expect(told).toEqual([70, 50])
  })

  it('is nothing when the settings are only read, whether the view shows them or not', async () => {
    const told = toldOpacities()
    const w = await open({ overlayOpacity: 80 })
    w.unmount()
    vi.mocked(api.settings).mockRejectedValue(new ApiError(0, 'OFFLINE', 'stopped'))
    Object.assign(config, { loaded: false, settings: null })
    ;(await open()).unmount()
    expect(told).toEqual([])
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
  it('shows the message of the backend, puts the previous values back and tells the overlay nothing', async () => {
    vi.mocked(api.saveSettings).mockRejectedValue(new ApiError(400, 'BAD_REQUEST', 'Refused by the backend'))
    const postMessage = vi.fn()
    vi.stubGlobal('ipc', { postMessage })
    const w = await open()
    await choose(w, 70)
    expect(postMessage).not.toHaveBeenCalledWith('{"type":"settingsSaved"}')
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
    expect(postMessage.mock.calls).toContainEqual(['{"type":"contentHeight","height":230}'])
  })
})

describe('place of the overlay', () => {
  const group = (w: VueWrapper) => w.get('[role="radiogroup"]')
  const places = (w: VueWrapper) => group(w).findAll<HTMLInputElement>('input[type="radio"]')
  const nameOf = (w: VueWrapper, place: HTMLInputElement) => w.get(`label[for="${place.id}"]`).text()
  /** names of the chosen places: one, always */
  const chosenPlaces = (w: VueWrapper) =>
    places(w)
      .filter((p) => p.element.checked)
      .map((p) => nameOf(w, p.element))

  it.each([
    ['en', 'Place on the top edge', ['Left', 'Centre', 'Right']],
    ['fr', 'Place sur le bord haut', ['Gauche', 'Centre', 'Droite']],
  ] as const)('is one of three, the saved one chosen (%s)', async (language, title, names) => {
    const w = await open({ language, overlayPlace: 'right' })
    expect(w.get(`#${group(w).attributes('aria-labelledby')}`).text()).toBe(title)
    expect(places(w).map((p) => nameOf(w, p.element))).toEqual(names)
    expect(chosenPlaces(w)).toEqual([names[2]])
    // one group: the arrows of the keyboard go from a place to the next one
    expect(new Set(places(w).map((p) => p.element.name)).size).toBe(1)
    expect(places(w)[0].element.name).not.toBe('')
  })

  it('is saved as soon as it is chosen', async () => {
    const w = await open()
    await places(w)[0].setValue()
    await flushPromises()
    expect(vi.mocked(api.saveSettings).mock.calls).toEqual([[{ overlayPlace: 'left', settingsVersion: 1 }]])
    expect(chosenPlaces(w)).toEqual(['Left'])
  })

  it('goes back to the saved one when it is refused', async () => {
    vi.mocked(api.saveSettings).mockRejectedValue(new ApiError(400, 'BAD_REQUEST', 'Refused by the backend'))
    const w = await open()
    await places(w)[2].setValue()
    await flushPromises()
    expect(w.get('.error-text').text()).toBe('Refused by the backend')
    expect(chosenPlaces(w)).toEqual(['Centre'])
  })
})

describe('shortcut of the overlay', () => {
  const HINT = 'Ctrl or Alt, then a key.'
  /** a text whose names of shortcuts are never cut by a line break: their spaces are no-break spaces */
  const unbroken = (text: string) => text.replaceAll(' + ', '\u00a0+\u00a0')
  const EXPECTED = unbroken(
    'Press Ctrl or Alt with a letter, a digit, F1 to F12, Space or Tab. Windows keeps Alt + Tab and Alt + F4.',
  )
  const ctrl = { ctrlKey: true }
  const field = (w: VueWrapper) => w.get<HTMLButtonElement>('.shortcut button')
  const reset = (w: VueWrapper) => w.get<HTMLButtonElement>('.shortcut button + button')
  /** line under the field: what is expected, or what went wrong */
  const under = (w: VueWrapper) => w.get(`#${field(w).attributes('aria-describedby')}`)
  const savedShortcuts = () => vi.mocked(api.saveSettings).mock.calls.map(([patch]) => patch.overlayShortcut)

  async function startCapture(over: Partial<Settings> = {}) {
    const w = await open(over)
    field(w).element.focus()
    await field(w).trigger('click')
    return w
  }
  /** presses a key of the keyboard; true when the page kept it for itself */
  async function press(w: VueWrapper, code: string, held: KeyboardEventInit = {}) {
    const key = code === 'Escape' ? 'Escape' : ''
    const keyCode = code.startsWith('Key') ? code.charCodeAt(3) : 0
    const e = new KeyboardEvent('keydown', { code, key, keyCode, bubbles: true, cancelable: true, ...held })
    field(w).element.dispatchEvent(e)
    await flushPromises()
    return e.defaultPrevented
  }
  const release = (w: VueWrapper, code: string) => field(w).trigger('keyup', { code })

  it.each([
    ['en', 'Open and fold', 'Ctrl + Shift + Space', HINT, 'Back to Ctrl + Space'],
    ['fr', 'Ouvrir et replier', 'Ctrl + Maj + Espace', 'Ctrl ou Alt, puis une touche.', 'Revenir à Ctrl + Espace'],
  ] as const)('is shown with the keys it needs (%s)', async (language, title, text, hint, back) => {
    const w = await open({ language, overlayShortcut: 'Ctrl+Shift+Space' })
    const names = field(w).attributes('aria-labelledby')!.split(' ')
    expect(names.map((id) => w.get(`#${id}`).text())).toEqual([title, unbroken(text)])
    expect(under(w).text()).toBe(hint)
    expect(reset(w).text()).toBe(unbroken(back))
  })

  it('is captured from the keys pressed, the modifier first, then saved', async () => {
    const w = await startCapture()
    expect(field(w).text()).toBe('Press the keys (Esc cancels)')
    expect(await press(w, 'ControlLeft', ctrl)).toBe(true)
    expect(api.saveSettings).not.toHaveBeenCalled()
    expect(under(w).text()).toBe(HINT)
    expect(await press(w, 'KeyD', ctrl)).toBe(true)
    await release(w, 'ControlLeft')
    expect(vi.mocked(api.saveSettings).mock.calls).toEqual([[{ overlayShortcut: 'Ctrl+D', settingsVersion: 1 }]])
    expect(field(w).text()).toBe(unbroken('Ctrl + D'))
    expect(under(w).text()).toBe(HINT)
  })

  it.each([
    ['Shift alone with a key', 'KeyA', { shiftKey: true }],
    ['Alt and Tab', 'Tab', { altKey: true }],
    ['Alt and F4', 'F4', { altKey: true }],
    ['Enter with a modifier', 'Enter', ctrl],
    ['Escape with a modifier', 'Escape', ctrl],
  ])('refuses %s, tells what is expected and goes on waiting', async (_, code, held) => {
    const w = await startCapture()
    expect(await press(w, code, held)).toBe(true)
    expect(under(w).text()).toBe(EXPECTED)
    expect(under(w).classes()).toContain('error-text')
    expect(savedShortcuts()).toEqual([])
    await press(w, 'F5', ctrl)
    expect(savedShortcuts()).toEqual(['Ctrl+F5'])
    expect(under(w).text()).toBe(HINT)
  })

  it('tells what is expected when a modifier is released without a key', async () => {
    const w = await startCapture()
    await press(w, 'AltLeft', { altKey: true })
    await release(w, 'AltLeft')
    expect(under(w).text()).toBe(EXPECTED)
    expect(savedShortcuts()).toEqual([])
  })

  it('does not take for a combination the key that opened the capture, held or released', async () => {
    const w = await startCapture()
    expect(await press(w, 'Enter', { repeat: true })).toBe(true)
    await release(w, 'Enter')
    expect(under(w).text()).toBe(HINT)
  })

  it('stays as it is after Escape, which folds the overlay only once the capture is over', async () => {
    const w = await startCapture()
    await press(w, 'Escape')
    expect(field(w).text()).toBe(unbroken('Ctrl + Space'))
    expect(savedShortcuts()).toEqual([])
    await press(w, 'Escape')
    expect(w.find('.shortcut').exists()).toBe(false)
  })

  it('stays as it is when the field loses the keyboard', async () => {
    const w = await startCapture()
    await press(w, 'KeyA')
    field(w).element.blur()
    await flushPromises()
    expect(field(w).text()).toBe(unbroken('Ctrl + Space'))
    expect(under(w).text()).toBe(HINT)
  })

  it('leaves the keys to the page outside a capture', async () => {
    const w = await open()
    field(w).element.focus()
    expect(await press(w, 'Tab')).toBe(false)
    expect(await press(w, 'KeyD', ctrl)).toBe(false)
    await release(w, 'ControlLeft')
    expect(savedShortcuts()).toEqual([])
    expect(under(w).text()).toBe(HINT)
  })

  it('goes back to the default one with its button', async () => {
    const w = await open({ overlayShortcut: 'Alt+F5' })
    await reset(w).trigger('click')
    await flushPromises()
    expect(savedShortcuts()).toEqual(['Ctrl+Space'])
    expect(field(w).text()).toBe(unbroken('Ctrl + Space'))
  })

  it('has the button of the default one only while another one is saved', async () => {
    const w = await open()
    expect(w.findAll('.shortcut button')).toHaveLength(1)
    await field(w).trigger('click')
    await press(w, 'KeyD', ctrl)
    expect(reset(w).text()).toBe(unbroken('Back to Ctrl + Space'))
    await reset(w).trigger('click')
    await flushPromises()
    expect(w.findAll('.shortcut button')).toHaveLength(1)
  })

  it('shows under the field the message of the backend that refuses it, until the next capture', async () => {
    vi.mocked(api.saveSettings).mockRejectedValue(new ApiError(400, 'BAD_REQUEST', 'Refused by the backend'))
    const w = await startCapture()
    await press(w, 'KeyD', ctrl)
    expect(under(w).text()).toBe('Refused by the backend')
    expect(under(w).classes()).toContain('error-text')
    expect(w.findAll('.error-text')).toHaveLength(1)
    expect(field(w).text()).toBe(unbroken('Ctrl + Space'))
    await field(w).trigger('click')
    expect(under(w).text()).toBe(HINT)
    await press(w, 'Escape')
    expect(under(w).text()).toBe(HINT)
  })

  describe('that the overlay listens to', () => {
    /** the page runs in a window of the overlay: returns the messages it posts */
    function nativeShell() {
      const posted: { type: string }[] = []
      vi.stubGlobal('ipc', { postMessage: (message: string) => posted.push(JSON.parse(message)) })
      return posted
    }
    const asked = (posted: { type: string }[]) => posted.filter(({ type }) => type === 'askShortcut').length
    async function tell(listened: string | null, refused: string | null = null) {
      window.overlayShell!.receive({ listened, refused, type: 'shortcut' })
      await flushPromises()
    }
    /** line about the shortcut that Windows refused; nothing when there is none */
    function told(w: VueWrapper) {
      const line = w.find('.shortcut .works')
      return line.exists() ? line.text() : undefined
    }
    afterEach(() => (shortcutState.value = null))

    it('is asked when the view shows it, then when the saved one changes', async () => {
      const posted = nativeShell()
      const w = await open()
      expect(posted.filter(({ type }) => type !== 'contentHeight')).toEqual([{ type: 'askShortcut' }])
      await choose(w, 70)
      expect(asked(posted)).toBe(1)
      await field(w).trigger('click')
      await press(w, 'KeyD', ctrl)
      expect(asked(posted)).toBe(2)
    })

    it('is not told when it is the saved one, nor before the overlay knows', async () => {
      nativeShell()
      const w = await open()
      expect(told(w)).toBeUndefined()
      await tell(null)
      expect(told(w)).toBeUndefined()
      await tell('Ctrl+Space')
      expect(told(w)).toBeUndefined()
      // the refused one has just been given up for the one that works
      await tell('Ctrl+Space', 'Alt+F5')
      expect(told(w)).toBeUndefined()
    })

    it.each([
      [
        'en',
        'Ctrl+Space',
        'Windows refused Ctrl + Shift + D. Ctrl + Space still opens the overlay.',
      ],
      [
        'en',
        null,
        'Windows refused Ctrl + Shift + D. The overlay has no shortcut: click its band to open it.',
      ],
      [
        'fr',
        'Ctrl+Space',
        "Windows a refusé Ctrl + Maj + D. Ctrl + Espace ouvre toujours l'overlay.",
      ],
      [
        'fr',
        null,
        "Windows a refusé Ctrl + Maj + D. L'overlay n'a pas de raccourci : cliquez sur son bandeau pour l'ouvrir.",
      ],
    ] as const)('is told when Windows refused the saved one: %s, %s', async (language, listened, text) => {
      nativeShell()
      const w = await open({ language, overlayShortcut: 'Ctrl+Shift+D' })
      await tell(listened, 'Ctrl+Shift+D')
      expect(told(w)).toBe(unbroken(text))
      expect(w.get('.works').classes()).toContain('error-text')
      expect(w.get('.works').attributes('role')).toBe('alert')
    })

    // the overlay reads the settings again as soon as they are saved, then tells which shortcut works
    it.each([
      ['another one worked', 'Ctrl+Space', null],
      ['Windows had refused the former one', null, 'Ctrl+Space'],
    ])('is not told after a save, as long as the overlay has not tried it, when %s', async (_, listened, refused) => {
      nativeShell()
      const w = await open()
      await tell(listened, refused)
      await field(w).trigger('click')
      await press(w, 'KeyD', ctrl)
      expect(field(w).text()).toBe(unbroken('Ctrl + D'))
      expect(told(w)).toBeUndefined()
      await tell(listened, 'Ctrl+D')
      expect(told(w)).toContain(unbroken('Windows refused Ctrl + D.'))
      await tell('Ctrl+D')
      expect(told(w)).toBeUndefined()
    })

    it('is never told in an ordinary browser, even after a save', async () => {
      const w = await startCapture()
      expect(shortcutState.value).toMatchObject({ listened: 'Ctrl+Space', refused: null })
      await press(w, 'KeyD', ctrl)
      expect(field(w).text()).toBe(unbroken('Ctrl + D'))
      expect(told(w)).toBeUndefined()
    })
  })

  it('has nothing under its field when another setting is refused', async () => {
    vi.mocked(api.saveSettings).mockRejectedValue(new ApiError(400, 'BAD_REQUEST', 'Refused by the backend'))
    const w = await open()
    await choose(w, 70)
    expect(under(w).text()).toBe(HINT)
    expect(w.get('.error-text').text()).toBe('Refused by the backend')
  })
})
