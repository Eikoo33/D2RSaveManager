import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type Status } from '../api'
import { showView } from '../overlayFakeShell'
import type { ShellOrder } from '../overlayShell'
import { store } from '../store'
import OverlayApp from './OverlayApp.vue'

enableAutoUnmount(afterEach)

/** opens the page at an address, as a window of the overlay or a browser does */
async function open(hash = '') {
  location.hash = hash
  const w = mount(OverlayApp, { attachTo: document.body })
  await flushPromises()
  return w
}

/** the page runs in a window of the overlay: returns the messages it posts */
function nativeShell() {
  const posted: unknown[] = []
  vi.stubGlobal('ipc', { postMessage: (message: string) => posted.push(JSON.parse(message)) })
  return posted
}

/** surfaces shown, in the order of the page: the band, then the name of each framed one */
const surfaces = (w: VueWrapper) =>
  w.findAll('.overlay-band, .overlay-surface').map((s) => (s.classes('overlay-band') ? 'band' : s.attributes('aria-label')))

const button = (w: VueWrapper, label: string) => w.get(`button[aria-label="${label}"]`)
const press = async (key: string) => {
  window.dispatchEvent(new KeyboardEvent('keydown', { key }))
  await flushPromises()
}
const order = async (o: ShellOrder) => {
  window.overlayShell!.receive(o)
  await flushPromises()
}

beforeEach(() => {
  store.status = null
  localStorage.clear()
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en' } as Status)
})

afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
  location.hash = ''
  showView({ name: 'band' })
  document.documentElement.removeAttribute('style')
})

describe('page of a window of the overlay', () => {
  it.each([
    ['#/band', ['band']],
    ['#/panel', ['Search']],
    ['#/settings', ['Settings']],
    ['#/card/a', ['Item card']],
  ])('shows one view alone at %s', async (hash, shown) => {
    nativeShell()
    expect(surfaces(await open(hash))).toEqual(shown)
  })

  it('shows the item of its address, then the one that the window orders', async () => {
    nativeShell()
    const w = await open('#/card/char%3AEikar')
    expect(w.get('.overlay-surface').attributes('data-item')).toBe('char:Eikar')
    await order({ type: 'showCard', itemId: 'stash:1' })
    expect(w.get('.overlay-surface').attributes('data-item')).toBe('stash:1')
  })

  it('follows its address and the orders of the window', async () => {
    nativeShell()
    const w = await open('#/panel')
    location.hash = '#/settings'
    // the browser tells the change of the address later
    await vi.waitFor(() => expect(surfaces(w)).toEqual(['Settings']))
    await order({ type: 'showSearch' })
    expect(surfaces(w)).toEqual(['Search'])
    await order({ type: 'showSettings' })
    expect(surfaces(w)).toEqual(['Settings'])
  })

  it.each([
    ['#/band', 'Open or fold the overlay', { type: 'toggle' }],
    ['#/panel', 'Settings', { type: 'openSettings' }],
    ['#/panel', 'Fold (Esc)', { type: 'fold' }],
    ['#/settings', 'Search', { type: 'openSearch' }],
    ['#/settings', 'Fold (Esc)', { type: 'fold' }],
    ['#/card/a', 'Close', { type: 'closeCard' }],
  ])('at %s, the button "%s" asks the window and changes nothing itself', async (hash, label, message) => {
    const posted = nativeShell()
    const w = await open(hash)
    const before = surfaces(w)
    await button(w, label).trigger('click')
    expect(posted).toEqual([message])
    expect(surfaces(w)).toEqual(before)
  })

  it('asks the window to fold on Escape, and on no other key', async () => {
    const posted = nativeShell()
    await open('#/panel')
    await press('a')
    expect(posted).toEqual([])
    await press('Escape')
    expect(posted).toEqual([{ type: 'fold' }])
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
    await button(w, 'Open or fold the overlay').trigger('click')
    expect(surfaces(w)).toEqual(['band', 'Search'])
    await button(w, 'Open or fold the overlay').trigger('click')
    expect(surfaces(w)).toEqual(['band'])
  })

  it('folds the panel by its arrow and by Escape', async () => {
    const w = await open('#/panel')
    await button(w, 'Fold (Esc)').trigger('click')
    expect(surfaces(w)).toEqual(['band'])
    await button(w, 'Open or fold the overlay').trigger('click')
    await press('Escape')
    expect(surfaces(w)).toEqual(['band'])
  })

  it('goes from the search to the settings and back, in the panel', async () => {
    const w = await open('#/panel')
    await button(w, 'Settings').trigger('click')
    expect(surfaces(w)).toEqual(['band', 'Settings'])
    await button(w, 'Search').trigger('click')
    expect(surfaces(w)).toEqual(['band', 'Search'])
  })

  it('shows the card beside the panel, until it is closed or the overlay folded', async () => {
    const w = await open('#/card/a')
    expect(surfaces(w)).toEqual(['band', 'Search', 'Item card'])
    expect(w.get('.card .overlay-surface').attributes('data-item')).toBe('a')
    await button(w, 'Close').trigger('click')
    expect(surfaces(w)).toEqual(['band', 'Search'])
    await order({ type: 'showCard', itemId: 'b' })
    expect(surfaces(w)).toEqual(['band', 'Search', 'Item card'])
    await press('Escape')
    expect(surfaces(w)).toEqual(['band'])
  })

  it('obeys the same orders as in a window, even one that repeats its address', async () => {
    const w = await open('#/settings')
    await button(w, 'Search').trigger('click')
    await order({ type: 'showSettings' })
    expect(surfaces(w)).toEqual(['band', 'Settings'])
  })
})

describe('band', () => {
  it('has a dot, an arrow and the place of a count, which a screen reader leaves out', async () => {
    const w = await open()
    const band = w.get('.overlay-band')
    expect(band.find('.dot').exists()).toBe(true)
    expect(band.find('svg').exists()).toBe(true)
    expect(band.text()).toBe('–')
    expect(band.get('.count').attributes('aria-hidden')).toBe('true')
    expect(band.attributes('title')).toBe('Open or fold the overlay')
  })
})

describe('data followed by the page', () => {
  it('reads the status again every 10 s, whatever its view, and announces the saves that have changed', async () => {
    vi.useFakeTimers()
    store.revision = 0
    nativeShell()
    const status = (revision: string) => ({ language: 'en', revision }) as Status
    vi.mocked(api.status).mockResolvedValue(status('a'))
    const w = await open('#/card/a')
    expect(api.status).toHaveBeenCalledTimes(1)
    await vi.advanceTimersByTimeAsync(10000)
    expect(api.status).toHaveBeenCalledTimes(2)
    expect(store.revision).toBe(0)
    vi.mocked(api.status).mockResolvedValue(status('b'))
    await vi.advanceTimersByTimeAsync(10000)
    expect(store.revision).toBe(1)
    w.unmount()
    await vi.advanceTimersByTimeAsync(30000)
    expect(api.status).toHaveBeenCalledTimes(3)
  })
})

describe('language and opacity', () => {
  it('speaks the language of the settings of the user', async () => {
    vi.mocked(api.status).mockResolvedValue({ language: 'fr' } as Status)
    const w = await open('#/settings')
    expect(surfaces(w)).toEqual(['band', 'Réglages'])
    expect(w.find('button[aria-label="Replier (Échap)"]').exists()).toBe(true)
    expect(document.documentElement.lang).toBe('fr')
  })

  it('stays in the last known language while the backend does not answer', async () => {
    localStorage.setItem('lang', 'fr')
    vi.mocked(api.status).mockRejectedValue(new ApiError(0, 'OFFLINE', 'stopped'))
    expect(surfaces(await open('#/settings'))).toEqual(['band', 'Réglages'])
  })

  it('draws its surfaces at 50 % by default', async () => {
    await open()
    expect(document.documentElement.style.getPropertyValue('--overlay-opacity')).toBe('0.5')
  })
})
