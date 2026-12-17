import { mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { BufferedItem, DescribedItem, FavouriteList, ItemRecord, Status } from '../api'
import { favourites } from '../favourites'
import { moveBuffer } from '../moveBuffer'
import { endItemDrag } from '../itemDrag'
import { itemTypeIcon } from '../itemTypeIcons'
import { store } from '../store'
import { clearPicks, togglePick } from '../selection'
import { MERC_COLS, MERC_ROWS, MERC_SLOTS } from '../dollSlots'
import EquipmentDoll, { type DollSlot } from './EquipmentDoll.vue'
import ItemGrid from './ItemGrid.vue'

/** objet équipé à l'emplacement `x` du jeu ; par défaut une hache, qui va aux mains (4, 5, 11, 12) */
function equipped(id: string, x: number, over: Partial<DescribedItem> = {}): ItemRecord {
  const item = {
    name: `Objet ${id}`,
    code: 'hax',
    category: 'weap',
    quality: 'unique',
    runeword: false,
    ethereal: false,
    invWidth: 1,
    invHeight: 3,
    equipSlots: [4, 5, 11, 12],
    ...over,
  } as DescribedItem
  return { id, x, y: 0, location: 'equipped', item } as ItemRecord
}

const SLOTS: DollSlot[] = [
  { key: 'head', locations: [1], x: 3, y: 0, w: 2, h: 2 },
  { key: 'rhand', locations: [4, 11], x: 0, y: 1, w: 2, h: 4 },
  { key: 'neck', locations: [2], x: 5, y: 1, w: 1, h: 1 },
]

const doll = (
  items: ItemRecord[],
  extra: { weaponSet?: number; selectedId?: string; arriving?: string[]; unusable?: string[]; readOnly?: boolean } = {},
) =>
  mount(EquipmentDoll, { props: { items, slots: SLOTS, cols: 8, rows: 7, ...extra } })

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe("poupée d'équipement", () => {
  it('dessine chaque emplacement à sa place, vide avec son nom en infobulle', () => {
    const w = doll([])
    expect(w.get('.grid.doll').attributes('style')).toBe('--cols: 8; --rows: 7;')
    expect(w.findAll('.slot').map((s) => [s.attributes('style'), s.attributes('title')])).toEqual([
      ['grid-column: 4 / span 2; grid-row: 1 / span 2;', 'Head'],
      ['grid-column: 1 / span 2; grid-row: 2 / span 4;', 'Right hand'],
      ['grid-column: 6 / span 1; grid-row: 2 / span 1;', 'Amulet'],
    ])
    expect(w.find('button').exists()).toBe(false)
  })

  it('nomme les emplacements vides en français', () => {
    store.status = { language: 'fr' } as Status
    expect(doll([]).findAll('.slot').map((s) => s.attributes('title'))).toEqual(['Tête', 'Main droite', 'Amulette'])
  })

  it("montre l'objet équipé avec son nom, sa qualité, son image, et le choisit au clic", async () => {
    const helm = equipped('h', 1, {
      code: 'zzz',
      category: 'helm',
      quality: 'set',
      ethereal: true,
      invWidth: 2,
      invHeight: 2,
    })
    const w = doll([helm], { selectedId: 'h' })
    const slot = w.findAll('.slot')[0]
    expect(slot.attributes('title')).toBeUndefined()
    const tile = slot.get('button.tile')
    expect(tile.attributes('title')).toBe('Objet h')
    expect(tile.classes()).toEqual(['tile', 'q-set', 'sel', 'eth'])
    // taille d'inventaire égale à l'emplacement : toute la place
    expect(tile.attributes('style')).toBe('width: 100%; height: 100%;')
    expect(tile.find('img').exists()).toBe(false)
    const helmIcon = itemTypeIcon('zzz', 'helm')
    const paths = tile.findAll('svg path').map((p) => p.attributes('d'))
    expect(paths).toEqual(helmIcon.kind === 'svg' ? helmIcon.paths : [])
    await tile.trigger('click')
    expect(w.emitted('select')).toEqual([[helm]])
  })

  it("garde la taille d'inventaire d'une arme plus petite que l'emplacement des mains, centrée", () => {
    const w = doll([equipped('a', 4)])
    const tile = w.findAll('.slot')[1].get('button.tile')
    expect(tile.classes()).toEqual(['tile', 'q-unique'])
    expect(tile.attributes('style')).toBe(
      'width: calc((100% - 3px) / 2 * 1 + 0px); height: calc((100% - 9px) / 4 * 3 + 6px);',
    )
    expect(tile.get('img').attributes('src')).toMatch(/\/bases\/handaxe\.png$/)
  })

  it("remplit l'emplacement pour un objet de taille inconnue ou trop grand", () => {
    const amulet = equipped('n', 2, { invWidth: null, invHeight: 5 })
    const tile = doll([amulet]).findAll('.slot')[2].get('button.tile')
    expect(tile.attributes('style')).toBe('width: 100%; height: 100%;')
  })

  it("montre les armes du jeu d'armes choisi ; un emplacement sans second jeu garde son objet", () => {
    const items = [equipped('a', 4), equipped('b', 11, { runeword: true }), equipped('h', 1)]
    const titles = (ws?: number) =>
      doll(items, ws === undefined ? {} : { weaponSet: ws })
        .findAll('button.tile')
        .map((b) => b.attributes('title'))
    expect(titles()).toEqual(['Objet h', 'Objet a'])
    expect(titles(0)).toEqual(['Objet h', 'Objet a'])
    expect(titles(1)).toEqual(['Objet h', 'Objet b'])
    expect(doll(items, { weaponSet: 1 }).findAll('button.tile')[1].classes()).toContain('q-runeword')
  })
})

describe("objets choisis pour un déplacement, sur la poupée", () => {
  afterEach(clearPicks)

  it("marque l'objet équipé choisi, et lui seul", async () => {
    const head = equipped('h', 1)
    const weapon = equipped('a', 4)
    const w = doll([head, weapon])
    expect(w.findAll('.tile.picked')).toHaveLength(0)

    togglePick({ ...head, ownerId: '/Azula' })
    await w.vm.$nextTick()

    expect(w.findAll('.tile.picked').map((t) => t.attributes('title'))).toEqual(['Objet h'])
  })
})

describe('glisser-déposer sur la poupée (onglet Transfert)', () => {
  const dispatch = (el: Element, type: string) => {
    const e = new Event(type, { bubbles: true, cancelable: true })
    el.dispatchEvent(e)
    return e
  }

  it("sans glisser-déposer, l'objet n'est pas déplaçable et les emplacements refusent le survol", () => {
    const w = doll([equipped('h', 1)])
    expect(w.get('button.tile').attributes('draggable')).toBe('false')
    expect(dispatch(w.findAll('.slot')[1].element, 'dragover').defaultPrevented).toBe(false)
  })

  it("rend l'objet équipé déplaçable et envoie l'objet saisi, son id dans les données du glisser", async () => {
    const helm = equipped('h', 1)
    const w = mount(EquipmentDoll, { props: { items: [helm], slots: SLOTS, cols: 8, rows: 7, movable: true } })
    const tile = w.get('button.tile')
    expect(tile.attributes('draggable')).toBe('true')
    const dataTransfer = new DataTransfer()
    await tile.trigger('dragstart', { dataTransfer })
    expect(w.emitted('drag')).toEqual([[helm]])
    expect(dataTransfer.getData('text/plain')).toBe('h')
    expect(dataTransfer.effectAllowed).toBe('move')
  })

  it("accepte le survol d'un emplacement, même occupé, et envoie le numéro de l'emplacement déposé", () => {
    const w = mount(EquipmentDoll, {
      props: { items: [equipped('h', 1)], slots: SLOTS, cols: 8, rows: 7, movable: true },
    })
    const [head, rhand] = w.findAll('.slot')
    expect(dispatch(head.element, 'dragover').defaultPrevented).toBe(true)
    // déposé sur l'objet qui l'occupe : l'événement remonte à l'emplacement
    expect(dispatch(head.get('button.tile').element, 'drop').defaultPrevented).toBe(true)
    dispatch(rhand.element, 'drop')
    expect(w.emitted('drop')).toEqual([[1], [4]])
  })

  it("envoie l'emplacement du jeu d'armes affiché", () => {
    const w = mount(EquipmentDoll, {
      props: { items: [], slots: SLOTS, cols: 8, rows: 7, weaponSet: 1, movable: true },
    })
    dispatch(w.findAll('.slot')[1].element, 'drop')
    dispatch(w.findAll('.slot')[2].element, 'drop')
    expect(w.emitted('drop')).toEqual([[11], [2]])
  })

  it("envoie l'objet équipé survolé", async () => {
    const helm = equipped('h', 1)
    const w = mount(EquipmentDoll, { props: { items: [helm], slots: SLOTS, cols: 8, rows: 7, movable: true } })
    await w.get('button.tile').trigger('mouseenter')
    expect(w.emitted('hover')).toEqual([[helm]])
  })
})

describe('objets du tampon, sur la poupée', () => {
  afterEach(() => (moveBuffer.entries = []))

  it("marque d'une petite icône l'objet équipé qui est dans le tampon, et lui seul", async () => {
    const w = doll([equipped('h', 1), equipped('a', 4)])
    expect(w.findAll('.tile .buffer-mark')).toHaveLength(0)

    moveBuffer.entries = [{ reference: 'ref-h', name: 'Objet h', itemId: 'h' } as BufferedItem]
    await w.vm.$nextTick()

    const marked = w.findAll('button.tile').filter((t) => t.find('.buffer-mark').exists())
    expect(marked.map((t) => t.attributes('title'))).toEqual(['Objet h'])
    expect(marked[0].get('.buffer-mark').attributes('title')).toBe('In the buffer')
  })
})

describe('objets des listes de favoris, sur la poupée', () => {
  afterEach(() => {
    favourites.lists = []
    moveBuffer.entries = []
  })
  const runes = { name: 'Runes', entries: [{ id: 'gh', copies: [{ id: 'h' }] }] } as FavouriteList

  it("marque d'une ★ dorée, au coin bas droit, l'objet équipé d'une liste, et lui seul", async () => {
    const w = doll([equipped('h', 1), equipped('a', 4)])
    expect(w.findAll('.tile .favourite-mark')).toHaveLength(0)

    favourites.lists = [runes]
    await w.vm.$nextTick()

    const marked = w.findAll('button.tile').filter((t) => t.find('.favourite-mark').exists())
    expect(marked.map((t) => t.attributes('title'))).toEqual(['Objet h'])
    expect(marked[0].get('.favourite-mark').attributes('title')).toBe('In: Runes')
    expect(marked[0].get('.favourite-mark').classes()).toContain('corner-bottom')
  })

  it('en lecture seule (copie de sauvegarde), ne marque ni les favoris ni le tampon', () => {
    favourites.lists = [runes]
    moveBuffer.entries = [{ reference: 'ref-h', name: 'Objet h', itemId: 'h' } as BufferedItem]
    const w = doll([equipped('h', 1)], { readOnly: true })
    expect(w.find('.tile .favourite-mark').exists()).toBe(false)
    expect(w.find('.tile .buffer-mark').exists()).toBe(false)
  })
})

describe('identifiant du jeu en double, sur la poupée', () => {
  it("marque d'un « ⧉ » orange l'objet équipé dont l'identifiant est en double, et lui seul", () => {
    const w = doll([{ ...equipped('h', 1), duplicateId: true }, equipped('a', 4)])
    const marked = w.findAll('button.tile').filter((t) => t.find('.duplicate-mark').exists())
    expect(marked.map((t) => t.attributes('title'))).toEqual(['Objet h'])
    expect(marked[0].get('.duplicate-mark').classes()).toContain('corner-left')
  })
})

describe('objets arrivants, sur la poupée (aperçu de « Déplacer vers… »)', () => {
  it("distingue l'objet arrivant dans son emplacement, et lui seul", () => {
    const w = doll([equipped('h', 1), equipped('a', 4)], { arriving: ['a'] })
    expect(w.findAll('button.tile').map((b) => [b.attributes('title'), b.classes('arriving')])).toEqual([
      ['Objet h', false],
      ['Objet a', true],
    ])
  })

  it("sans objet arrivant, aucune tuile n'est distinguée", () => {
    expect(doll([equipped('h', 1)]).find('.tile.arriving').exists()).toBe(false)
  })
})

describe('objets inutilisables, sur la poupée (conditions non remplies, fond rouge du jeu)', () => {
  it("marque l'objet inutilisable dans son emplacement, et lui seul, sélectionné compris", () => {
    const w = doll([equipped('h', 1), equipped('a', 4), equipped('n', 2)], { unusable: ['h', 'a'], selectedId: 'a' })
    expect(w.findAll('button.tile').map((b) => [b.attributes('title'), b.classes('unusable'), b.classes('sel')])).toEqual(
      [
        ['Objet h', true, false],
        ['Objet a', true, true],
        ['Objet n', false, false],
      ],
    )
  })

  it("sans liste, aucune tuile n'est marquée", () => {
    expect(doll([equipped('h', 1)]).find('.tile.unusable').exists()).toBe(false)
  })
})

describe("empreinte de l'objet glissé, sur la poupée", () => {
  afterEach(endItemDrag)

  const HELM = equipped('h', 1, { invWidth: 2, invHeight: 2, equipSlots: [1] })
  const SWORD = equipped('s', 4)
  /** emplacements de la poupée où glisser : ceux des autres tests, et la main gauche */
  const DROP_SLOTS: DollSlot[] = [...SLOTS, { key: 'lhand', locations: [5, 12], x: 6, y: 1, w: 2, h: 4 }]
  const movable = (items: ItemRecord[], weaponSet = 0) =>
    mount(EquipmentDoll, { props: { items, slots: DROP_SLOTS, cols: 8, rows: 7, weaponSet, movable: true } })
  const grab = (w: VueWrapper, title: string) =>
    w.get(`button.tile[title="${title}"]`).trigger('dragstart', { dataTransfer: new DataTransfer() })
  /** objet d'une grille de 10 × 4, à saisir pour le glisser sur une poupée */
  const fromGrid = (over: Partial<DescribedItem> = {}) =>
    mount(ItemGrid, { props: { items: [equipped('g', 0, over)], cols: 10, rows: 4, movable: true } })
  /** emplacements entourés d'une poupée aux emplacements `slots` : leur clé, et s'ils sont rouges */
  const outlinedIn = (w: VueWrapper, slots: DollSlot[]) =>
    w.findAll('.slot').flatMap((s, i) =>
      s.classes().includes('footprint') ? [[slots[i].key, s.classes().includes('bad')]] : [],
    )
  const outlined = (w: VueWrapper) => outlinedIn(w, DROP_SLOTS)

  it("entoure en blanc l'emplacement survolé libre qui accepte l'objet, en rouge s'il est pris", async () => {
    const w = movable([HELM, SWORD])
    const [head, rhand, , lhand] = w.findAll('.slot')
    await grab(w, 'Objet s')
    // son propre emplacement : il le quitte
    await rhand.trigger('dragenter')
    expect(outlined(w)).toEqual([['rhand', false]])
    await lhand.trigger('dragenter')
    await rhand.trigger('dragleave')
    expect(outlined(w)).toEqual([['lhand', false]])
    await head.trigger('dragenter')
    await lhand.trigger('dragleave')
    expect(outlined(w)).toEqual([['head', true]])
  })

  it("garde le contour en passant sur l'objet de l'emplacement", async () => {
    const w = movable([HELM, SWORD])
    const rhand = w.findAll('.slot')[1]
    await grab(w, 'Objet h')
    await rhand.trigger('dragenter')
    await rhand.get('button.tile').trigger('dragenter')
    await rhand.trigger('dragleave')
    expect(outlined(w)).toEqual([['rhand', true]])
  })

  it("juge l'emplacement pris dans le jeu d'armes affiché", async () => {
    // une arme saisie sur une grille : la main droite du jeu I porte l'épée, celle du jeu II est libre
    const grid = fromGrid()
    const first = movable([SWORD], 0)
    const second = movable([SWORD], 1)
    await grab(grid, 'Objet g')
    await first.findAll('.slot')[1].trigger('dragenter')
    expect(outlined(first)).toEqual([['rhand', true]])
    await second.findAll('.slot')[1].trigger('dragenter')
    expect(outlined(second)).toEqual([['rhand', false]])
  })

  it('disparaît en quittant la poupée, au dépôt et à la fin du glisser', async () => {
    const w = movable([HELM])
    const neck = w.findAll('.slot')[2]
    await grab(w, 'Objet h')
    await neck.trigger('dragenter')
    await neck.trigger('dragleave')
    expect(outlined(w)).toEqual([])

    await neck.trigger('dragenter')
    await neck.trigger('drop')
    expect(outlined(w)).toEqual([])
    expect(w.emitted('drop')).toEqual([[2]])
    await neck.trigger('dragenter')
    expect(outlined(w)).toEqual([])

    await grab(w, 'Objet h')
    await neck.trigger('dragenter')
    await w.get('button.tile').trigger('dragend')
    expect(outlined(w)).toEqual([])
  })

  it("n'entoure rien sans glisser-déposer, ni pour un glisser qui ne vient pas d'un objet", async () => {
    const still = doll([SWORD])
    const w = movable([HELM])
    await still.findAll('.slot')[0].trigger('dragenter')
    await w.findAll('.slot')[2].trigger('dragenter')
    expect(outlined(w)).toEqual([])
    await grab(w, 'Objet h')
    await still.findAll('.slot')[0].trigger('dragenter')
    expect(outlined(still)).toEqual([])
  })

  it("donne la taille de l'objet saisi sur la poupée à son empreinte sur une grille", async () => {
    const w = movable([HELM])
    const grid = mount(ItemGrid, { props: { items: [], cols: 10, rows: 4, movable: true } })
    await grab(w, 'Objet h')
    await grid.findAll('.drop-cell')[13].trigger('dragenter')
    expect(grid.findAll('.footprint').map((f) => f.attributes('style'))).toEqual([
      'grid-column: 4 / span 2; grid-row: 2 / span 2;',
    ])
    expect(outlined(w)).toEqual([])
  })

  it("entoure en rouge l'emplacement survolé qui n'accepte pas l'objet saisi, libre ou pris", async () => {
    const w = movable([HELM, SWORD])
    const [head, rhand, neck] = w.findAll('.slot')
    await grab(w, 'Objet h')
    await head.trigger('dragenter')
    expect(outlined(w)).toEqual([['head', false]])
    await neck.trigger('dragenter')
    expect(outlined(w)).toEqual([['neck', true]])
    await rhand.trigger('dragenter')
    expect(outlined(w)).toEqual([['rhand', true]])
    endItemDrag()

    await grab(w, 'Objet s')
    await rhand.trigger('dragenter')
    expect(outlined(w)).toEqual([['rhand', false]])
    await neck.trigger('dragenter')
    expect(outlined(w)).toEqual([['neck', true]])
  })

  it("juge les emplacements acceptés d'un objet saisi sur une grille", async () => {
    const grid = fromGrid({ code: 'amu', category: 'amul', invWidth: 1, invHeight: 1, equipSlots: [2] })
    const w = movable([])
    await grab(grid, 'Objet g')
    await w.findAll('.slot')[2].trigger('dragenter')
    expect(outlined(w)).toEqual([['neck', false]])
    await w.findAll('.slot')[0].trigger('dragenter')
    expect(outlined(w)).toEqual([['head', true]])
  })

  it("juge l'emplacement accepté dans le jeu d'armes affiché", async () => {
    // objet qui ne va qu'à l'emplacement 11 (main droite du jeu d'armes II)
    const grid = fromGrid({ equipSlots: [11] })
    const first = movable([], 0)
    const second = movable([], 1)
    await grab(grid, 'Objet g')
    await second.findAll('.slot')[1].trigger('dragenter')
    expect(outlined(second)).toEqual([['rhand', false]])
    await first.findAll('.slot')[1].trigger('dragenter')
    expect(outlined(first)).toEqual([['rhand', true]])
  })

  it("entoure en rouge l'emplacement d'un autre propriétaire pour un objet compact (il reste dans son fichier)", async () => {
    const amulet = equipped('g', 0, { invWidth: 1, invHeight: 1, equipSlots: [2] })
    const compact = { ...amulet, ownerId: '/Azula', compact: true }
    const grid = mount(ItemGrid, { props: { items: [compact], cols: 10, rows: 4, movable: true } })
    const props = { items: [], slots: DROP_SLOTS, cols: 8, rows: 7, movable: true }
    const own = mount(EquipmentDoll, { props: { ...props, owner: '/Azula' } })
    const other = mount(EquipmentDoll, { props: { ...props, owner: '/Bob' } })
    await grab(grid, 'Objet g')
    await other.findAll('.slot')[2].trigger('dragenter')
    expect(outlined(other)).toEqual([['neck', true]])
    await own.findAll('.slot')[2].trigger('dragenter')
    expect(outlined(own)).toEqual([['neck', false]])
  })

  it('juge de même les emplacements de la poupée du mercenaire', async () => {
    const grid = fromGrid({ code: 'cap', category: 'helm', invWidth: 2, invHeight: 2, equipSlots: [1] })
    const merc = mount(EquipmentDoll, {
      props: { items: [], slots: MERC_SLOTS, cols: MERC_COLS, rows: MERC_ROWS, movable: true },
    })
    const [rhand, head, torso] = merc.findAll('.slot')
    await grab(grid, 'Objet g')
    await head.trigger('dragenter')
    expect(outlinedIn(merc, MERC_SLOTS)).toEqual([['head', false]])
    await torso.trigger('dragenter')
    expect(outlinedIn(merc, MERC_SLOTS)).toEqual([['torso', true]])
    await rhand.trigger('dragenter')
    expect(outlinedIn(merc, MERC_SLOTS)).toEqual([['rhand', true]])
  })
})
