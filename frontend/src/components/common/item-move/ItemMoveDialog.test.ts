/** @module-tag component */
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
} from '../../../api'
import { dialog } from '../../../dialogs'
import { offerUndo } from '../../../moveUndo'
import { clearPicks, isPicked, togglePick } from '../../../selection'
import { store } from '../../../store'
import ItemMoveDialog from './ItemMoveDialog.vue'
import { characterStats } from '../../../statValues.fixture'

/** picked item: its API id, its name, its fingerprint and its owner (Azula, active character, by default) */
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

/** the same item, at this inventory size */
const sized = (r: ItemRecord, w: number | null, h: number | null) => ({
  ...r,
  item: { ...r.item, invWidth: w, invHeight: h },
})

const SHAKO = sized(rec('/Azula#1', 'Shako'), 2, 2)
const RING = rec('/Azula#2', 'Ring')
const AMULET = rec('/Azula#3', 'Amulet')

const CHARACTERS = [
  { id: '/Azula', name: 'Azula', folder: '', archived: false, hasMercenary: true, hasCube: true },
  { id: 'Mules/Bob', name: 'Bob', folder: 'Mules', archived: true, hasMercenary: false, hasCube: false },
] as CharacterInfo[]

const STASHES = [{ id: '/Shared.d2i', name: 'Shared stash', normalTabs: 3 }] as StashInfo[]

/** accepted preview: arrival place in the inventory */
const preview = (over: Partial<MovePreview> = {}): MovePreview => ({
  location: 'inventory',
  locationLabel: 'Inventory',
  x: 0,
  y: 2,
  contentHash: 'h',
  warnings: [],
  ...over,
})

/** answer of the preview of a series: an item accepted (its arrival place), or refused */
const accepted = (itemId: string, over: Partial<MovePreview> = {}) => ({ itemId, preview: preview(over), error: null })
const refused = (itemId: string, code: string, message: string) => ({ itemId, preview: null, error: { code, message } })
const series = (...items: MoveSeriesPreview['items']): MoveSeriesPreview => ({ items })
/** preview accepted with a warning, which prevents the item from being moved */
const PALADIN: Partial<MovePreview> = {
  warnings: [{ kind: 'class', message: 'Reserved to the Paladin', required: 3, actual: 1, base: null }],
}

let previewMove: ReturnType<typeof vi.spyOn>
let seriesPreview: ReturnType<typeof vi.spyOn>
let characterSheet: ReturnType<typeof vi.spyOn>

/** sheet of Azula read again by the API: these items, with their present ids, and these hidden cells */
const sheet = (...items: ItemRecord[]) =>
  ({
    character: CHARACTERS[0],
    items,
    hiddenCells: [] as OccupiedCells[],
    hiddenItems: [] as ItemRecord[],
    inventoryCarryConflicts: [],
    weaponSetInHand: 1,
    stats: characterStats(),
    mercenaryStats: null,
    mercenary: null,
    experience: null,
    quests: [],
    skills: { trees: [], itemSkills: [], bonuses: [[], []] },
    auras: [],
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
  // by default, each item is accepted, two columns after the previous one, on the third row
  seriesPreview = vi
    .spyOn(api, 'previewItemMoveSeries')
    .mockImplementation(async (_d: MoveDestination, items: MoveSeriesItem[]) =>
      series(...items.map((it, i) => accepted(it.itemId, { x: 2 * i, y: 2 }))),
    )
  // by default, the sheet read again keeps the original ids
  characterSheet = vi.spyOn(api, 'character').mockResolvedValue(sheet(SHAKO, RING, AMULET))
})

async function open(items: ItemRecord[] = [SHAKO]) {
  const w = mount(ItemMoveDialog, { props: { items } })
  await flushPromises()
  return w
}

/** chooses the owner then the place, and waits for the previews */
async function choose(w: VueWrapper, owner: string, place?: string) {
  await w.get('select.owner').setValue(owner)
  if (place !== undefined) await w.get('select.place').setValue(place)
  await flushPromises()
}

/** options of a list: value, text, and label of the group that holds it ('' outside a group) */
const options = (w: VueWrapper, select: string) =>
  [...w.get(select).element.querySelectorAll('option')].map((o) => [
    o.value,
    o.textContent!.trim(),
    o.parentElement instanceof HTMLOptGroupElement ? o.parentElement.label : '',
  ])

const moveButton = (w: VueWrapper) => w.get('button.primary')
/** reasons written under each tile of the series: the refusal, or the warnings; [] for an item without a reason */
const reasons = (w: VueWrapper) =>
  w.findAll('.series .member').map((m) => m.findAll('p.reason, .reason li').map((e) => e.text()))
const toasts = () => store.toasts.map((t) => [t.kind, t.text])

/** tiles of the preview of the place (grid): name, cell and size, arriving item */
const tiles = (w: VueWrapper) =>
  w
    .findAll('.preview-layout button.tile')
    .map((b) => [b.attributes('title'), b.attributes('style'), b.classes('arriving')])
/** taken slots of the preview of the place (doll): name of the item, place of the slot, arriving item */
const slotted = (w: VueWrapper) =>
  w
    .findAll('.preview-layout .slot')
    .filter((s) => s.find('button.tile').exists())
    .map((s) => {
      const b = s.get('button.tile')
      return [b.attributes('title'), s.attributes('style'), b.classes('arriving')]
    })
/** found, otherwise a failure that says what is missing in the preview */
function found<T>(what: T | undefined, missing: string): T {
  if (what === undefined) throw new Error(`missing in the preview: ${missing}`)
  return what
}
const tile = (w: VueWrapper, name: string) =>
  found(
    w.findAll('.preview-layout button.tile').find((b) => b.attributes('title') === name),
    `tile ${name}`,
  )
/** cell (x, y) of a grid of `cols` columns of the preview */
const cell = (w: VueWrapper, x: number, y: number, cols = 10) =>
  found(w.findAll('.preview-layout .drop-cell')[y * cols + x], `cell (${x}, ${y})`)
/** slot n of the doll of the preview, in the order of its slots */
const slot = (w: VueWrapper, n: number) => found(w.findAll('.preview-layout .slot')[n], `slot ${n}`)
/** holds the item of the preview and drops it on the cell or the slot */
async function dragTo(w: VueWrapper, name: string, target: DOMWrapper<Element>) {
  await tile(w, name).trigger('dragstart', { dataTransfer: new DataTransfer() })
  await target.trigger('drop')
  await flushPromises()
}
/** items sent to the last preview of a series */
const lastSeries = () => seriesPreview.mock.lastCall![1]

describe('move window: destinations', () => {
  it('names the item to move, or the number of items', async () => {
    expect((await open()).get('h3').text()).toBe('Move Shako')
    expect((await open([SHAKO, RING])).get('h3').text()).toBe('Move 2 items')
  })

  it('offers the active characters, the mules, then the shared stashes, archived ones with folder', async () => {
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

  it('opens on the owner it receives, its place left to choose', async () => {
    const w = mount(ItemMoveDialog, { props: { items: [SHAKO], owner: 'Mules/Bob' } })
    await flushPromises()
    expect(w.get<HTMLSelectElement>('select.owner').element.value).toBe('Mules/Bob')
    expect(w.get<HTMLSelectElement>('select.place').element.value).toBe('')
    expect(options(w, 'select.place').map(([value]) => value)).toContain('inventory')
    expect(seriesPreview).not.toHaveBeenCalled()
  })

  it('previews and draws the place chosen on the owner it opened on', async () => {
    const crown = rec('Mules/Bob#1', 'Crown')
    characterSheet.mockResolvedValue({ ...sheet(crown), character: CHARACTERS[1] })
    const w = mount(ItemMoveDialog, { props: { items: [SHAKO], owner: 'Mules/Bob' } })
    await flushPromises()
    await w.get('select.place').setValue('inventory')
    await flushPromises()
    expect(characterSheet).toHaveBeenLastCalledWith('Mules', 'Bob')
    expect(seriesPreview).toHaveBeenLastCalledWith({ owner: 'Mules/Bob', place: 'inventory' }, [{ itemId: SHAKO.id }])
    expect(w.findAll('.preview-layout .tile').map((b) => b.attributes('title'))).toEqual(['Crown', 'Shako'])
  })

  it('says why the owners cannot be read, and then offers no destination', async () => {
    vi.spyOn(api, 'stashes').mockRejectedValue(new ApiError(0, 'OFFLINE', 'The backend is not responding'))
    const w = await open()
    const error = w.get('.load-error')
    expect(error.text()).toBe('The backend is not responding')
    expect(error.classes()).toContain('error-text')
    expect(options(w, 'select.owner')).toEqual([['', 'Choose a character or a shared stash…', '']])
  })

  it('does not show an empty group of owners', async () => {
    const groups = (w: VueWrapper) => w.findAll('select.owner optgroup').map((g) => g.attributes('label'))
    expect(groups(await open())).toEqual(['Active characters', 'Shared stashes'])
    store.status = { language: 'en', muleRegex: '^(Mule|Toto)' } as Status
    vi.spyOn(api, 'characters').mockResolvedValue([{ ...CHARACTERS[0], id: '/MuleRunes', name: 'MuleRunes' }])
    vi.spyOn(api, 'stashes').mockResolvedValue([])
    expect(groups(await open())).toEqual(['Mules'])
  })

  it('shows no error when the owners are read', async () => {
    expect((await open()).find('.load-error').exists()).toBe(false)
  })

  it('offers, for a character, its grids, its equipment and the one of its mercenary', async () => {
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

  it('offers neither the cube nor the mercenary to a character without one', async () => {
    const w = await open()
    await choose(w, 'Mules/Bob')
    expect(options(w, 'select.place').map(([v]) => v)).toEqual(['', 'inventory', 'stash', 'equipped'])
  })

  it('offers neither the equipment nor the cube of a mule, but its other places', async () => {
    store.status = { language: 'en', muleRegex: '^(Mule|Toto)' } as Status
    const runes = { ...CHARACTERS[0], id: '/MuleRunes', name: 'MuleRunes' }
    vi.spyOn(api, 'characters').mockResolvedValue([...CHARACTERS, runes])
    const w = await open()
    await choose(w, '/MuleRunes')
    expect(options(w, 'select.place').map(([v]) => v)).toEqual(['', 'inventory', 'stash', 'mercenary'])
    await choose(w, '/Azula')
    const all = ['', 'inventory', 'stash', 'cube', 'equipped', 'mercenary']
    expect(options(w, 'select.place').map(([v]) => v)).toEqual(all)
  })

  it('offers, for a shared stash, its normal tabs', async () => {
    const w = await open()
    await choose(w, '/Shared.d2i')
    expect(options(w, 'select.place')).toEqual([
      ['', 'Choose a place…', ''],
      ['stash-tab-1', 'Tab 1', ''],
      ['stash-tab-2', 'Tab 2', ''],
      ['stash-tab-3', 'Tab 3', ''],
    ])
  })

  it('in French', async () => {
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

describe('move window: preview of the series', () => {
  it('asks for the preview of the series in one call, in the chosen order; no text when it is accepted', async () => {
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

  it('lets the server choose the slots: neither the destination nor the items name one', async () => {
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

  it('greys the tile of the item warned about and writes its warnings under it, in yellow', async () => {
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

  it('writes the reason of the backend under the tile of the refused item, which is not drawn', async () => {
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

  it('makes the move unavailable when no item can be moved, refused or warned about', async () => {
    seriesPreview.mockResolvedValue(
      series(accepted('/Azula#1', PALADIN), refused('/Azula#2', 'NO_ROOM', 'No room for this item')),
    )
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    expect(w.findAll('.series .member').map((m) => m.classes('blocked'))).toEqual([true, true])
    expect(w.find('.partial').exists()).toBe(false)
    expect(moveButton(w).attributes('disabled')).toBeDefined()
  })

  it('refuses each item when the preview of the series fails as a whole', async () => {
    seriesPreview.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    expect(reasons(w)).toEqual([['Backend unreachable'], ['Backend unreachable']])
    expect(moveButton(w).attributes('disabled')).toBeDefined()
  })

  it('clears the place and the preview when the owner changes', async () => {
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

describe('move window: layout of the chosen place', () => {
  it('shows the grid of the place, its items, its hidden cells, and the arriving items on their cell', async () => {
    const charm = sized(rec('/Azula#7', 'Grand Charm', { x: 5, y: 1 }), 1, 3)
    const jewel = rec('/Azula#8', 'Jewel', { location: 'stash', x: 1, y: 1 })
    const hidden: OccupiedCells[] = [
      { location: 'inventory', x: 9, y: 3, width: 1, height: 1 },
      { location: 'stash', x: 0, y: 0, width: 1, height: 1 },
    ]
    // Shako, still in the inventory of Azula, is only drawn at its arrival place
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

  it('draws the hidden items of the place with their image, without hatching their cells', async () => {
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
    // only the hidden cell without a served hidden item stays hatched
    expect(w.findAll('.preview-layout .hidden-cell').map((c) => c.attributes('style'))).toEqual([
      'grid-column: 9 / span 1; grid-row: 4 / span 1;',
    ])
  })

  it('shows the cube (3 × 4) and the personal stash (10 × 10), in the folder of an archived character', async () => {
    const w = await open()
    await choose(w, '/Azula', 'cube')
    expect(w.findAll('.preview-layout .drop-cell')).toHaveLength(12)
    await choose(w, 'Mules/Bob', 'stash')
    expect(w.findAll('.preview-layout .drop-cell')).toHaveLength(100)
    expect(characterSheet).toHaveBeenCalledWith('Mules', 'Bob')
  })

  it('shows the chosen tab of a shared stash (10 × 10), with its items and its hidden items', async () => {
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

  it('shows the equipment doll of the character, the arriving item in its slot', async () => {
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

  it('shows the second weapon set when an item arrives in a hand of set II', async () => {
    const axe = rec('/Azula#5', 'Axe', { location: 'equipped', x: 4 })
    characterSheet.mockResolvedValue(sheet(SHAKO, axe))
    seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'equipped', x: 11, y: 0 })))
    const w = await open()
    await choose(w, '/Azula', 'equipped')
    expect(slotted(w)).toEqual([['Shako', 'grid-column: 1 / span 2; grid-row: 2 / span 4;', true]])
  })

  describe('when the set II is in hand', () => {
    const axe = rec('/Azula#5', 'Axe', { location: 'equipped', x: 4 })
    const bow = rec('/Azula#6', 'Bow', { location: 'equipped', x: 11 })
    /** names of the items drawn once the Shako arrives in the slot `slot` of Azula, who wears `worn` */
    async function drawn(slot: number, ...worn: ItemRecord[]) {
      characterSheet.mockResolvedValue({ ...sheet(SHAKO, ...worn), weaponSetInHand: 2 })
      seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'equipped', x: slot, y: 0 })))
      const w = await open()
      await choose(w, '/Azula', 'equipped')
      return slotted(w).map(([name]) => name)
    }

    it('shows it when no item arrives in a hand', async () => {
      expect(await drawn(1, axe, bow)).toEqual(['Bow', 'Shako'])
    })

    it('shows the set I when it holds no item of the character', async () => {
      expect(await drawn(1, axe)).toEqual(['Axe', 'Shako'])
    })

    it('shows the set I when an item arrives in one of its hands', async () => {
      expect(await drawn(5, axe, bow)).toEqual(['Axe', 'Shako'])
    })
  })

  it('shows the doll of the mercenary, without the equipment of the character', async () => {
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

  it('says why the place cannot be read', async () => {
    characterSheet.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    const error = w.get('.layout-error')
    expect(error.text()).toBe('Backend unreachable')
    expect(error.classes()).toContain('error-text')
    expect(w.find('.preview-layout .grid').exists()).toBe(false)
  })
})

describe('move window: arrival place chosen by dragging', () => {
  it('asks for the preview of the series again with the chosen cell, and draws the item at its new place', async () => {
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

  it('keeps the chosen cell of an item when another one is moved', async () => {
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Shako', cell(w, 4, 1))
    await dragTo(w, 'Ring', cell(w, 0, 3))
    expect(lastSeries()).toEqual([
      { itemId: '/Azula#1', cell: { x: 4, y: 1 } },
      { itemId: '/Azula#2', cell: { x: 0, y: 3 } },
    ])
  })

  it('asks for the preview again with the slot chosen on the doll', async () => {
    seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'equipped', x: 4, y: 0 })))
    const w = await open()
    await choose(w, '/Azula', 'equipped')
    // slots of the doll: right hand, then head
    await dragTo(w, 'Shako', slot(w, 1))
    expect(seriesPreview.mock.lastCall).toEqual([
      { owner: '/Azula', place: 'equipped' },
      [{ itemId: '/Azula#1', slot: 1 }],
    ])
  })

  it('forgets the chosen places when the place or the owner changes', async () => {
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

  it('does not ask for the preview again for an arriving item dropped on its own cell or slot', async () => {
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    // the default preview puts it at (0, 2)
    await dragTo(w, 'Shako', cell(w, 0, 2))
    expect(seriesPreview).toHaveBeenCalledOnce()

    seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'equipped', x: 4, y: 0 })))
    await choose(w, '/Azula', 'equipped')
    // slots of the doll: right hand (4), then head (1)
    await dragTo(w, 'Shako', slot(w, 0))
    expect(seriesPreview).toHaveBeenCalledTimes(2)
    expect(previewMove).not.toHaveBeenCalled()
  })

  it('does not ask again for an item dropped on its hand of the second weapon set, but does on the other', async () => {
    seriesPreview.mockResolvedValue(series(accepted('/Azula#1', { location: 'equipped', x: 11, y: 0 })))
    const w = await open()
    await choose(w, '/Azula', 'equipped')
    // set II shown: right hand (11), head, neck, torso, left hand (12)
    await dragTo(w, 'Shako', slot(w, 0))
    expect(seriesPreview).toHaveBeenCalledOnce()

    await dragTo(w, 'Shako', slot(w, 4))
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1', slot: 12 }])
  })

  it('asks for the preview again for an arriving item dropped on a cell next to its own', async () => {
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

  it('does not ask for the preview again for a drop without a held item', async () => {
    const w = await open()
    await choose(w, '/Azula', 'inventory')
    await cell(w, 1, 0).trigger('drop')
    await flushPromises()
    expect(seriesPreview).toHaveBeenCalledOnce()
  })

  it('lets the pointer through the tiles while dragging; a drop after its end is ignored', async () => {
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

describe('move window: game running', () => {
  it('warns in a window that the game must be closed, without offering to force', async () => {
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

  it('also stops the move started when the game was launched meanwhile', async () => {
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

describe('move window: move', () => {
  it('moves the item (fingerprint, cell of its preview), unpicks it, refreshes and closes', async () => {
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

  it('puts each item on the cell of its preview, the one chosen by dragging included', async () => {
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

  it('equips the item in the slot of its preview, the one chosen by dragging', async () => {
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

  it('offers no undo, and takes the offer of a former drop away as soon as it starts', async () => {
    const undo = vi.fn()
    const w = await open()
    await choose(w, '/Azula', 'stash')
    offerUndo('Ring moved', undo)
    const former = store.toasts[0].action!
    let answer = (_: MovePreview) => {}
    vi.spyOn(api, 'moveItem').mockReturnValue(new Promise((resolve) => (answer = resolve)))
    await moveButton(w).trigger('click')
    expect(store.toasts).toEqual([])
    former.run()
    expect(undo).not.toHaveBeenCalled()
    answer(preview())
    await flushPromises()
    expect(store.toasts).toMatchObject([{ text: 'Shako moved to Azula', action: undefined }])
  })

  it('moves several items one by one, in order, and announces it', async () => {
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

  it('waits for the end of a move before it starts the next one', async () => {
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

  it('stops at the first refusal: those before stay moved, the others in place; the item is named', async () => {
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

  it('refreshes nothing when the first item is refused', async () => {
    vi.spyOn(api, 'moveItem').mockRejectedValue(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(w.get('.stopped').text()).toBe('Move stopped. Shako: No room for this item')
    expect(store.revision).toBe(0)
  })

  it('announces the move in French', async () => {
    store.status = { language: 'fr' } as Status
    // the refresh after the first move reads the status again: the language stays French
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

describe('move window: partial move', () => {
  /** Shako refused, Ring movable, Amulet warned about */
  const mixed = () =>
    seriesPreview.mockResolvedValue(
      series(
        refused('/Azula#1', 'NO_ROOM', 'No room for this item'),
        accepted('/Azula#2', { x: 4, y: 1 }),
        accepted('/Azula#3', PALADIN),
      ),
    )

  it('moves only the items without a refusal nor a warning; the others stay picked, the toast counts', async () => {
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

  it('warns about the items that will move and those that will not, and refers to the tiles', async () => {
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
    // each reason only once: under its tile
    expect(w.text().match(/No room for this item/g)).toHaveLength(1)
  })

  it('warns about and announces the partial move in French', async () => {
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

  it('stops at the first refusal among the movable items, without closing; the others stay picked', async () => {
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

describe('move window: series, item found again after each move', () => {
  /** starts the move to the personal stash of Bob and returns the spy of moveItem; only the later readings of the
   * series count in the spy of the sheet (the layout of the destination has already been read) */
  async function run(items: ItemRecord[], destination: [string, string] = ['Mules/Bob', 'stash']) {
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    const w = await open(items)
    await choose(w, destination[0], destination[1])
    characterSheet.mockClear()
    await moveButton(w).trigger('click')
    await flushPromises()
    return { w, move }
  }

  it('reads the source sheet again before the next item, and takes the present id of its fingerprint', async () => {
    // once Shako is gone, Ring becomes the first item of Azula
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

  it('finds a picked hidden item among the hidden items of the sheet read again', async () => {
    const potion = (id: string) => rec(id, 'Super Healing Potion', { contentHash: 'hash-potion' })
    // once Shako is gone, the potion becomes the first item of Azula
    characterSheet.mockResolvedValue({ ...sheet(), hiddenItems: [potion('/Azula#1')] })
    const { move } = await run([SHAKO, potion('/Azula#2')])

    expect(move.mock.calls.map((c) => c.slice(0, 2))).toEqual([
      ['/Azula#1', 'hash-/Azula#1'],
      ['/Azula#1', 'hash-potion'],
    ])
  })

  it('reads the sheet of an archived character again in its folder', async () => {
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

  it('reads the items of a source shared stash again, hidden items included', async () => {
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

  it('takes, among identical items, the first one not moved yet', async () => {
    const gem = (id: string, over: Partial<ItemRecord> = {}) =>
      rec(id, 'Perfect Ruby', { contentHash: 'hash-gem', ...over })
    // the first ruby goes to the personal stash of Azula, on the cell (0, 0): it stays in the sheet read again
    characterSheet.mockResolvedValue(sheet(gem('/Azula#1', { location: 'stash', x: 0, y: 0 }), gem('/Azula#2')))
    const move = vi.spyOn(api, 'moveItem').mockResolvedValue(preview({ location: 'stash', x: 0, y: 0 }))
    const w = await open([gem('/Azula#1', { x: 3 }), gem('/Azula#2', { x: 4 })])
    await choose(w, '/Azula', 'stash')
    await moveButton(w).trigger('click')
    await flushPromises()

    expect(move.mock.calls.map(([id]) => id)).toEqual(['/Azula#1', '/Azula#2'])
  })

  it('stops, naming the item, when the next item is no longer at its owner', async () => {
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

  it('also stops when the source sheet cannot be read again', async () => {
    characterSheet.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const { w, move } = await run([SHAKO, RING])
    expect(move).toHaveBeenCalledOnce()
    expect(w.get('.stopped').text()).toBe('Move stopped. Ring: Backend unreachable')
  })

  it('shows the refusal of an unreadable file like the others', async () => {
    vi.spyOn(api, 'moveItem').mockRejectedValue(new ApiError(409, 'SAVE_UNREADABLE', 'The save cannot be read'))
    const w = await open([SHAKO])
    await choose(w, 'Mules/Bob', 'inventory')
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(w.get('.stopped').text()).toBe('Move stopped. Shako: The save cannot be read')
  })
})

describe('move window: items of the series', () => {
  /** window attached to the document: the checkbox of a clicked tile only emits `change` in the document */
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
  /** click on the tile of rank n */
  async function click(w: VueWrapper, n: number) {
    await w.findAll('.series .member label')[n].trigger('click')
    await flushPromises()
  }
  /** tiles of the items of the series: name, owner, container, included */
  const members = (w: VueWrapper) =>
    w
      .findAll('.series .member')
      .map((m) => [
        m.get('.name').text(),
        m.get('.owner').text(),
        m.get('.place').text(),
        (m.get('input[type="checkbox"]').element as HTMLInputElement).checked,
      ])

  it('shows a tile per item, before the destination: image, name, owner, container, included', async () => {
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

  it('excludes an item by a click on its tile, previewed again without it; a second click includes it', async () => {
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

  it('greys the tile of a refused item, its reason under it; excluding the other one makes it active', async () => {
    const RING_2 = rec('/Azula#4', 'Ring')
    // a single free ring slot: the first ring of the series takes it, the next one is refused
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

  it('counts only the included items in the warning of the partial move', async () => {
    // Shako refused, Amulet warned about, Ring accepted, whatever the items sent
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

  it('does not move the excluded item, which stays picked; the toast counts only the included ones', async () => {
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

  it('names the item moved when it is the only one included', async () => {
    vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
    const w = await openAttached([SHAKO, RING])
    await choose(w, '/Azula', 'inventory')
    await click(w, 0)
    await moveButton(w).trigger('click')
    await flushPromises()
    expect(toasts()).toEqual([['ok', 'Ring moved to Azula']])
  })

  it('forgets the chosen cell of an excluded item; the others keep theirs', async () => {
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

  it('without an included item, asks for no preview (the server refuses an empty series)', async () => {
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
    // the place stays drawn, empty of arriving items
    expect(w.find('.preview-layout').exists()).toBe(true)
  })

  it('draws the excluded item already in the chosen place where it is, without the arrival outline', async () => {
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

describe('move window: closing', () => {
  it('closes without moving anything by "Cancel", a framed button', async () => {
    const move = vi.spyOn(api, 'moveItem')
    const w = await open()
    const cancel = w.get('.actions button:not(.primary)')
    expect(cancel.text()).toBe('Cancel')
    expect(cancel.classes()).not.toContain('ghost')
    await cancel.trigger('click')
    expect(w.emitted('close')).toHaveLength(1)
    expect(move).not.toHaveBeenCalled()
  })

  it('closes by a click on the veil, but not by a click in the window', async () => {
    const w = await open()
    await w.get('[role="dialog"]').trigger('mousedown')
    expect(w.emitted('close')).toBeUndefined()
    await w.get('.backdrop').trigger('mousedown')
    expect(w.emitted('close')).toHaveLength(1)
  })

  it('closes with the Escape key', async () => {
    const w = await open()
    await w.get('[role="dialog"]').trigger('keydown', { key: 'Escape' })
    expect(w.emitted('close')).toHaveLength(1)
  })
})

describe('move window: tooltips of the buttons', () => {
  const cancelButton = (w: VueWrapper) => w.get('.actions button:not(.primary)')

  it('"Cancel" says that it closes without moving, in English then in French', async () => {
    expect(cancelButton(await open()).attributes('title')).toBe('Close this window without moving the items')
    store.status = { language: 'fr' } as Status
    expect(cancelButton(await open()).attributes('title')).toBe('Ferme cette fenêtre sans déplacer les objets')
  })

  it('"Move" says why it is disabled while no included item has its place, then what it does', async () => {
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

  it('"Move" says it in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    expect(moveButton(w).attributes('title')).toBe('Choisissez une destination où au moins un objet inclus a sa place')
    await choose(w, '/Azula', 'inventory')
    expect(moveButton(w).attributes('title')).toBe('Déplace les objets inclus vers la destination choisie')
  })

  it('"Move" disabled says that the move is in progress', async () => {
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

  it('"Move" disabled says that the move stopped, reason above', async () => {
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

describe('move window: order of the series', () => {
  const ARMOR = sized(rec('/Azula#4', 'Armor'), 2, 3)
  const POLEARM = sized(rec('/Azula#5', 'Polearm'), 2, 4)
  const BOOTS = sized(rec('/Azula#6', 'Boots'), 2, 2)
  const WAND = sized(rec('/Azula#7', 'Wand'), 1, 2)
  const UNKNOWN = sized(rec('/Azula#8', 'Unknown'), null, null)
  const FLAT = sized(rec('/Azula#9', 'Flat'), 2, 0)

  it('asks for the preview of the largest first, gives each tile its place; the display does not change', async () => {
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

  it('sorts by height, then area, then the order of the series; the items without a size last', async () => {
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

  it('puts first the items whose place is chosen, in the order of the series', async () => {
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

  it('moves the items in the order of the preview, each to its cell', async () => {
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

describe('move window: rearrangement of the destination', () => {
  const CHARM = sized(rec('/Azula#7', 'Grand Charm', { x: 5, y: 1 }), 1, 3)
  const JEWEL = rec('/Azula#8', 'Jewel', { x: 9, y: 3 })
  /** preview that puts each item on the cell or slot asked for, otherwise two columns after the previous one */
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

  it('moves in the preview an item already in the place: asked first with its cell, drawn elsewhere', async () => {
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
    // not a tile of the series
    expect(w.findAll('.series .member')).toHaveLength(1)

    // can still be moved; on its new cell, nothing is asked again
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))
    expect(seriesPreview).toHaveBeenCalledTimes(2)
    await dragTo(w, 'Grand Charm', cell(w, 3, 0))
    expect(lastSeries()).toEqual([{ itemId: '/Azula#7', cell: { x: 3, y: 0 } }, { itemId: '/Azula#1' }])
  })

  it('asks for the rearrangements in the order of the drops, an item dropped again going last', async () => {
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

  it('cancels the rearrangement of an item dropped back on its original place', async () => {
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))
    await dragTo(w, 'Grand Charm', cell(w, 5, 1))
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1' }])
    expect(tile(w, 'Grand Charm').attributes('style')).toBe('grid-column: 6 / span 1; grid-row: 2 / span 3;')
  })

  it('moves on the doll an item already equipped, to the chosen slot', async () => {
    const ring = rec('/Azula#5', 'Ring', { location: 'equipped', x: 6 })
    characterSheet.mockResolvedValue(sheet(SHAKO, ring))
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'equipped')
    // slots of the doll: right hand, head, neck, torso, left hand, gloves, right ring, belt, left
    // ring
    await dragTo(w, 'Ring', slot(w, 8))
    expect(lastSeries()).toEqual([{ itemId: '/Azula#5', slot: 7 }, { itemId: '/Azula#1' }])
    expect(slotted(w)).toContainEqual(['Ring', 'grid-column: 6 / span 1; grid-row: 6 / span 1;', false])
  })

  it('cancels a refused rearrangement, says it above the preview, and asks again without it', async () => {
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

    // the next drop clears the message
    await dragTo(w, 'Jewel', cell(w, 9, 0))
    expect(errors(w)).toEqual([])
  })

  it('also cancels a rearrangement warned about, its warnings named', async () => {
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')
    seriesPreview.mockImplementationOnce(async (_d: MoveDestination, items: MoveSeriesItem[]) =>
      series(accepted(items[0].itemId, PALADIN), accepted(items[1].itemId)),
    )
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))
    expect(lastSeries()).toEqual([{ itemId: '/Azula#1' }])
    expect(errors(w)).toEqual(['Grand Charm: Reserved to the Paladin'])
  })

  it('shows a discreet note as long as a rearrangement exists', async () => {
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

  it('writes the note in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open([SHAKO])
    await choose(w, '/Azula', 'inventory')
    await dragTo(w, 'Grand Charm', cell(w, 0, 0))
    expect(note(w).text()).toBe(
      "Réorganisation : les objets déjà présents ne seront déplacés qu'en validant avec « Déplacer ».",
    )
  })

  it('forgets the rearrangements and their messages when the place changes; excluding a tile keeps them', async () => {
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

  it('removes the rearrangement of an excluded item included again: it arrives with the series', async () => {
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

  it('runs the rearrangements first, then the series; the toast counts only the arriving items', async () => {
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

  it('names the only arriving item; a rearranged item excluded from the series stays picked', async () => {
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

  it('stops at the refusal of a rearrangement, naming the item, without moving the series', async () => {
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

/** window attached to the document, where the checkbox of a clicked tile emits `change`; the test unmounts it */
async function openAttachedDialog(items: ItemRecord[]) {
  const w = mount(ItemMoveDialog, { props: { items }, attachTo: document.body })
  await flushPromises()
  return w
}
