/** @module-tag integration */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type DescribedItem,
  type BackupOverview,
  type CollectionView as Collection,
  type ItemPage,
  type Settings,
  type Status,
} from './api'
import { openFavourites, openOwner, store, toast } from './store'
import { config } from './config'
import { CHARACTER, resetSheet } from './characterSheet.fixture'
import { list, page } from './favourites.fixture'
import { newScans, refreshScans, scanNow, scans } from './scans'
import { scanPage, scanRun } from './scans.fixture'
import { dismissVersion, newUpdateCheck, updateCheck } from './updateCheck'
import { formatDate } from './i18n'
import { views } from './views'
import App from './App.vue'
import source from './App.vue?raw'
import CharactersView from './components/characters/CharactersView.vue'
import ItemsView from './components/items/ItemsView.vue'
import CollectionView from './components/collection/CollectionView.vue'
import BackupView from './components/backups/BackupView.vue'
import ScansView from './components/scans/ScansView.vue'
import TransferView from './components/transfer/TransferView.vue'
import SettingsDialog from './components/settings/SettingsDialog.vue'
import AboutDialog from './components/shell/AboutDialog.vue'
import UpdateBanner from './components/shell/UpdateBanner.vue'
import GameModePicker from './components/shell/GameModePicker.vue'
// same resolution as the src of the template: '/favicon.svg' in the build, its inlined content under Vitest
import favicon from '/favicon.svg'

const VIEWS = {
  characters: CharactersView,
  items: ItemsView,
  collection: CollectionView,
  transfer: TransferView,
  backup: BackupView,
  scans: ScansView,
}

function status(over: Partial<Status> = {}): Status {
  return {
    version: '1.2.0',
    savesDir: '/saves',
    savesDirExists: true,
    language: 'en',
    itemLanguage: 'en',
    gameRunning: false,
    characterCount: 12,
    archivedCount: 3,
    itemCount: 4567,
    scannedAt: Date.UTC(2026, 11, 8, 10, 30),
    revision: 'r1',
    lastScanTrigger: 'STARTUP',
    scanIntervalMinutes: 0,
    nextScanAt: 0,
    muleRegex: '',
    gameMode: { gameKind: 'rotw', hardcore: false },
    gameModes: [{ gameKind: 'rotw', hardcore: false }],
    settingsVersion: 1,
    collectionNovelties: 0,
    ...over,
  }
}

/** started collection of the mode shown, with `novelties` new finds */
function collectionView(novelties: number): Collection {
  return {
    gameMode: { gameKind: 'rotw', hardcore: false },
    state: 'started',
    startedAt: Date.UTC(2026, 11, 1),
    found: 12,
    total: 688,
    novelties,
    originLabels: { chronicle: 'Chronicle', scan: 'Scan', foundBefore: 'Found before' },
    categories: [],
    lastFinds: [],
    progress: [],
  }
}

/** application mounted, child views replaced by stubs but the ones that `stubs` sets to false, first status read */
async function open(stubs: Record<string, boolean> = {}) {
  const w = mount(App, {
    global: {
      stubs: {
        CharactersView: true,
        ItemsView: true,
        TransferView: true,
        BackupView: true,
        ScansView: true,
        SettingsDialog: true,
        AboutDialog: true,
        DialogHost: true,
        UpdateBanner: true,
        ...stubs,
      },
    },
  })
  await flushPromises()
  return w
}
type Wrapper = Awaited<ReturnType<typeof open>>

/** view shown in the content */
const shownView = (w: Wrapper) =>
  (Object.keys(VIEWS) as (keyof typeof VIEWS)[]).filter((k) => w.findComponent(VIEWS[k]).exists())

const tabButton = (w: Wrapper, label: string) => w.findAll('[role="tab"]').find((b) => b.text() === label)!
/** button of the header by its sign */
const headerButton = (w: Wrapper, sign: string) =>
  w.findAll('.icons button').find((b) => b.get('.sign').text() === sign)!
const rescanButton = (w: Wrapper) => headerButton(w, '⟳')
const settingsButton = (w: Wrapper) => headerButton(w, '⚙')
const aboutButton = (w: Wrapper) => headerButton(w, 'ⓘ')

enableAutoUnmount(afterEach)

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
  localStorage.clear()
  // language of the interface until the status is read
  localStorage.setItem('lang', 'en')
  store.status = null
  store.offline = false
  store.revision = 0
  store.toasts.splice(0)
  store.navigate = null
  store.openFavourites = null
  vi.spyOn(api, 'status').mockResolvedValue(status())
  // mode not locked: the selectors of the mode are shown
  vi.spyOn(api, 'settings').mockResolvedValue({ gameModeLocked: false, settingsVersion: 1 } as Settings)
  vi.spyOn(api, 'backup').mockResolvedValue({ dir: 'D:/copies', settingsVersion: 1 } as BackupOverview)
  // the Collection view, the only one mounted as is: its collection, without a new find
  vi.spyOn(api, 'collection').mockResolvedValue(collectionView(0))
  // setting of the dated collections turned off: nothing of them is shown
  vi.spyOn(api, 'datedCollections').mockResolvedValue({
    enabled: false,
    total: 688,
    dated: { state: 'none', startedAt: null, endedAt: null, found: 0 },
    trophies: [],
    trophiesReadable: true,
  })
  Object.assign(scans, newScans())
  Object.assign(updateCheck, newUpdateCheck())
  config.loaded = false
  config.settings = null
  config.backup = null
  config.version = undefined
})
afterEach(() => {
  vi.useRealTimers()
})

describe('header', () => {
  it('shows the icon of the application, the same as the one of the browser tab', async () => {
    const w = await open()
    const logo = w.find('.brand img.logo')
    expect(logo.attributes('src')).toBe(favicon)
    expect(w.find('.brand svg').exists()).toBe(false)
    expect(w.get('.brand h1').text()).toBe('D2R Save Manager')
  })

  it('shows the counters of the status, in the language of the interface', async () => {
    const w = await open()
    expect(w.get('.stats').text()).toBe('12 active · 3 archived · 4,567 items')
    const tabs = w.findAll('[role="tab"]').map((b) => b.text())
    expect(tabs).toEqual(['Characters', 'Items', 'Collection', 'Transfer', 'Backups', 'Scans'])
  })

  it('shows them in French and sets the language of the document', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ language: 'fr' }))
    const w = await open()
    expect(w.get('.stats').text()).toBe('12 actifs · 3 archivés · 4 567 objets')
    expect(document.documentElement.lang).toBe('fr')
    expect(rescanButton(w).attributes('title')).toMatch(/^Scanner maintenant\n/)
    vi.mocked(api.status).mockResolvedValue(status({ language: 'en' }))
    await vi.advanceTimersByTimeAsync(10000)
    expect(document.documentElement.lang).toBe('en')
    expect(w.get('.stats').text()).toBe('12 active · 3 archived · 4,567 items')
  })

  it.each([
    ['en', 1, '1 active · 1 archived · 1 item'],
    ['en', 0, '0 active · 0 archived · 0 items'],
    ['fr', 1, '1 actif · 1 archivé · 1 objet'],
    ['fr', 0, '0 actif · 0 archivé · 0 objet'],
  ] as const)('uses the right plural for each counter in %s for %i', async (language, n, said) => {
    vi.mocked(api.status).mockResolvedValue(status({ language, characterCount: n, archivedCount: n, itemCount: n }))
    expect((await open()).get('.stats').text().replace(/\s+/g, ' ')).toBe(said)
  })

  it('shows neither counters nor badge until the status is known', async () => {
    vi.mocked(api.status).mockReturnValue(new Promise(() => {}))
    const w = await open()
    expect(w.find('.stats').exists()).toBe(false)
    expect(w.find('.badge').exists()).toBe(false)
    expect(w.findComponent(GameModePicker).exists()).toBe(false)
    expect(rescanButton(w).attributes('title')).toBe('Scan now')
  })

  it('writes the mode shown in full, above its selectors and the counters', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ gameMode: { gameKind: 'expansion', hardcore: true } }))
    const w = await open()
    const header = w.get('header.top')
    const picker = header.findComponent(GameModePicker)
    expect((picker.get('select.kind').element as HTMLSelectElement).value).toBe('expansion')
    expect((picker.get('select.hardcore').element as HTMLSelectElement).value).toBe('true')
    // a block on the right of the tabs: the mode shown, the selectors, then the counters
    const block = header.get('.spacer + .mode')
    expect([...block.element.children]).toEqual([
      block.get('.mode-shown').element,
      picker.element,
      block.get('.stats').element,
    ])
    expect(block.get('.mode-shown').text()).toBe('Expansion · Hardcore')
    expect(block.get('.mode-shown').attributes('title')).toBe('Game mode shown')
  })

  it('locked mode: the mode shown stays written, without selectors nor button', async () => {
    vi.mocked(api.settings).mockResolvedValue({ gameModeLocked: true, settingsVersion: 1 } as Settings)
    const w = await open()
    expect(w.get('.mode-shown').text()).toBe('Reign of the Warlock · Softcore')
    expect(w.find('.mode select').exists()).toBe(false)
    expect(w.find('.mode button').exists()).toBe(false)
    expect(w.get('.mode .stats').text()).toBe('12 active · 3 archived · 4,567 items')
  })

  it('locked mode: marked by a padlock, which leaves with the lock', async () => {
    vi.mocked(api.settings).mockResolvedValue({ gameModeLocked: true, settingsVersion: 1 } as Settings)
    const w = await open()
    expect(w.get('.mode').classes()).toContain('locked')
    expect(w.get('.mode-shown .padlock svg').attributes('aria-hidden')).toBe('true')
    config.settings = { gameModeLocked: false } as Settings
    await flushPromises()
    expect(w.get('.mode').classes()).not.toContain('locked')
    expect(w.find('.padlock').exists()).toBe(false)
  })

  it.each([
    ['en', 'The game mode is locked. Unlock it in the settings.'],
    ['fr', 'Le mode de jeu est verrouillé. Déverrouillez-le dans les paramètres.'],
  ] as const)('locked mode: the padlock tells in %s where to unlock it, and is no button', async (language, tip) => {
    vi.mocked(api.status).mockResolvedValue(status({ language }))
    vi.mocked(api.settings).mockResolvedValue({ gameModeLocked: true, settingsVersion: 1 } as Settings)
    const padlock = (await open()).get('.mode-shown .padlock')
    // on an HTML element: a browser shows no tip for the title attribute of an svg
    expect(padlock.element.tagName).toBe('SPAN')
    expect(padlock.attributes()).toMatchObject({ role: 'img', title: tip, 'aria-label': tip })
  })

  it('shows no padlock while the settings are not read', async () => {
    vi.mocked(api.settings).mockReturnValue(new Promise(() => {}))
    const w = await open()
    expect(w.get('.mode').classes()).not.toContain('locked')
    expect(w.find('.padlock').exists()).toBe(false)
  })

  it('the mode shown follows the status, not an unconfirmed choice of the selectors, and reads in French', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ language: 'fr' }))
    const w = await open()
    await w.get('select.kind').setValue('expansion')
    await w.get('select.hardcore').setValue('true')
    expect(w.get('.mode-shown').text()).toBe('Reign of the Warlock · Softcore')
    expect(w.get('.mode-shown').attributes('title')).toBe('Mode de jeu affiché')
    const expansion = { gameKind: 'expansion', hardcore: false } as const
    vi.mocked(api.status).mockResolvedValue(status({ language: 'fr', gameMode: expansion }))
    await vi.advanceTimersByTimeAsync(10000)
    expect(w.get('.mode-shown').text()).toBe('Expansion · Softcore')
  })

  it('tells that the game is running', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ gameRunning: true }))
    const w = await open()
    const badge = w.get('.badge.warn')
    expect(badge.text()).toBe('● Game running')
    expect(badge.attributes('title')).toBe('Close the game before moving characters')
  })

  it('does not tell it when the game is closed', async () => {
    const w = await open()
    expect(w.find('.badge').exists()).toBe(false)
  })

  it('offers the user guide as a PDF, next to the settings', async () => {
    const w = await open()
    const guide = w.get('header a.ghost')
    expect(guide.get('.sign').text()).toBe('?')
    expect(guide.attributes('href')).toBe('/user-guide.pdf')
    expect(guide.attributes('download')).toBe('D2R-Save-Manager-user-guide.pdf')
    expect(guide.attributes('title')).toBe('User guide (PDF)')
    expect(guide.attributes('aria-label')).toBe('User guide (PDF)')
    expect(guide.element.nextElementSibling).toBe(settingsButton(w).element)
  })

  it('keeps its four buttons in one group, which goes to the next line as a whole in a narrow window', async () => {
    const w = await open()
    expect(w.findAll('header .icons > .ghost').map((b) => b.get('.sign').text())).toEqual(['⟳', '?', '⚙', 'ⓘ'])
  })

  it.each([
    ['en', ['Scan', 'Guide', 'Settings', 'About']],
    ['fr', ['Scanner', 'Guide', 'Réglages', 'À propos']],
  ] as const)('writes a word in %s under the sign of each button', async (language, words) => {
    vi.mocked(api.status).mockResolvedValue(status({ language }))
    const buttons = (await open()).findAll('header .icons > .ghost')
    expect(buttons.map((b) => b.get('.sign + .word').text())).toEqual(words)
    // the sign is a drawing: a screen reader reads the word
    for (const b of buttons) expect(b.get('.sign').attributes('aria-hidden')).toBe('true')
  })

  it.each([
    ['en', 'Version 1.3 is available.'],
    ['fr', 'La version 1.3 est disponible.'],
  ] as const)('marks the About button in %s while a newer version exists, even ignored', async (language, tip) => {
    vi.mocked(api.status).mockResolvedValue(status({ language }))
    dismissVersion('1.3')
    const w = await open()
    expect(w.find('.icons .news').exists()).toBe(false)
    Object.assign(updateCheck, { done: true, latest: { version: '1.3', url: 'https://github.com/x' } })
    await flushPromises()
    expect(w.findAll('.icons .news')).toHaveLength(1)
    expect(aboutButton(w).get('.news').attributes()).toMatchObject({ role: 'img', title: tip, 'aria-label': tip })
  })

  it('tells in French that the guide is in English', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ language: 'fr' }))
    const w = await open()
    const guide = w.get('header a.ghost')
    expect(guide.attributes('title')).toBe('Guide utilisateur (PDF, en anglais)')
    expect(guide.attributes('aria-label')).toBe('Guide utilisateur (PDF, en anglais)')
  })
})

describe('header in a narrow window', () => {
  /** rules of the scoped style that apply up to `width` px */
  const upTo = (width: number) => source.split(`@media (max-width: ${width}px) {`)[1]?.split('\n}')[0]

  it('up to 1900 px, takes the title off the screen, still read by a screen reader next to the logo', () => {
    const title = /\.brand h1 \{([^}]*)\}/.exec(upTo(1900) ?? '')?.[1]
    expect(title).toContain('position: absolute;')
    expect(title).toContain('width: 1px;')
    expect(title).toContain('clip-path: inset(50%);')
    expect(source).not.toMatch(/h1 \{\s*display: none/)
  })

  it('keeps the size of the tabs down to 1440 px: tighter below, the French header stays on one line', () => {
    expect(upTo(1900)).not.toContain('.tabs')
    expect(upTo(1439)).toContain('--header-gap: 10px;')
    expect(upTo(1439)).toContain('--tab-inset: 7px;')
  })

  it('up to 1270 px, brings everything closer: the French header with new finds holds on one line at 1100 px', () => {
    expect(upTo(1270)).toContain('padding-inline: 8px;')
    expect(upTo(1270)).toMatch(/\.tabs \{\s*--tab-inset: 5px;\s*gap: 0;/)
    expect(upTo(1270)).toMatch(/\.icons \{\s*gap: 0;/)
    expect(upTo(1270)).toContain('width: 44px;')
    const thresholds = [...source.matchAll(/@media \(max-width: (\d+)px\)/g)].map(([, width]) => width)
    expect(thresholds).toEqual(['1900', '1439', '1270'])
  })

  it('gives the same width to the four buttons, whatever their word', () => {
    const box = /\n\.icons \.ghost \{([^}]*)\}/.exec(source)![1]
    expect(box).toContain('width: 52px;')
    // the whole width for the word: "Réglages" takes 45 px
    expect(box).toContain('padding: 2px 0;')
  })
})

describe('tooltip of the reload button', () => {
  const last = () => `Last scan: ${formatDate(Date.UTC(2026, 11, 8, 10, 30))}`

  it('gives the last scan and the disabled automatic scan', async () => {
    const w = await open()
    expect(rescanButton(w).attributes('title')).toBe(`Scan now\n${last()}\nautomatic scan disabled`)
  })

  it('gives the date of the next automatic scan', async () => {
    const next = Date.UTC(2026, 11, 8, 10, 35)
    vi.mocked(api.status).mockResolvedValue(status({ nextScanAt: next, scanIntervalMinutes: 5 }))
    const w = await open()
    expect(rescanButton(w).attributes('title')).toBe(
      `Scan now\n${last()}\nnext automatic scan: ${formatDate(next)}`,
    )
  })

  it('gives the continuous scan while the game runs', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ liveScan: true, nextScanAt: Date.UTC(2026, 11, 8, 10, 35) }))
    const w = await open()
    expect(rescanButton(w).attributes('title')).toBe(
      `Scan now\n${last()}\ncontinuous scan: the game is running, saved files are picked up immediately`,
    )
  })
})

describe('tabs', () => {
  it('opens the Characters tab by default', async () => {
    const w = await open()
    expect(shownView(w)).toEqual(['characters'])
    expect(tabButton(w, 'Characters').attributes('aria-selected')).toBe('true')
    expect(tabButton(w, 'Items').attributes('aria-selected')).toBe('false')
  })

  it('changes the view on click and remembers the tab chosen', async () => {
    const w = await open()
    for (const [label, view] of [
      ['Items', 'items'],
      ['Collection', 'collection'],
      ['Transfer', 'transfer'],
      ['Backups', 'backup'],
      ['Scans', 'scans'],
      ['Characters', 'characters'],
    ] as const) {
      await tabButton(w, label).trigger('click')
      // the file of the view is loaded
      await flushPromises()
      expect(shownView(w)).toEqual([view])
      expect(w.findAll('[role="tab"][aria-selected="true"]').map((tab) => tab.text())).toEqual([label])
      expect(w.findAll('[role="tab"][aria-selected="false"]')).toHaveLength(5)
      expect(localStorage.getItem('tab')).toBe(view)
    }
  })

  it('places the Transfer tab after the items, in the language of the interface', async () => {
    const labels = async () => (await open()).findAll('[role="tab"]').map((b) => b.text())
    expect(await labels()).toEqual(['Characters', 'Items', 'Collection', 'Transfer', 'Backups', 'Scans'])
    vi.mocked(api.status).mockResolvedValue(status({ language: 'fr' }))
    expect(await labels()).toEqual(['Personnages', 'Objets', 'Collection', 'Transfert', 'Sauvegardes', 'Scans'])
  })

  it('reopens the remembered Collection tab', async () => {
    localStorage.setItem('tab', 'collection')
    const w = await open()
    expect(shownView(w)).toEqual(['collection'])
    expect(tabButton(w, 'Collection').attributes('aria-selected')).toBe('true')
  })

  it('reopens the remembered Transfer tab', async () => {
    localStorage.setItem('tab', 'transfer')
    expect(shownView(await open())).toEqual(['transfer'])
  })

  it('reopens the last remembered tab', async () => {
    localStorage.setItem('tab', 'backup')
    const w = await open()
    expect(shownView(w)).toEqual(['backup'])
    expect(tabButton(w, 'Backups').attributes('aria-selected')).toBe('true')
  })

  it('ignores an unknown remembered tab', async () => {
    localStorage.setItem('tab', 'bidon')
    const w = await open()
    expect(shownView(w)).toEqual(['characters'])
  })

  it('goes back to the Characters tab to open a sheet requested elsewhere', async () => {
    const w = await open()
    await tabButton(w, 'Items').trigger('click')
    store.navigate = { kind: 'stash', id: 's1' }
    await flushPromises()
    expect(shownView(w)).toEqual(['characters'])
    expect(localStorage.getItem('tab')).toBe('characters')
  })

  it('switches to the Transfer tab to open the favourites requested elsewhere', async () => {
    const w = await open()
    await tabButton(w, 'Items').trigger('click')
    openFavourites({ id: '1a2b3c4d', item: { name: 'Venom Grip' } as DescribedItem })
    await flushPromises()
    expect(shownView(w)).toEqual(['transfer'])
    expect(localStorage.getItem('tab')).toBe('transfer')
  })

  it('stays on the current tab when the request to open the favourites is cleared', async () => {
    openFavourites()
    const w = await open()
    await tabButton(w, 'Scans').trigger('click')
    store.openFavourites = null
    await flushPromises()
    expect(shownView(w)).toEqual(['scans'])
  })

  it('stays on the current tab when the navigation request is cleared', async () => {
    store.navigate = { kind: 'character', id: 'c1' }
    const w = await open()
    await tabButton(w, 'Scans').trigger('click')
    store.navigate = null
    await flushPromises()
    expect(shownView(w)).toEqual(['scans'])
  })
})

describe('views loaded on demand', () => {
  type View = keyof typeof VIEWS
  /** holds the load of the file of a view; the function returned ends it */
  function holdLoad(view: View) {
    const load = views[view]
    let end!: () => void
    const held = new Promise<void>((resolve) => (end = resolve))
    vi.spyOn(views, view).mockImplementation((() => held.then(load)) as never)
    return end
  }

  it('loads the file of a tab only when the tab is opened', async () => {
    const loads = (Object.keys(VIEWS) as View[]).map((k) => [k, vi.spyOn(views, k)] as const)
    const loaded = () => loads.filter(([, load]) => load.mock.calls.length > 0).map(([k]) => k)
    const w = await open()
    expect(loaded()).toEqual(['characters'])
    await tabButton(w, 'Transfer').trigger('click')
    expect(loaded()).toEqual(['characters', 'transfer'])
  })

  it('a tab left while its file loads is neither shown nor consulted; it is when the user comes back', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ collectionNovelties: 3 }))
    vi.mocked(api.collection).mockResolvedValue(collectionView(3))
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 3 })
    const end = holdLoad('collection')
    const w = await open()
    await w.findAll('[role="tab"]')[2].trigger('click')
    await tabButton(w, 'Items').trigger('click')
    end()
    await flushPromises()
    expect(shownView(w)).toEqual(['items'])
    expect(seen).not.toHaveBeenCalled()
    await w.findAll('[role="tab"]')[2].trigger('click')
    await flushPromises()
    expect(shownView(w)).toEqual(['collection'])
    expect(seen).toHaveBeenCalledOnce()
  })

  it('keeps a loaded view alive behind the other tabs', async () => {
    const w = await open()
    const first = w.getComponent(CharactersView).element
    await tabButton(w, 'Items').trigger('click')
    await flushPromises()
    expect(first.isConnected).toBe(false)
    await tabButton(w, 'Characters').trigger('click')
    await flushPromises()
    expect(w.getComponent(CharactersView).element).toBe(first)
  })

  it('opens the sheet asked while the Characters tab loads, once the tab is there', async () => {
    localStorage.setItem('tab', 'items')
    vi.spyOn(api, 'folders').mockResolvedValue([
      { name: '', label: 'Saves', active: true, characterCount: 1, holdsOtherModes: false },
    ])
    vi.spyOn(api, 'characters').mockResolvedValue([CHARACTER])
    vi.spyOn(api, 'stashes').mockResolvedValue([])
    resetSheet()
    // the status is read by the application
    store.status = null
    const end = holdLoad('characters')
    const w = await open({ CharactersView: false })
    openOwner('character', CHARACTER.id)
    await flushPromises()
    expect(shownView(w)).toEqual([])
    expect(api.character).not.toHaveBeenCalled()
    end()
    await flushPromises()
    expect(w.get('.drawer .sheet-name').text()).toBe('Azula')
    expect(store.navigate).toBeNull()
  })

  it('shows the favourites asked while the Transfer tab loads, once the tab is there', async () => {
    vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
    vi.spyOn(api, 'buffer').mockResolvedValue({ entries: [], removed: [], unverified: [] })
    const end = holdLoad('transfer')
    const w = await open({ TransferView: false })
    openFavourites({ id: '1a2b3c4d', item: { name: 'Venom Grip' } as DescribedItem })
    await flushPromises()
    expect(shownView(w)).toEqual([])
    end()
    await flushPromises()
    expect(w.get('.transfer-view [aria-selected="true"]').text()).toBe('Favourites')
    expect(w.get('.transfer-view .item-filter').text()).toContain('Lists of Venom Grip')
  })
})

describe('scroll position of a tab, back from another one', () => {
  const FOLDER = { name: '', label: 'Saves', active: true, characterCount: 1, holdsOtherModes: false }
  const NO_ITEM = page([])
  const TAB_NAMES = ['Characters', 'Items', 'Collection', 'Transfer', 'Backups', 'Scans']

  beforeEach(() => {
    // the status is read by the application
    resetSheet()
    store.status = null
    store.revision = 0
    vi.spyOn(api, 'folders').mockResolvedValue([FOLDER, { ...FOLDER, name: 'Old', label: 'Old', active: false }])
    const old = { ...CHARACTER, id: 'Old/Bor', name: 'Bor', folder: 'Old' }
    vi.spyOn(api, 'characters').mockResolvedValue([CHARACTER, old])
    vi.spyOn(api, 'stashes').mockResolvedValue([])
  })

  async function show(w: Wrapper, name: string) {
    await tabButton(w, name).trigger('click')
    await flushPromises()
  }
  /** scrolls elements of the tab shown */
  function scroll(elements: Element[], top: number) {
    for (const el of elements) el.scrollTop = top
  }
  /** another tab takes the place of the one shown: the browser forgets the position of what leaves the page */
  async function leave(w: Wrapper) {
    const left = [...w.get('.content').element.querySelectorAll('*')]
    await show(w, left.some((el) => el.matches('scans-view-stub')) ? 'Backups' : 'Scans')
    for (const el of left) el.scrollTo(0, 0)
  }
  async function newScan() {
    store.revision++
    await flushPromises()
  }

  it.each(TAB_NAMES)('%s comes back where it was left, up and down and sideways', async (name) => {
    const w = await open({ CollectionView: true })
    await show(w, name)
    const area = w.get('.content > *').element
    area.scrollTo(40, 300)
    await leave(w)
    await show(w, name)
    expect(w.get('.content > *').element).toBe(area)
    expect([area.scrollLeft, area.scrollTop]).toEqual([40, 300])
    // back at its top, it forgets the former position
    area.scrollTo(0, 0)
    await leave(w)
    await show(w, name)
    expect([area.scrollLeft, area.scrollTop]).toEqual([0, 0])
  })

  it.each([
    ['Characters', () => openOwner('character', '/Nobody')],
    ['Transfer', () => openFavourites()],
  ])('%s opens at its top when another tab asks it to show something', async (name, ask) => {
    const w = await open()
    await show(w, name)
    const area = w.get('.content > *').element
    scroll([area], 300)
    await leave(w)
    ask()
    await flushPromises()
    expect(w.get('.content > *').element).toBe(area)
    expect(area.scrollTop).toBe(0)
  })

  it('stays after a new status, and is the top once another game mode is shown', async () => {
    const w = await open()
    const area = w.get('.content > *').element
    const next = async (hardcore: boolean) => {
      scroll([area], 300)
      await leave(w)
      store.status = status({ gameMode: { gameKind: 'rotw', hardcore } })
      await flushPromises()
      await show(w, 'Characters')
      return area.scrollTop
    }
    expect(await next(false)).toBe(300)
    expect(await next(true)).toBe(0)
  })

  it('the grid of the characters keeps it in the same folder, not once this folder is gone', async () => {
    const w = await open({ CharactersView: false })
    await w.findAll('.sidebar .label').find((l) => l.text() === 'Old')!.trigger('click')
    const grid = w.get('.grid-wrap').element
    scroll([grid], 300)
    await leave(w)
    await newScan()
    await show(w, 'Characters')
    expect(grid.scrollTop).toBe(300)
    await leave(w)
    vi.mocked(api.folders).mockResolvedValue([FOLDER])
    await newScan()
    await show(w, 'Characters')
    expect(w.get('.grid-wrap').element).toBe(grid)
    expect(grid.scrollTop).toBe(0)
  })

  it('the sheet of a character keeps it on the same tab, not once this tab is gone', async () => {
    const w = await open({ CharactersView: false })
    await w.get('.grid-wrap .card').trigger('click')
    await flushPromises()
    await show(w, 'Skills')
    const sheet = w.get('.detail').element
    scroll([sheet], 300)
    await leave(w)
    await newScan()
    await show(w, 'Characters')
    expect(sheet.scrollTop).toBe(300)
    await leave(w)
    // the character is now a mule, whose sheet has no Skills tab
    store.status = status({ muleRegex: 'Azula' })
    await flushPromises()
    await show(w, 'Characters')
    expect(w.get('.detail').element).toBe(sheet)
    expect(sheet.scrollTop).toBe(0)
  })

  it('the items of a favourite list keep it, not once another list takes their place', async () => {
    vi.spyOn(api, 'items').mockResolvedValue(NO_ITEM)
    const lists = [list('For Ilda'), list('Magic find')]
    vi.mocked(api.favourites).mockResolvedValue({ lists })
    localStorage.setItem('transferTab', 'favourites')
    const w = await open({ TransferView: false })
    await show(w, 'Transfer')
    const entries = w.get('.entries-column .window-body').element
    scroll([entries], 300)
    await leave(w)
    await show(w, 'Transfer')
    expect(entries.scrollTop).toBe(300)
    await leave(w)
    vi.mocked(api.favourites).mockResolvedValue({ lists: lists.slice(1) })
    await newScan()
    await show(w, 'Transfer')
    expect(w.get('.entries-column .window-body').element).toBe(entries)
    expect(entries.scrollTop).toBe(0)
  })

  describe('Items tab', () => {
    /** the list of the Items tab, scrolled, and its reads */
    async function items() {
      const read = vi.spyOn(api, 'items').mockResolvedValue(NO_ITEM)
      const w = await open({ ItemsView: false })
      await show(w, 'Items')
      const list = w.get('.results .list').element
      scroll([list, w.get('.filters').element], 900)
      read.mockClear()
      return { w, list, read }
    }

    it('the list keeps it without another read, even when the results were read again meanwhile', async () => {
      const { w, list, read } = await items()
      const focus = document.activeElement
      await leave(w)
      await show(w, 'Items')
      expect([list.scrollTop, w.get('.filters').element.scrollTop]).toEqual([900, 900])
      expect(read).not.toHaveBeenCalled()
      expect(document.activeElement).toBe(focus)
      await leave(w)
      await newScan()
      expect(read).toHaveBeenCalled()
      await show(w, 'Items')
      expect(list.scrollTop).toBe(900)
    })

    it('the list is at its top when a new search has answered meanwhile, the filters stay', async () => {
      const { w, list, read } = await items()
      let answer!: (found: ItemPage) => void
      read.mockReturnValueOnce(new Promise((resolve) => (answer = resolve)))
      await w.get('.toolbar select').setValue('owner')
      await leave(w)
      answer(NO_ITEM)
      await flushPromises()
      await show(w, 'Items')
      expect([list.scrollTop, w.get('.filters').element.scrollTop]).toEqual([0, 900])
    })
  })
})

describe('badge of the new finds of the Collection tab', () => {
  const collectionTab = (w: Wrapper) => w.findAll('[role="tab"]')[2]

  it('shows the number of finds not seen yet, announced in full', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ collectionNovelties: 3 }))
    const w = await open()
    const badge = collectionTab(w).get('.badge.novelties')
    expect(badge.text()).toBe('3')
    expect(badge.attributes('role')).toBe('img')
    expect(badge.attributes('aria-label')).toBe('3 new finds')
    expect(badge.attributes('title')).toBe('3 new finds')
    expect(collectionTab(w).text()).toBe('Collection 3')
    expect(w.findAll('.badge.novelties')).toHaveLength(1)
  })

  it.each([
    ['en', 1, '1 new find'],
    ['fr', 1, '1 nouvelle trouvaille'],
    ['fr', 2, '2 nouvelles trouvailles'],
  ] as const)('uses the right plural in %s: %i', async (language, n, text) => {
    vi.mocked(api.status).mockResolvedValue(status({ language, collectionNovelties: n }))
    const badge = collectionTab(await open()).get('.badge.novelties')
    expect([badge.attributes('aria-label'), badge.attributes('title')]).toEqual([text, text])
  })

  it('does not appear without a new find', async () => {
    const w = await open()
    expect(collectionTab(w).text()).toBe('Collection')
    expect(w.find('.badge.novelties').exists()).toBe(false)
  })

  it('disappears when the Collection tab is opened, and stays until then', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ collectionNovelties: 3 }))
    vi.mocked(api.collection).mockResolvedValue(collectionView(3))
    const seen = vi.spyOn(api, 'markCollectionSeen').mockResolvedValue({ seen: 3 })
    const w = await open()
    await vi.advanceTimersByTimeAsync(10000)
    expect(seen).not.toHaveBeenCalled()
    expect(collectionTab(w).find('.badge.novelties').exists()).toBe(true)
    vi.mocked(api.status).mockResolvedValue(status({ collectionNovelties: 0 }))
    await collectionTab(w).trigger('click')
    await flushPromises()
    expect(seen).toHaveBeenCalledOnce()
    expect(collectionTab(w).find('.badge.novelties').exists()).toBe(false)
  })
})

describe('reload of the saves', () => {
  it('reads the saves again, reloads the views and confirms it', async () => {
    let done!: (s: Status) => void
    const rescan = vi.spyOn(api, 'rescan').mockReturnValue(new Promise((r) => (done = r)))
    const w = await open()
    const calls = vi.mocked(api.status).mock.calls.length
    await rescanButton(w).trigger('click')
    expect(rescan).toHaveBeenCalledOnce()
    expect(rescanButton(w).attributes('disabled')).toBeDefined()
    done(status())
    await flushPromises()
    expect(rescanButton(w).attributes('disabled')).toBeUndefined()
    expect(store.revision).toBe(1)
    expect(vi.mocked(api.status).mock.calls.length).toBe(calls + 1)
    expect(w.get('.toast').text()).toBe('Scan done')
    await vi.advanceTimersByTimeAsync(2000)
    expect(w.find('.toast').exists()).toBe(false)
  })

  it('shows the first page of the history of the scans, like the button of the Scans tab', async () => {
    vi.spyOn(api, 'rescan').mockResolvedValue(status())
    const read = vi.spyOn(api, 'scans').mockResolvedValue(scanPage([scanRun(1)], 45))
    const w = await open()
    await refreshScans()
    scans.runs.page = 2
    await rescanButton(w).trigger('click')
    await flushPromises()
    expect(scans.runs.page).toBe(0)
    expect(read.mock.calls.slice(2)).toEqual([
      [0, 20, false],
      [0, 1],
    ])
  })

  it('disables its button while the Scans tab waits for a scan', async () => {
    let done!: (s: Status) => void
    vi.spyOn(api, 'rescan').mockReturnValue(new Promise((r) => (done = r)))
    const w = await open()
    const scan = scanNow()
    await flushPromises()
    expect(rescanButton(w).attributes('disabled')).toBeDefined()
    done(status())
    await scan
    await flushPromises()
    expect(rescanButton(w).attributes('disabled')).toBeUndefined()
  })

  it('shows the error and enables the button again when the reload fails', async () => {
    vi.spyOn(api, 'rescan').mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'Le jeu est lancé'))
    const w = await open()
    await rescanButton(w).trigger('click')
    await flushPromises()
    expect(w.get('.toast .error-text').text()).toBe('Le jeu est lancé')
    expect(rescanButton(w).attributes('disabled')).toBeUndefined()
    expect(store.revision).toBe(0)
  })
})

describe('status polling', () => {
  it('reads the status every 10 s when the game is closed', async () => {
    await open()
    expect(api.status).toHaveBeenCalledTimes(1)
    await vi.advanceTimersByTimeAsync(9999)
    expect(api.status).toHaveBeenCalledTimes(1)
    await vi.advanceTimersByTimeAsync(1)
    expect(api.status).toHaveBeenCalledTimes(2)
  })

  it('every 2 s while the game runs', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ gameRunning: true }))
    await open()
    await vi.advanceTimersByTimeAsync(1999)
    expect(api.status).toHaveBeenCalledTimes(1)
    await vi.advanceTimersByTimeAsync(1)
    expect(api.status).toHaveBeenCalledTimes(2)
  })

  it('keeps reading it when the backend does not answer', async () => {
    vi.mocked(api.status).mockRejectedValue(new ApiError(0, 'OFFLINE', 'hors ligne'))
    await open()
    await vi.advanceTimersByTimeAsync(10000)
    expect(api.status).toHaveBeenCalledTimes(2)
  })

  it('reloads the views when the saves have changed, not at the first reading', async () => {
    vi.mocked(api.status)
      .mockResolvedValueOnce(status({ revision: 'a' }))
      .mockResolvedValueOnce(status({ revision: 'a' }))
      .mockResolvedValueOnce(status({ revision: 'b' }))
    await open()
    expect(store.revision).toBe(0)
    await vi.advanceTimersByTimeAsync(10000)
    expect(store.revision).toBe(0)
    await vi.advanceTimersByTimeAsync(10000)
    expect(store.revision).toBe(1)
  })

  it('reads the configuration only once when the interface loads', async () => {
    await open()
    expect(config.settings).toEqual({ gameModeLocked: false, settingsVersion: 1 })
    expect(config.backup).toEqual({ dir: 'D:/copies', settingsVersion: 1 })
    await vi.advanceTimersByTimeAsync(30000)
    expect(api.status).toHaveBeenCalledTimes(4)
    expect(api.settings).toHaveBeenCalledTimes(1)
    expect(api.backup).toHaveBeenCalledTimes(1)
  })

  it('reads the configuration again once when the status announces another version, without a message', async () => {
    await open()
    vi.mocked(api.status).mockResolvedValue(status({ settingsVersion: 2 }))
    vi.mocked(api.settings).mockResolvedValue({ gameModeLocked: true, settingsVersion: 2 } as Settings)
    vi.mocked(api.backup).mockResolvedValue({ dir: 'E:/copies', settingsVersion: 2 } as BackupOverview)
    await vi.advanceTimersByTimeAsync(10000)
    expect(config.settings).toEqual({ gameModeLocked: true, settingsVersion: 2 })
    expect(config.backup).toEqual({ dir: 'E:/copies', settingsVersion: 2 })
    await vi.advanceTimersByTimeAsync(20000)
    expect(api.settings).toHaveBeenCalledTimes(2)
    expect(api.backup).toHaveBeenCalledTimes(2)
    expect(store.toasts).toEqual([])
  })

  it('failed reading: tried again at the next status, once per status', async () => {
    await open()
    vi.mocked(api.status).mockResolvedValue(status({ settingsVersion: 2 }))
    vi.mocked(api.settings).mockRejectedValue(new ApiError(0, 'OFFLINE', 'hors ligne'))
    await vi.advanceTimersByTimeAsync(10000)
    expect(api.settings).toHaveBeenCalledTimes(2)
    expect(config.settings).toEqual({ gameModeLocked: false, settingsVersion: 1 })
    vi.mocked(api.settings).mockResolvedValue({ gameModeLocked: true, settingsVersion: 2 } as Settings)
    vi.mocked(api.backup).mockResolvedValue({ dir: 'E:/copies', settingsVersion: 2 } as BackupOverview)
    await vi.advanceTimersByTimeAsync(10000)
    expect(api.settings).toHaveBeenCalledTimes(3)
    expect(config.settings).toEqual({ gameModeLocked: true, settingsVersion: 2 })
    expect(store.toasts).toEqual([])
  })

  it('backend stopped at load: the configuration is read as soon as the status answers again', async () => {
    vi.mocked(api.status).mockRejectedValue(new ApiError(0, 'OFFLINE', 'hors ligne'))
    vi.mocked(api.settings).mockRejectedValue(new ApiError(0, 'OFFLINE', 'hors ligne'))
    await open()
    expect(config.settings).toBeNull()
    vi.mocked(api.status).mockResolvedValue(status())
    vi.mocked(api.settings).mockResolvedValue({ gameModeLocked: true, settingsVersion: 1 } as Settings)
    await vi.advanceTimersByTimeAsync(10000)
    expect(config.settings).toEqual({ gameModeLocked: true, settingsVersion: 1 })
    await vi.advanceTimersByTimeAsync(10000)
    expect(api.settings).toHaveBeenCalledTimes(2)
    expect(store.toasts).toEqual([])
  })

  it('stops reading the status once the application is closed', async () => {
    const w = await open()
    w.unmount()
    await vi.advanceTimersByTimeAsync(60000)
    expect(api.status).toHaveBeenCalledTimes(1)
  })
})

describe('banners and settings', () => {
  it('tells that the backend does not answer', async () => {
    vi.mocked(api.status).mockRejectedValue(new ApiError(0, 'OFFLINE', 'hors ligne'))
    const w = await open()
    const banner = w.get('.banner.error')
    expect(banner.text()).toBe('The backend is not responding. Start it and reload the page.')
    expect(w.find('.banner.warn').exists()).toBe(false)
  })

  it('tells that the saves folder is not found and offers to change it', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ savesDirExists: false, savesDir: '/introuvable' }))
    const w = await open()
    const banner = w.get('.banner.warn')
    expect(banner.text()).toContain('Saves folder not found:')
    expect(banner.get('button.small').text()).toBe('Change')
    expect(banner.get('code').text()).toBe('/introuvable')
    expect(w.findComponent(SettingsDialog).exists()).toBe(false)
    await banner.get('button.small').trigger('click')
    expect(w.findComponent(SettingsDialog).exists()).toBe(true)
  })

  it('places the banner of a new version after the red and yellow banners, before the content', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ savesDirExists: false }))
    const w = await open()
    const banner = w.findComponent(UpdateBanner).element
    expect(banner.previousElementSibling).toBe(w.get('.banner.warn').element)
    expect(banner.nextElementSibling).toBe(w.get('.content').element)
  })

  it('shows no banner when all is well', async () => {
    const w = await open()
    expect(w.find('.banner').exists()).toBe(false)
  })

  it('opens the settings with the ⚙ button and closes them at their request', async () => {
    const w = await open()
    expect(settingsButton(w).attributes('title')).toBe('Settings')
    expect(w.findComponent(SettingsDialog).exists()).toBe(false)
    await settingsButton(w).trigger('click')
    const dialog = w.findComponent(SettingsDialog)
    expect(dialog.exists()).toBe(true)
    dialog.vm.$emit('close')
    await flushPromises()
    expect(w.findComponent(SettingsDialog).exists()).toBe(false)
  })

  it('opens the tab that the settings ask for', async () => {
    const w = await open()
    await settingsButton(w).trigger('click')
    w.findComponent(SettingsDialog).vm.$emit('openTab', 'scans')
    await flushPromises()
    expect(w.get('nav [aria-selected="true"]').text()).toBe('Scans')
  })

  it('opens the About window with the ⓘ button, just after ⚙, and closes it at its request', async () => {
    const w = await open()
    const icons = w.findAll('header button.ghost').map((b) => b.get('.sign').text())
    expect(icons.slice(icons.indexOf('⚙'))).toEqual(['⚙', 'ⓘ'])
    expect(aboutButton(w).attributes('title')).toBe('About')
    // no aria-label: it would hide the dot of a newer version from a screen reader
    expect(aboutButton(w).attributes('aria-label')).toBeUndefined()
    expect(w.findComponent(AboutDialog).exists()).toBe(false)
    await aboutButton(w).trigger('click')
    const dialog = w.findComponent(AboutDialog)
    expect(dialog.exists()).toBe(true)
    dialog.vm.$emit('close')
    await flushPromises()
    expect(w.findComponent(AboutDialog).exists()).toBe(false)
  })
})

describe('notifications', () => {
  it('writes the text of a failure in the red of the errors, the text of the other messages in the ordinary colour', async () => {
    const w = await open()
    toast('Folder created', 'ok')
    toast('Scan done', 'info')
    toast('Disk full', 'error')
    await flushPromises()
    expect(w.get('.toasts').attributes('aria-live')).toBe('polite')
    expect(w.findAll('.toast .text').map((x) => [x.text(), x.classes('error-text')])).toEqual([
      ['Folder created', false],
      ['Scan done', false],
      ['Disk full', true],
    ])
  })

  it('a notification that stays has a named close button, reachable with the keyboard; the others have none', async () => {
    const w = await open()
    toast('Collection restored.', 'ok', null)
    toast('Scan done', 'info')
    await flushPromises()
    const [kept, timed] = w.findAll('.toast')
    expect(timed.find('button').exists()).toBe(false)
    const close = kept.get('button.close')
    expect(kept.get('.text').text()).toBe('Collection restored.')
    expect(close.attributes()).toMatchObject({ type: 'button', 'aria-label': 'Close the message' })
    expect(close.classes()).toContain('ghost')
    await close.trigger('click')
    expect(w.findAll('.toast').map((t) => t.text())).toEqual(['Scan done'])
  })

  it('runs the action of a notification once: its button takes the notification away', async () => {
    const w = await open()
    const run = vi.fn()
    toast('Shako removed', 'ok', 4500, { label: 'Undo', run })
    await flushPromises()
    const button = w.get('.toast .text + button.action')
    expect(button.text()).toBe('Undo')
    expect(button.attributes('type')).toBe('button')
    expect(button.classes()).toContain('small')
    expect(button.classes()).not.toContain('ghost')
    await button.trigger('click')
    expect(run).toHaveBeenCalledOnce()
    expect(w.find('.toast').exists()).toBe(false)
  })

  it('in French', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ language: 'fr' }))
    const w = await open()
    toast('Collection restaurée.', 'ok', null)
    await flushPromises()
    expect(w.get('.toast button.close').attributes('aria-label')).toBe('Fermer le message')
  })
})
