/** @module-tag integration */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, onTestFinished, vi } from 'vitest'
import {
  api,
  ApiError,
  type BackupOverview,
  type BufferedItem,
  type GameMode,
  type ItemPage,
  type Settings,
  type Status,
} from '../../api'
import { config } from '../../config'
import { GRIP, list } from '../../favourites.fixture'
import type { Lang } from '../../i18n'
import { showView } from '../../overlayFakeShell'
import { openCopiesList, openedCard, panelOpen, type ShellOrder } from '../../overlayOrders'
import { overlayPanelView } from '../../overlayPanelView'
import { overlaySearch } from '../../overlaySearch'
import { sendToShell } from '../../overlayShell'
import { referenceItem } from '../../referenceItem.fixture'
import { BEST_RING, LOW_RING } from '../../spare.fixture'
import { store } from '../../store'
import OverlayApp from './OverlayApp.vue'

enableAutoUnmount(afterEach)

/** opens the page at an address, as a window of the overlay or a browser does */
async function open(hash = '') {
  location.hash = hash
  const w = mount(OverlayApp, { attachTo: document.body })
  await flushPromises()
  return w
}

/** settings of the overlay kept by the backend, at this version */
function serve(settings: Partial<Settings>, settingsVersion: number, status: Partial<Status> = {}) {
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en', settingsVersion, ...status } as Status)
  vi.spyOn(api, 'settings').mockResolvedValue({
    overlayOpacity: 50,
    overlayStartWithGame: true,
    overlayPlace: 'centre',
    overlayShortcut: 'Ctrl+Space',
    ...settings,
    settingsVersion,
  } as Settings)
  vi.spyOn(api, 'buffer').mockResolvedValue({ entries: [], removed: [], unverified: [] })
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
  vi.spyOn(api, 'backup').mockResolvedValue({ settingsVersion } as BackupOverview)
}

const opacity = () => document.documentElement.style.getPropertyValue('--overlay-opacity')

/** the page runs in a window of the overlay: returns the messages it posts */
function nativeShell() {
  const posted: unknown[] = []
  vi.stubGlobal('ipc', { postMessage: (message: string) => posted.push(JSON.parse(message)) })
  return posted
}

/** the window of the overlay gives an order to its page */
async function order(o: ShellOrder) {
  window.overlayShell!.receive(o)
  await flushPromises()
}

/** surfaces shown, in the order of the page: the band, then the name of each framed one */
const surfaces = (w: VueWrapper) =>
  w.findAll('.overlay-band, .overlay-surface').map((s) => (s.classes('overlay-band') ? 'band' : s.attributes('aria-label')))

const button = (w: VueWrapper, label: string) => w.get(`button[aria-label="${label}"]`)
const press = async (key: string) => {
  window.dispatchEvent(new KeyboardEvent('keydown', { key }))
  await flushPromises()
}

beforeEach(() => {
  store.status = null
  localStorage.clear()
  Object.assign(config, { loaded: false, settings: null, backup: null, version: undefined })
  serve({}, 1)
  // the card keeps its title while it waits for its item
  vi.spyOn(api, 'items').mockReturnValue(new Promise(() => {}))
  vi.spyOn(api, 'catalogue').mockResolvedValue([])
})

afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
  location.hash = ''
  // the panel keeps its last view once folded: back to the search
  showView({ name: 'panel' })
  showView({ name: 'band' })
  overlayPanelView.tab = 'search'
  panelOpen.value = null
  openCopiesList.value = null
  openedCard.value = null
  document.documentElement.removeAttribute('style')
})

describe('page of a window of the overlay', () => {
  it.each([
    ['#/band', ['band']],
    ['#/panel', ['Search']],
    ['#/settings', ['Settings']],
    ['#/card/a/copy/1', ['Item card']],
    ['#/copies/a', ['List of the copies']],
  ])('shows one view alone at %s', async (hash, shown) => {
    nativeShell()
    expect(surfaces(await open(hash))).toEqual(shown)
  })

  it('shows the item of its address', async () => {
    nativeShell()
    const w = await open('#/card/char%3AEikar/copy/1')
    expect(w.get('.overlay-surface').attributes('data-item')).toBe('char:Eikar')
  })

  it('shows the copy of its address, pinned or not', async () => {
    const held = ['Eikar', 'Ilda'].map((ownerName, i) => ({
      id: `/${ownerName}#${i}`,
      ownerId: `/${ownerName}`,
      ownerName,
      location: 'equipped',
      item: { name: 'Shako', quality: 'unique', category: 'helm', properties: [], setBonuses: [], socketed: [] },
    }))
    vi.mocked(api.items).mockResolvedValue({ entries: [{ key: 'unique:248', items: held }] } as unknown as ItemPage)
    nativeShell()
    const w = await open('#/card/unique%3A248/copy/%2FIlda%231')
    const owner = () => w.get('.overlay-head .owner').text()
    expect(owner()).toBe('Ilda')
    location.hash = '#/card/unique%3A248/copy/%2FIlda%231/pinned'
    await vi.waitFor(() => expect(w.get('.pin').attributes('aria-pressed')).toBe('true'))
    expect(owner()).toBe('Ilda')
    expect(api.items).toHaveBeenCalledTimes(1)
  })

  it('shows the two copies of its address, pinned or not, then one of them alone', async () => {
    vi.mocked(api.items).mockResolvedValue({
      entries: [{ key: 'unique:122', items: [LOW_RING, BEST_RING] }],
    } as unknown as ItemPage)
    nativeShell()
    const w = await open('#/card/unique%3A122/copy/ring-low/with/spare%3Aring-best')
    expect(surfaces(w)).toEqual(['Two cards of the same item'])
    location.hash = '#/card/unique%3A122/copy/ring-low/with/spare%3Aring-best/pinned'
    await vi.waitFor(() => expect(w.get('.pin').attributes('aria-pressed')).toBe('true'))
    expect(surfaces(w)).toEqual(['Two cards of the same item'])
    location.hash = '#/card/unique%3A122/copy/ring-low'
    await vi.waitFor(() => expect(surfaces(w)).toEqual(['Item card']))
  })

  it('follows the pin of its address without reading the item again', async () => {
    vi.mocked(api.items).mockResolvedValue({ entries: [] } as unknown as ItemPage)
    nativeShell()
    const w = await open('#/card/unique%3A248/copy/1')
    const pressed = () => w.get('.pin').attributes('aria-pressed')
    expect(pressed()).toBe('false')
    location.hash = '#/card/unique%3A248/copy/1/pinned'
    await vi.waitFor(() => expect(pressed()).toBe('true'))
    location.hash = '#/card/unique%3A248/copy/1'
    await vi.waitFor(() => expect(pressed()).toBe('false'))
    expect(vi.mocked(api.items).mock.calls).toEqual([[{ key: 'unique:248' }]])
  })

  it('opens pinned at the address of a pinned card, then takes another item', async () => {
    nativeShell()
    const w = await open('#/card/unique%3A248/copy/1/pinned')
    expect(w.get('.pin').attributes('aria-pressed')).toBe('true')
    location.hash = '#/card/unique%3A7/copy/1'
    await vi.waitFor(() => expect(w.get('.pin').attributes('aria-pressed')).toBe('false'))
    expect(vi.mocked(api.items).mock.calls).toEqual([[{ key: 'unique:248' }], [{ key: 'unique:7' }]])
  })

  it('shows the copies of another item when its address changes, without a new page', async () => {
    nativeShell()
    const w = await open('#/copies/unique%3A248')
    const list = w.get('.overlay-surface').element
    location.hash = '#/copies/unique%3A7'
    const keys = () => vi.mocked(api.items).mock.calls.map(([query]) => query.key)
    await vi.waitFor(() => expect(keys()).toEqual(['unique:248', 'unique:7']))
    expect(w.get('.overlay-surface').element).toBe(list)
  })

  // as the shell writes it: every byte encoded, but the letters, the digits and "-._~"
  it('reads the search of a list of copies in its address', async () => {
    nativeShell()
    await open('#/copies/unique%3A248%3Fq%3D%22%C3%A9pique%22%20-mule%2Fa%7Cb%25')
    expect(vi.mocked(api.items).mock.calls).toEqual([[{ key: 'unique:248', q: '"épique" -mule/a|b%' }]])
  })

  it('follows its address', async () => {
    nativeShell()
    const w = await open('#/panel')
    location.hash = '#/settings'
    // the browser tells the change of the address later
    await vi.waitFor(() => expect(surfaces(w)).toEqual(['Settings']))
  })

  it.each([
    ['#/band', 'Open the overlay', { type: 'toggle' }],
    ['#/panel', 'Settings', { type: 'openSettings' }],
    ['#/settings', 'Search', { type: 'openSearch' }],
    ['#/card/a/copy/1', 'Close', { type: 'closeCard' }],
    ['#/card/a/copy/1', 'Pin this card', { type: 'pinCard' }],
    ['#/card/a/copy/1/pinned', 'Unpin this card', { type: 'unpinCard' }],
  ])('at %s, the button "%s" asks the window and changes nothing itself', async (hash, label, message) => {
    const posted = nativeShell()
    const w = await open(hash)
    const before = surfaces(w)
    // the settings ask for the shortcut when they show, the band and the card whether the panel is open
    posted.length = 0
    await button(w, label).trigger('click')
    expect(posted).toEqual([message])
    expect(surfaces(w)).toEqual(before)
  })

  it.each([
    ['#/panel', ['Settings']],
    ['#/settings', ['Search']],
  ])('at %s, has no button that folds: the band and Escape do it', async (hash, labels) => {
    nativeShell()
    const w = await open(hash)
    expect(w.findAll('.overlay-head button').map((b) => b.attributes('aria-label'))).toEqual(labels)
  })

  it.each([
    ['#/band', 1],
    ['#/card/a/copy/1', 1],
    ['#/card/a/copy/1/pinned', 1],
    ['#/copies/a', 0],
    ['#/panel', 0],
    ['#/settings', 0],
  ])('at %s, asks once whether the panel is open, when it can hear the answer: %i time', async (hash, times) => {
    const heard: boolean[] = []
    vi.stubGlobal('ipc', {
      postMessage: (message: string) => {
        if (message === '{"type":"askPanel"}') heard.push(window.overlayShell !== undefined)
      },
    })
    await open(hash)
    await order({ type: 'panel', open: true })
    location.hash = hash === '#/card/a/copy/1' ? '#/card/b/copy/1' : hash
    await new Promise((resolve) => setTimeout(resolve))
    expect(heard).toEqual(Array(times).fill(true))
  })

  // the window alone knows whether the list of the copies is open: the page of a card does not
  it.each([
    '#/panel',
    '#/settings',
    '#/card/a/copy/1',
    '#/card/a/copy/1/pinned',
    '#/copies/a',
  ])('at %s, tells Escape to the window, which chooses what closes, and tells no other key', async (hash) => {
    const posted = nativeShell()
    await open(hash)
    openCopiesList.value = 'unique:248'
    posted.length = 0
    await press('a')
    expect(posted).toEqual([])
    await press('Escape')
    expect(posted).toEqual([{ type: 'escape' }])
  })

  // held down, the Escape that closed the list of the copies would then fold the overlay
  it('tells Escape once while the key is held down', async () => {
    const posted = nativeShell()
    await open('#/panel')
    await press('Escape')
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', repeat: true }))
    expect(posted).toEqual([{ type: 'escape' }])
  })

  it('reads the item of the card again when the status announces other saves', async () => {
    vi.useFakeTimers()
    nativeShell()
    serve({}, 1, { revision: 'a' })
    await open('#/card/unique%3A248/copy/1')
    expect(vi.mocked(api.items).mock.calls).toEqual([[{ key: 'unique:248' }]])
    await vi.advanceTimersByTimeAsync(10_000)
    expect(api.items).toHaveBeenCalledTimes(1)
    serve({}, 1, { revision: 'b' })
    vi.mocked(api.items).mockResolvedValue({ entries: [] } as unknown as ItemPage)
    await vi.advanceTimersByTimeAsync(10_000)
    expect(vi.mocked(api.items).mock.calls).toEqual([[{ key: 'unique:248' }], [{ key: 'unique:248' }]])
    expect(document.querySelector('.overlay-content')!.textContent).toContain('This item is no longer in the saves.')
  })

  it('listens to nothing any more once closed', async () => {
    const posted = nativeShell()
    const w = await open('#/panel')
    w.unmount()
    await press('Escape')
    expect(posted).toEqual([])
    expect(window.overlayShell).toBeUndefined()
  })
})

describe('page in an ordinary browser', () => {
  it('shows the band alone, whose click opens the panel then folds it', async () => {
    const w = await open()
    expect(surfaces(w)).toEqual(['band'])
    await button(w, 'Open the overlay').trigger('click')
    expect(surfaces(w)).toEqual(['band', 'Search'])
    await button(w, 'Fold the overlay (Esc)').trigger('click')
    expect(surfaces(w)).toEqual(['band'])
  })

  it('folds the panel by Escape too, which the arrow of the band follows', async () => {
    const w = await open('#/panel')
    expect(w.find('[aria-label="Fold the overlay (Esc)"]').exists()).toBe(true)
    await press('Escape')
    expect(surfaces(w)).toEqual(['band'])
    expect(w.find('[aria-label="Open the overlay"]').exists()).toBe(true)
  })

  it('goes from the search to the settings and back, in the panel', async () => {
    const w = await open('#/panel')
    await button(w, 'Settings').trigger('click')
    expect(surfaces(w)).toEqual(['band', 'Settings'])
    await button(w, 'Search').trigger('click')
    expect(surfaces(w)).toEqual(['band', 'Search'])
  })

  it('comes back from the settings to the search, which their button names, whatever tab was open', async () => {
    const w = await open('#/panel')
    await w.findAll('[role="tab"]')[2].trigger('click')
    expect(surfaces(w)).toEqual(['band', 'Lists'])
    await button(w, 'Settings').trigger('click')
    await button(w, 'Search').trigger('click')
    expect(surfaces(w)).toEqual(['band', 'Search'])
  })

  it('shows the lists again once unfolded, and a card of their items beside them', async () => {
    vi.mocked(api.favourites).mockResolvedValue({ lists: [list('Build', [GRIP])] })
    const w = await open('#/panel')
    await w.findAll('[role="tab"]')[2].trigger('click')
    await press('Escape')
    expect(surfaces(w)).toEqual(['band'])
    await w.get('.overlay-band').trigger('click')
    await flushPromises()
    expect(surfaces(w)).toEqual(['band', 'Lists'])
    await w.get('.list-row .copy').trigger('click')
    expect(surfaces(w)).toEqual(['band', 'Lists', 'Item card'])
    expect(w.get('.card .overlay-surface').attributes('data-item')).toBe('unique:291')
    // its card is closed by its own ✕: the row is no longer marked
    expect(w.find('.copy[aria-current]').exists()).toBe(true)
    await w.get('.card button[aria-label="Close"]').trigger('click')
    expect(w.find('.copy[aria-current]').exists()).toBe(false)
  })

  it('folds on Escape from the mules, and shows them again with their size once unfolded', async () => {
    const gameMode: GameMode = { gameKind: 'rotw', hardcore: false }
    serve({}, 1, { gameMode, gameModes: [gameMode] })
    vi.spyOn(api, 'characters').mockResolvedValue([])
    const w = await open('#/panel')
    await w.get('input').setValue('/room 2x4')
    await w.get('input').trigger('keydown', { key: 'Enter' })
    expect(surfaces(w)).toEqual(['band', 'Mules'])
    await press('Escape')
    expect(surfaces(w)).toEqual(['band'])
    await w.get('.overlay-band').trigger('click')
    await flushPromises()
    expect(surfaces(w)).toEqual(['band', 'Mules'])
    expect(w.get('.sizes [aria-pressed="true"]').text()).toBe('2×4')
  })

  it('closes the list of the copies when the settings take the place of the search', async () => {
    const w = await open('#/copies/a')
    expect(surfaces(w)).toEqual(['band', 'Search', 'List of the copies'])
    await button(w, 'Settings').trigger('click')
    await flushPromises()
    expect(surfaces(w)).toEqual(['band', 'Settings'])
  })

  it('shows the card beside the panel, until it is closed or the overlay folded', async () => {
    const w = await open('#/card/a/copy/1')
    expect(surfaces(w)).toEqual(['band', 'Search', 'Item card'])
    expect(w.get('.card .overlay-surface').attributes('data-item')).toBe('a')
    await button(w, 'Close').trigger('click')
    expect(surfaces(w)).toEqual(['band', 'Search'])
    sendToShell({ type: 'openCard', itemId: 'b', copy: '1' })
    await flushPromises()
    expect(surfaces(w)).toEqual(['band', 'Search', 'Item card'])
    await press('Escape')
    expect(surfaces(w)).toEqual(['band'])
  })

  it('shows a pair and the card of its first copy, each one closed on its own', async () => {
    vi.mocked(api.items).mockResolvedValue({
      entries: [{ key: 'unique:122', items: [LOW_RING, BEST_RING] }],
    } as unknown as ItemPage)
    const w = await open('#/panel')
    const card = { itemId: 'unique:122', copy: 'ring-low' }
    sendToShell({ type: 'openCard', ...card, with: 'spare:ring-best' })
    await flushPromises()
    await w.get('.overlay-pair .pin').trigger('click')
    sendToShell({ type: 'openCard', ...card })
    await flushPromises()
    expect(surfaces(w).slice(2)).toEqual(['Two cards of the same item', 'Item card'])
    await w.get('.overlay-pair button[aria-label="Close"]').trigger('click')
    expect(surfaces(w).slice(2)).toEqual(['Item card'])
  })

  it('shows several cards beside the panel, each one with its own buttons', async () => {
    const w = await open('#/card/a/copy/1')
    const cards = () => w.findAll('.card .overlay-surface').map((c) => c.attributes('data-item'))
    await button(w, 'Pin this card').trigger('click')
    sendToShell({ type: 'openCard', itemId: 'b', copy: '1' })
    await flushPromises()
    expect(cards()).toEqual(['a', 'b'])
    expect(w.findAll('.card .pin').map((p) => p.attributes('aria-pressed'))).toEqual(['true', 'false'])
    // each item is read once: neither the pin nor another card reads it again
    expect(vi.mocked(api.items).mock.calls).toEqual([[{ key: 'a' }], [{ key: 'b' }]])
    await w.findAll('.card .close')[0].trigger('click')
    expect(cards()).toEqual(['b'])
  })

  it('shows the list of the copies beside the panel and the cards, until Escape, which then folds', async () => {
    const w = await open('#/copies/a')
    sendToShell({ type: 'openCard', itemId: 'a', copy: '1' })
    await flushPromises()
    expect(surfaces(w)).toEqual(['band', 'Search', 'List of the copies', 'Item card'])
    await press('Escape')
    expect(surfaces(w)).toEqual(['band', 'Search', 'Item card'])
    await press('Escape')
    expect(surfaces(w)).toEqual(['band'])
  })

  it('tells apart the cards of the copies of one item', async () => {
    const w = await open('#/card/a/copy/1/pinned')
    const pins = () => w.findAll('.card .pin').map((p) => p.attributes('aria-pressed'))
    sendToShell({ type: 'openCard', itemId: 'a', copy: '2' })
    await flushPromises()
    await w.findAll('.card .pin')[1].trigger('click')
    sendToShell({ type: 'openCard', itemId: 'a', copy: '3' })
    await flushPromises()
    expect(pins()).toEqual(['true', 'true', 'false'])
    // the card that closes is the one of the button, and the others are not read again
    vi.mocked(api.items).mockClear()
    await w.findAll('.card .close')[1].trigger('click')
    expect(pins()).toEqual(['true', 'false'])
    expect(api.items).not.toHaveBeenCalled()
  })

  it('marks in the buffer the item of the card whose button is clicked, and shows it on this card alone', async () => {
    const record = (id: string) => ({
      id,
      ownerId: '/Eikar',
      ownerName: 'Eikar',
      location: 'equipped',
      item: { name: id, quality: 'unique', category: 'helm', properties: [], setBonuses: [], socketed: [] },
    })
    vi.mocked(api.items).mockImplementation(({ key }) =>
      Promise.resolve({ entries: [{ key, items: [record(`copy of ${key}`)] }] } as unknown as ItemPage),
    )
    const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue({
      entries: [{ reference: '/Eikar.d2s|character|10-34|1|bb', itemId: 'copy of b' } as BufferedItem],
      removed: [],
      unverified: [],
    })
    const w = await open('#/card/a/copy/copy%20of%20a/pinned')
    sendToShell({ type: 'openCard', itemId: 'b', copy: 'copy of b' })
    await flushPromises()
    const buttons = () => w.findAll('.card .buffer')
    await buttons()[1].trigger('click')
    await flushPromises()
    expect(add.mock.calls).toEqual([['copy of b']])
    expect(buttons().map((b) => b.attributes('aria-pressed'))).toEqual(['false', 'true'])
  })

  it('keeps a pinned card once folded, which the mouse and the keyboard no longer reach', async () => {
    const w = await open('#/card/a/copy/1/pinned')
    const frozen = () => w.get('.card').element.closest('[inert]') !== null
    expect(frozen()).toBe(false)
    await press('Escape')
    expect(surfaces(w)).toEqual(['band', 'Item card'])
    expect(frozen()).toBe(true)
    await button(w, 'Open the overlay').trigger('click')
    expect(surfaces(w)).toEqual(['band', 'Search', 'Item card'])
    expect(frozen()).toBe(false)
  })

  it('shows nothing any more once the overlay is stopped, until the address changes', async () => {
    const w = await open('#/card/a/copy/1/pinned')
    sendToShell({ type: 'quit' })
    await flushPromises()
    expect(surfaces(w)).toEqual([])
    location.hash = '#/panel'
    await vi.waitFor(() => expect(surfaces(w)).toEqual(['band', 'Search']))
  })
})

describe('band', () => {
  const band = (w: VueWrapper) => w.get('.overlay-band')
  const DOWN = 'M6 9l6 6 6-6'
  const UP = 'M6 15l6-6 6 6'

  it('has a dot, an arrow and the place of a count, which a screen reader leaves out', async () => {
    const w = await open()
    expect(band(w).find('.dot').exists()).toBe(true)
    expect(band(w).find('svg').exists()).toBe(true)
    expect(band(w).text()).toBe('–')
    expect(band(w).get('.count').attributes('aria-hidden')).toBe('true')
  })

  it.each([
    ['en', true, 'on', 'The game is running.'],
    ['en', false, 'off', 'The game is not running.'],
    ['fr', true, 'on', 'Le jeu est lancé.'],
    ['fr', false, 'off', "Le jeu n'est pas lancé."],
  ])('tells by its dot, in words too, whether the game runs: %s, %s', async (language, gameRunning, dot, text) => {
    serve({}, 1, { language: language as Lang, gameRunning })
    const w = await open()
    expect(band(w).get('.dot').classes()).toEqual(['dot', dot])
    expect(band(w).get('.dot').attributes('title')).toBe(text)
    // a screen reader reads the name of the button, then this description
    expect(band(w).get('.dot').attributes('id')).toBe(band(w).attributes('aria-describedby'))
  })

  it('says nothing about the game before the first status', async () => {
    vi.mocked(api.status).mockReturnValue(new Promise(() => {}))
    const w = await open()
    expect(band(w).get('.dot').classes()).toEqual(['dot'])
    expect(band(w).get('.dot').attributes('title')).toBeUndefined()
  })

  it('follows the game at the next status, 2 s later while it runs, 10 s later otherwise', async () => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
    nativeShell()
    serve({}, 1, { gameRunning: true })
    const w = await open('#/band')
    const dot = () => band(w).get('.dot').classes('on')
    serve({}, 1, { gameRunning: false })
    await vi.advanceTimersByTimeAsync(2000)
    expect(dot()).toBe(false)
    serve({}, 1, { gameRunning: true })
    await vi.advanceTimersByTimeAsync(9999)
    expect(dot()).toBe(false)
    await vi.advanceTimersByTimeAsync(1)
    expect(dot()).toBe(true)
  })

  it.each([
    ['en', 'Open the overlay', 'Fold the overlay (Esc)'],
    ['fr', "Ouvrir l'overlay", "Replier l'overlay (Échap)"],
  ])('says what its click does, with an arrow that opens down and folds up (%s)', async (language, opens, folds) => {
    nativeShell()
    serve({}, 1, { language: language as Lang })
    const w = await open('#/band')
    const shown = () => [
      band(w).attributes('title'),
      band(w).attributes('aria-label'),
      band(w).get('path').attributes('d'),
    ]
    // before the answer of the window, the panel is folded
    expect(shown()).toEqual([opens, opens, DOWN])
    await order({ type: 'panel', open: true })
    expect(shown()).toEqual([folds, folds, UP])
    await order({ type: 'panel', open: false })
    expect(shown()).toEqual([opens, opens, DOWN])
  })
})

describe('language and opacity', () => {
  it('speaks the language of the settings of the user', async () => {
    vi.mocked(api.status).mockResolvedValue({ language: 'fr' } as Status)
    const w = await open('#/settings')
    expect(surfaces(w)).toEqual(['band', 'Réglages'])
    expect(w.find('button[aria-label="Recherche"]').exists()).toBe(true)
    expect(document.documentElement.lang).toBe('fr')
  })

  it('stays in the last known language while the backend does not answer', async () => {
    localStorage.setItem('lang', 'fr')
    vi.mocked(api.status).mockRejectedValue(new ApiError(0, 'OFFLINE', 'stopped'))
    expect(surfaces(await open('#/settings'))).toEqual(['band', 'Réglages'])
  })

  it('draws its surfaces at 50 % as long as the settings are not read', async () => {
    vi.mocked(api.settings).mockRejectedValue(new ApiError(0, 'OFFLINE', 'stopped'))
    await open()
    expect(opacity()).toBe('0.5')
  })

  it.each([
    '#/band',
    '#/panel',
    '#/settings',
    '#/card/a/copy/1',
  ])('draws %s at the opacity of the settings', async (hash) => {
    nativeShell()
    serve({ overlayOpacity: 80 }, 1)
    await open(hash)
    expect(opacity()).toBe('0.8')
  })

  // each window is a page of its own: only the version of the settings tells it that another one saved the opacity
  it('takes the opacity saved by another window, at the next status', async () => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
    nativeShell()
    serve({}, 1, { gameRunning: true })
    await open('#/band')
    serve({ overlayOpacity: 20 }, 2, { gameRunning: true })
    await vi.advanceTimersByTimeAsync(2000)
    expect(opacity()).toBe('0.2')
  })

  it.each(['#/band', '#/card/a/copy/1', '#/card/a/copy/1/with/better:2', '#/copies/a'])(
    'draws %s at the opacity that its window orders, then at the one saved',
    async (hash) => {
      vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
      nativeShell()
      serve({}, 1, { gameRunning: true })
      await open(hash)
      await order({ type: 'opacity', percent: 70 })
      expect(opacity()).toBe('0.7')
      // a status without a new opacity leaves the one of the slider
      await vi.advanceTimersByTimeAsync(2000)
      expect(opacity()).toBe('0.7')
      serve({ overlayOpacity: 20 }, 2, { gameRunning: true })
      await vi.advanceTimersByTimeAsync(2000)
      expect(opacity()).toBe('0.2')
    },
  )
})

describe('search that follows the status', () => {
  const answer = (name: string) =>
    ({ entries: [{ key: `item:${name}`, items: [{ id: name, item: { name } }] }], entryTotal: 1 }) as ItemPage
  const names = (w: VueWrapper) => w.findAll('.item-name').map((n) => n.text())

  /** window of the search, on the results of a text already typed */
  async function openSearch() {
    vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
    nativeShell()
    Object.assign(overlaySearch, { q: 'shako', filter: 'all', results: null, selected: null, error: '' })
    vi.spyOn(api, 'items').mockResolvedValue(answer('Old'))
    serve({}, 1, { gameRunning: true, revision: 'r1', gameModes: [] })
    const w = await open('#/panel')
    expect(names(w)).toEqual(['Old'])
    return w
  }
  afterEach(() => Object.assign(overlaySearch, { q: '', results: null }))

  it('searches again when the status announces other saves, and only then', async () => {
    const w = await openSearch()
    vi.mocked(api.items).mockClear().mockResolvedValue(answer('New'))
    await vi.advanceTimersByTimeAsync(2000)
    expect(api.items).not.toHaveBeenCalled()
    serve({}, 1, { gameRunning: true, revision: 'r2', gameModes: [] })
    await vi.advanceTimersByTimeAsync(2000)
    expect(api.items).toHaveBeenCalledTimes(1)
    expect(names(w)).toEqual(['New'])
  })

  it('says that the backend stopped, then shows its results again once the status answers', async () => {
    const w = await openSearch()
    vi.mocked(api.status).mockRejectedValue(new ApiError(0, 'OFFLINE', 'stopped'))
    await vi.advanceTimersByTimeAsync(2000)
    expect(w.get('.error-text').text()).toBe('Backend unreachable: is it running?')
    serve({}, 1, { gameRunning: true, revision: 'r1', gameModes: [] })
    await vi.advanceTimersByTimeAsync(2000)
    expect(w.find('.error-text').exists()).toBe(false)
    expect(names(w)).toEqual(['Old'])
    expect(api.items).toHaveBeenCalledTimes(1)
  })
})

describe('card opened from the search', () => {
  afterEach(() => Object.assign(overlaySearch, { q: '', results: null, selected: null }))

  it('is the one of the copy chosen by the keyboard alone, in the list of the result', async () => {
    const crest = {
      key: 'unique:248',
      items: ['Eikar', 'Ilda'].map((ownerName) => ({
        id: ownerName,
        ownerId: `/${ownerName}`,
        ownerName,
        item: { name: 'Harlequin Crest', quality: 'unique', properties: [], setBonuses: [], socketed: [] },
      })),
    }
    vi.spyOn(api, 'items').mockResolvedValue({ entries: [crest], entryTotal: 1 } as unknown as ItemPage)
    serve({}, 1, { gameModes: [] })
    Object.assign(overlaySearch, { q: 'shako', filter: 'all', results: null, selected: null, error: '' })
    const w = await open('#/panel')
    expect(surfaces(w)).toEqual(['band', 'Search'])
    const press = async (key: string) => {
      await w.get('input').trigger('keydown', { key })
      await flushPromises()
    }
    await press('ArrowDown')
    await press('Enter')
    expect(surfaces(w)).toEqual(['band', 'Search', 'List of the copies', 'Item card'])
    expect(w.get('.card .overlay-head .owner').text()).toBe('Eikar')
    await press('ArrowDown')
    await press('Enter')
    expect(surfaces(w)).toEqual(['band', 'Search', 'List of the copies', 'Item card'])
    expect(w.get('.card .overlay-head .owner').text()).toBe('Ilda')
    expect(api.items).toHaveBeenLastCalledWith({ key: 'unique:248' })
    expect(w.get('.card .tooltip .name').text()).toBe('Harlequin Crest')
    expect(w.findAll('[role="option"][aria-selected="true"]')).toHaveLength(1)
    await w.get('.card .close').trigger('click')
    expect(w.findAll('[role="option"][aria-selected="true"]')).toHaveLength(0)
  })
})

describe('list and card of the rows chosen one after the other', () => {
  const group = (key: string, name: string, ...owners: string[]) => ({
    key,
    items: owners.map((ownerName) => ({
      id: `${key}/${ownerName}`,
      ownerId: `/${ownerName}`,
      ownerName,
      item: { name, quality: 'unique', properties: [], setBonuses: [], socketed: [] },
    })),
  })
  const CREST = group('unique:248', 'Harlequin Crest', 'Eikar', 'Ilda')
  const ROCK = group('unique:7', 'Rockstopper', 'Lydia')
  const GAZE = group('unique:8', 'Vampire Gaze', 'Totoi', 'Valhara')
  const TUSK = group('unique:9', 'Howltusk', 'Totoi')
  afterEach(() => Object.assign(overlaySearch, { q: '', results: null, selected: null }))

  /** the search finds the four rows, in this order; `choose` clicks one, `cards` gives the owners of the open cards */
  async function openRows() {
    vi.spyOn(api, 'items').mockImplementation(({ key }) => {
      const entries = [CREST, ROCK, GAZE, TUSK].filter((g) => !key || g.key === key)
      return Promise.resolve({ entries, entryTotal: entries.length } as unknown as ItemPage)
    })
    serve({}, 1, { gameModes: [] })
    Object.assign(overlaySearch, { q: 'helm', filter: 'all', results: null, selected: null, error: '' })
    const w = await open('#/panel')
    const cards = () => w.findAll('.card .overlay-head .owner').map((o) => o.text())
    const choose = async (i: number) => {
      await w.findAll('[role="option"]')[i].trigger('click')
      await flushPromises()
    }
    return { w, cards, choose }
  }

  it.each([
    ['a click on another row with several copies', 0, ['Search', 'List of the copies', 'Item card'], ['Eikar']],
    ['a second click on its row', 1, ['Search'], []],
    ['a click on another row with a single copy', 3, ['Search', 'Item card'], ['Totoi']],
  ])('the card of a row with a single copy closes at %s', async (_, row, shown, owners) => {
    const { w, cards, choose } = await openRows()
    await choose(1)
    expect(cards()).toEqual(['Lydia'])
    await choose(row)
    expect(surfaces(w)).toEqual(['band', ...shown])
    expect(cards()).toEqual(owners)
  })

  // the list already holds the copies of the new text, whose rows are not there yet
  it.each([
    ['of the first copy of the list', false, 'Ilda'],
    ['of the copy chosen in the list meanwhile', true, 'Eikar'],
  ])('the answer to a text typed just before the click leaves the card %s', async (_, chooses, owner) => {
    const { w, cards, choose } = await openRows()
    const ILDA_FIRST = { ...CREST, items: [...CREST.items].reverse() }
    vi.mocked(api.items).mockResolvedValue({ entries: [ILDA_FIRST], entryTotal: 1 } as unknown as ItemPage)
    vi.useFakeTimers()
    onTestFinished(() => void vi.useRealTimers())
    await w.get('input').setValue('helm -mule')
    await choose(0)
    if (chooses) await w.findAll('.copies-list li button')[1].trigger('click')
    await vi.advanceTimersByTimeAsync(220)
    await flushPromises()
    expect(cards()).toEqual([owner])
    expect(w.findAll('.copies-list [aria-current] .owner').map((o) => o.text())).toEqual([owner])
  })

  it('a pinned card stays at a second click on its row', async () => {
    const { w, cards, choose } = await openRows()
    await choose(1)
    await w.get('.card .pin').trigger('click')
    await choose(1)
    expect(cards()).toEqual(['Lydia'])
  })

  it.each([
    ['a single copy', 1, ['Search', 'Item card', 'Item card'], ['Eikar', 'Lydia'], []],
    ['several copies', 2, ['Search', 'List of the copies', 'Item card', 'Item card'], ['Eikar', 'Totoi'], ['Totoi']],
  ])('the list and the card give way to another row, but no pinned card: one with %s', async (_, row, ...after) => {
    const [shown, owners, highlighted] = after
    const { w, cards, choose } = await openRows()
    await choose(0)
    await w.get('.card .pin').trigger('click')
    await w.findAll('.copies-list li button')[1].trigger('click')
    await flushPromises()
    expect(cards()).toEqual(['Eikar', 'Ilda'])
    await choose(row)
    expect(surfaces(w)).toEqual(['band', ...shown])
    expect(cards()).toEqual(owners)
    expect(w.findAll('.copies-list [aria-current] .owner').map((o) => o.text())).toEqual(highlighted)
  })
})

describe('card of an item without a copy to show, opened from the search', () => {
  beforeEach(() => {
    serve({}, 1, { gameModes: [] })
    vi.spyOn(api, 'items').mockResolvedValue({ entries: [], entryTotal: 0 } as unknown as ItemPage)
    vi.spyOn(api, 'reference').mockResolvedValue(referenceItem())
    vi.spyOn(api, 'catalogue').mockResolvedValue([])
  })
  const tooltips = (w: VueWrapper) => w.findAll('.tooltip .name').map((n) => n.text())

  it('is the reference card, alone in its window, which asks whether the panel is open', async () => {
    const posted = nativeShell()
    const w = await open('#/card/reference%3Aunique%3A154/pinned')
    expect(tooltips(w)).toEqual(['Bloodletter'])
    expect(w.get('.pin').attributes('aria-pressed')).toBe('true')
    expect(posted).toContainEqual({ type: 'askPanel' })
  })

  it('is a card like the others in the page of a browser: pinned, replaced, then closed', async () => {
    const w = await open('#/panel')
    sendToShell({ type: 'openCard', itemId: 'reference:unique:154' })
    await flushPromises()
    expect(surfaces(w)).toEqual(['band', 'Search', 'Item card'])
    expect(tooltips(w)).toEqual(['Bloodletter'])
    await w.get('.card .pin').trigger('click')
    expect(w.get('.card .pin').attributes('aria-pressed')).toBe('true')
    sendToShell({ type: 'openCard', itemId: 'unique:154', copy: '1' })
    await flushPromises()
    sendToShell({ type: 'openCard', itemId: 'reference:set:75' })
    await flushPromises()
    expect(surfaces(w)).toEqual(['band', 'Search', 'Item card', 'Item card'])
    expect(tooltips(w)).toHaveLength(2)
    await w.findAll('.card .close')[0].trigger('click')
    expect(w.findAll('.card [data-item]').map((c) => c.attributes('data-item'))).toEqual(['reference:set:75'])
  })
})
