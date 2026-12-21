import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type BackupOverview,
  type CollectionView as Collection,
  type Settings,
  type Status,
} from './api'
import { openFavourites, store, toast } from './store'
import { config } from './config'
import { formatDate } from './i18n'
import App from './App.vue'
import CharactersView from './components/CharactersView.vue'
import ItemsView from './components/ItemsView.vue'
import CollectionView from './components/CollectionView.vue'
import BackupView from './components/BackupView.vue'
import ScansView from './components/ScansView.vue'
import TransferView from './components/TransferView.vue'
import SettingsDialog from './components/SettingsDialog.vue'
import AboutDialog from './components/AboutDialog.vue'
import UpdateBanner from './components/UpdateBanner.vue'
import GameModePicker from './components/GameModePicker.vue'
// même résolution que le src du template : '/favicon.svg' au build, son contenu en ligne sous Vitest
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

/** collection commencée du mode affiché, avec `novelties` nouveautés */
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

/** application montée, vues filles remplacées par des bouchons, premier statut lu */
async function open() {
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
      },
    },
  })
  await flushPromises()
  return w
}
type Wrapper = Awaited<ReturnType<typeof open>>

/** vue affichée dans le contenu */
const shownView = (w: Wrapper) =>
  (Object.keys(VIEWS) as (keyof typeof VIEWS)[]).filter((k) => w.findComponent(VIEWS[k]).exists())

const tabButton = (w: Wrapper, label: string) => w.findAll('[role="tab"]').find((b) => b.text() === label)!
const rescanButton = (w: Wrapper) => w.findAll('button.ghost').find((b) => b.text() === '⟳')!
const settingsButton = (w: Wrapper) => w.findAll('button.ghost').find((b) => b.text() === '⚙')!
const aboutButton = (w: Wrapper) => w.findAll('button.ghost').find((b) => b.text() === 'ⓘ')!

enableAutoUnmount(afterEach)

beforeEach(() => {
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
  localStorage.clear()
  // langue de l'interface tant que le statut n'est pas lu
  localStorage.setItem('lang', 'en')
  store.status = null
  store.offline = false
  store.revision = 0
  store.toasts.splice(0)
  store.navigate = null
  store.openFavourites = null
  vi.spyOn(api, 'status').mockResolvedValue(status())
  // mode non verrouillé : les sélecteurs du mode sont montrés
  vi.spyOn(api, 'settings').mockResolvedValue({ gameModeLocked: false, settingsVersion: 1 } as Settings)
  vi.spyOn(api, 'backup').mockResolvedValue({ dir: 'D:/copies', settingsVersion: 1 } as BackupOverview)
  // la vue Collection, seule montée telle quelle : sa collection, sans nouveauté
  vi.spyOn(api, 'collection').mockResolvedValue(collectionView(0))
  // réglage des collections datées coupé : rien d'elles ne se montre
  vi.spyOn(api, 'datedCollections').mockResolvedValue({
    enabled: false,
    total: 688,
    dated: { state: 'none', startedAt: null, endedAt: null, found: 0 },
    trophies: [],
    trophiesReadable: true,
  })
  config.loaded = false
  config.settings = null
  config.backup = null
  config.version = undefined
})
afterEach(() => {
  vi.useRealTimers()
})

describe('en-tête', () => {
  it("affiche l'icône de l'application, la même que celle de l'onglet", async () => {
    const w = await open()
    const logo = w.find('.brand img.logo')
    expect(logo.attributes('src')).toBe(favicon)
    expect(w.find('.brand svg').exists()).toBe(false)
    expect(w.get('.brand h1').text()).toBe('D2R Save Manager')
  })

  it('affiche les compteurs du statut, dans la langue de l’interface', async () => {
    const w = await open()
    expect(w.get('.stats').text()).toBe('12 active · 3 archived · 4,567 items')
    const tabs = w.findAll('[role="tab"]').map((b) => b.text())
    expect(tabs).toEqual(['Characters', 'Items', 'Collection', 'Transfer', 'Backups', 'Scans'])
  })

  it('les affiche en français et règle la langue du document', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ language: 'fr' }))
    const w = await open()
    expect(w.get('.stats').text()).toBe('12 actifs · 3 archivés · 4 567 objets')
    expect(document.documentElement.lang).toBe('fr')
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
  ] as const)('accorde chaque compteur en %s pour %i', async (language, n, said) => {
    vi.mocked(api.status).mockResolvedValue(status({ language, characterCount: n, archivedCount: n, itemCount: n }))
    expect((await open()).get('.stats').text().replace(/\s+/g, ' ')).toBe(said)
  })

  it("n'affiche ni compteurs ni badge tant que le statut n'est pas connu", async () => {
    vi.mocked(api.status).mockReturnValue(new Promise(() => {}))
    const w = await open()
    expect(w.find('.stats').exists()).toBe(false)
    expect(w.find('.badge').exists()).toBe(false)
    expect(w.findComponent(GameModePicker).exists()).toBe(false)
    expect(rescanButton(w).attributes('title')).toBe('Reload saves')
  })

  it('écrit le mode affiché en toutes lettres, au-dessus de ses sélecteurs et des compteurs', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ gameMode: { gameKind: 'expansion', hardcore: true } }))
    const w = await open()
    const header = w.get('header.top')
    const picker = header.findComponent(GameModePicker)
    expect((picker.get('select.kind').element as HTMLSelectElement).value).toBe('expansion')
    expect((picker.get('select.hardcore').element as HTMLSelectElement).value).toBe('true')
    // un bloc à droite des onglets : le mode affiché, les sélecteurs, puis les compteurs
    const block = header.get('.spacer + .mode')
    expect([...block.element.children]).toEqual([
      block.get('.mode-shown').element,
      picker.element,
      block.get('.stats').element,
    ])
    expect(block.get('.mode-shown').text()).toBe('Expansion · Hardcore')
    expect(block.get('.mode-shown').attributes('title')).toBe('Game mode shown')
  })

  it('mode verrouillé : le mode affiché reste écrit, sans sélecteurs ni bouton', async () => {
    vi.mocked(api.settings).mockResolvedValue({ gameModeLocked: true } as Settings)
    const w = await open()
    expect(w.get('.mode-shown').text()).toBe('Reign of the Warlock · Softcore')
    expect(w.find('.mode select').exists()).toBe(false)
    expect(w.find('.mode button').exists()).toBe(false)
    expect(w.get('.mode .stats').text()).toBe('12 active · 3 archived · 4,567 items')
  })

  it('le mode affiché suit le statut, pas un choix non validé des sélecteurs, et se lit en français', async () => {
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

  it('signale que le jeu est lancé', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ gameRunning: true }))
    const w = await open()
    const badge = w.get('.badge.warn')
    expect(badge.text()).toBe('● Game running')
    expect(badge.attributes('title')).toBe('Close the game before moving characters')
  })

  it('ne le signale pas quand le jeu est fermé', async () => {
    const w = await open()
    expect(w.find('.badge').exists()).toBe(false)
  })

  it('propose le guide utilisateur en PDF, à côté des réglages', async () => {
    const w = await open()
    const guide = w.get('header a.ghost')
    expect(guide.text()).toBe('?')
    expect(guide.attributes('href')).toBe('/user-guide.pdf')
    expect(guide.attributes('download')).toBe('D2R-Save-Manager-user-guide.pdf')
    expect(guide.attributes('title')).toBe('User guide (PDF)')
    expect(guide.attributes('aria-label')).toBe('User guide (PDF)')
    expect(guide.element.nextElementSibling).toBe(settingsButton(w).element)
  })

  it('signale en français que le guide est en anglais', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ language: 'fr' }))
    const w = await open()
    const guide = w.get('header a.ghost')
    expect(guide.attributes('title')).toBe('Guide utilisateur (PDF, en anglais)')
    expect(guide.attributes('aria-label')).toBe('Guide utilisateur (PDF, en anglais)')
  })
})

describe('bulle du bouton de relecture', () => {
  const last = () => `Last scan: ${formatDate(Date.UTC(2026, 11, 8, 10, 30))}`

  it('indique le dernier scan et le scan automatique désactivé', async () => {
    const w = await open()
    expect(rescanButton(w).attributes('title')).toBe(`Reload saves\n${last()}\nautomatic scan disabled`)
  })

  it('indique la date du prochain scan automatique', async () => {
    const next = Date.UTC(2026, 11, 8, 10, 35)
    vi.mocked(api.status).mockResolvedValue(status({ nextScanAt: next, scanIntervalMinutes: 5 }))
    const w = await open()
    expect(rescanButton(w).attributes('title')).toBe(
      `Reload saves\n${last()}\nnext automatic scan: ${formatDate(next)}`,
    )
  })

  it('indique le scan en continu pendant que le jeu tourne', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ liveScan: true, nextScanAt: Date.UTC(2026, 11, 8, 10, 35) }))
    const w = await open()
    expect(rescanButton(w).attributes('title')).toBe(
      `Reload saves\n${last()}\ncontinuous scan: the game is running, saved files are picked up immediately`,
    )
  })
})

describe('onglets', () => {
  it("ouvre l'onglet Characters par défaut", async () => {
    const w = await open()
    expect(shownView(w)).toEqual(['characters'])
    expect(tabButton(w, 'Characters').classes()).toContain('on')
    expect(tabButton(w, 'Items').classes()).not.toContain('on')
  })

  it('change de vue au clic et retient l’onglet choisi', async () => {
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
      expect(shownView(w)).toEqual([view])
      expect(tabButton(w, label).classes()).toContain('on')
      expect(w.findAll('[role="tab"].on')).toHaveLength(1)
      expect(localStorage.getItem('tab')).toBe(view)
    }
  })

  it("place l'onglet Transfert après les objets, dans la langue de l'interface", async () => {
    const labels = async () => (await open()).findAll('[role="tab"]').map((b) => b.text())
    expect(await labels()).toEqual(['Characters', 'Items', 'Collection', 'Transfer', 'Backups', 'Scans'])
    vi.mocked(api.status).mockResolvedValue(status({ language: 'fr' }))
    expect(await labels()).toEqual(['Personnages', 'Objets', 'Collection', 'Transfert', 'Sauvegardes', 'Scans'])
  })

  it("rouvre l'onglet Collection retenu", async () => {
    localStorage.setItem('tab', 'collection')
    const w = await open()
    expect(shownView(w)).toEqual(['collection'])
    expect(tabButton(w, 'Collection').classes()).toContain('on')
  })

  it("rouvre l'onglet Transfert retenu", async () => {
    localStorage.setItem('tab', 'transfer')
    expect(shownView(await open())).toEqual(['transfer'])
  })

  it('rouvre le dernier onglet retenu', async () => {
    localStorage.setItem('tab', 'backup')
    const w = await open()
    expect(shownView(w)).toEqual(['backup'])
    expect(tabButton(w, 'Backups').classes()).toContain('on')
  })

  it('ignore un onglet retenu inconnu', async () => {
    localStorage.setItem('tab', 'bidon')
    const w = await open()
    expect(shownView(w)).toEqual(['characters'])
  })

  it("revient à l'onglet Characters pour ouvrir une fiche demandée ailleurs", async () => {
    const w = await open()
    await tabButton(w, 'Items').trigger('click')
    store.navigate = { kind: 'stash', id: 's1' }
    await flushPromises()
    expect(shownView(w)).toEqual(['characters'])
    expect(localStorage.getItem('tab')).toBe('characters')
  })

  it("passe à l'onglet Transfer pour ouvrir les favoris demandés ailleurs", async () => {
    const w = await open()
    await tabButton(w, 'Items').trigger('click')
    openFavourites('1a2b3c4d')
    await flushPromises()
    expect(shownView(w)).toEqual(['transfer'])
    expect(localStorage.getItem('tab')).toBe('transfer')
  })

  it("reste sur l'onglet courant quand la demande d'ouverture des favoris est effacée", async () => {
    openFavourites()
    const w = await open()
    await tabButton(w, 'Scans').trigger('click')
    store.openFavourites = null
    await flushPromises()
    expect(shownView(w)).toEqual(['scans'])
  })

  it("reste sur l'onglet courant quand la demande de navigation est effacée", async () => {
    store.navigate = { kind: 'character', id: 'c1' }
    const w = await open()
    await tabButton(w, 'Scans').trigger('click')
    store.navigate = null
    await flushPromises()
    expect(shownView(w)).toEqual(['scans'])
  })
})

describe("pastille des nouveautés de l'onglet Collection", () => {
  const collectionTab = (w: Wrapper) => w.findAll('[role="tab"]')[2]

  it('montre le nombre de trouvailles pas encore vues, annoncé en toutes lettres', async () => {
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
  ] as const)('accorde le nombre en %s : %i', async (language, n, text) => {
    vi.mocked(api.status).mockResolvedValue(status({ language, collectionNovelties: n }))
    const badge = collectionTab(await open()).get('.badge.novelties')
    expect([badge.attributes('aria-label'), badge.attributes('title')]).toEqual([text, text])
  })

  it("n'apparaît pas sans nouveauté", async () => {
    const w = await open()
    expect(collectionTab(w).text()).toBe('Collection')
    expect(w.find('.badge.novelties').exists()).toBe(false)
  })

  it("disparaît quand l'onglet Collection est consulté, et reste tant qu'il ne l'est pas", async () => {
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

describe('relecture des sauvegardes', () => {
  it('relit les sauvegardes, recharge les vues et le confirme', async () => {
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
    expect(w.get('.toast.info').text()).toBe('Saves reloaded')
    await vi.advanceTimersByTimeAsync(2000)
    expect(w.find('.toast').exists()).toBe(false)
  })

  it("affiche l'erreur et réactive le bouton si la relecture échoue", async () => {
    vi.spyOn(api, 'rescan').mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'Le jeu est lancé'))
    const w = await open()
    await rescanButton(w).trigger('click')
    await flushPromises()
    expect(w.get('.toast.error').text()).toBe('Le jeu est lancé')
    expect(rescanButton(w).attributes('disabled')).toBeUndefined()
    expect(store.revision).toBe(0)
  })
})

describe('suivi du statut', () => {
  it('relit le statut toutes les 10 s quand le jeu est fermé', async () => {
    await open()
    expect(api.status).toHaveBeenCalledTimes(1)
    await vi.advanceTimersByTimeAsync(9999)
    expect(api.status).toHaveBeenCalledTimes(1)
    await vi.advanceTimersByTimeAsync(1)
    expect(api.status).toHaveBeenCalledTimes(2)
  })

  it('toutes les 2 s pendant que le jeu tourne', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ gameRunning: true }))
    await open()
    await vi.advanceTimersByTimeAsync(1999)
    expect(api.status).toHaveBeenCalledTimes(1)
    await vi.advanceTimersByTimeAsync(1)
    expect(api.status).toHaveBeenCalledTimes(2)
  })

  it('continue de le relire quand le backend ne répond pas', async () => {
    vi.mocked(api.status).mockRejectedValue(new ApiError(0, 'OFFLINE', 'hors ligne'))
    await open()
    await vi.advanceTimersByTimeAsync(10000)
    expect(api.status).toHaveBeenCalledTimes(2)
  })

  it('recharge les vues quand les sauvegardes ont changé, pas à la première lecture', async () => {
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

  it("lit la configuration une seule fois au chargement de l'interface", async () => {
    await open()
    expect(config.settings).toEqual({ gameModeLocked: false, settingsVersion: 1 })
    expect(config.backup).toEqual({ dir: 'D:/copies', settingsVersion: 1 })
    await vi.advanceTimersByTimeAsync(30000)
    expect(api.status).toHaveBeenCalledTimes(4)
    expect(api.settings).toHaveBeenCalledTimes(1)
    expect(api.backup).toHaveBeenCalledTimes(1)
  })

  it('relit la configuration une fois quand le statut annonce une autre version, sans message', async () => {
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

  it('relecture en échec : retentée au statut suivant, une fois par statut', async () => {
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

  it('backend arrêté au chargement : la configuration est lue dès que le statut répond de nouveau', async () => {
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

  it("arrête de relire le statut une fois l'application fermée", async () => {
    const w = await open()
    w.unmount()
    await vi.advanceTimersByTimeAsync(60000)
    expect(api.status).toHaveBeenCalledTimes(1)
  })
})

describe('bandeaux et réglages', () => {
  it("signale que le backend ne répond pas", async () => {
    vi.mocked(api.status).mockRejectedValue(new ApiError(0, 'OFFLINE', 'hors ligne'))
    const w = await open()
    const banner = w.get('.banner.error')
    expect(banner.text()).toBe('The backend is not responding. Start it and reload the page.')
    expect(w.find('.banner.warn').exists()).toBe(false)
  })

  it("signale un dossier de sauvegardes introuvable et propose d'en changer", async () => {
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

  it('place le bandeau de nouvelle version après les bandeaux rouge et jaune, avant le contenu', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ savesDirExists: false }))
    const w = await open()
    const banner = w.findComponent(UpdateBanner).element
    expect(banner.previousElementSibling).toBe(w.get('.banner.warn').element)
    expect(banner.nextElementSibling).toBe(w.get('.content').element)
  })

  it("n'affiche aucun bandeau quand tout va bien", async () => {
    const w = await open()
    expect(w.find('.banner').exists()).toBe(false)
  })

  it('ouvre les réglages par le bouton ⚙ et les ferme à leur demande', async () => {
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

  it('ouvre la fenêtre À propos par le bouton ⓘ, juste après ⚙, et la ferme à sa demande', async () => {
    const w = await open()
    const icons = w.findAll('header button.ghost').map((b) => b.text())
    expect(icons.slice(icons.indexOf('⚙'))).toEqual(['⚙', 'ⓘ'])
    expect(aboutButton(w).attributes('title')).toBe('About')
    expect(aboutButton(w).attributes('aria-label')).toBe('About')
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
  it('une notification gardée a un bouton de fermeture nommé, pris au clavier ; les autres n’en ont pas', async () => {
    const w = await open()
    toast('Collection restored.', 'ok', null)
    toast('Saves reloaded', 'info')
    await flushPromises()
    const [kept, timed] = w.findAll('.toast')
    expect(timed.find('button').exists()).toBe(false)
    const close = kept.get('button.close')
    expect(kept.get('.text').text()).toBe('Collection restored.')
    expect(close.attributes()).toMatchObject({ type: 'button', 'aria-label': 'Close the message' })
    expect(close.classes()).toContain('ghost')
    await close.trigger('click')
    expect(w.findAll('.toast').map((t) => t.text())).toEqual(['Saves reloaded'])
  })

  it('en français', async () => {
    vi.mocked(api.status).mockResolvedValue(status({ language: 'fr' }))
    const w = await open()
    toast('Collection restaurée.', 'ok', null)
    await flushPromises()
    expect(w.get('.toast button.close').attributes('aria-label')).toBe('Fermer le message')
  })
})
