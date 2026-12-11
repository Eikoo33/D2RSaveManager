import { mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { BufferedItem, DescribedItem, ItemRecord, Status } from '../api'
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

  it("hachure les cases des potions, avec une infobulle dans la langue de l'interface", () => {
    store.status = { language: 'fr' } as Status
    const hidden = [{ location: 'inventory', x: 9, y: 3, width: 1, height: 1 }]
    const w = mount(ItemGrid, { props: { items: [], cols: 10, rows: 4, hidden } })
    const cell = w.get('.hidden-cell')
    expect(cell.attributes('style')).toBe('grid-column: 10 / span 1; grid-row: 4 / span 1;')
    expect(cell.attributes('title')).toBe('Potion (non listée)')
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
