import { mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { BufferedItem, DescribedItem, FavouriteList, ItemRecord, OccupiedCells, Status } from '../api'
import { favourites } from '../favourites'
import { endItemDrag } from '../itemDrag'
import { moveBuffer } from '../moveBuffer'
import { store } from '../store'
import { clearPicks, togglePick } from '../selection'
import ItemGrid from './ItemGrid.vue'

function record(id: string, x: number, y: number, over: Partial<DescribedItem> = {}): ItemRecord {
  const item = {
    name: `Objet ${id}`,
    code: 'hax',
    category: 'weap',
    quality: 'magic',
    runeword: false,
    ethereal: false,
    invWidth: 1,
    invHeight: 3,
    equipSlots: [4, 5, 11, 12],
    ...over,
  } as DescribedItem
  return { id, x, y, item } as ItemRecord
}

const AXE = record('a', 2, 1)
const RING = record('r', 0, 0, {
  code: 'zzz',
  category: 'ring',
  quality: 'set',
  ethereal: true,
  invWidth: null,
  invHeight: null,
  equipSlots: [6, 7],
})
const RUNEWORD = record('w', 5, 0, { quality: 'normal', runeword: true, invWidth: 2 })

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe("grille d'objets", () => {
  it('fixe le nombre de colonnes et de lignes de la grille', () => {
    const w = mount(ItemGrid, { props: { items: [], cols: 10, rows: 4 } })
    expect(w.get('.grid.cells').attributes('style')).toBe('--cols: 10; --rows: 4;')
    expect(w.findAll('.grid > *')).toHaveLength(0)
  })

  it('pose chaque objet à sa position et à sa taille, avec son nom en infobulle et la teinte de sa qualité', () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING, RUNEWORD], cols: 10, rows: 4, selectedId: 'w' } })
    const tiles = w.findAll('button.tile')
    expect(tiles.map((b) => [b.attributes('title'), b.attributes('style'), b.classes()])).toEqual([
      ['Objet a', 'grid-column: 3 / span 1; grid-row: 2 / span 3;', ['tile', 'q-magic']],
      // taille inconnue : une case
      ['Objet r', 'grid-column: 1 / span 1; grid-row: 1 / span 1;', ['tile', 'q-set', 'eth']],
      ['Objet w', 'grid-column: 6 / span 2; grid-row: 1 / span 3;', ['tile', 'q-runeword', 'sel']],
    ])
  })

  it("borde la case d'une rune comme celle d'un objet ordinaire : seul son nom est orange", () => {
    const rune = record('k', 0, 0, { code: 'r01', category: 'rune', quality: 'normal', invHeight: 1 })
    const tile = mount(ItemGrid, { props: { items: [rune], cols: 10, rows: 4 } }).get('button.tile')
    expect(tile.classes()).toEqual(['tile', 'q-normal'])
  })

  it("montre l'image réelle de l'objet, ou le pictogramme de sa catégorie", () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4 } })
    const [axe, ring] = w.findAll('button.tile')
    expect(axe.get('img').attributes('src')).toMatch(/\/bases\/handaxe\.png$/)
    expect(axe.get('img').attributes('alt')).toBe('')
    expect(axe.find('svg').exists()).toBe(false)
    expect(ring.find('img').exists()).toBe(false)
    expect(ring.findAll('svg path').map((p) => p.attributes('d'))).toEqual([
      'M12 9 a5.5 5.5 0 1 1 0 11 a5.5 5.5 0 1 1 0 -11 Z',
      'M10 9.4 l2 -4.4 2 4.4',
    ])
  })

  it("envoie l'objet cliqué", async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4 } })
    await w.findAll('button.tile')[1].trigger('click')
    expect(w.emitted('select')).toEqual([[RING]])
  })

  it("hachure les cases des objets cachés non servis, avec une infobulle dans la langue de l'interface", () => {
    store.status = { language: 'fr' } as Status
    const hidden = [{ location: 'inventory', x: 9, y: 3, width: 1, height: 1 }]
    const w = mount(ItemGrid, { props: { items: [], cols: 10, rows: 4, hidden } })
    const cell = w.get('.hidden-cell')
    expect(cell.attributes('style')).toBe('grid-column: 10 / span 1; grid-row: 4 / span 1;')
    expect(cell.attributes('title')).toBe('Objet divers (non listé)')
  })

  it('montre en vert les emplacements libres demandés', () => {
    const highlight = [
      { x: 0, y: 0, w: 1, h: 2 },
      { x: 4, y: 1, w: 2, h: 2 },
    ]
    const w = mount(ItemGrid, { props: { items: [], cols: 10, rows: 4, highlight } })
    expect(w.findAll('.spot').map((s) => s.attributes('style'))).toEqual([
      'grid-column: 1 / span 1; grid-row: 1 / span 2;',
      'grid-column: 5 / span 2; grid-row: 2 / span 2;',
    ])
  })
})

describe('objets choisis pour un déplacement', () => {
  afterEach(clearPicks)

  it('marque la tuile des objets choisis, et elle seule', () => {
    togglePick({ ...AXE, location: 'inventory', ownerId: '/Azula' })
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4 } })
    const tiles = w.findAll('.tile')
    expect(tiles[0].classes()).toContain('picked')
    expect(tiles[1].classes()).not.toContain('picked')
  })

  it("suit la sélection quand elle change, sans changer l'objet affiché", async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4, selectedId: 'a' } })
    expect(w.findAll('.tile.picked')).toHaveLength(0)

    togglePick({ ...RING, location: 'inventory', ownerId: '/Azula' })
    await w.vm.$nextTick()

    expect(w.findAll('.tile.picked').map((t) => t.attributes('title'))).toEqual(['Objet r'])
    expect(w.findAll('.tile.sel').map((t) => t.attributes('title'))).toEqual(['Objet a'])
  })
})

describe('glisser-déposer (onglet Transfert)', () => {
  /** événement de glisser envoyé à la main, pour lire ensuite s'il a été accepté (preventDefault) */
  const dispatch = (el: Element, type: string) => {
    const e = new Event(type, { bubbles: true, cancelable: true })
    el.dispatchEvent(e)
    return e
  }

  it("sans glisser-déposer, ni tuile déplaçable ni case où déposer", () => {
    const w = mount(ItemGrid, { props: { items: [AXE], cols: 10, rows: 4 } })
    expect(w.get('button.tile').attributes('draggable')).toBe('false')
    expect(w.find('.drop-cell').exists()).toBe(false)
  })

  it("rend les tuiles déplaçables et envoie l'objet saisi, son id dans les données du glisser", async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4, movable: true } })
    const tile = w.findAll('button.tile')[1]
    expect(tile.attributes('draggable')).toBe('true')
    const dataTransfer = new DataTransfer()
    await tile.trigger('dragstart', { dataTransfer })
    expect(w.emitted('drag')).toEqual([[RING]])
    expect(dataTransfer.getData('text/plain')).toBe('r')
    expect(dataTransfer.effectAllowed).toBe('move')
  })

  it('pose une case de dépôt sur chaque case de la grille, sous les objets', () => {
    const w = mount(ItemGrid, { props: { items: [AXE], cols: 3, rows: 2, movable: true } })
    const cells = w.findAll('.drop-cell')
    expect(cells.map((c) => c.attributes('style'))).toEqual([
      'grid-column: 1 / span 1; grid-row: 1 / span 1;',
      'grid-column: 2 / span 1; grid-row: 1 / span 1;',
      'grid-column: 3 / span 1; grid-row: 1 / span 1;',
      'grid-column: 1 / span 1; grid-row: 2 / span 1;',
      'grid-column: 2 / span 1; grid-row: 2 / span 1;',
      'grid-column: 3 / span 1; grid-row: 2 / span 1;',
    ])
    // les cases d'abord : les tuiles s'affichent par-dessus
    expect(w.get('.grid').element.lastElementChild!.classList.contains('tile')).toBe(true)
  })

  it('accepte le survol des cases et envoie la case du dépôt, coin haut gauche de l’objet', async () => {
    const w = mount(ItemGrid, { props: { items: [], cols: 3, rows: 2, movable: true } })
    const cell = w.findAll('.drop-cell')[5]
    expect(dispatch(cell.element, 'dragover').defaultPrevented).toBe(true)
    const drop = dispatch(cell.element, 'drop')
    expect(drop.defaultPrevented).toBe(true)
    expect(w.emitted('drop')).toEqual([[{ x: 2, y: 1 }]])
  })

  it("envoie l'objet survolé, sans rien envoyer quand le pointeur le quitte", async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING], cols: 10, rows: 4, movable: true } })
    const [axe, ring] = w.findAll('button.tile')
    await axe.trigger('mouseenter')
    await axe.trigger('mouseleave')
    await ring.trigger('mouseenter')
    expect(w.emitted('hover')).toEqual([[AXE], [RING]])
  })
})

describe('objets du tampon, sur la grille', () => {
  afterEach(() => (moveBuffer.entries = []))

  it("marque d'une petite icône la tuile d'un objet du tampon, et elle seule", async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RUNEWORD], cols: 10, rows: 4 } })
    expect(w.findAll('.tile .buffer-mark')).toHaveLength(0)

    moveBuffer.entries = [{ reference: 'ref-a', name: 'Objet a', itemId: 'a' } as BufferedItem]
    await w.vm.$nextTick()

    const marked = w.findAll('button.tile').filter((t) => t.find('.buffer-mark').exists())
    expect(marked.map((t) => t.attributes('title'))).toEqual(['Objet a'])
    expect(marked[0].get('.buffer-mark').attributes('title')).toBe('In the buffer')
  })
})

describe('objets des listes de favoris, sur la grille', () => {
  afterEach(() => {
    favourites.lists = []
    moveBuffer.entries = []
  })
  const runes = { name: 'Runes', entries: [{ id: 'ga', copies: [{ id: 'a' }] }] } as FavouriteList

  it("marque d'une ★ dorée, au coin bas droit, la tuile d'un objet d'une liste, et elle seule", async () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RUNEWORD], cols: 10, rows: 4 } })
    expect(w.findAll('.tile .favourite-mark')).toHaveLength(0)

    favourites.lists = [runes]
    await w.vm.$nextTick()

    const marked = w.findAll('button.tile').filter((t) => t.find('.favourite-mark').exists())
    expect(marked.map((t) => t.attributes('title'))).toEqual(['Objet a'])
    expect(marked[0].get('.favourite-mark').attributes('title')).toBe('In: Runes')
    expect(marked[0].get('.favourite-mark').classes()).toContain('corner-bottom')
  })

  it("en lecture seule (copie de sauvegarde), ne marque ni les favoris ni le tampon", () => {
    favourites.lists = [runes]
    moveBuffer.entries = [{ reference: 'ref-a', name: 'Objet a', itemId: 'a' } as BufferedItem]
    const w = mount(ItemGrid, { props: { items: [AXE], cols: 10, rows: 4, readOnly: true } })
    expect(w.find('.tile .favourite-mark').exists()).toBe(false)
    expect(w.find('.tile .buffer-mark').exists()).toBe(false)
  })
})

describe('identifiant du jeu en double, sur la grille', () => {
  it("marque d'un « ⧉ » orange, au coin haut gauche, la tuile d'un objet à l'identifiant en double, elle seule", () => {
    const w = mount(ItemGrid, { props: { items: [{ ...AXE, duplicateId: true }, RUNEWORD], cols: 10, rows: 4 } })
    const marked = w.findAll('button.tile').filter((t) => t.find('.duplicate-mark').exists())
    expect(marked.map((t) => t.attributes('title'))).toEqual(['Objet a'])
    expect(marked[0].get('.duplicate-mark').classes()).toContain('corner-left')
  })
})

describe('objets arrivants (aperçu de « Déplacer vers… »)', () => {
  it('distingue les tuiles des objets arrivants, et elles seules', () => {
    const w = mount(ItemGrid, { props: { items: [AXE, RING, RUNEWORD], cols: 10, rows: 4, arriving: ['a', 'w'] } })
    expect(w.findAll('button.tile').map((b) => [b.attributes('title'), b.classes('arriving')])).toEqual([
      ['Objet a', true],
      ['Objet r', false],
      ['Objet w', true],
    ])
  })

  it("sans objet arrivant, aucune tuile n'est distinguée", () => {
    const w = mount(ItemGrid, { props: { items: [AXE], cols: 10, rows: 4 } })
    expect(w.find('.tile.arriving').exists()).toBe(false)
  })
})

describe('objets inutilisables (conditions non remplies, comme le fond rouge du jeu)', () => {
  it('marque les tuiles des objets inutilisables, et elles seules, sélectionnée comprise', () => {
    const w = mount(ItemGrid, {
      props: { items: [AXE, RING, RUNEWORD], cols: 10, rows: 4, unusable: ['r', 'w'], selectedId: 'w' },
    })
    expect(w.findAll('button.tile').map((b) => [b.attributes('title'), b.classes('unusable'), b.classes('sel')])).toEqual(
      [
        ['Objet a', false, false],
        ['Objet r', true, false],
        ['Objet w', true, true],
      ],
    )
  })

  it("sans liste, aucune tuile n'est marquée", () => {
    const w = mount(ItemGrid, { props: { items: [AXE], cols: 10, rows: 4 } })
    expect(w.find('.tile.unusable').exists()).toBe(false)
  })
})

describe("empreinte de l'objet glissé, sur la grille", () => {
  afterEach(endItemDrag)

  const grid = (items: ItemRecord[], extra: { hidden?: OccupiedCells[]; owner?: string } = {}) =>
    mount(ItemGrid, { props: { items, cols: 10, rows: 4, movable: true, ...extra } })
  /** case (x, y) d'une grille de 10 colonnes */
  const cell = (w: VueWrapper, x: number, y: number) => w.findAll('.drop-cell')[y * 10 + x]
  const grab = (w: VueWrapper, title: string) =>
    w.get(`button.tile[title="${title}"]`).trigger('dragstart', { dataTransfer: new DataTransfer() })
  /** empreintes affichées : leur place, et si elles sont rouges */
  const footprints = (w: VueWrapper) =>
    w.findAll('.footprint').map((f) => [f.attributes('style'), f.classes().includes('bad')])

  it("entoure en blanc les cases que l'objet occuperait, la case survolée étant son coin haut gauche", async () => {
    const w = grid([AXE, RUNEWORD])
    await grab(w, 'Objet w')
    await cell(w, 0, 0).trigger('dragenter')
    expect(footprints(w)).toEqual([['grid-column: 1 / span 2; grid-row: 1 / span 3;', false]])
    expect(w.get('.footprint').classes()).toEqual(['footprint'])
  })

  it("passe au rouge, réduit à sa partie dans la grille, quand l'objet en sortirait", async () => {
    const w = grid([RUNEWORD])
    await grab(w, 'Objet w')
    await cell(w, 9, 2).trigger('dragenter')
    expect(footprints(w)).toEqual([['grid-column: 10 / span 1; grid-row: 3 / span 2;', true]])
  })

  it("passe au rouge sur un autre objet, mais pas sur les cases que l'objet glissé quitte", async () => {
    const w = grid([AXE, RUNEWORD])
    await grab(w, 'Objet w')
    // colonnes 5 et 6 : la colonne 6 est la sienne
    await cell(w, 4, 0).trigger('dragenter')
    expect(footprints(w)).toEqual([['grid-column: 5 / span 2; grid-row: 1 / span 3;', false]])
    // colonnes 2 et 3 : la hache est en colonne 3
    await cell(w, 1, 0).trigger('dragenter')
    expect(footprints(w)).toEqual([['grid-column: 2 / span 2; grid-row: 1 / span 3;', true]])
  })

  it('compte les cases cachées des objets cachés comme prises', async () => {
    const hidden = [{ location: 'inventory', x: 0, y: 3, width: 1, height: 1 }]
    const w = grid([AXE], { hidden })
    await grab(w, 'Objet a')
    await cell(w, 0, 1).trigger('dragenter')
    expect(footprints(w)).toEqual([['grid-column: 1 / span 1; grid-row: 2 / span 3;', true]])
    await cell(w, 1, 1).trigger('dragenter')
    expect(footprints(w)).toEqual([['grid-column: 2 / span 1; grid-row: 2 / span 3;', false]])
  })

  it("prend une case pour un objet de taille inconnue, et l'objet d'une autre grille garde sa taille", async () => {
    const from = grid([RING, RUNEWORD])
    const to = grid([AXE])
    await grab(from, 'Objet r')
    await cell(to, 3, 3).trigger('dragenter')
    expect(footprints(to)).toEqual([['grid-column: 4 / span 1; grid-row: 4 / span 1;', false]])
    await grab(from, 'Objet w')
    await cell(to, 1, 1).trigger('dragenter')
    expect(footprints(to)).toEqual([['grid-column: 2 / span 2; grid-row: 2 / span 3;', true]])
    expect(footprints(from)).toEqual([])
  })

  it("passe au rouge sur la grille d'un autre propriétaire pour un objet compact (il reste dans son fichier)", async () => {
    const rune = { ...record('k', 0, 0, { invHeight: 1 }), ownerId: '/Azula', compact: true }
    const own = grid([rune], { owner: '/Azula' })
    const other = grid([], { owner: '/Bob' })
    await grab(own, 'Objet k')
    await cell(other, 3, 3).trigger('dragenter')
    expect(footprints(other)).toEqual([['grid-column: 4 / span 1; grid-row: 4 / span 1;', true]])
    await cell(own, 3, 3).trigger('dragenter')
    expect(footprints(own)).toEqual([['grid-column: 4 / span 1; grid-row: 4 / span 1;', false]])
  })

  it("ne montre qu'une empreinte : elle suit la case survolée, d'une case à l'autre et d'une grille à l'autre", async () => {
    const one = grid([AXE])
    const two = grid([])
    await grab(one, 'Objet a')
    // le navigateur entre dans la nouvelle case avant de quitter l'ancienne
    await cell(one, 5, 0).trigger('dragenter')
    await cell(one, 6, 0).trigger('dragenter')
    await cell(one, 5, 0).trigger('dragleave')
    expect(footprints(one)).toEqual([['grid-column: 7 / span 1; grid-row: 1 / span 3;', false]])
    await cell(two, 0, 0).trigger('dragenter')
    await cell(one, 6, 0).trigger('dragleave')
    expect(footprints(one)).toEqual([])
    expect(footprints(two)).toEqual([['grid-column: 1 / span 1; grid-row: 1 / span 3;', false]])
  })

  it('disparaît en quittant la grille, au dépôt et à la fin du glisser', async () => {
    const w = grid([AXE])
    await grab(w, 'Objet a')
    await cell(w, 5, 0).trigger('dragenter')
    await cell(w, 5, 0).trigger('dragleave')
    expect(footprints(w)).toEqual([])

    await cell(w, 5, 0).trigger('dragenter')
    await cell(w, 5, 0).trigger('drop')
    expect(footprints(w)).toEqual([])
    expect(w.emitted('drop')).toEqual([[{ x: 5, y: 0 }]])
    // le dépôt finit le glisser
    await cell(w, 6, 0).trigger('dragenter')
    expect(footprints(w)).toEqual([])

    await grab(w, 'Objet a')
    await cell(w, 5, 0).trigger('dragenter')
    await w.get('button.tile').trigger('dragend')
    expect(footprints(w)).toEqual([])
  })

  it("ne montre rien pour un glisser qui ne vient pas d'un objet (un fichier, un texte)", async () => {
    const w = grid([AXE])
    await cell(w, 5, 0).trigger('dragenter')
    expect(footprints(w)).toEqual([])
  })
})
