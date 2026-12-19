import { enableAutoUnmount, flushPromises, mount, type DOMWrapper, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type BufferedItem,
  type BufferView,
  type CharacterInfo,
  type DescribedItem,
  type FavouritesView,
  type GameMode,
  type ItemRecord,
  type MovePreview,
  type Status,
  type StashInfo,
} from '../api'
import { dialog } from '../dialogs'
import { endItemDrag } from '../itemDrag'
import { moveBuffer } from '../moveBuffer'
import { clearPicks, isPicked, togglePick } from '../selection'
import { store } from '../store'
import MoveView from './MoveView.vue'
import { characterStats } from '../statValues.fixture'

/** objet d'Azula : son id d'API, son nom, son empreinte, à l'emplacement `location` ; décrit pour sa fiche */
const rec = (n: number, name: string, location: string, x = 0, y = 0) =>
  ({
    id: `/Azula#${n}`,
    item: {
      name,
      code: 'hax',
      category: 'weap',
      quality: 'unique',
      invWidth: 1,
      invHeight: 1,
      equipSlots: [4, 5, 11, 12],
      identified: true,
      properties: [],
      setBonuses: [],
      socketed: [],
    } as unknown as DescribedItem,
    contentHash: `hash-${n}`,
    compact: false,
    duplicateId: false,
    ownerType: 'character',
    ownerId: '/Azula',
    ownerName: 'Azula',
    folder: '',
    location,
    x,
    y,
  }) as ItemRecord

const SHAKO = rec(1, 'Shako', 'inventory', 0, 0)
const RING = rec(2, 'Ring', 'stash', 4, 4)

const CHARACTERS = [
  { id: '/Azula', name: 'Azula', folder: '', archived: false, hasMercenary: false, hasCube: false },
] as CharacterInfo[]
const STASHES = [{ id: '/Shared.d2i', name: 'Shared stash', normalTabs: 2 }] as StashInfo[]

/** aperçu accepté, sans avertissement */
const preview = (over: Partial<MovePreview> = {}): MovePreview => ({
  location: 'stash-tab-1',
  locationLabel: 'Tab 1',
  x: 4,
  y: 2,
  contentHash: 'hash-1',
  warnings: [],
  ...over,
})

let characters: ReturnType<typeof vi.spyOn>
let stashes: ReturnType<typeof vi.spyOn>
let characterSheet: ReturnType<typeof vi.spyOn>
let stashItems: ReturnType<typeof vi.spyOn>
let previewMove: ReturnType<typeof vi.spyOn>
let moveItem: ReturnType<typeof vi.spyOn>
let bufferRead: ReturnType<typeof vi.spyOn>
let bufferAdd: ReturnType<typeof vi.spyOn>
let bufferRemove: ReturnType<typeof vi.spyOn>
let favouritesRead: ReturnType<typeof vi.spyOn>

/** objet du tampon : la charme d'Azula, dans son inventaire */
const CHARM: BufferedItem = {
  reference: '/Azula.d2s|character|1012-1034|4104371330|e83120aeac99aa76',
  name: 'Ruby Small Charm',
  itemId: '/Azula#5',
  ownerId: '/Azula',
  folder: '',
  location: 'inventory',
  locationLabel: 'Inventory',
  x: 2,
  y: 0,
  invWidth: 1,
  invHeight: 1,
  equipSlots: [],
  contentHash: 'e83120aeac99aa76',
  duplicateId: false,
  item: {
    name: 'Ruby Small Charm',
    code: 'cm1',
    category: 'char',
    quality: 'magic',
    invWidth: 1,
    invHeight: 1,
    equipSlots: [] as number[],
    identified: true,
    properties: [],
    setBonuses: [],
    socketed: [],
  } as unknown as DescribedItem,
}
const bufferView = (over: Partial<BufferView> = {}): BufferView => ({
  entries: [],
  removed: [],
  unverified: [],
  ...over,
})

enableAutoUnmount(afterEach)

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }

beforeEach(() => {
  // mode affiché qui a des sauvegardes (le cas d'un mode vide est testé à part)
  store.status = { language: 'en', gameMode: ROTW, gameModes: [ROTW] } as Status
  store.revision = 0
  store.toasts.splice(0)
  dialog.current = null
  moveBuffer.entries = []
  moveBuffer.unverified = []
  moveBuffer.notices = []
  moveBuffer.loadError = null
  clearPicks()
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en', gameMode: ROTW, gameModes: [ROTW] } as Status)
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
  characters = vi.spyOn(api, 'characters').mockResolvedValue(CHARACTERS)
  stashes = vi.spyOn(api, 'stashes').mockResolvedValue(STASHES)
  characterSheet = vi
    .spyOn(api, 'character')
    .mockResolvedValue({
      character: CHARACTERS[0],
      items: [SHAKO, RING],
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      stats: characterStats(),
      mercenaryStats: null,
      mercenary: null,
      experience: null,
      quests: [],
      skills: { trees: [], itemSkills: [], bonuses: [[], []] },
    })
  stashItems = vi.spyOn(api, 'stash').mockResolvedValue({ items: [], hiddenCells: [], hiddenItems: [] })
  previewMove = vi.spyOn(api, 'previewItemMove').mockResolvedValue(preview())
  moveItem = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
  bufferRead = vi.spyOn(api, 'buffer').mockResolvedValue(bufferView())
  bufferAdd = vi.spyOn(api, 'addToBuffer').mockResolvedValue(bufferView())
  bufferRemove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(bufferView())
  favouritesRead = vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
  localStorage.removeItem('favouritesPanel')
})

/** onglet Transfert : Azula à gauche, le coffre partagé à droite */
async function open() {
  const w = mount(MoveView)
  await flushPromises()
  const [left, right] = w.findAll('.owner-panel')
  await left.findAll('select.owner')[0].setValue('/Azula')
  await right.get('button.stash-owner').trigger('click')
  await flushPromises()
  return w
}

const panels = (w: VueWrapper) => w.findAll('.owner-panel')
/** tuile d'un objet d'Azula, par son nom */
const tile = (w: VueWrapper, name: string) => panels(w)[0].findAll('.tile').find((b) => b.attributes('title') === name)!
/** case (x, y) de l'onglet `tab` du coffre partagé, à droite */
const stashCell = (w: VueWrapper, tab: number, x: number, y: number) =>
  panels(w)[1].findAll('section.panel')[tab - 1].findAll('.drop-cell')[y * 10 + x]

/** glisse l'objet sur la cible (case ou emplacement) et attend l'aperçu et le déplacement */
async function dragTo(from: DOMWrapper<Element>, to: DOMWrapper<Element>) {
  await from.trigger('dragstart', { dataTransfer: new DataTransfer() })
  await to.trigger('drop')
  await flushPromises()
}

describe('onglet Transfert : propriétaires', () => {
  it('montre deux panneaux côte à côte, chacun avec la liste des personnages actifs et le bouton du coffre', async () => {
    const w = mount(MoveView)
    await flushPromises()
    expect(panels(w)).toHaveLength(2)
    for (const p of panels(w)) {
      expect(p.findAll('select.owner').map((l) => l.findAll('option').map((o) => o.text()))).toEqual([
        ['Active character…', 'Azula'],
      ])
      expect(p.findAll('button.stash-owner').map((b) => b.text())).toEqual(['Shared stash'])
    }
    expect(w.find('.load-error').exists()).toBe(false)
    expect(w.find('.no-save').exists()).toBe(false)
  })

  it('mode affiché sans aucune sauvegarde : le dit en nommant le mode, au lieu de panneaux vides', async () => {
    store.status = { ...store.status!, gameMode: { gameKind: 'rotw', hardcore: true }, gameModes: [] }
    characters.mockResolvedValue([])
    stashes.mockResolvedValue([])
    const w = mount(MoveView)
    await flushPromises()
    expect(w.get('.no-save').text()).toBe('No save in Reign of the Warlock, Hardcore.')
  })

  it('occupe toute la largeur, sans centrage sur la largeur des pages', () => {
    const classes = mount(MoveView).classes()
    expect(classes).toContain('move-view')
    expect(classes).not.toContain('centred-page')
  })

  it("explique en haut de l'onglet comment déplacer et choisir un objet", async () => {
    const w = mount(MoveView)
    await flushPromises()
    expect(w.get('.help').text()).toBe(
      'Drag an item onto a cell or a slot to move it; click an item to pick it for “Move to…”.',
    )
    store.status = { ...store.status!, language: 'fr' }
    await flushPromises()
    expect(w.get('.help').text()).toBe(
      'Glissez un objet sur une case ou un emplacement pour le déplacer ; ' +
        'cliquez sur un objet pour le choisir pour « Déplacer vers… ».',
    )
  })

  it('montre chaque propriétaire choisi dans son panneau', async () => {
    const w = await open()
    expect(panels(w)[0].findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Shako', 'Ring'])
    expect(panels(w)[1].findAll('.panel-title').map((t) => t.text())).toEqual(['Tab 1 (0)', 'Tab 2 (0)'])
  })

  it('dit pourquoi les propriétaires ne se lisent pas, puis les relit quand les sauvegardes changent', async () => {
    characters.mockRejectedValueOnce(new ApiError(0, 'OFFLINE', 'The backend is not responding'))
    const w = mount(MoveView)
    await flushPromises()
    const error = w.get('.load-error')
    expect(error.text()).toBe('The backend is not responding')
    expect(error.classes()).toContain('error-text')
    expect(panels(w)[0].findAll('select.owner')).toHaveLength(0)
    expect(panels(w)[0].findAll('button.stash-owner')).toHaveLength(0)
    store.revision++
    await flushPromises()
    expect(w.find('.load-error').exists()).toBe(false)
    expect(panels(w)[0].findAll('select.owner')).toHaveLength(1)
    expect(panels(w)[0].findAll('button.stash-owner')).toHaveLength(1)
    expect(stashes).toHaveBeenCalledTimes(2)
  })
})

describe('onglet Transfert : sélection', () => {
  it('montre la barre de la sélection, avec « Move to… », dès qu’un objet est choisi', async () => {
    const w = await open()
    expect(w.find('.move-selection').exists()).toBe(false)
    await tile(w, 'Shako').trigger('click')
    expect(w.get('.move-selection').text()).toContain('1 item selected')
    expect(w.get('.move-selection').findAll('button').map((b) => b.text())).toEqual([
      'Unselect all',
      'Move to…',
      'Add to a list…',
    ])
  })
})

describe('onglet Transfert : glisser-déposer', () => {
  it("vérifie le dépôt par l'aperçu, puis déplace l'objet avec son empreinte vers la case choisie", async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    const dest = { owner: '/Shared.d2i', place: 'stash-tab-1', cell: { x: 4, y: 2 } }
    expect(previewMove).toHaveBeenCalledWith('/Azula#1', dest)
    expect(moveItem).toHaveBeenCalledWith('/Azula#1', 'hash-1', dest)
    expect(previewMove.mock.invocationCallOrder[0]).toBeLessThan(moveItem.mock.invocationCallOrder[0])
  })

  it('après le déplacement, relit les deux panneaux, rafraîchit les vues et le confirme', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(store.revision).toBe(1)
    expect(characterSheet).toHaveBeenCalledTimes(2)
    expect(stashItems).toHaveBeenCalledTimes(2)
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['ok', 'Shako moved to Shared stash']])
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it("déplace aussi à l'intérieur d'un panneau, vers un emplacement d'équipement", async () => {
    const w = await open()
    await dragTo(tile(w, 'Ring'), panels(w)[0].findAll('.slot')[1])
    const dest = { owner: '/Azula', place: 'equipped', slot: 1 }
    expect(moveItem).toHaveBeenCalledWith('/Azula#2', 'hash-2', dest)
    expect(store.toasts.map((t) => t.text)).toEqual(['Ring moved to Azula'])
  })

  it("retire l'objet déplacé de la sélection", async () => {
    togglePick(SHAKO)
    togglePick(RING)
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 2, 0, 0))
    expect(isPicked('/Azula#1')).toBe(false)
    expect(isPicked('/Azula#2')).toBe(true)
  })

  it("ne déplace pas un objet dont l'aperçu a des avertissements, et les montre en nommant l'objet", async () => {
    previewMove.mockResolvedValue(
      preview({
        warnings: [
          { kind: 'level', message: 'Requires level 60 (is 42)', required: 60, actual: 42, base: null },
          { kind: 'strength', message: 'Requires 50 strength (has 30)', required: 50, actual: 30, base: 30 },
        ],
      }),
    )
    const w = await open()
    await dragTo(tile(w, 'Shako'), panels(w)[0].findAll('.slot')[1])
    expect(moveItem).not.toHaveBeenCalled()
    expect(store.revision).toBe(0)
    const result = w.get('.drop-result')
    expect(result.get('.not-moved').text()).toBe('Shako not moved:')
    expect(result.findAll('.warnings li').map((li) => li.text())).toEqual([
      'Requires level 60 (is 42)',
      'Requires 50 strength (has 30)',
    ])
  })

  it("le dit en français", async () => {
    store.status = { ...store.status!, language: 'fr' }
    previewMove.mockResolvedValue(
      preview({ warnings: [{ kind: 'class', message: 'Réservé au Paladin', required: 3, actual: 1, base: null }] }),
    )
    const w = await open()
    await dragTo(tile(w, 'Shako'), panels(w)[0].findAll('.slot')[1])
    expect(w.get('.drop-result .not-moved').text()).toBe('Objet non déplacé : Shako')
  })

  it("ne déplace pas un objet refusé par l'aperçu, et donne la raison en nommant l'objet", async () => {
    previewMove.mockRejectedValue(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 9, 9))
    expect(moveItem).not.toHaveBeenCalled()
    const refused = w.get('.drop-result .refused')
    expect(refused.text()).toBe('Shako: No room for this item')
    expect(refused.classes()).toContain('error-text')
  })

  it("montre le refus du déplacement lui-même, sans rien rafraîchir", async () => {
    moveItem.mockRejectedValue(new ApiError(409, 'ITEM_CHANGED', 'The item changed'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(w.get('.drop-result .refused').text()).toBe('Shako: The item changed')
    expect(store.revision).toBe(0)
    expect(store.toasts).toEqual([])
  })

  it('efface le message du dépôt précédent au dépôt suivant', async () => {
    previewMove.mockRejectedValueOnce(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 9, 9))
    expect(w.find('.drop-result').exists()).toBe(true)
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it("avertit par une fenêtre que le jeu tourne, à l'aperçu, sans rien déplacer ni proposer de forcer", async () => {
    previewMove.mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(dialog.current).toMatchObject({ kind: 'alert', title: 'Diablo II: Resurrected is running' })
    expect(dialog.current!.message).toBe(
      'Quit the game before moving items: the move cannot be forced while the game is running.',
    )
    expect(moveItem).not.toHaveBeenCalled()
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it('avertit de même quand le jeu a démarré entre l’aperçu et le déplacement', async () => {
    moveItem.mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(dialog.current).toMatchObject({ kind: 'alert', title: 'Diablo II: Resurrected is running' })
    expect(store.revision).toBe(0)
  })

  it("ignore un dépôt qui ne vient pas d'un objet saisi, ou après un glisser abandonné", async () => {
    const w = await open()
    await stashCell(w, 1, 4, 2).trigger('drop')
    await tile(w, 'Shako').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await tile(w, 'Shako').trigger('dragend')
    await stashCell(w, 1, 4, 2).trigger('drop')
    await flushPromises()
    expect(previewMove).not.toHaveBeenCalled()
  })

  it('laisse passer le dépôt sous les objets pendant un glisser, et seulement pendant', async () => {
    const w = await open()
    const root = () => w.get('.move-view')
    expect(root().classes()).not.toContain('dragging')
    await tile(w, 'Shako').trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(root().classes()).toContain('dragging')
    await stashCell(w, 1, 4, 2).trigger('drop')
    expect(root().classes()).not.toContain('dragging')
  })
})

/** panneau du tampon de l'onglet */
const bufferPanel = (w: VueWrapper) => w.find('.buffer-panel')
/** objet du tampon, par son nom */
const bufferEntry = (w: VueWrapper, name: string) =>
  w.findAll('.buffer-panel .entry').find((e) => e.get('.name').text() === name)!
/** noms des objets du tampon */
const buffered = (w: VueWrapper) => w.findAll('.buffer-panel .entry .name').map((e) => e.text())

describe('onglet Transfert : tampon', () => {
  it("montre le panneau du tampon, lu à l'ouverture, avec le nom des propriétaires", async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    expect(bufferRead).toHaveBeenCalledOnce()
    expect(bufferPanel(w).get('.entry .owner').text()).toBe('Azula')
    expect(bufferPanel(w).get('.entry .place').text()).toBe('Inventory')
  })

  it("met dans le tampon l'objet glissé sur le panneau, sans rien déplacer", async () => {
    bufferAdd.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    expect(bufferAdd).toHaveBeenCalledWith('/Azula#1')
    expect(buffered(w)).toEqual(['Ruby Small Charm'])
    expect(store.toasts).toEqual([])
    expect(previewMove).not.toHaveBeenCalled()
    expect(store.revision).toBe(0)
    expect(dialog.current).toBeNull()
  })

  it("garde cochée l'objet glissé dans le tampon : le tampon et la sélection sont indépendants", async () => {
    bufferAdd.mockResolvedValue(bufferView({ entries: [{ ...CHARM, itemId: '/Azula#1' }] }))
    togglePick(SHAKO)
    const w = await open()
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    expect(bufferAdd).toHaveBeenCalledWith('/Azula#1')
    expect(isPicked('/Azula#1')).toBe(true)
  })

  it("dit pourquoi l'objet glissé n'entre pas dans le tampon, en le nommant, comme un dépôt refusé", async () => {
    bufferAdd.mockRejectedValue(new ApiError(409, 'ALREADY_IN_BUFFER', 'The item is already in the buffer.'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    const refused = w.get('.drop-result .refused')
    expect(refused.text()).toBe('Shako: The item is already in the buffer.')
    expect(refused.classes()).toContain('error-text')
    expect(store.toasts).toEqual([])
  })

  it("efface le refus d'un ajout précédent au dépôt suivant", async () => {
    bufferAdd.mockRejectedValueOnce(new ApiError(409, 'ALREADY_IN_BUFFER', 'The item is already in the buffer.'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    expect(w.find('.drop-result').exists()).toBe(true)
    await dragTo(tile(w, 'Ring'), bufferPanel(w))
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it("marque d'une petite icône la tuile d'un objet du tampon, dès qu'il y entre", async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [{ ...CHARM, itemId: '/Azula#2' }] }))
    bufferAdd.mockResolvedValue(bufferView({ entries: [{ ...CHARM, itemId: '/Azula#2' }, { ...CHARM, itemId: '/Azula#1' }] }))
    const w = await open()
    expect(tile(w, 'Ring').find('.buffer-mark').exists()).toBe(true)
    expect(tile(w, 'Shako').find('.buffer-mark').exists()).toBe(false)
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    expect(tile(w, 'Shako').get('.buffer-mark').attributes('title')).toBe('In the buffer')
  })

  it("ignore un objet du tampon redéposé sur le tampon, et un dépôt qui ne vient pas d'un objet saisi", async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await bufferPanel(w).trigger('drop')
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), bufferPanel(w))
    expect(bufferAdd).not.toHaveBeenCalled()
  })
})

describe('onglet Transfert : dépôt depuis le tampon', () => {
  beforeEach(() => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
  })

  it("déplace l'objet du tampon vers la case choisie : l'aperçu, puis le déplacement avec son empreinte", async () => {
    const w = await open()
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), stashCell(w, 1, 4, 2))
    const dest = { owner: '/Shared.d2i', place: 'stash-tab-1', cell: { x: 4, y: 2 } }
    expect(previewMove).toHaveBeenCalledWith('/Azula#5', dest)
    expect(moveItem).toHaveBeenCalledWith('/Azula#5', 'e83120aeac99aa76', dest)
  })

  it('le retire ensuite du tampon par sa référence, rafraîchit les vues et le confirme', async () => {
    const w = await open()
    bufferRead.mockResolvedValue(bufferView())
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), stashCell(w, 1, 4, 2))
    expect(bufferRemove).toHaveBeenCalledWith(CHARM.reference)
    expect(moveItem.mock.invocationCallOrder[0]).toBeLessThan(bufferRemove.mock.invocationCallOrder[0])
    expect(store.revision).toBe(1)
    expect(store.toasts.map((t) => t.text)).toEqual(['Ruby Small Charm moved to Shared stash'])
    expect(buffered(w)).toEqual([])
  })

  it('rafraîchit et confirme le déplacement même si le retrait du tampon échoue, et dit pourquoi', async () => {
    bufferRemove.mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'This reference is not in the buffer.'))
    const w = await open()
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), stashCell(w, 1, 4, 2))
    expect(store.revision).toBe(1)
    expect(store.toasts.map((t) => t.text)).toEqual(['Ruby Small Charm moved to Shared stash'])
    expect(w.get('.drop-result .refused').text()).toBe('Ruby Small Charm: This reference is not in the buffer.')
  })

  it("ne déplace ni ne retire du tampon un objet dont l'aperçu a des avertissements", async () => {
    previewMove.mockResolvedValue(
      preview({
        warnings: [{ kind: 'level', message: 'Requires level 60 (is 42)', required: 60, actual: 42, base: null }],
      }),
    )
    const w = await open()
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), panels(w)[0].findAll('.slot')[1])
    expect(moveItem).not.toHaveBeenCalled()
    expect(bufferRemove).not.toHaveBeenCalled()
    expect(w.get('.drop-result .not-moved').text()).toBe('Ruby Small Charm not moved:')
    expect(buffered(w)).toEqual(['Ruby Small Charm'])
  })

  it('nomme un objet du tampon refusé, sans le retirer du tampon', async () => {
    moveItem.mockRejectedValue(new ApiError(409, 'ITEM_CHANGED', 'The item changed'))
    const w = await open()
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), stashCell(w, 1, 4, 2))
    expect(w.get('.drop-result .refused').text()).toBe('Ruby Small Charm: The item changed')
    expect(bufferRemove).not.toHaveBeenCalled()
  })

  it("avertit par une fenêtre que le jeu tourne, sans rien déplacer ni retirer du tampon", async () => {
    previewMove.mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    const w = await open()
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), stashCell(w, 1, 4, 2))
    expect(dialog.current).toMatchObject({ kind: 'alert', title: 'Diablo II: Resurrected is running' })
    expect(moveItem).not.toHaveBeenCalled()
    expect(bufferRemove).not.toHaveBeenCalled()
  })

  it("laisse passer le dépôt sous les objets pendant qu'un objet du tampon est saisi", async () => {
    const w = await open()
    await bufferEntry(w, 'Ruby Small Charm').trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(w.get('.move-view').classes()).toContain('dragging')
  })
})

/** case (x, y) de la grille `title` (« Inventory », « Personal stash »…) d'Azula, à gauche */
const azulaCell = (w: VueWrapper, title: string, x: number, y: number) =>
  panels(w)[0]
    .findAll('section.panel')
    .find((s) => s.find('.panel-title').text().startsWith(title))!
    .findAll('.drop-cell')[y * 10 + x]
/** casque d'Azula, à l'emplacement de la tête */
const HELM = rec(3, 'Helm', 'equipped', 1, 0)

/** rien n'a été demandé au serveur, rien rafraîchi ni annoncé */
function nothingHappened(w: VueWrapper) {
  expect(previewMove).not.toHaveBeenCalled()
  expect(moveItem).not.toHaveBeenCalled()
  expect(store.revision).toBe(0)
  expect(store.toasts).toEqual([])
  expect(w.find('.drop-result').exists()).toBe(false)
}

describe('onglet Transfert : dépôt sur sa propre place', () => {
  it("ne fait rien pour un objet déposé sur sa propre case : ni aperçu, ni déplacement, sélection gardée", async () => {
    togglePick(SHAKO)
    const w = await open()
    await dragTo(tile(w, 'Shako'), azulaCell(w, 'Inventory', 0, 0))
    nothingHappened(w)
    expect(isPicked(SHAKO.id)).toBe(true)
    expect(w.get('.move-view').classes()).not.toContain('dragging')
  })

  it('garde le refus ou les avertissements du dépôt précédent', async () => {
    moveItem.mockRejectedValueOnce(new ApiError(409, 'ITEM_CHANGED', 'The item changed'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    await dragTo(tile(w, 'Shako'), azulaCell(w, 'Inventory', 0, 0))
    expect(w.get('.drop-result .refused').text()).toBe('Shako: The item changed')

    const warnings = [{ kind: 'level', message: 'Requires level 62', required: 62, actual: 1, base: null }] as const
    previewMove.mockResolvedValueOnce(preview({ warnings: [...warnings] }))
    await dragTo(tile(w, 'Ring'), stashCell(w, 1, 4, 2))
    await dragTo(tile(w, 'Ring'), azulaCell(w, 'Personal stash', 4, 4))
    expect(w.get('.drop-result .not-moved').text()).toBe('Ring not moved:')
    expect(previewMove).toHaveBeenCalledTimes(2)
  })

  it("ne fait rien pour un objet équipé déposé sur son propre emplacement", async () => {
    characterSheet.mockResolvedValue({
      character: CHARACTERS[0],
      items: [SHAKO, RING, HELM],
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
    })
    const w = await open()
    // emplacements de la poupée : main droite, puis tête
    await dragTo(tile(w, 'Helm'), panels(w)[0].findAll('.slot')[1])
    nothingHappened(w)
  })

  it("ne fait rien pour un objet du tampon déposé sur sa propre case : il reste dans le tampon", async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), azulaCell(w, 'Inventory', 2, 0))
    nothingHappened(w)
    expect(bufferRemove).not.toHaveBeenCalled()
    expect(buffered(w)).toEqual(['Ruby Small Charm'])
  })

  it('déplace un objet déposé sur une case voisine, même si elle chevauche sa place', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), azulaCell(w, 'Inventory', 1, 0))
    expect(previewMove).toHaveBeenCalledWith('/Azula#1', { owner: '/Azula', place: 'inventory', cell: { x: 1, y: 0 } })
    expect(moveItem).toHaveBeenCalledOnce()
  })

  it('déplace un objet déposé sur une autre ligne de sa colonne', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), azulaCell(w, 'Inventory', 0, 1))
    expect(previewMove).toHaveBeenCalledWith('/Azula#1', { owner: '/Azula', place: 'inventory', cell: { x: 0, y: 1 } })
  })

  it("déplace un objet déposé sur la même case d'une autre place, ou chez un autre propriétaire", async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), azulaCell(w, 'Personal stash', 0, 0))
    expect(previewMove).toHaveBeenLastCalledWith('/Azula#1', { owner: '/Azula', place: 'stash', cell: { x: 0, y: 0 } })
    await dragTo(tile(w, 'Ring'), stashCell(w, 1, 4, 4))
    expect(previewMove).toHaveBeenLastCalledWith('/Azula#2', {
      owner: '/Shared.d2i',
      place: 'stash-tab-1',
      cell: { x: 4, y: 4 },
    })
  })

  it("déplace un objet équipé déposé sur un autre emplacement", async () => {
    characterSheet.mockResolvedValue({
      character: CHARACTERS[0],
      items: [SHAKO, RING, HELM],
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
    })
    const w = await open()
    await dragTo(tile(w, 'Helm'), panels(w)[0].findAll('.slot')[0])
    expect(previewMove).toHaveBeenCalledWith('/Azula#3', { owner: '/Azula', place: 'equipped', slot: 4 })
  })
})

/** colonne de la fiche de l'objet survolé, à droite de tout l'onglet */
const itemCard = (w: VueWrapper) => w.get('.move-view > aside.item-card')
const cardName = (w: VueWrapper) => itemCard(w).find('.tooltip .name')

describe('onglet Transfert : fiche des objets survolés', () => {
  beforeEach(endItemDrag)

  it("invite à survoler un objet tant qu'aucun ne l'a été, dans une seule colonne à droite de l'onglet", async () => {
    const w = await open()
    expect(w.findAll('.move-view > *').map((e) => e.classes()[0])).toEqual(['main', 'item-card'])
    expect(w.findAll('.main > .buffer-panel, .main > .favourites-panel, .main > .panels')).toHaveLength(3)
    expect(w.get('.main > .buffer-panel').element.nextElementSibling).toBe(w.get('.main > .favourites-panel').element)
    expect(itemCard(w).classes()).toContain('panel')
    expect(itemCard(w).get('.hover-hint').text()).toBe('Hover an item to see its card')
    store.status = { ...store.status!, language: 'fr' }
    await flushPromises()
    expect(itemCard(w).get('.hover-hint').text()).toBe('Survolez un objet pour voir sa fiche')
    moveBuffer.entries = [CHARM]
    await flushPromises()
    expect(w.findAll('.tooltip')).toHaveLength(0)
    expect(itemCard(w).find('.hover-hint').exists()).toBe(true)
  })

  it("montre la fiche d'une tuile du tampon survolée, puis celle d'une grille, en gardant la dernière", async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Ruby Small Charm')
    expect(w.getComponent({ name: 'ItemFavouriteLists' }).props('itemId')).toBe(CHARM.itemId)
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseleave')
    expect(cardName(w).text()).toBe('Ruby Small Charm')
    await tile(w, 'Shako').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Shako')
    expect(w.getComponent({ name: 'ItemFavouriteLists' }).props('itemId')).toBe(SHAKO.id)
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Ruby Small Charm')
    expect(w.findAll('.tooltip')).toHaveLength(1)
  })

  it("garde la fiche d'un objet du tampon à sa relecture, l'efface quand il quitte le tampon", async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    moveBuffer.entries = [{ ...CHARM, item: { ...CHARM.item, name: 'Petit charme de rubis' } }]
    await flushPromises()
    expect(cardName(w).text()).toBe('Petit charme de rubis')
    moveBuffer.entries = []
    await flushPromises()
    expect(itemCard(w).find('.hover-hint').exists()).toBe(true)
    // revenu plus tard, il ne la rouvre pas
    moveBuffer.entries = [CHARM]
    await flushPromises()
    expect(itemCard(w).find('.hover-hint').exists()).toBe(true)
  })

  it("ne change rien au survol d'une tuile du tampon pendant un glisser", async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await tile(w, 'Shako').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    expect(itemCard(w).find('.hover-hint').exists()).toBe(true)
  })

  it("montre la fiche de l'objet survolé et la garde quand le pointeur le quitte, jusqu'au suivant", async () => {
    stashItems.mockResolvedValue({
      items: [{ ...rec(1, 'Amulet', 'stash-tab-1'), id: '/Shared.d2i#1' }],
      hiddenCells: [],
      hiddenItems: [],
    })
    const w = await open()
    await tile(w, 'Shako').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Shako')
    expect(itemCard(w).find('.hover-hint').exists()).toBe(false)
    await tile(w, 'Shako').trigger('mouseleave')
    expect(cardName(w).text()).toBe('Shako')
    await panels(w)[1].get('.tile').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Amulet')
  })

  it("montre la fiche d'un objet caché survolé dans la disposition d'un personnage", async () => {
    const potion = rec(7, 'Super Healing Potion', 'inventory', 5, 2)
    characterSheet.mockResolvedValue({
      character: CHARACTERS[0],
      items: [SHAKO],
      hiddenCells: [],
      hiddenItems: [potion],
    })
    const w = await open()
    await tile(w, 'Super Healing Potion').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Super Healing Potion')
  })

  it('garde le clic pour choisir la tuile survolée', async () => {
    const w = await open()
    await tile(w, 'Ring').trigger('mouseenter')
    await tile(w, 'Ring').trigger('click')
    expect(isPicked('/Azula#2')).toBe(true)
    expect(cardName(w).text()).toBe('Ring')
  })

  it("ne change rien au survol pendant un glisser, et reprend après", async () => {
    const w = await open()
    await tile(w, 'Shako').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await tile(w, 'Ring').trigger('mouseenter')
    expect(itemCard(w).find('.hover-hint').exists()).toBe(true)
    await tile(w, 'Shako').trigger('dragend')
    await tile(w, 'Ring').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Ring')
  })

  it("garde la fiche à la relecture tant que l'objet reste chez lui, l'efface quand il en sort", async () => {
    const w = await open()
    await tile(w, 'Ring').trigger('mouseenter')
    store.revision++
    await flushPromises()
    expect(cardName(w).text()).toBe('Ring')
    characterSheet.mockResolvedValue({
      character: CHARACTERS[0],
      items: [SHAKO],
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
    })
    store.revision++
    await flushPromises()
    expect(itemCard(w).find('.hover-hint').exists()).toBe(true)
    // revenu plus tard, il ne la rouvre pas
    characterSheet.mockResolvedValue({
      character: CHARACTERS[0],
      items: [SHAKO, RING],
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
    })
    store.revision++
    await flushPromises()
    expect(itemCard(w).find('.hover-hint').exists()).toBe(true)
  })

  it("montre la fiche du premier exemplaire d'un favori survolé, l'efface quand il n'en a plus", async () => {
    const favourite = (copies: ItemRecord[]): FavouritesView => ({
      lists: [
        {
          name: 'Build',
          entries: [
            {
              id: '0000beef',
              name: 'Harlequin Crest',
              baseName: 'Shako',
              quality: 'unique',
              code: 'uap',
              category: 'helm',
              graphic: null,
              uniqueId: 254,
              setItemId: null,
              invWidth: 2,
              invHeight: 2,
              copies,
              lastSeen: null,
            },
          ],
        },
      ],
    })
    favouritesRead.mockResolvedValue(favourite([rec(8, 'Harlequin Crest', 'stash'), rec(9, 'Other copy', 'stash')]))
    localStorage.setItem('favouritesPanel', 'open')
    const w = await open()
    await w.get('.favourites-panel .entry').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Harlequin Crest')
    const lists = itemCard(w).get('.item-favourite-lists')
    expect(lists.findAll('li').map((li) => li.text())).toEqual(['Build'])
    expect(itemCard(w).get('.tooltip').element.nextElementSibling).toBe(lists.element)
    favouritesRead.mockResolvedValue(favourite([]))
    store.revision++
    await flushPromises()
    expect(itemCard(w).find('.hover-hint').exists()).toBe(true)
  })

  it("efface la fiche quand le panneau de l'objet passe à un autre propriétaire", async () => {
    const w = await open()
    await tile(w, 'Shako').trigger('mouseenter')
    await panels(w)[0].get('button.stash-owner').trigger('click')
    await flushPromises()
    expect(itemCard(w).find('.hover-hint').exists()).toBe(true)
  })
})
