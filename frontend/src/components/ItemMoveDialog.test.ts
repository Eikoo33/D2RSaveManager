import { flushPromises, mount, type DOMWrapper, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type CharacterInfo,
  type ItemRecord,
  type MoveDestination,
  type MovePreview,
  type MoveSeriesItem,
  type MoveSeriesPreview,
  type OccupiedCells,
  type Status,
  type StashInfo,
} from '../api'
import { dialog } from '../dialogs'
import { clearPicks, isPicked, togglePick } from '../selection'
import { store } from '../store'
import ItemMoveDialog from './ItemMoveDialog.vue'
import { characterStats } from '../statValues.fixture'

/** objet choisi : son id d'API, son nom, son empreinte et son propriétaire (Azula, personnage actif, par défaut) */
const rec = (id: string, name: string, over: Partial<ItemRecord> = {}) =>
  ({
    id,
    item: { name, code: 'zzz', category: 'misc', invWidth: 1, invHeight: 1, equipSlots: [] },
    contentHash: `hash-${id}`,
    compact: false,
    duplicateId: false,
    ownerType: 'character',
    ownerId: id.split('#')[0],
    ownerName: 'Azula',
    folder: '',
    location: 'inventory',
    x: 0,
    y: 0,
    ...over,
  }) as ItemRecord

/** le même objet, à cette taille d'inventaire */
const sized = (r: ItemRecord, w: number | null, h: number | null) => ({
  ...r,
  item: { ...r.item, invWidth: w, invHeight: h },
})

const SHAKO = sized(rec('/Azula#1', 'Shako'), 2, 2)
const RING = rec('/Azula#2', 'Ring')
const AMULET = rec('/Azula#3', 'Amulet')

const CHARACTERS = [
  { id: '/Azula', name: 'Azula', folder: '', archived: false, expansion: true, hasMercenary: true, hasCube: true },
  { id: 'Mules/Bob', name: 'Bob', folder: 'Mules', archived: true, expansion: false, hasMercenary: false, hasCube: false },
] as CharacterInfo[]

const STASHES = [{ id: '/Shared.d2i', name: 'Shared stash', folder: '', archived: false, normalTabs: 3 }] as StashInfo[]

/** aperçu accepté : place d'arrivée dans l'inventaire */
const preview = (over: Partial<MovePreview> = {}): MovePreview => ({
  location: 'inventory',
  locationLabel: 'Inventory',
  x: 0,
  y: 2,
  contentHash: 'h',
  warnings: [],
  ...over,
})

/** réponse de l'aperçu d'une série : un objet accepté (sa place d'arrivée), ou refusé */
const accepted = (itemId: string, over: Partial<MovePreview> = {}) => ({ itemId, preview: preview(over), error: null })
const refused = (itemId: string, code: string, message: string) => ({ itemId, preview: null, error: { code, message } })
const series = (...items: MoveSeriesPreview['items']): MoveSeriesPreview => ({ items })
/** aperçu accepté avec un avertissement, qui empêche de déplacer l'objet */
const PALADIN: Partial<MovePreview> = {
  warnings: [{ kind: 'class', message: 'Reserved to the Paladin', required: 3, actual: 1, base: null }],
}

let previewMove: ReturnType<typeof vi.spyOn>
let seriesPreview: ReturnType<typeof vi.spyOn>
let characterSheet: ReturnType<typeof vi.spyOn>

/** fiche d'Azula relue par l'API : ces objets, avec leurs ids du moment, et ces cases cachées */
const sheet = (...items: ItemRecord[]) =>
  ({
    character: CHARACTERS[0],
    items,
    personalStashSize: { width: 10, height: 10 },
    hiddenCells: [] as OccupiedCells[],
    hiddenItems: [] as ItemRecord[],
    inventoryCarryConflicts: [],
    stats: characterStats(),
    mercenaryStats: null,
    mercenary: null,
    experience: null,
    quests: [],
    skills: { trees: [], itemSkills: [], bonuses: [[], []] },
  }) as Awaited<ReturnType<typeof api.character>>

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  store.revision = 0
  dialog.current = null
  clearPicks()
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en' } as Status)
  vi.spyOn(api, 'characters').mockResolvedValue(CHARACTERS)
  vi.spyOn(api, 'stashes').mockResolvedValue(STASHES)
  vi.spyOn(api, 'stash').mockResolvedValue({ items: [], hiddenCells: [], hiddenItems: [] })
  previewMove = vi.spyOn(api, 'previewItemMove').mockResolvedValue(preview())
  // par défaut, chaque objet est accepté, deux colonnes après le précédent, sur la troisième ligne
  seriesPreview = vi
    .spyOn(api, 'previewItemMoveSeries')
    .mockImplementation(async (_d: MoveDestination, items: MoveSeriesItem[]) =>
      series(...items.map((it, i) => accepted(it.itemId, { x: 2 * i, y: 2 }))),
    )
  // par défaut, la fiche relue garde les ids d'origine
  characterSheet = vi.spyOn(api, 'character').mockResolvedValue(sheet(SHAKO, RING, AMULET))
})

async function open(items: ItemRecord[] = [SHAKO]) {
  const w = mount(ItemMoveDialog, { props: { items } })
  await flushPromises()
  return w
}

/** choisit le propriétaire puis la place, et attend les aperçus */
async function choose(w: VueWrapper, owner: string, place?: string) {
  await w.get('select.owner').setValue(owner)
  if (place !== undefined) await w.get('select.place').setValue(place)
  await flushPromises()
}

/** options d'une liste : valeur, texte, et libellé du groupe qui la contient ('' hors groupe) */
const options = (w: VueWrapper, select: string) =>
  [...w.get(select).element.querySelectorAll('option')].map((o) => [
    o.value,
    o.textContent!.trim(),
    o.parentElement instanceof HTMLOptGroupElement ? o.parentElement.label : '',
  ])

const moveButton = (w: VueWrapper) => w.get('button.primary')
/** raisons écrites sous chaque tuile de la série : le refus, ou les avertissements ; [] pour un objet sans raison */
const reasons = (w: VueWrapper) =>
  w.findAll('.series .member').map((m) => m.findAll('p.reason, .reason li').map((e) => e.text()))
const toasts = () => store.toasts.map((t) => [t.kind, t.text])

/** tuiles de l'aperçu de la place (grille) : nom, case et taille, objet arrivant */
const tiles = (w: VueWrapper) =>
  w
    .findAll('.preview-layout button.tile')
    .map((b) => [b.attributes('title'), b.attributes('style'), b.classes('arriving')])
/** emplacements occupés de l'aperçu de la place (poupée) : nom de l'objet, place de l'emplacement, objet arrivant */
const slotted = (w: VueWrapper) =>
  w
    .findAll('.preview-layout .slot')
    .filter((s) => s.find('button.tile').exists())
    .map((s) => {
      const b = s.get('button.tile')
      return [b.attributes('title'), s.attributes('style'), b.classes('arriving')]
    })
/** trouvé, sinon un échec qui dit ce qui manque dans l'aperçu */
function found<T>(what: T | undefined, missing: string): T {
  if (what === undefined) throw new Error(`absent de l'aperçu : ${missing}`)
  return what
}
const tile = (w: VueWrapper, name: string) =>
  found(
    w.findAll('.preview-layout button.tile').find((b) => b.attributes('title') === name),
    `tuile ${name}`,
  )
/** case (x, y) d'une grille de `cols` colonnes de l'aperçu */
const cell = (w: VueWrapper, x: number, y: number, cols = 10) =>
  found(w.findAll('.preview-layout .drop-cell')[y * cols + x], `case (${x}, ${y})`)
/** emplacement n de la poupée de l'aperçu, dans l'ordre de ses emplacements */
const slot = (w: VueWrapper, n: number) => found(w.findAll('.preview-layout .slot')[n], `emplacement ${n}`)
/** saisit l'objet de l'aperçu et le dépose sur la case ou l'emplacement */
async function dragTo(w: VueWrapper, name: string, target: DOMWrapper<Element>) {
  await tile(w, name).trigger('dragstart', { dataTransfer: new DataTransfer() })
  await target.trigger('drop')
  await flushPromises()
}
/** objets envoyés au dernier aperçu de série */
const lastSeries = () => seriesPreview.mock.lastCall![1]

describe('fenêtre de déplacement : destinations', () => {
  it("nomme l'objet à déplacer, ou le nombre d'objets", async () => {
    expect((await open()).get('h3').text()).toBe('Move Shako')
    expect((await open([SHAKO, RING])).get('h3').text()).toBe('Move 2 items')
  })

  it('propose les personnages actifs, les mules puis les coffres partagés, avec le dossier des archivés', async () => {
    store.status = { language: 'en', muleRegex: '^(Mule|Toto)' } as Status
    const mule = (name: string) => ({ ...CHARACTERS[0], id: `/${name}`, name })
    vi.spyOn(api, 'characters').mockResolvedValue([mule('MuleZ'), CHARACTERS[0], mule('MuleA'), CHARACTERS[1]])
    const w = await open()
    expect(options(w, 'select.owner')).toEqual([
      ['', 'Choose a character or a shared stash…', ''],
      ['/Azula', 'Azula', 'Active characters'],
      ['Mules/Bob', 'Bob (Mules)', 'Active characters'],
      ['/MuleZ', 'MuleZ', 'Mules'],
      ['/MuleA', 'MuleA', 'Mules'],
      ['/Shared.d2i', 'Shared stash', 'Shared stashes'],
    ])
    expect(w.get('select.place').attributes('disabled')).toBeDefined()
    expect(moveButton(w).attributes('disabled')).toBeDefined()
  })

  it('dit pourquoi les propriétaires ne peuvent pas être lus, et ne propose alors aucune destination', async () => {
    vi.spyOn(api, 'stashes').mockRejectedValue(new ApiError(0, 'OFFLINE', 'The backend is not responding'))
    const w = await open()
    const error = w.get('.load-error')
    expect(error.text()).toBe('The backend is not responding')
    expect(error.classes()).toContain('error-text')
    expect(options(w, 'select.owner')).toEqual([['', 'Choose a character or a shared stash…', '']])
  })

  it("n'affiche pas un groupe de propriétaires vide", async () => {
    const groups = (w: VueWrapper) => w.findAll('select.owner optgroup').map((g) => g.attributes('label'))
    expect(groups(await open())).toEqual(['Active characters', 'Shared stashes'])
    store.status = { language: 'en', muleRegex: '^(Mule|Toto)' } as Status
    vi.spyOn(api, 'characters').mockResolvedValue([{ ...CHARACTERS[0], id: '/MuleRunes', name: 'MuleRunes' }])
    vi.spyOn(api, 'stashes').mockResolvedValue([])
    expect(groups(await open())).toEqual(['Mules'])
  })

  it("n'affiche aucune erreur quand les propriétaires sont lus", async () => {
    expect((await open()).find('.load-error').exists()).toBe(false)
  })

  it('propose, pour un personnage, ses grilles, son équipement et celui de son mercenaire', async () => {
    const w = await open()
    await choose(w, '/Azula')
    expect(w.get('select.place').attributes('disabled')).toBeUndefined()
    expect(options(w, 'select.place')).toEqual([
      ['', 'Choose a place…', ''],
      ['inventory', 'Inventory', ''],
      ['stash', 'Personal stash', ''],
      ['cube', 'Horadric Cube', ''],
      ['equipped', 'Equipment', ''],
      ['mercenary', 'Mercenary', ''],
    ])
  })

  it("ne propose ni le cube ni le mercenaire au personnage qui n'en a pas", async () => {
    const w = await open()
    await choose(w, 'Mules/Bob')
    expect(options(w, 'select.place').map(([v]) => v)).toEqual(['', 'inventory', 'stash', 'equipped'])
  })

  it("ne propose ni l'équipement ni le cube à une mule, mais ses autres places", async () => {
    store.status = { language: 'en', muleRegex: '^(Mule|Toto)' } as Status
    vi.spyOn(api, 'characters').mockResolvedValue([...CHARACTERS, { ...CHARACTERS[0], id: '/MuleRunes', name: 'MuleRunes' }])
    const w = await open()
    await choose(w, '/MuleRunes')
    expect(options(w, 'select.place').map(([v]) => v)).toEqual(['', 'inventory', 'stash', 'mercenary'])
    await choose(w, '/Azula')
    const all = ['', 'inventory', 'stash', 'cube', 'equipped', 'mercenary']
    expect(options(w, 'select.place').map(([v]) => v)).toEqual(all)
  })

  it('propose, pour un coffre partagé, ses onglets normaux', async () => {
    const w = await open()
    await choose(w, '/Shared.d2i')
    expect(options(w, 'select.place')).toEqual([
      ['', 'Choose a place…', ''],
      ['stash-tab-1', 'Tab 1', ''],
      ['stash-tab-2', 'Tab 2', ''],
      ['stash-tab-3', 'Tab 3', ''],
    ])
  })

  it("en français", async () => {
    store.status = { language: 'fr' } as Status
    const w = await open([SHAKO, RING])
    expect(w.get('h3').text()).toBe('Déplacer 2 objets')
    expect(options(w, 'select.owner')[0][1]).toBe('Choisir un personnage ou un coffre partagé…')
    expect(options(w, 'select.owner')[1][2]).toBe('Personnages actifs')
    await choose(w, '/Azula')
    expect(options(w, 'select.place').slice(0, 2)).toEqual([
      ['', 'Choisir une place…', ''],
      ['inventory', 'Inventaire', ''],
    ])
    expect(options(w, 'select.place').slice(4)).toEqual([
      ['equipped', 'Équipement', ''],
      ['mercenary', 'Mercenaire', ''],
    ])
    expect(moveButton(w).text()).toBe('Déplacer')
  })
})

describe('fenêtre de déplacement : aperçu de la série', () => {
  it("demande en un seul appel l'aperçu de la série, dans l'ordre choisi ; aucun texte s'il est accepté", async () => {
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')

    expect(seriesPreview.mock.calls).toEqual([
      [{ owner: '/Azula', place: 'inventory' }, [{ itemId: '/Azula#1' }, { itemId: '/Azula#2' }]],
    ])
    expect(previewMove).not.toHaveBeenCalled()
    expect(reasons(w)).toEqual([[], []])
    expect(w.findAll('.series .member.blocked')).toHaveLength(0)
    expect(w.find('.partial').exists()).toBe(false)
    expect(moveButton(w).attributes('disabled')).toBeUndefined()
  })

  it("laisse le serveur choisir les emplacements : ni la destination ni les objets n'en nomment", async () => {
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'mercenary')
    expect(seriesPreview.mock.calls).toEqual([
      [{ owner: '/Azula', place: 'mercenary' }, [{ itemId: '/Azula#1' }, { itemId: '/Azula#2' }]],
    ])
    await choose(w, '/Azula', 'equipped')
    expect(seriesPreview.mock.lastCall).toEqual([
      { owner: '/Azula', place: 'equipped' },
      [{ itemId: '/Azula#1' }, { itemId: '/Azula#2' }],
    ])
  })

  it("grise la tuile de l'objet averti et écrit ses avertissements dessous, en jaune", async () => {
    seriesPreview.mockResolvedValue(
      series(
        accepted('/Azula#1', {
          location: 'equipped',
          x: 1,
          warnings: [
            { kind: 'class', message: 'Reserved to the Paladin', required: 3, actual: 1, base: null },
            { kind: 'level', message: 'Requires level 60 (is 42)', required: 60, actual: 42, base: null },
            { kind: 'strength', message: 'Requires 50 strength (has 30)', required: 50, actual: 30, base: 30 },
            { kind: 'dexterity', message: 'Requires 40 dexterity (has 20)', required: 40, actual: 20, base: 20 },
          ],
        }),
        accepted('/Azula#2', { location: 'equipped', x: 6 }),
      ),
    )
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'equipped')
    expect(reasons(w)).toEqual([
      [
        'Reserved to the Paladin',
        'Requires level 60 (is 42)',
        'Requires 50 strength (has 30)',
        'Requires 40 dexterity (has 20)',
      ],
      [],
    ])
    expect(w.findAll('.series .member').map((m) => m.classes('blocked'))).toEqual([true, false])
    expect(w.get('.series .warnings').classes()).not.toContain('error-text')
  })

  it("écrit sous la tuile de l'objet refusé la raison du backend ; il n'est pas dessiné", async () => {
    seriesPreview.mockResolvedValue(
      series(accepted('/Azula#1'), refused('/Azula#2', 'NO_ROOM', 'No room for this item')),
    )
    characterSheet.mockResolvedValue(sheet())
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    expect(reasons(w)).toEqual([[], ['No room for this item']])
    expect(w.get('.series .refused').classes()).toContain('error-text')
    expect(tiles(w).map(([name]) => name)).toEqual(['Shako'])
  })

  it("rend le déplacement indisponible quand aucun objet n'est déplaçable, refusé ou averti", async () => {
    seriesPreview.mockResolvedValue(
      series(accepted('/Azula#1', PALADIN), refused('/Azula#2', 'NO_ROOM', 'No room for this item')),
    )
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    expect(w.findAll('.series .member').map((m) => m.classes('blocked'))).toEqual([true, true])
    expect(w.find('.partial').exists()).toBe(false)
    expect(moveButton(w).attributes('disabled')).toBeDefined()
  })

  it("refuse chaque objet quand l'aperçu de la série échoue en entier", async () => {
    seriesPreview.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    expect(reasons(w)).toEqual([['Backend unreachable'], ['Backend unreachable']])
    expect(moveButton(w).attributes('disabled')).toBeDefined()
  })

  it("efface la place et l'aperçu quand le propriétaire change", async () => {
    seriesPreview.mockResolvedValue(series(refused('/Azula#1', 'NO_ROOM', 'No room for this item')))
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    expect(reasons(w)).toEqual([['No room for this item']])
    expect(w.find('.preview-layout').exists()).toBe(true)
    await choose(w, '/Shared.d2i')
    expect((w.get('select.place').element as HTMLSelectElement).value).toBe('')
    expect(reasons(w)).toEqual([[]])
    expect(w.find('.preview-layout').exists()).toBe(false)
    expect(moveButton(w).attributes('disabled')).toBeDefined()
  })
})

describe('fenêtre de déplacement : disposition de la place choisie', () => {
  it('montre la grille de la place, ses objets, ses cases cachées, et les objets arrivants à leur case', async () => {
    const charm = sized(rec('/Azula#7', 'Grand Charm', { x: 5, y: 1 }), 1, 3)
    const jewel = rec('/Azula#8', 'Jewel', { location: 'stash', x: 1, y: 1 })
    const hidden: OccupiedCells[] = [
      { location: 'inventory', x: 9, y: 3, width: 1, height: 1 },
      { location: 'stash', x: 0, y: 0, width: 1, height: 1 },
    ]
    // Shako, encore dans l'inventaire d'Azula, n'est dessiné qu'à sa place d'arrivée
    characterSheet.mockResolvedValue({ ...sheet(SHAKO, charm, jewel), hiddenCells: hidden })
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')

    expect(characterSheet).toHaveBeenCalledWith('', 'Azula')
    expect(w.findAll('.preview-layout .drop-cell')).toHaveLength(40)
    expect(w.findAll('.preview-layout .hidden-cell')).toHaveLength(1)
    expect(tiles(w)).toEqual([
      ['Grand Charm', 'grid-column: 6 / span 1; grid-row: 2 / span 3;', false],
      ['Shako', 'grid-column: 1 / span 2; grid-row: 3 / span 2;', true],
    ])
  })

  it('dessine les objets cachés de la place avec leur image, sans hachurer leurs cases', async () => {
    const potion = rec('/Azula#9', 'Super Healing Potion', { x: 9, y: 3 })
    potion.item.code = 'hp5'
    const hidden: OccupiedCells[] = [
      { location: 'inventory', x: 9, y: 3, width: 1, height: 1 },
      { location: 'inventory', x: 8, y: 3, width: 1, height: 1 },
    ]
    characterSheet.mockResolvedValue({ ...sheet(SHAKO), hiddenCells: hidden, hiddenItems: [potion] })
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')

    expect(tiles(w)).toEqual([
      ['Super Healing Potion', 'grid-column: 10 / span 1; grid-row: 4 / span 1;', false],
      ['Shako', 'grid-column: 1 / span 2; grid-row: 3 / span 2;', true],
    ])
    expect(w.get('.preview-layout button.tile img').attributes('src')).toMatch(/\/bases\/superhealing\.png$/)
    // seule reste hachurée la case cachée sans objet caché servi
    expect(w.findAll('.preview-layout .hidden-cell').map((c) => c.attributes('style'))).toEqual([
      'grid-column: 9 / span 1; grid-row: 4 / span 1;',
    ])
  })

  it("montre le cube (3 × 4) et le coffre personnel (10 × 10), lu dans le dossier d'un archivé", async () => {
    const w = await open()
    await choose(w, '/Azula', 'cube')
    expect(w.findAll('.preview-layout .drop-cell')).toHaveLength(12)
    await choose(w, 'Mules/Bob', 'stash')
    expect(w.findAll('.preview-layout .drop-cell')).toHaveLength(100)
    expect(characterSheet).toHaveBeenCalledWith('Mules', 'Bob')
  })

  it('montre le coffre personnel à la taille lue avec la fiche : 6 × 4 en Classique, rien avant la lecture', async () => {
    let answer!: (s: Awaited<ReturnType<typeof api.character>>) => void
    characterSheet.mockReturnValue(new Promise((resolve) => (answer = resolve)))
    const w = await open()
    await choose(w, '/Azula', 'stash')
    expect(w.find('.preview-layout').exists()).toBe(false)
    answer({ ...sheet(), personalStashSize: { width: 6, height: 4 } })
    await flushPromises()
    expect(w.findAll('.preview-layout .drop-cell')).toHaveLength(24)
    expect(w.get('.preview-layout').attributes('style')).toBe('width: 204px;')
  })

  it("montre l'onglet choisi d'un coffre partagé (10 × 10), avec ses objets et ses objets cachés", async () => {
    const own = (id: string, name: string, over: Partial<ItemRecord>) =>
      rec(id, name, { ownerType: 'stash', ownerId: '/Shared.d2i', ...over })
    const key = own('/Shared.d2i#3', 'Key', { location: 'stash-tab-2', x: 7, y: 8 })
    const stash = vi.spyOn(api, 'stash').mockResolvedValue({
      items: [
        own('/Shared.d2i#1', 'Ber', { location: 'stash-tab-1' }),
        own('/Shared.d2i#2', 'Jah', { location: 'stash-tab-2', x: 3, y: 4 }),
      ],
      hiddenCells: [
        { location: 'stash-tab-2', x: 7, y: 8, width: 1, height: 1 },
        { location: 'stash-tab-2', x: 9, y: 9, width: 1, height: 1 },
      ],
      hiddenItems: [key],
    })
    const w = await open()
    await choose(w, '/Shared.d2i', 'stash-tab-2')

    expect(stash).toHaveBeenCalledWith('/Shared.d2i')
    expect(characterSheet).not.toHaveBeenCalled()
    expect(w.findAll('.preview-layout .drop-cell')).toHaveLength(100)
    expect(tiles(w)).toEqual([
      ['Jah', 'grid-column: 4 / span 1; grid-row: 5 / span 1;', false],
      ['Key', 'grid-column: 8 / span 1; grid-row: 9 / span 1;', false],
      ['Shako', 'grid-column: 1 / span 2; grid-row: 3 / span 2;', true],
    ])
    expect(w.findAll('.preview-layout .hidden-cell').map((c) => c.attributes('style'))).toEqual([
      'grid-column: 10 / span 1; grid-row: 10 / span 1;',
    ])
  })

  it("montre la poupée d'équipement du personnage, l'objet arrivant dans son emplacement", async () => {
    const ring = rec('/Azula#5', 'Ring', { location: 'equipped', x: 6 })
    const mercHelm = rec('/Azula#6', 'Mercenary helm', { location: 'mercenary', x: 1 })
    characterSheet.mockResolvedValue(sheet(SHAKO, ring, mercHelm))
    seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'equipped', x: 1, y: 0 })))
    const w = await open()
    await choose(w, '/Azula', 'equipped')

    expect(w.get('.preview-layout .grid.doll').attributes('style')).toBe('--cols: 8; --rows: 7;')
    expect(slotted(w)).toEqual([
      ['Shako', 'grid-column: 4 / span 2; grid-row: 1 / span 2;', true],
      ['Ring', 'grid-column: 3 / span 1; grid-row: 6 / span 1;', false],
    ])
  })

  it('montre le second jeu d’armes quand un objet arrive dans une main du jeu II', async () => {
    const axe = rec('/Azula#5', 'Axe', { location: 'equipped', x: 4 })
    characterSheet.mockResolvedValue(sheet(SHAKO, axe))
    seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'equipped', x: 11, y: 0 })))
    const w = await open()
    await choose(w, '/Azula', 'equipped')
    expect(slotted(w)).toEqual([['Shako', 'grid-column: 1 / span 2; grid-row: 2 / span 4;', true]])
  })

  it('montre la poupée du mercenaire, sans l’équipement du personnage', async () => {
    const ring = rec('/Azula#5', 'Ring', { location: 'equipped', x: 6 })
    const mercArmor = rec('/Azula#6', 'Mercenary armor', { location: 'mercenary', x: 3 })
    characterSheet.mockResolvedValue(sheet(SHAKO, ring, mercArmor))
    seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'mercenary', x: 1, y: 0 })))
    const w = await open()
    await choose(w, '/Azula', 'mercenary')

    expect(w.get('.preview-layout .grid.doll').attributes('style')).toBe('--cols: 6; --rows: 5;')
    expect(slotted(w)).toEqual([
      ['Shako', 'grid-column: 3 / span 2; grid-row: 1 / span 2;', true],
      ['Mercenary armor', 'grid-column: 3 / span 2; grid-row: 3 / span 3;', false],
    ])
  })

  it('dit pourquoi la place ne peut pas être lue', async () => {
    characterSheet.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    const error = w.get('.layout-error')
    expect(error.text()).toBe('Backend unreachable')
    expect(error.classes()).toContain('error-text')
    expect(w.find('.preview-layout .grid').exists()).toBe(false)
  })
})

describe("fenêtre de déplacement : place d'arrivée choisie en glissant", () => {
  it("redemande l'aperçu de la série avec la case choisie, et dessine l'objet à sa nouvelle place", async () => {
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    seriesPreview.mockResolvedValueOnce(
      series(accepted('/Azula#1', { x: 4, y: 1 }), accepted('/Azula#2', { x: 0, y: 0 })),
    )
    await dragTo(w, 'Shako', cell(w, 4, 1))

    expect(seriesPreview).toHaveBeenCalledTimes(2)
    expect(seriesPreview.mock.lastCall).toEqual([
      { owner: '/Azula', place: 'inventory' },
      [{ itemId: '/Azula#1', cell: { x: 4, y: 1 } }, { itemId: '/Azula#2' }],
    ])
    expect(tile(w, 'Shako').attributes('style')).toBe('grid-column: 5 / span 2; grid-row: 2 / span 2;')
    expect(tile(w, 'Ring').attributes('style')).toBe('grid-column: 1 / span 1; grid-row: 1 / span 1;')
  })

  it("garde la case choisie d'un objet quand un autre est déplacé", async () => {
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Shako', cell(w, 4, 1))
    await dragTo(w, 'Ring', cell(w, 0, 3))
    expect(lastSeries()).toEqual([
      { itemId: '/Azula#1', cell: { x: 4, y: 1 } },
      { itemId: '/Azula#2', cell: { x: 0, y: 3 } },
    ])
  })

  it("redemande l'aperçu avec l'emplacement choisi sur la poupée", async () => {
    seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'equipped', x: 4, y: 0 })))
    const w = await open()
    await choose(w, '/Azula', 'equipped')
    // emplacements de la poupée : main droite, puis tête
    await dragTo(w, 'Shako', slot(w, 1))
    expect(seriesPreview.mock.lastCall).toEqual([
      { owner: '/Azula', place: 'equipped' },
      [{ itemId: '/Azula#1', slot: 1 }],
    ])
  })

  it('oublie les places choisies quand la place ou le propriétaire change', async () => {
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Shako', cell(w, 4, 1))
    await w.get('select.place').setValue('stash')
    await flushPromises()
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1' }])

    await dragTo(w, 'Shako', cell(w, 4, 1))
    await choose(w, '/Shared.d2i', 'stash-tab-1')
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1' }])
  })

  it("ne redemande pas l'aperçu pour un objet arrivant déposé sur sa propre case ou sur son emplacement", async () => {
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    // l'aperçu par défaut le pose en (0, 2)
    await dragTo(w, 'Shako', cell(w, 0, 2))
    expect(seriesPreview).toHaveBeenCalledOnce()

    seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'equipped', x: 4, y: 0 })))
    await choose(w, '/Azula', 'equipped')
    // emplacements de la poupée : main droite (4), puis tête (1)
    await dragTo(w, 'Shako', slot(w, 0))
    expect(seriesPreview).toHaveBeenCalledTimes(2)
    expect(previewMove).not.toHaveBeenCalled()
  })

  it("ne redemande pas l'aperçu pour un objet déposé sur sa main du second jeu d'armes, mais bien sur l'autre", async () => {
    seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'equipped', x: 11, y: 0 })))
    const w = await open()
    await choose(w, '/Azula', 'equipped')
    // jeu II affiché : main droite (11), tête, cou, torse, main gauche (12)
    await dragTo(w, 'Shako', slot(w, 0))
    expect(seriesPreview).toHaveBeenCalledOnce()

    await dragTo(w, 'Shako', slot(w, 4))
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1', slot: 12 }])
  })

  it("redemande l'aperçu pour un objet arrivant déposé sur une case voisine de la sienne", async () => {
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Shako', cell(w, 1, 2))
    await dragTo(w, 'Shako', cell(w, 0, 3))
    expect(seriesPreview.mock.calls.map((c: [MoveDestination, MoveSeriesItem[]]) => c[1])).toEqual([
      [{ itemId: '/Azula#1' }],
      [{ itemId: '/Azula#1', cell: { x: 1, y: 2 } }],
      [{ itemId: '/Azula#1', cell: { x: 0, y: 3 } }],
    ])
  })

  it("ne redemande pas l'aperçu pour un dépôt sans objet saisi", async () => {
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    await cell(w, 1, 0).trigger('drop')
    await flushPromises()
    expect(seriesPreview).toHaveBeenCalledOnce()
  })

  it('rend les tuiles transparentes au pointeur pendant le glisser ; un dépôt après sa fin est ignoré', async () => {
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    const layout = () => w.get('.preview-layout')
    expect(layout().classes()).not.toContain('dragging')

    await tile(w, 'Shako').trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(layout().classes()).toContain('dragging')
    await tile(w, 'Shako').trigger('dragend')
    expect(layout().classes()).not.toContain('dragging')
    await cell(w, 4, 1).trigger('drop')
    await flushPromises()
    expect(seriesPreview).toHaveBeenCalledOnce()

    await dragTo(w, 'Shako', cell(w, 4, 1))
    expect(layout().classes()).not.toContain('dragging')
    expect(seriesPreview).toHaveBeenCalledTimes(2)
  })
})

describe('fenêtre de déplacement : jeu en cours', () => {
  it("avertit par une fenêtre qu'il faut quitter le jeu, sans proposer de forcer", async () => {
    seriesPreview.mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    expect(dialog.current).toMatchObject({
      kind: 'alert',
      title: 'Diablo II: Resurrected is running',
      message: 'Quit the game before moving items: the move cannot be forced while the game is running.',
    })
    expect(w.find('.series .reason').exists()).toBe(false)
    expect(w.find('.preview-layout .tile.arriving').exists()).toBe(false)
    expect(moveButton(w).attributes('disabled')).toBeDefined()
  })

  it('arrête aussi le déplacement lancé quand le jeu a démarré entre-temps', async () => {
    const move = vi.spyOn(api, 'moveItem').mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    togglePick(SHAKO)
    togglePick(RING)
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(move).toHaveBeenCalledOnce()
    expect(dialog.current).toMatchObject({ kind: 'alert', title: 'Diablo II: Resurrected is running' })
    expect(isPicked('/Azula#1')).toBe(true)
    expect(w.emitted('close')).toBeUndefined()
  })
})

describe('fenêtre de déplacement : déplacement', () => {
  it("déplace l'objet (empreinte, case de son aperçu), le retire de la sélection, rafraîchit et se ferme", async () => {
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    togglePick(SHAKO)
    togglePick(AMULET)
    const w = await open([SHAKO])
    await choose(w, 'Mules/Bob', 'stash')
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move).toHaveBeenCalledWith('/Azula#1', 'hash-/Azula#1', {
      owner: 'Mules/Bob',
      place: 'stash',
      cell: { x: 0, y: 2 },
    })
    expect(isPicked('/Azula#1')).toBe(false)
    expect(isPicked('/Azula#3')).toBe(true)
    expect(store.revision).toBe(1)
    expect(toasts()).toEqual([['ok', 'Shako moved to Bob']])
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('pose chaque objet à la case de son aperçu, celle choisie en glissant comprise', async () => {
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    const w = await open([SHAKO, RING])
    await choose(w, '/Shared.d2i', 'stash-tab-2')
    seriesPreview.mockResolvedValueOnce(
      series(accepted('/Azula#1', { x: 4, y: 1 }), accepted('/Azula#2', { x: 0, y: 0 })),
    )
    await dragTo(w, 'Shako', cell(w, 4, 1))
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move.mock.calls.map(([, , destination]) => destination)).toEqual([
      { owner: '/Shared.d2i', place: 'stash-tab-2', cell: { x: 4, y: 1 } },
      { owner: '/Shared.d2i', place: 'stash-tab-2', cell: { x: 0, y: 0 } },
    ])
  })

  it("équipe l'objet à l'emplacement de son aperçu, celui choisi en glissant", async () => {
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'equipped', x: 4, y: 0 })))
    const w = await open()
    await choose(w, '/Azula', 'equipped')
    seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'equipped', x: 1, y: 0 })))
    await dragTo(w, 'Shako', slot(w, 1))
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move).toHaveBeenCalledWith('/Azula#1', 'hash-/Azula#1', { owner: '/Azula', place: 'equipped', slot: 1 })
  })

  it("déplace plusieurs objets un par un, dans l'ordre, et l'annonce", async () => {
    const order: string[] = []
    vi.spyOn(api, 'moveItem').mockImplementation(async (id) => {
      order.push(id)
      return preview()
    })
    const w = await open([SHAKO, RING, AMULET])
    await choose(w, '/Shared.d2i', 'stash-tab-2')
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(order).toEqual(['/Azula#1', '/Azula#2', '/Azula#3'])
    expect(toasts()).toEqual([['ok', '3 items moved to Shared stash']])
    expect(w.emitted('close')).toHaveLength(1)
  })

  it("attend la fin d'un déplacement avant de lancer le suivant", async () => {
    let finish!: () => void
    const move = vi.spyOn(api, 'moveItem').mockImplementationOnce(
      () => new Promise<MovePreview>((resolve) => (finish = () => resolve(preview()))),
    )
    move.mockResolvedValue(preview())
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(move).toHaveBeenCalledOnce()
    expect(moveButton(w).attributes('disabled')).toBeDefined()

    finish()
    await flushPromises()
    expect(move).toHaveBeenCalledTimes(2)
  })

  it("s'arrête au premier refus : ceux d'avant restent déplacés, les autres en place ; l'objet est nommé", async () => {
    const move = vi
      .spyOn(api, 'moveItem')
      .mockResolvedValueOnce(preview())
      .mockRejectedValueOnce(new ApiError(409, 'ITEM_CHANGED', 'The item changed since the preview'))
    togglePick(SHAKO)
    togglePick(RING)
    togglePick(AMULET)
    const w = await open([SHAKO, RING, AMULET])
    await choose(w, '/Azula', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move.mock.calls.map(([id]) => id)).toEqual(['/Azula#1', '/Azula#2'])
    expect(isPicked('/Azula#1')).toBe(false)
    expect(isPicked('/Azula#2')).toBe(true)
    expect(isPicked('/Azula#3')).toBe(true)
    const stopped = w.get('.stopped')
    expect(stopped.text()).toBe('Move stopped. Ring: The item changed since the preview')
    expect(stopped.classes()).toContain('error-text')
    expect(store.revision).toBe(1)
    expect(toasts()).toEqual([])
    expect(moveButton(w).attributes('disabled')).toBeDefined()
    expect(w.emitted('close')).toBeUndefined()
  })

  it("ne rafraîchit rien quand le premier objet est refusé", async () => {
    vi.spyOn(api, 'moveItem').mockRejectedValue(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(w.get('.stopped').text()).toBe('Move stopped. Shako: No room for this item')
    expect(store.revision).toBe(0)
  })

  it('annonce le déplacement en français', async () => {
    store.status = { language: 'fr' } as Status
    // le rafraîchissement après le premier déplacement relit l'état : la langue reste le français
    vi.spyOn(api, 'status').mockResolvedValue({ language: 'fr' } as Status)
    vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    const one = await open([SHAKO])
    await choose(one, '/Azula', 'inventory')
    await moveButton(one).trigger('click')
    await flushPromises()
    const several = await open([SHAKO, RING])
    await choose(several, '/Azula', 'inventory')
    await moveButton(several).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([
      ['ok', 'Objet déplacé vers Azula : Shako'],
      ['ok', '2 objets déplacés vers Azula'],
    ])
  })
})

describe('fenêtre de déplacement : déplacement partiel', () => {
  /** Shako refusé, Ring déplaçable, Amulet averti */
  const mixed = () =>
    seriesPreview.mockResolvedValue(
      series(
        refused('/Azula#1', 'NO_ROOM', 'No room for this item'),
        accepted('/Azula#2', { x: 4, y: 1 }),
        accepted('/Azula#3', PALADIN),
      ),
    )

  it('ne déplace que les objets sans refus ni avertissement ; les autres restent cochés, le toast compte', async () => {
    mixed()
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    togglePick(SHAKO)
    togglePick(RING)
    togglePick(AMULET)
    const w = await open([SHAKO, RING, AMULET])
    await choose(w, '/Azula', 'inventory')
    expect(moveButton(w).attributes('disabled')).toBeUndefined()
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move.mock.calls).toEqual([
      ['/Azula#2', 'hash-/Azula#2', { owner: '/Azula', place: 'inventory', cell: { x: 4, y: 1 } }],
    ])
    expect([isPicked('/Azula#1'), isPicked('/Azula#2'), isPicked('/Azula#3')]).toEqual([true, false, true])
    expect(store.revision).toBe(1)
    expect(toasts()).toEqual([['ok', '1 of 3 items moved to Azula']])
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('avertit des objets qui seront déplacés et de ceux qui ne le seront pas, renvoyant aux tuiles', async () => {
    mixed()
    const w = await open([SHAKO, RING, AMULET])
    await choose(w, '/Azula', 'inventory')
    const partial = w.get('.partial')
    expect(partial.findAll('p').map((p) => p.text())).toEqual([
      'To be moved (1 of 3): Ring',
      'Not moved (left in place, still selected): the greyed tiles, reason underneath.',
    ])
    expect(partial.classes()).not.toContain('error-text')
    expect(reasons(w)).toEqual([['No room for this item'], [], ['Reserved to the Paladin']])
    // une seule fois chaque raison : sous sa tuile
    expect(w.text().match(/No room for this item/g)).toHaveLength(1)
  })

  it("avertit et annonce le déplacement partiel en français", async () => {
    store.status = { language: 'fr' } as Status
    vi.spyOn(api, 'status').mockResolvedValue({ language: 'fr' } as Status)
    vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    seriesPreview.mockResolvedValue(
      series(accepted('/Azula#1'), refused('/Azula#2', 'NO_ROOM', 'Pas de place'), accepted('/Azula#3')),
    )
    const w = await open([SHAKO, RING, AMULET])
    await choose(w, '/Shared.d2i', 'stash-tab-1')
    expect(w.findAll('.partial p').map((p) => p.text())).toEqual([
      'À déplacer (2 sur 3) : Shako, Amulet',
      'Non déplacés (laissés en place, toujours sélectionnés) : les tuiles grisées, raison dessous.',
    ])
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([['ok', 'Objets déplacés vers Shared stash : 2 sur 3']])
  })

  it("s'arrête au premier refus parmi les objets déplaçables, sans se fermer ; les autres restent cochés", async () => {
    seriesPreview.mockResolvedValue(
      series(
        accepted('/Azula#1'),
        accepted('/Azula#2', PALADIN),
        accepted('/Azula#3', { x: 5 }),
      ),
    )
    const move = vi
      .spyOn(api, 'moveItem')
      .mockResolvedValueOnce(preview())
      .mockRejectedValueOnce(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    togglePick(SHAKO)
    togglePick(RING)
    togglePick(AMULET)
    const w = await open([SHAKO, RING, AMULET])
    await choose(w, '/Azula', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move.mock.calls.map(([id, hash, d]) => [id, hash, d])).toEqual([
      ['/Azula#1', 'hash-/Azula#1', { owner: '/Azula', place: 'inventory', cell: { x: 0, y: 2 } }],
      ['/Azula#3', 'hash-/Azula#3', { owner: '/Azula', place: 'inventory', cell: { x: 5, y: 2 } }],
    ])
    expect(w.get('.stopped').text()).toBe('Move stopped. Amulet: No room for this item')
    expect([isPicked('/Azula#1'), isPicked('/Azula#2'), isPicked('/Azula#3')]).toEqual([false, true, true])
    expect(toasts()).toEqual([])
    expect(w.emitted('close')).toBeUndefined()
  })
})

describe('fenêtre de déplacement : série, objet retrouvé après chaque déplacement', () => {
  /** lance le déplacement vers le coffre personnel de Bob et rend l'espion de moveItem ; seules les relectures de la
   * série comptent dans l'espion de la fiche (la disposition de la destination a déjà été lue) */
  async function run(items: ItemRecord[], destination: [string, string] = ['Mules/Bob', 'stash']) {
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    const w = await open(items)
    await choose(w, destination[0], destination[1])
    characterSheet.mockClear()
    await moveButton(w).trigger('click')
    await flushPromises()
    return { w, move }
  }

  it("relit la fiche source avant l'objet suivant, et prend l'id actuel de l'objet de même empreinte", async () => {
    // après le départ de Shako, Ring devient le premier objet d'Azula
    characterSheet.mockResolvedValue(sheet(rec('/Azula#1', 'Ring', { contentHash: 'hash-/Azula#2' })))
    const { move } = await run([SHAKO, RING])

    const destination = (x: number) => ({ owner: 'Mules/Bob', place: 'stash', cell: { x, y: 2 } })
    expect(move.mock.calls).toEqual([
      ['/Azula#1', 'hash-/Azula#1', destination(0)],
      ['/Azula#1', 'hash-/Azula#2', destination(2)],
    ])
    expect(characterSheet).toHaveBeenCalledOnce()
    expect(characterSheet).toHaveBeenCalledWith('', 'Azula')
    expect(characterSheet.mock.invocationCallOrder[0]).toBeGreaterThan(move.mock.invocationCallOrder[0])
  })

  it("retrouve un objet caché choisi parmi les objets cachés de la fiche relue", async () => {
    const potion = (id: string) => rec(id, 'Super Healing Potion', { contentHash: 'hash-potion' })
    // après le départ de Shako, la potion devient le premier objet d'Azula
    characterSheet.mockResolvedValue({ ...sheet(), hiddenItems: [potion('/Azula#1')] })
    const { move } = await run([SHAKO, potion('/Azula#2')])

    expect(move.mock.calls.map((c) => c.slice(0, 2))).toEqual([
      ['/Azula#1', 'hash-/Azula#1'],
      ['/Azula#1', 'hash-potion'],
    ])
  })

  it("relit la fiche d'un personnage archivé dans son dossier", async () => {
    const own = (id: string, name: string, hash: string) =>
      rec(id, name, { ownerId: 'Mules/Bob', ownerName: 'Bob', folder: 'Mules', contentHash: hash })
    characterSheet.mockResolvedValue(sheet(own('Mules/Bob#1', 'Ring', 'r')))
    const { move } = await run([own('Mules/Bob#1', 'Shako', 's'), own('Mules/Bob#2', 'Ring', 'r')], [
      '/Azula',
      'inventory',
    ])
    expect(characterSheet).toHaveBeenCalledWith('Mules', 'Bob')
    expect(move.mock.calls.map(([id, hash]) => [id, hash])).toEqual([
      ['Mules/Bob#1', 's'],
      ['Mules/Bob#1', 'r'],
    ])
  })

  it("relit les objets d'un coffre partagé source, objets cachés compris", async () => {
    const own = (id: string, name: string, hash: string) =>
      rec(id, name, { ownerType: 'stash', ownerId: '/Shared.d2i', ownerName: 'Shared stash', contentHash: hash })
    const stash = vi.spyOn(api, 'stash').mockResolvedValue({
      items: [own('/Shared.d2i#4', 'Ring', 'r')],
      hiddenCells: [],
      hiddenItems: [own('/Shared.d2i#5', 'Tome', 't')],
    })
    const { move } = await run([
      own('/Shared.d2i#2', 'Shako', 's'),
      own('/Shared.d2i#5', 'Ring', 'r'),
      own('/Shared.d2i#6', 'Tome', 't'),
    ])
    expect(stash).toHaveBeenCalledWith('/Shared.d2i')
    expect(characterSheet).not.toHaveBeenCalled()
    expect(move.mock.calls.map(([id, hash]) => [id, hash])).toEqual([
      ['/Shared.d2i#2', 's'],
      ['/Shared.d2i#4', 'r'],
      ['/Shared.d2i#5', 't'],
    ])
  })

  it("prend, parmi des objets identiques, le premier qui n'a pas encore été déplacé", async () => {
    const gem = (id: string, over: Partial<ItemRecord> = {}) =>
      rec(id, 'Perfect Ruby', { contentHash: 'hash-gem', ...over })
    // le premier rubis va dans le coffre personnel d'Azula, à la case (0, 0) : il reste dans la fiche relue
    characterSheet.mockResolvedValue(sheet(gem('/Azula#1', { location: 'stash', x: 0, y: 0 }), gem('/Azula#2')))
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview({ location: 'stash', x: 0, y: 0 }))
    const w = await open([gem('/Azula#1', { x: 3 }), gem('/Azula#2', { x: 4 })])
    await choose(w, '/Azula', 'stash')
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move.mock.calls.map(([id]) => id)).toEqual(['/Azula#1', '/Azula#2'])
  })

  it("s'arrête, en nommant l'objet, quand l'objet suivant n'est plus chez son propriétaire", async () => {
    characterSheet.mockResolvedValue(sheet())
    togglePick(SHAKO)
    togglePick(RING)
    const { w, move } = await run([SHAKO, RING])

    expect(move).toHaveBeenCalledOnce()
    expect(w.get('.stopped').text()).toBe('Move stopped. Ring: the item is no longer in Azula')
    expect(isPicked('/Azula#1')).toBe(false)
    expect(isPicked('/Azula#2')).toBe(true)
    expect(store.revision).toBe(1)
    expect(w.emitted('close')).toBeUndefined()
  })

  it("s'arrête aussi quand la fiche de la source ne peut pas être relue", async () => {
    characterSheet.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const { w, move } = await run([SHAKO, RING])
    expect(move).toHaveBeenCalledOnce()
    expect(w.get('.stopped').text()).toBe('Move stopped. Ring: Backend unreachable')
  })

  it('affiche le refus d’un fichier illisible comme les autres', async () => {
    vi.spyOn(api, 'moveItem').mockRejectedValue(new ApiError(409, 'SAVE_UNREADABLE', 'The save cannot be read'))
    const w = await open([SHAKO])
    await choose(w, 'Mules/Bob', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(w.get('.stopped').text()).toBe('Move stopped. Shako: The save cannot be read')
  })
})

describe('fenêtre de déplacement : objets de la série', () => {
  /** fenêtre attachée au document : la case d'une tuile cliquée n'émet `change` que dans le document */
  let attached: VueWrapper | null = null
  afterEach(() => {
    attached?.unmount()
    attached = null
  })
  async function openAttached(items: ItemRecord[]) {
    attached = mount(ItemMoveDialog, { props: { items }, attachTo: document.body })
    await flushPromises()
    return attached
  }
  /** clic sur la tuile de rang n */
  async function click(w: VueWrapper, n: number) {
    await w.findAll('.series .member label')[n].trigger('click')
    await flushPromises()
  }
  /** tuiles des objets de la série : nom, propriétaire, contenant, inclus */
  const members = (w: VueWrapper) =>
    w
      .findAll('.series .member')
      .map((m) => [
        m.get('.name').text(),
        m.get('.owner').text(),
        m.get('.place').text(),
        (m.get('input[type="checkbox"]').element as HTMLInputElement).checked,
      ])

  it('montre une tuile par objet, avant la destination : image, nom, propriétaire, contenant, incluse', async () => {
    const BOB_RING = rec('Mules/Bob#7', 'Ring', {
      ownerName: 'Bob',
      folder: 'Mules',
      archived: true,
      locationLabel: 'Stash',
      item: { ...RING.item, quality: 'unique', runeword: false },
    })
    const w = await open([{ ...SHAKO, locationLabel: 'Inventory' }, BOB_RING])
    expect(members(w)).toEqual([
      ['Shako', 'Azula', 'Inventory', true],
      ['Ring', 'Bob (Mules)', 'Stash', true],
    ])
    expect(w.findAll('.series .member .name')[1].classes()).toContain('q-unique')
    expect(w.findAll('.series .member .type-icon')).toHaveLength(2)
  })

  it("exclut un objet d'un clic sur sa tuile, l'aperçu redemandé sans lui ; un second clic le réinclut", async () => {
    const w = await openAttached([SHAKO, RING, AMULET])
    await choose(w, '/Azula', 'inventory')
    await click(w, 1)
    expect(members(w).map(([name, , , included]) => [name, included])).toEqual([
      ['Shako', true],
      ['Ring', false],
      ['Amulet', true],
    ])
    expect(w.findAll('.series .member').map((m) => m.classes('excluded'))).toEqual([false, true, false])
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1' }, { itemId: '/Azula#3' }])
    expect(tiles(w).filter(([, , arriving]) => arriving).map(([name]) => name)).toEqual(['Shako', 'Amulet'])

    await click(w, 1)
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1' }, { itemId: '/Azula#2' }, { itemId: '/Azula#3' }])
    expect(w.findAll('.series .member').map((m) => m.classes('excluded'))).toEqual([false, false, false])
  })

  it("grise la tuile d'un objet refusé, sa raison dessous ; exclure l'autre la rend active", async () => {
    const RING_2 = rec('/Azula#4', 'Ring')
    // une seule place d'anneau libre : le premier anneau de la série la prend, le suivant est refusé
    seriesPreview.mockImplementation(async (_d: MoveDestination, items: MoveSeriesItem[]) =>
      series(
        ...items.map((it, i) =>
          i === 0 ? accepted(it.itemId, { location: 'equipped', x: 6 }) : refused(it.itemId, 'NO_SLOT', 'No free slot'),
        ),
      ),
    )
    const w = await openAttached([RING, RING_2])
    await choose(w, '/Azula', 'equipped')
    const member = (n: number) => w.findAll('.series .member')[n]
    expect([member(0).classes('blocked'), member(1).classes('blocked')]).toEqual([false, true])
    expect(member(0).find('.reason').exists()).toBe(false)
    const reason = member(1).get('.reason')
    expect(reason.text()).toBe('No free slot')
    expect(reason.classes()).toContain('error-text')

    await click(w, 0)
    expect(lastSeries()).toEqual([{ itemId: '/Azula#4' }])
    expect([member(0).classes('blocked'), member(1).classes('blocked')]).toEqual([false, false])
    expect(member(1).find('.reason').exists()).toBe(false)
    expect(moveButton(w).attributes('disabled')).toBeUndefined()
  })

  it("ne compte que les objets inclus dans l'avertissement du déplacement partiel", async () => {
    // Shako refusé, Amulet averti, Ring accepté, quels que soient les objets envoyés
    seriesPreview.mockImplementation(async (_d: MoveDestination, items: MoveSeriesItem[]) =>
      series(
        ...items.map((it) =>
          it.itemId === '/Azula#1'
            ? refused(it.itemId, 'NO_ROOM', 'No room for this item')
            : accepted(it.itemId, it.itemId === '/Azula#3' ? PALADIN : {}),
        ),
      ),
    )
    const w = await openAttached([SHAKO, RING, AMULET])
    await choose(w, '/Azula', 'inventory')
    await click(w, 2)
    expect(w.get('.partial p').text()).toBe('To be moved (1 of 2): Ring')
    await click(w, 0)
    expect(w.find('.partial').exists()).toBe(false)
  })

  it("ne déplace pas l'objet exclu, qui reste coché ; le toast ne compte que les inclus", async () => {
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    togglePick(SHAKO)
    togglePick(RING)
    togglePick(AMULET)
    const w = await openAttached([SHAKO, RING, AMULET])
    await choose(w, '/Azula', 'inventory')
    await click(w, 1)
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(move.mock.calls.map(([id]) => id)).toEqual(['/Azula#1', '/Azula#3'])
    expect([isPicked('/Azula#1'), isPicked('/Azula#2'), isPicked('/Azula#3')]).toEqual([false, true, false])
    expect(toasts()).toEqual([['ok', '2 items moved to Azula']])
  })

  it("nomme l'objet déplacé quand il est le seul inclus", async () => {
    vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    const w = await openAttached([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await click(w, 0)
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([['ok', 'Ring moved to Azula']])
  })

  it("oublie la case choisie d'un objet exclu ; les autres gardent la leur", async () => {
    characterSheet.mockResolvedValue(sheet())
    const w = await openAttached([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Shako', cell(w, 4, 1))
    await dragTo(w, 'Ring', cell(w, 0, 3))
    await click(w, 1)
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1', cell: { x: 4, y: 1 } }])
    await click(w, 1)
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1', cell: { x: 4, y: 1 } }, { itemId: '/Azula#2' }])
  })

  it("sans objet inclus, ne demande pas d'aperçu (le serveur refuse une série vide) : rien n'arrive", async () => {
    characterSheet.mockResolvedValue(sheet())
    const w = await openAttached([SHAKO, RING])
    await click(w, 0)
    await choose(w, '/Azula', 'inventory')
    expect(lastSeries()).toEqual([{ itemId: '/Azula#2' }])
    await click(w, 1)
    expect(seriesPreview).toHaveBeenCalledOnce()
    expect(tiles(w)).toEqual([])
    expect(reasons(w)).toEqual([[], []])
    expect(moveButton(w).attributes('disabled')).toBeDefined()
    // la place reste dessinée, vide de flèches d'arrivée
    expect(w.find('.preview-layout').exists()).toBe(true)
  })

  it("dessine l'objet exclu déjà à la place choisie là où il est, sans le contour d'arrivée", async () => {
    characterSheet.mockResolvedValue(sheet(SHAKO, { ...RING, x: 9, y: 3 }, AMULET))
    const w = await openAttached([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await click(w, 1)
    expect(tiles(w)).toEqual([
      ['Ring', 'grid-column: 10 / span 1; grid-row: 4 / span 1;', false],
      ['Amulet', 'grid-column: 1 / span 1; grid-row: 1 / span 1;', false],
      ['Shako', 'grid-column: 1 / span 2; grid-row: 3 / span 2;', true],
    ])
  })
})

describe('fenêtre de déplacement : fermeture', () => {
  it('se ferme sans rien déplacer par « Cancel », bouton encadré', async () => {
    const move = vi.spyOn(api, 'moveItem')
    const w = await open()
    const cancel = w.get('.actions button:not(.primary)')
    expect(cancel.text()).toBe('Cancel')
    expect(cancel.classes()).not.toContain('ghost')
    await cancel.trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
    expect(move).not.toHaveBeenCalled()
  })

  it('se ferme par un clic sur le fond, mais pas par un clic dans la fenêtre', async () => {
    const w = await open()
    await w.get('[role="dialog"]').trigger('mousedown')
    expect(w.emitted('close')).toBeUndefined()
    await w.get('.backdrop').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('se ferme par la touche Échap', async () => {
    const w = await open()
    await w.get('[role="dialog"]').trigger('keydown', { key: 'Escape' })
    expect(w.emitted('close')).toHaveLength(1)
  })
})

describe('fenêtre de déplacement : infobulles des boutons', () => {
  const cancelButton = (w: VueWrapper) => w.get('.actions button:not(.primary)')

  it('« Cancel » dit qu’il ferme sans déplacer, en anglais puis en français', async () => {
    expect(cancelButton(await open()).attributes('title')).toBe('Close this window without moving the items')
    store.status = { language: 'fr' } as Status
    expect(cancelButton(await open()).attributes('title')).toBe('Ferme cette fenêtre sans déplacer les objets')
  })

  it('« Move » dit pourquoi il est grisé tant qu’aucun objet inclus n’a sa place, puis ce qu’il fait', async () => {
    seriesPreview.mockResolvedValueOnce(series(refused('/Azula#1', 'NO_ROOM', 'No room')))
    const w = await open()
    expect(moveButton(w).attributes('title')).toBe('Choose a destination where at least one included item fits')
    await choose(w, '/Azula', 'inventory')
    expect(moveButton(w).attributes('disabled')).toBeDefined()
    expect(moveButton(w).attributes('title')).toBe('Choose a destination where at least one included item fits')
    await choose(w, '/Azula', 'stash')
    expect(moveButton(w).attributes('disabled')).toBeUndefined()
    expect(moveButton(w).attributes('title')).toBe('Move the included items to the chosen destination')
  })

  it('« Move » le dit en français', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    expect(moveButton(w).attributes('title')).toBe('Choisissez une destination où au moins un objet inclus a sa place')
    await choose(w, '/Azula', 'inventory')
    expect(moveButton(w).attributes('title')).toBe('Déplace les objets inclus vers la destination choisie')
  })

  it('« Move » grisé dit que le déplacement est en cours', async () => {
    let finish!: () => void
    vi.spyOn(api, 'moveItem').mockImplementationOnce(
      () => new Promise<MovePreview>((resolve) => (finish = () => resolve(preview()))),
    )
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(moveButton(w).attributes('title')).toBe('Move in progress…')
    store.status = { language: 'fr' } as Status
    await flushPromises()
    expect(moveButton(w).attributes('title')).toBe('Déplacement en cours…')
    finish()
    await flushPromises()
  })

  it('« Move » grisé dit que le déplacement s’est arrêté, raison au-dessus', async () => {
    vi.spyOn(api, 'moveItem').mockRejectedValueOnce(new ApiError(409, 'ITEM_CHANGED', 'The item changed'))
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(moveButton(w).attributes('disabled')).toBeDefined()
    expect(moveButton(w).attributes('title')).toBe('The move stopped: see the reason above')
    store.status = { language: 'fr' } as Status
    await flushPromises()
    expect(moveButton(w).attributes('title')).toBe("Le déplacement s'est arrêté : voir la raison au-dessus")
  })
})

describe('fenêtre de déplacement : ordre de la série', () => {
  const ARMOR = sized(rec('/Azula#4', 'Armor'), 2, 3)
  const POLEARM = sized(rec('/Azula#5', 'Polearm'), 2, 4)
  const BOOTS = sized(rec('/Azula#6', 'Boots'), 2, 2)
  const WAND = sized(rec('/Azula#7', 'Wand'), 1, 2)
  const UNKNOWN = sized(rec('/Azula#8', 'Unknown'), null, null)
  const FLAT = sized(rec('/Azula#9', 'Flat'), 2, 0)

  it("demande l'aperçu des plus grands d'abord, rend à chaque tuile sa place ; l'affichage ne change pas", async () => {
    const w = await open([ARMOR, POLEARM])
    await choose(w, '/Azula', 'inventory')

    expect(lastSeries()).toEqual([{ itemId: '/Azula#5' }, { itemId: '/Azula#4' }])
    expect(tile(w, 'Polearm').attributes('style')).toBe('grid-column: 1 / span 2; grid-row: 3 / span 4;')
    expect(tile(w, 'Armor').attributes('style')).toBe('grid-column: 3 / span 2; grid-row: 3 / span 3;')
    expect(w.findAll('.series .member').map((m) => m.text())).toEqual([
      expect.stringContaining('Armor'),
      expect.stringContaining('Polearm'),
    ])
  })

  it("range par hauteur, puis surface, puis dans l'ordre de la série ; les objets sans taille en dernier", async () => {
    const w = await open([UNKNOWN, RING, WAND, FLAT, BOOTS, AMULET, ARMOR])
    await choose(w, '/Shared.d2i', 'stash-tab-1')
    expect(lastSeries().map((it: MoveSeriesItem) => it.itemId)).toEqual([
      '/Azula#4',
      '/Azula#6',
      '/Azula#7',
      '/Azula#2',
      '/Azula#3',
      '/Azula#8',
      '/Azula#9',
    ])
  })

  it("met d'abord les objets dont la place est choisie, dans l'ordre de la série", async () => {
    const w = await open([POLEARM, RING, AMULET])
    await choose(w, '/Shared.d2i', 'stash-tab-1')
    await dragTo(w, 'Amulet', cell(w, 9, 9))
    await dragTo(w, 'Ring', cell(w, 8, 9))
    expect(lastSeries()).toEqual([
      { itemId: '/Azula#2', cell: { x: 8, y: 9 } },
      { itemId: '/Azula#3', cell: { x: 9, y: 9 } },
      { itemId: '/Azula#5' },
    ])
  })

  it("déplace les objets dans l'ordre de l'aperçu, chacun à sa case", async () => {
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    characterSheet.mockResolvedValue(sheet(RING, ARMOR, POLEARM))
    const w = await open([RING, ARMOR, POLEARM])
    await choose(w, '/Shared.d2i', 'stash-tab-1')
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move.mock.calls.map(([id, , destination]) => [id, destination])).toEqual([
      ['/Azula#5', { owner: '/Shared.d2i', place: 'stash-tab-1', cell: { x: 0, y: 2 } }],
      ['/Azula#4', { owner: '/Shared.d2i', place: 'stash-tab-1', cell: { x: 2, y: 2 } }],
      ['/Azula#2', { owner: '/Shared.d2i', place: 'stash-tab-1', cell: { x: 4, y: 2 } }],
    ])
    expect(toasts()).toEqual([['ok', '3 items moved to Shared stash']])
  })
})

describe('fenêtre de déplacement : réorganisation de la destination', () => {
  const CHARM = sized(rec('/Azula#7', 'Grand Charm', { x: 5, y: 1 }), 1, 3)
  const JEWEL = rec('/Azula#8', 'Jewel', { x: 9, y: 3 })
  /** aperçu qui pose chaque objet à la case ou à l'emplacement demandé, sinon deux colonnes après le précédent */
  const echo = async (_d: MoveDestination, items: MoveSeriesItem[]) =>
    series(
      ...items.map((it, i) =>
        accepted(
          it.itemId,
          it.cell ? it.cell : it.slot ? { location: 'equipped', x: it.slot, y: 0 } : { x: 2 * i, y: 2 },
        ),
      ),
    )
  beforeEach(() => {
    seriesPreview.mockImplementation(echo)
    characterSheet.mockResolvedValue(sheet(SHAKO, RING, CHARM, JEWEL))
  })
  const note = (w: VueWrapper) => w.find('.rearrange-note')
  const errors = (w: VueWrapper) => w.findAll('.rearrange-error').map((e) => e.text())

  it("déplace dans l'aperçu un objet déjà à la place : demandé d'abord avec sa case, dessiné ailleurs", async () => {
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))

    expect(lastSeries()).toEqual([{ itemId: '/Azula#7', cell: { x: 0, y: 0 } }, { itemId: '/Azula#1' }])
    expect(tiles(w)).toEqual([
      ['Ring', 'grid-column: 1 / span 1; grid-row: 1 / span 1;', false],
      ['Grand Charm', 'grid-column: 1 / span 1; grid-row: 1 / span 3;', false],
      ['Jewel', 'grid-column: 10 / span 1; grid-row: 4 / span 1;', false],
      ['Shako', 'grid-column: 3 / span 2; grid-row: 3 / span 2;', true],
    ])
    // pas une tuile de la série
    expect(w.findAll('.series .member')).toHaveLength(1)

    // encore déplaçable ; sur sa nouvelle case, rien n'est redemandé
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))
    expect(seriesPreview).toHaveBeenCalledTimes(2)
    await dragTo(w, 'Grand Charm', cell(w, 3, 0))
    expect(lastSeries()).toEqual([{ itemId: '/Azula#7', cell: { x: 3, y: 0 } }, { itemId: '/Azula#1' }])
  })

  it("demande les réorganisations dans l'ordre des dépôts, un objet redéposé passant en dernier", async () => {
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))
    await dragTo(w, 'Jewel', cell(w, 9, 0))
    expect(lastSeries()).toEqual([
      { itemId: '/Azula#7', cell: { x: 0, y: 0 } },
      { itemId: '/Azula#8', cell: { x: 9, y: 0 } },
      { itemId: '/Azula#1' },
    ])
    await dragTo(w, 'Grand Charm', cell(w, 1, 0))
    expect(lastSeries()).toEqual([
      { itemId: '/Azula#8', cell: { x: 9, y: 0 } },
      { itemId: '/Azula#7', cell: { x: 1, y: 0 } },
      { itemId: '/Azula#1' },
    ])
  })

  it('annule la réorganisation d’un objet redéposé à sa place d’origine', async () => {
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))
    await dragTo(w, 'Grand Charm', cell(w, 5, 1))
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1' }])
    expect(tile(w, 'Grand Charm').attributes('style')).toBe('grid-column: 6 / span 1; grid-row: 2 / span 3;')
  })

  it("déplace sur la poupée un objet déjà équipé, vers l'emplacement choisi", async () => {
    const ring = rec('/Azula#5', 'Ring', { location: 'equipped', x: 6 })
    characterSheet.mockResolvedValue(sheet(SHAKO, ring))
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'equipped')
    // emplacements de la poupée : main droite, tête, cou, torse, main gauche, gants, anneau droit, ceinture, anneau
    // gauche
    await dragTo(w, 'Ring', slot(w, 8))
    expect(lastSeries()).toEqual([{ itemId: '/Azula#5', slot: 7 }, { itemId: '/Azula#1' }])
    expect(slotted(w)).toContainEqual(['Ring', 'grid-column: 6 / span 1; grid-row: 6 / span 1;', false])
  })

  it('annule à la fois une réorganisation refusée, la dit au-dessus de l’aperçu, et redemande sans elle', async () => {
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')
    seriesPreview.mockImplementationOnce(async (_d: MoveDestination, items: MoveSeriesItem[]) =>
      series(refused(items[0].itemId, 'NO_ROOM', 'No room for this item'), accepted(items[1].itemId)),
    )
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))

    expect(seriesPreview).toHaveBeenCalledTimes(3)
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1' }])
    expect(errors(w)).toEqual(['Grand Charm: No room for this item'])
    expect(w.get('.rearrange-error').classes()).toContain('error-text')
    expect(tile(w, 'Grand Charm').attributes('style')).toBe('grid-column: 6 / span 1; grid-row: 2 / span 3;')
    expect(note(w).exists()).toBe(false)

    // le dépôt suivant efface le message
    await dragTo(w, 'Jewel', cell(w, 9, 0))
    expect(errors(w)).toEqual([])
  })

  it('annule aussi une réorganisation avertie, ses avertissements nommés', async () => {
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')
    seriesPreview.mockImplementationOnce(async (_d: MoveDestination, items: MoveSeriesItem[]) =>
      series(accepted(items[0].itemId, PALADIN), accepted(items[1].itemId)),
    )
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1' }])
    expect(errors(w)).toEqual(['Grand Charm: Reserved to the Paladin'])
  })

  it('montre une note discrète tant qu’une réorganisation existe', async () => {
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')
    expect(note(w).exists()).toBe(false)
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))
    expect(note(w).text()).toBe('Rearranged: the items already there move only when you confirm with “Move”.')
    expect(note(w).classes()).toContain('muted')
    expect(note(w).classes()).not.toContain('error-text')
    await dragTo(w, 'Grand Charm', cell(w, 5, 1))
    expect(note(w).exists()).toBe(false)
  })

  it('écrit la note en français', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))
    expect(note(w).text()).toBe(
      "Réorganisation : les objets déjà présents ne seront déplacés qu'en validant avec « Déplacer ».",
    )
  })

  it('oublie les réorganisations et leurs messages quand la place change ; exclure une tuile les garde', async () => {
    const w = await openAttachedDialog([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))
    await w.findAll('.series .member label')[1].trigger('click')
    await flushPromises()
    expect(lastSeries()).toEqual([{ itemId: '/Azula#7', cell: { x: 0, y: 0 } }, { itemId: '/Azula#1' }])

    seriesPreview.mockImplementationOnce(async (_d: MoveDestination, items: MoveSeriesItem[]) =>
      series(refused(items[0].itemId, 'NO_ROOM', 'No room for this item'), accepted(items[1].itemId)),
    )
    await dragTo(w, 'Jewel', cell(w, 9, 0))
    expect(errors(w)).toHaveLength(1)
    await w.get('select.place').setValue('stash')
    await flushPromises()
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1' }])
    expect(errors(w)).toEqual([])
    expect(note(w).exists()).toBe(false)
    w.unmount()
  })

  it("retire la réorganisation d'un objet exclu de la série qu'on réinclut : il arrive avec la série", async () => {
    characterSheet.mockResolvedValue(sheet(SHAKO, { ...RING, x: 9, y: 3 }))
    const w = await openAttachedDialog([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    const click = async () => {
      await w.findAll('.series .member label')[1].trigger('click')
      await flushPromises()
    }
    await click()
    await dragTo(w, 'Ring', cell(w, 9, 0))
    expect(lastSeries()).toEqual([{ itemId: '/Azula#2', cell: { x: 9, y: 0 } }, { itemId: '/Azula#1' }])
    await click()
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1' }, { itemId: '/Azula#2' }])
    w.unmount()
  })

  it("exécute les réorganisations d'abord, puis la série ; le toast ne compte que les objets arrivants", async () => {
    const move = vi.spyOn(api, 'moveItem').mockImplementation(async (_id, _h, d) => preview(d.cell))
    characterSheet.mockResolvedValue(sheet(SHAKO, AMULET, { ...CHARM, location: 'stash' }))
    const w = await open([SHAKO, AMULET])
    await choose(w, '/Azula', 'stash')
    await dragTo(w, 'Grand Charm', cell(w, 9, 0))
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move.mock.calls.map(([id, , d]) => [id, d])).toEqual([
      ['/Azula#7', { owner: '/Azula', place: 'stash', cell: { x: 9, y: 0 } }],
      ['/Azula#1', { owner: '/Azula', place: 'stash', cell: { x: 2, y: 2 } }],
      ['/Azula#3', { owner: '/Azula', place: 'stash', cell: { x: 4, y: 2 } }],
    ])
    expect(toasts()).toEqual([['ok', '2 items moved to Azula']])
  })

  it("nomme le seul objet arrivant ; un objet réorganisé exclu de la série reste coché", async () => {
    vi.spyOn(api, 'moveItem').mockImplementation(async (_id, _h, d) => preview(d.cell))
    characterSheet.mockResolvedValue(sheet(SHAKO, { ...RING, location: 'stash', x: 9, y: 3 }))
    togglePick(SHAKO)
    togglePick(RING)
    const w = await openAttachedDialog([SHAKO, RING])
    await choose(w, '/Azula', 'stash')
    await w.findAll('.series .member label')[1].trigger('click')
    await flushPromises()
    await dragTo(w, 'Ring', cell(w, 9, 0))
    await moveButton(w).trigger('click')
    await flushPromises()
    expect([isPicked('/Azula#1'), isPicked('/Azula#2')]).toEqual([false, true])
    expect(toasts()).toEqual([['ok', 'Shako moved to Azula']])
    w.unmount()
  })

  it("s'arrête au refus d'une réorganisation, en nommant l'objet, sans déplacer la série", async () => {
    const move = vi.spyOn(api, 'moveItem').mockRejectedValue(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(move).toHaveBeenCalledOnce()
    expect(w.get('.stopped').text()).toBe('Move stopped. Grand Charm: No room for this item')
  })
})

/** fenêtre attachée au document, où la case d'une tuile cliquée émet `change` ; à démonter par le test */
async function openAttachedDialog(items: ItemRecord[]) {
  const w = mount(ItemMoveDialog, { props: { items }, attachTo: document.body })
  await flushPromises()
  return w
}
