import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type CarryConflict,
  type CharacterInfo,
  type ItemRecord,
  type Status,
  type StashInfo,
} from '../api'
import { clearPicks, isPicked, pickCount, togglePick } from '../selection'
import { store } from '../store'
import { endItemDrag } from '../itemDrag'
import { SLOTS } from '../dollSlots'
import OwnerPanel from './OwnerPanel.vue'

/** objet `id` de son propriétaire, à l'emplacement `location`, en (x, y) ; `code` : type (`box` : cube horadrique) */
const rec = (ownerId: string, n: number, location: string, x = 0, y = 0, code = 'hax') =>
  ({
    id: `${ownerId}#${n}`,
    item: {
      name: `Objet ${n}`,
      code,
      category: 'weap',
      quality: 'magic',
      invWidth: 1,
      invHeight: 1,
      equipSlots: [4, 5, 11, 12],
    },
    contentHash: `hash-${n}`,
    compact: false,
    duplicateId: false,
    ownerType: ownerId.endsWith('.d2i') ? 'stash' : 'character',
    ownerId,
    ownerName: 'Azula',
    folder: '',
    location,
    x,
    y,
  }) as ItemRecord

const CHARACTERS = [
  { id: '/Azula', name: 'Azula', folder: '', archived: false, expansion: true, hasMercenary: true, hasCube: true },
  { id: 'Mules/Bob', name: 'Bob', folder: 'Mules', archived: true, expansion: false, hasMercenary: false, hasCube: false },
] as CharacterInfo[]
const STASHES = [{ id: '/Shared.d2i', name: 'Shared stash', folder: '', archived: false, normalTabs: 3 }] as StashInfo[]

// Azula possède un cube horadrique, rangé dans son coffre personnel
const AZULA = [
  rec('/Azula', 1, 'equipped', 1),
  rec('/Azula', 2, 'inventory', 3, 1),
  rec('/Azula', 3, 'cube', 0, 0),
  rec('/Azula', 4, 'stash', 0, 0, 'box'),
]
const SHARED = [rec('/Shared.d2i', 1, 'stash-tab-1', 0, 0), rec('/Shared.d2i', 2, 'stash-tab-3', 9, 9)]

/** fiche d'un personnage telle que l'API la renvoie */
const sheet = (
  character: CharacterInfo,
  items: ItemRecord[],
  inventoryCarryConflicts: CarryConflict[] = [],
  hiddenItems: ItemRecord[] = [],
) =>
  ({
    character,
    items,
    personalStashSize: { width: 10, height: 10 },
    hiddenCells: [{ location: 'cube', x: 2, y: 3, width: 1, height: 1 }, ...hiddenItems.map(cellOf)],
    hiddenItems,
    inventoryCarryConflicts,
  }) as Awaited<ReturnType<typeof api.character>>
/** détail d'un coffre partagé tel que l'API le renvoie : ses objets cachés, et une case cachée de plus */
const stashDetail = (items: ItemRecord[], hiddenItems: ItemRecord[] = []) => ({
  items,
  hiddenCells: hiddenItems.map(cellOf),
  hiddenItems,
})
/** cases cachées d'un objet caché, telles que l'API les renvoie aussi */
const cellOf = (r: ItemRecord) => ({ location: r.location, x: r.x, y: r.y, width: 1, height: 1 })
/** potion d'Azula dans son inventaire */
const POTION = {
  ...rec('/Azula', 5, 'inventory', 5, 2, 'hp5'),
  item: { ...rec('/Azula', 5, 'inventory', 5, 2, 'hp5').item, name: 'Super Healing Potion', category: 'poti' },
} as ItemRecord

let characterSheet: ReturnType<typeof vi.spyOn>
let stashItems: ReturnType<typeof vi.spyOn>

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.revision = 0
  clearPicks()
  characterSheet = vi.spyOn(api, 'character').mockImplementation(async (_folder, name) =>
    sheet(CHARACTERS.find((c) => c.name === name)!, name === 'Azula' ? AZULA : []),
  )
  stashItems = vi.spyOn(api, 'stash').mockResolvedValue(stashDetail(SHARED))
})

function open() {
  return mount(OwnerPanel, { props: { characters: CHARACTERS, stashes: STASHES } })
}

/** listes de propriétaires affichées */
const lists = (w: VueWrapper) => w.findAll<HTMLSelectElement>('select.owner')

/** boutons des coffres partagés */
const stashButtons = (w: VueWrapper) => w.findAll('button.stash-owner')

/**
 * choisit `owner` : un coffre partagé par son bouton, un personnage dans la liste qui le propose ; '' remet sur son
 * invite la liste dont un propriétaire est choisi
 */
async function choose(w: VueWrapper, owner: string) {
  const stash = STASHES.find((s) => s.id === owner)
  if (stash) await stashButtons(w).find((b) => b.text() === stash.name)!.trigger('click')
  else {
    const list = lists(w).find((l) =>
      owner === '' ? l.element.value !== '' : [...l.element.options].some((o) => o.value === owner),
    )!
    await list.setValue(owner)
  }
  await flushPromises()
}

const titles = (w: VueWrapper) => w.findAll('.panel-title').map((p) => p.text())
const dispatch = (el: Element, type: string) => el.dispatchEvent(new Event(type, { bubbles: true, cancelable: true }))

describe("panneau d'un propriétaire : choix", () => {
  /** chaque liste : sa valeur, puis ses options (valeur, texte) */
  const shown = (w: VueWrapper) =>
    lists(w).map((l) => [l.element.value, ...[...l.element.options].map((o) => [o.value, o.textContent!.trim()])])

  it('propose côte à côte les personnages actifs et les mules, chacun avec son invite, puis le coffre partagé', () => {
    store.status = { language: 'en', muleRegex: '^Azu' } as Status
    const w = open()
    expect(shown(w)).toEqual([
      ['', ['', 'Active character…'], ['Mules/Bob', 'Bob (Mules)']],
      ['', ['', 'Mule…'], ['/Azula', 'Azula']],
    ])
    expect(lists(w).map((l) => l.classes('unset'))).toEqual([true, true])
    // le coffre partagé du mode affiché : un bouton encadré à son nom, après les listes
    const [button] = stashButtons(w)
    expect(stashButtons(w)).toHaveLength(1)
    expect(button.text()).toBe('Shared stash')
    expect(button.attributes('type')).toBe('button')
    expect(button.classes()).not.toContain('ghost')
    expect(button.attributes('aria-pressed')).toBe('false')
    expect(button.element.previousElementSibling).toBe(lists(w)[1].element)
    expect(w.find('.panel').exists()).toBe(false)
    expect(characterSheet).not.toHaveBeenCalled()
  })

  it("un bouton par coffre partagé renvoyé, aucun quand il n'y en a pas (Classique)", () => {
    const other = { ...STASHES[0], id: '/Other.d2i', name: 'Shared stash HC' }
    let w = mount(OwnerPanel, { props: { characters: CHARACTERS, stashes: [...STASHES, other] } })
    expect(stashButtons(w).map((b) => b.text())).toEqual(['Shared stash', 'Shared stash HC'])
    w = mount(OwnerPanel, { props: { characters: CHARACTERS, stashes: [] } })
    expect(stashButtons(w)).toHaveLength(0)
    expect(lists(w)).toHaveLength(1)
  })

  it('garde le choix dans une seule liste : les autres reviennent sur leur invite', async () => {
    store.status = { language: 'en', muleRegex: '^Azu' } as Status
    const w = open()
    await choose(w, '/Azula')
    expect(lists(w).map((l) => [l.element.value, l.classes('unset')])).toEqual([
      ['', true],
      ['/Azula', false],
    ])
    expect(characterSheet).toHaveBeenLastCalledWith('', 'Azula')
    expect(stashButtons(w)[0].attributes('aria-pressed')).toBe('false')
    await choose(w, '/Shared.d2i')
    expect(lists(w).map((l) => l.element.value)).toEqual(['', ''])
    expect(stashButtons(w)[0].attributes('aria-pressed')).toBe('true')
    expect(stashButtons(w)[0].classes()).toContain('on')
    expect(stashItems).toHaveBeenCalledWith('/Shared.d2i')
    await choose(w, '/Azula')
    expect(stashButtons(w)[0].attributes('aria-pressed')).toBe('false')
  })

  it("garde l'ordre des personnages dans leur liste, et n'affiche pas une liste vide", () => {
    const w = open()
    expect(shown(w).map((l) => l.slice(1).map((o) => o[1]))).toEqual([['Active character…', 'Azula', 'Bob (Mules)']])
    store.status = { language: 'en', muleRegex: '.' } as Status
    expect(shown(open()).map((l) => l[1][1])).toEqual(['Mule…'])
  })

  it('nomme les invites des listes en français', () => {
    store.status = { language: 'fr', muleRegex: '^Azu' } as Status
    expect(shown(open()).map((l) => l[1][1])).toEqual(['Personnage actif…', 'Mule…'])
  })

  it("montre l'équipement, le mercenaire, l'inventaire, le cube et le coffre personnel d'un personnage", async () => {
    const w = open()
    await choose(w, '/Azula')
    expect(characterSheet).toHaveBeenCalledWith('', 'Azula')
    expect(titles(w)).toEqual([
      'Equipment (1)',
      'Mercenary (0)',
      'Inventory (1)',
      'Horadric Cube (1)',
      'Personal stash (1)',
    ])
    expect(w.findAll('.tile').map((b) => [b.attributes('title'), b.attributes('draggable')])).toEqual([
      ['Objet 1', 'true'],
      ['Objet 2', 'true'],
      ['Objet 3', 'true'],
      ['Objet 4', 'true'],
    ])
    // case cachée sans objet servi : hachurée
    expect(w.findAll('.hidden-cell')).toHaveLength(1)
  })

  it("lit un personnage archivé dans son dossier, sans mercenaire s'il n'en a pas", async () => {
    const w = open()
    await choose(w, 'Mules/Bob')
    expect(characterSheet).toHaveBeenCalledWith('Mules', 'Bob')
    // Bob ne possède pas de cube : pas de panneau du cube
    expect(titles(w)).toEqual(['Equipment (0)', 'Inventory (0)', 'Personal stash (0)'])
  })

  it('dessine le coffre personnel à la taille lue avec la fiche : 6 × 4 en Classique', async () => {
    characterSheet.mockResolvedValue({ ...sheet(CHARACTERS[0], []), personalStashSize: { width: 6, height: 4 } })
    const w = open()
    await choose(w, '/Azula')
    expect(w.findAll('.grid.cells').at(-1)!.attributes('style')).toBe('--cols: 6; --rows: 4;')
  })

  it("ne montre ni le cube ni l'équipement d'une mule, mais son mercenaire", async () => {
    store.status = { language: 'en', muleRegex: '^Azu' } as Status
    const w = open()
    await choose(w, '/Azula')
    expect(titles(w)).toEqual(['Mercenary (0)', 'Inventory (1)', 'Personal stash (1)'])
  })

  it("montre chaque onglet normal d'un coffre partagé, vides compris", async () => {
    const w = open()
    await choose(w, '/Shared.d2i')
    expect(stashItems).toHaveBeenCalledWith('/Shared.d2i')
    expect(titles(w)).toEqual(['Tab 1 (1)', 'Tab 2 (0)', 'Tab 3 (1)'])
    const grids = w.findAll('.grid.cells')
    expect(grids.map((g) => g.attributes('style'))).toEqual(Array(3).fill('--cols: 10; --rows: 10;'))
    expect(grids[2].findAll('.tile').map((b) => [b.attributes('title'), b.attributes('draggable')])).toEqual([
      ['Objet 2', 'true'],
    ])
  })

  it('nomme les onglets du coffre en français', async () => {
    store.status = { language: 'fr' } as Status
    const w = open()
    await choose(w, '/Shared.d2i')
    expect(titles(w)).toEqual(['Onglet 1 (1)', 'Onglet 2 (0)', 'Onglet 3 (1)'])
  })

  it("passe d'un propriétaire à l'autre, et ne montre plus rien quand aucun n'est choisi", async () => {
    const w = open()
    await choose(w, '/Shared.d2i')
    await choose(w, '/Azula')
    expect(titles(w)[0]).toBe('Equipment (1)')
    await choose(w, '')
    expect(w.find('.panel').exists()).toBe(false)
  })
})

describe("panneau d'un propriétaire : objets en double d'un groupe « un seul par inventaire »", () => {
  const conflicts = (w: VueWrapper) => w.findAll('p.carry-conflict').map((p) => p.text())

  beforeEach(() => {
    characterSheet.mockImplementation(async (_folder: string, name: string) =>
      name === 'Azula'
        ? sheet(CHARACTERS[0], AZULA, [{ itemIds: ['/Azula#2', '/Azula#3'] }, { itemIds: ['/Azula#1', '/Azula#4'] }])
        : sheet(CHARACTERS[1], []),
    )
  })

  it("avertit au-dessus des grilles d'un personnage, une ligne par groupe, avec le nom des objets", async () => {
    const w = open()
    await choose(w, '/Azula')
    expect(conflicts(w)).toEqual([
      'Inventory: the game allows only one of these, this character holds several: Objet 2, Objet 3.',
      'Inventory: the game allows only one of these, this character holds several: Objet 1, Objet 4.',
    ])
    const warning = w.get('p.carry-conflict').element
    const grids = w.get('.layout-panels').element
    expect(warning.compareDocumentPosition(grids) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
  })

  it('avertit en français', async () => {
    store.status = { language: 'fr' } as Status
    const w = open()
    await choose(w, '/Azula')
    expect(conflicts(w)[0]).toBe(
      'Inventaire : un seul de ce type est permis par le jeu, ce personnage en a plusieurs : Objet 2, Objet 3.',
    )
  })

  it("n'affiche rien pour un personnage sans conflit, un coffre partagé ou sans propriétaire", async () => {
    const w = open()
    await choose(w, '/Azula')
    await choose(w, 'Mules/Bob')
    expect(conflicts(w)).toEqual([])
    await choose(w, '/Azula')
    await choose(w, '/Shared.d2i')
    expect(conflicts(w)).toEqual([])
    await choose(w, '/Azula')
    await choose(w, '')
    expect(conflicts(w)).toEqual([])
  })
})

describe("panneau d'un propriétaire : relecture", () => {
  it('envoie les objets lus à chaque lecture, aucun sans propriétaire ou si la lecture échoue', async () => {
    stashItems.mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'Cannot read Shared.d2i'))
    const w = open()
    await choose(w, '/Azula')
    store.revision++
    await flushPromises()
    await choose(w, '/Shared.d2i')
    await choose(w, '/Azula')
    await choose(w, '')
    expect(w.emitted('items')).toEqual([[AZULA], [AZULA], [[]], [AZULA], [[]]])
  })

  it('relit le propriétaire choisi quand les sauvegardes changent', async () => {
    const w = open()
    await choose(w, '/Azula')
    characterSheet.mockResolvedValue(sheet(CHARACTERS[0], [rec('/Azula', 1, 'inventory', 5, 2)]))
    store.revision++
    await flushPromises()
    expect(characterSheet).toHaveBeenCalledTimes(2)
    // le cube a disparu avec les autres objets
    expect(titles(w)).toEqual(['Equipment (0)', 'Mercenary (0)', 'Inventory (1)', 'Personal stash (0)'])
  })

  it("garde les grilles affichées pendant la relecture du même propriétaire, jusqu'à la réponse", async () => {
    const w = open()
    await choose(w, '/Azula')
    let answer!: (s: Awaited<ReturnType<typeof api.character>>) => void
    characterSheet.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    store.revision++
    await flushPromises()
    expect(titles(w)).toEqual([
      'Equipment (1)',
      'Mercenary (0)',
      'Inventory (1)',
      'Horadric Cube (1)',
      'Personal stash (1)',
    ])
    expect(w.findAll('.hidden-cell')).toHaveLength(1)
    expect(w.emitted('items')).toEqual([[AZULA]])
    answer(sheet(CHARACTERS[0], [rec('/Azula', 1, 'inventory', 5, 2)]))
    await flushPromises()
    expect(titles(w)).toEqual(['Equipment (0)', 'Mercenary (0)', 'Inventory (1)', 'Personal stash (0)'])
    expect(w.emitted('items')).toHaveLength(2)
  })

  it("garde les onglets du coffre pendant sa relecture, jusqu'à la réponse", async () => {
    const w = open()
    await choose(w, '/Shared.d2i')
    let answer!: (detail: ReturnType<typeof stashDetail>) => void
    stashItems.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    store.revision++
    await flushPromises()
    expect(titles(w)).toEqual(['Tab 1 (1)', 'Tab 2 (0)', 'Tab 3 (1)'])
    answer(stashDetail([]))
    await flushPromises()
    expect(titles(w)).toEqual(['Tab 1 (0)', 'Tab 2 (0)', 'Tab 3 (0)'])
  })

  it('vide aussitôt les grilles quand le propriétaire change, avant sa lecture', async () => {
    const w = open()
    await choose(w, '/Azula')
    let answer!: (s: Awaited<ReturnType<typeof api.character>>) => void
    characterSheet.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    await choose(w, 'Mules/Bob')
    // le coffre personnel attend sa taille, lue avec la fiche
    expect(titles(w)).toEqual(['Equipment (0)', 'Inventory (0)'])
    expect(w.findAll('.tile')).toHaveLength(0)
    expect(w.findAll('.hidden-cell')).toHaveLength(0)
    answer(sheet(CHARACTERS[1], [rec('Mules/Bob', 1, 'inventory')]))
    await flushPromises()
    expect(titles(w)).toEqual(['Equipment (0)', 'Inventory (1)', 'Personal stash (0)'])
  })

  it("ignore la réponse tardive d'un ancien propriétaire, ou d'une lecture dépassée", async () => {
    const answers: ((s: Awaited<ReturnType<typeof api.character>>) => void)[] = []
    const failures: ((e: Error) => void)[] = []
    const w = open()
    characterSheet.mockImplementationOnce(() => new Promise((resolve) => answers.push(resolve)))
    await choose(w, '/Azula')
    // Azula est encore en lecture quand on choisit le coffre
    await choose(w, '/Shared.d2i')
    answers[0](sheet(CHARACTERS[0], AZULA))
    await flushPromises()
    expect(titles(w)).toEqual(['Tab 1 (1)', 'Tab 2 (0)', 'Tab 3 (1)'])
    expect(w.emitted('items')).toEqual([[SHARED]])
    // deux relectures du coffre : la première, en échec, répond après la seconde
    stashItems.mockImplementationOnce(() => new Promise((_, reject) => failures.push(reject)))
    stashItems.mockResolvedValueOnce(stashDetail([SHARED[0]]))
    store.revision++
    await flushPromises()
    store.revision++
    await flushPromises()
    failures[0](new ApiError(500, 'IO_ERROR', 'Cannot read Shared.d2i'))
    await flushPromises()
    expect(w.find('.load-error').exists()).toBe(false)
    expect(titles(w)).toEqual(['Tab 1 (1)', 'Tab 2 (0)', 'Tab 3 (0)'])
    expect(w.emitted('items')).toEqual([[SHARED], [[SHARED[0]]]])
  })

  it("ne retire pas de la sélection les objets d'un propriétaire dont la réponse est ignorée", async () => {
    let answer!: (s: Awaited<ReturnType<typeof api.character>>) => void
    characterSheet.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    togglePick(rec('/Azula', 9, 'inventory'))
    const w = open()
    await choose(w, '/Azula')
    await choose(w, '')
    answer(sheet(CHARACTERS[0], AZULA))
    await flushPromises()
    expect(pickCount()).toBe(1)
    expect(w.emitted('items')).toEqual([[[]]])
  })

  it("ne lit rien quand les sauvegardes changent sans propriétaire choisi", async () => {
    open()
    store.revision++
    await flushPromises()
    expect(characterSheet).not.toHaveBeenCalled()
    expect(stashItems).not.toHaveBeenCalled()
  })

  it('dit pourquoi le propriétaire ne peut pas être lu, puis efface le message à la lecture suivante', async () => {
    stashItems.mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'Cannot read Shared.d2i'))
    const w = open()
    await choose(w, '/Shared.d2i')
    const error = w.get('.load-error')
    expect(error.text()).toBe('Cannot read Shared.d2i')
    expect(error.classes()).toContain('error-text')
    expect(w.find('.panel').exists()).toBe(false)
    store.revision++
    await flushPromises()
    expect(w.find('.load-error').exists()).toBe(false)
    expect(titles(w)).toEqual(['Tab 1 (1)', 'Tab 2 (0)', 'Tab 3 (1)'])
  })

  it("vide la sélection quand un objet choisi de ce propriétaire a disparu", async () => {
    togglePick(rec('/Azula', 9, 'inventory'))
    const w = open()
    await choose(w, '/Azula')
    expect(pickCount()).toBe(0)
    togglePick(AZULA[1])
    await choose(w, '/Shared.d2i')
    expect(pickCount()).toBe(1)
  })
})

describe("panneau d'un propriétaire : sélection et glisser-déposer", () => {
  it("dessine les potions d'un personnage, les choisit, les saisit et les envoie avec les objets lus", async () => {
    characterSheet.mockResolvedValue(sheet(CHARACTERS[0], AZULA, [], [POTION]))
    const w = open()
    await choose(w, '/Azula')
    expect(titles(w)[2]).toBe('Inventory (1)')
    const tile = w.findAll('.tile').find((b) => b.attributes('title') === 'Super Healing Potion')!
    expect(tile.get('img').attributes('src')).toMatch(/\/bases\/superhealing\.png$/)
    // seule reste hachurée la case cachée sans potion servie (dans le cube)
    expect(w.findAll('.hidden-cell')).toHaveLength(1)
    expect(w.emitted('items')).toEqual([[[...AZULA, POTION]]])
    await tile.trigger('click')
    await tile.trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(w.emitted('drag')).toEqual([[POTION]])
    // la potion choisie reste choisie à la relecture
    store.revision++
    await flushPromises()
    expect(isPicked(POTION.id)).toBe(true)
  })

  it("dessine les objets cachés d'un coffre dans leur onglet, les choisit, les saisit et les envoie", async () => {
    const base = rec('/Shared.d2i', 3, 'stash-tab-2', 4, 4, 'tbk')
    const tome = { ...base, item: { ...base.item, name: 'Tome of Town Portal', category: 'misc' } } as ItemRecord
    // une case cachée sans objet servi reste hachurée
    const unserved = { location: 'stash-tab-3', x: 0, y: 0, width: 1, height: 1 }
    stashItems.mockResolvedValue({ ...stashDetail(SHARED, [tome]), hiddenCells: [cellOf(tome), unserved] })
    const w = open()
    await choose(w, '/Shared.d2i')
    expect(titles(w)).toEqual(['Tab 1 (1)', 'Tab 2 (0)', 'Tab 3 (1)'])
    const tabs = w.findAll('.tabs section.panel')
    expect(tabs[1].findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Tome of Town Portal'])
    expect(tabs.map((t) => t.findAll('.hidden-cell').length)).toEqual([0, 0, 1])
    expect(w.emitted('items')).toEqual([[[...SHARED, tome]]])
    const tile = tabs[1].get('.tile')
    await tile.trigger('click')
    expect(isPicked(tome.id)).toBe(true)
    await tile.trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(w.emitted('drag')).toEqual([[tome]])
    // l'objet caché choisi reste choisi à la relecture
    store.revision++
    await flushPromises()
    expect(isPicked(tome.id)).toBe(true)
  })

  it("choisit ou retire de la sélection l'objet cliqué, d'un personnage comme d'un coffre", async () => {
    const w = open()
    await choose(w, '/Azula')
    await w.findAll('.tile')[1].trigger('click')
    expect(isPicked('/Azula#2')).toBe(true)
    expect(w.findAll('.tile.picked').map((b) => b.attributes('title'))).toEqual(['Objet 2'])
    await w.findAll('.tile')[1].trigger('click')
    expect(isPicked('/Azula#2')).toBe(false)
    await choose(w, '/Shared.d2i')
    await w.findAll('.tile')[0].trigger('click')
    expect(isPicked('/Shared.d2i#1')).toBe(true)
  })

  it("envoie l'objet saisi, d'un personnage comme d'un coffre", async () => {
    const w = open()
    await choose(w, '/Azula')
    await w.findAll('.tile')[2].trigger('dragstart', { dataTransfer: new DataTransfer() })
    await choose(w, '/Shared.d2i')
    await w.findAll('.tile')[1].trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(w.emitted('drag')).toEqual([[AZULA[2]], [SHARED[1]]])
  })

  it("envoie l'objet survolé, d'un personnage comme d'un coffre", async () => {
    const w = open()
    await choose(w, '/Azula')
    await w.findAll('.tile')[2].trigger('mouseenter')
    await choose(w, '/Shared.d2i')
    await w.findAll('.tile')[1].trigger('mouseenter')
    expect(w.emitted('hover')).toEqual([[AZULA[2]], [SHARED[1]]])
  })

  it('envoie la destination du dépôt chez un personnage : propriétaire, place, case ou emplacement', async () => {
    const w = open()
    await choose(w, '/Azula')
    const panels = w.findAll('section.panel')
    dispatch(panels[0].findAll('.slot')[1].element, 'drop')
    dispatch(panels[1].findAll('.slot')[0].element, 'drop')
    dispatch(panels[3].findAll('.drop-cell')[5].element, 'drop')
    expect(w.emitted('drop')).toEqual([
      [{ owner: '/Azula', place: 'equipped', slot: 1 }],
      [{ owner: '/Azula', place: 'mercenary', slot: 4 }],
      [{ owner: '/Azula', place: 'cube', cell: { x: 2, y: 1 } }],
    ])
  })

  it("envoie la destination du dépôt dans un onglet du coffre : propriétaire, onglet, case", async () => {
    const w = open()
    await choose(w, '/Shared.d2i')
    const tab2 = w.findAll('section.panel')[1]
    const cell = tab2.findAll('.drop-cell')[34].element
    expect(dispatch(cell, 'dragover')).toBe(false)
    dispatch(cell, 'drop')
    expect(w.emitted('drop')).toEqual([[{ owner: '/Shared.d2i', place: 'stash-tab-2', cell: { x: 4, y: 3 } }]])
  })

  describe("objet compact (rune, gemme, potion…), qui ne quitte pas son fichier", () => {
    afterEach(endItemDrag)
    const isBad = (el: { classes: () => string[] }) => el.classes().includes('bad')
    /** saisit la tuile de l'objet de ce nom */
    const grab = (w: VueWrapper, title: string) =>
      w.findAll('.tile').find((b) => b.attributes('title') === title)!.trigger('dragstart', {
        dataTransfer: new DataTransfer(),
      })

    it("entoure en rouge les cases d'un autre propriétaire, pas celles ni les emplacements du sien", async () => {
      const rune = { ...rec('/Azula', 6, 'inventory', 0, 0), compact: true }
      characterSheet.mockResolvedValue(sheet(CHARACTERS[0], [...AZULA, rune]))
      const left = open()
      const right = open()
      await choose(left, '/Azula')
      await choose(right, '/Shared.d2i')
      await grab(left, 'Objet 6')
      await left.findAll('section.panel')[4].findAll('.drop-cell')[55].trigger('dragenter')
      expect(isBad(left.get('.footprint'))).toBe(false)
      const rhand = SLOTS.findIndex((s) => s.key === 'rhand')
      await left.findAll('section.panel')[0].findAll('.slot')[rhand].trigger('dragenter')
      expect(isBad(left.get('.slot.footprint'))).toBe(false)
      await right.findAll('.drop-cell')[55].trigger('dragenter')
      expect(isBad(right.get('.footprint'))).toBe(true)
    })

    it("n'entoure pas en rouge les autres onglets de son coffre partagé", async () => {
      const gem = { ...rec('/Shared.d2i', 3, 'stash-tab-1', 5, 5), compact: true }
      stashItems.mockResolvedValue(stashDetail([...SHARED, gem]))
      const w = open()
      await choose(w, '/Shared.d2i')
      await grab(w, 'Objet 3')
      await w.findAll('section.panel')[1].findAll('.drop-cell')[55].trigger('dragenter')
      expect(isBad(w.get('.footprint'))).toBe(false)
    })
  })
})
