/** @module-tag component */
import { type DOMWrapper, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, ItemRecord, OccupiedCells, Status } from '../../../api'
import type { Spot } from '../../../freeSpace'
import { store } from '../../../store'
import CharacterLayout from './CharacterLayout.vue'

/** item `id` in the place `location`, at (x, y); `code`: type of the item (`box`: Horadric Cube) */
function rec(id: string, location: string, x: number, y = 0, code = 'hax'): ItemRecord {
  const item = {
    name: `Objet ${id}`,
    code,
    category: 'weap',
    quality: 'magic',
    runeword: false,
    ethereal: false,
    invWidth: 1,
    invHeight: 1,
    equipSlots: [4, 5, 11, 12],
  } as DescribedItem
  return { id, x, y, location, item } as ItemRecord
}

type Props = {
  name?: string
  weaponSet?: number
  items: ItemRecord[]
  hidden?: OccupiedCells[]
  hiddenItems?: ItemRecord[]
  selectedId?: string | null
  part?: 'equipment' | 'mercenary'
  hasMercenary?: boolean
  highlight?: Spot[]
  movable?: boolean
  unusable?: string[][]
  mercenaryUnusable?: string[]
  filter?: string
  hideWeaponSets?: boolean
  readOnly?: boolean
}
const layout = (props: Props) => mount(CharacterLayout, { props: { name: 'Azula', ...props } })

/** text of a title, without the buttons I and II of the equipment */
const titleText = (p: DOMWrapper<Element>) => p.text().replace(/III$/, '')
const titles = (w: ReturnType<typeof layout>) => w.findAll('.panel-title').map(titleText)
/** titles of the grids, column by column */
const columns = (w: ReturnType<typeof layout>) =>
  w.findAll('.column').map((c) => c.findAll('.panel-title').map(titleText))
/**
 * expected style of a column without drag and drop: it starts from nothing and grows by `grow`, between `min` and `max`
 * px of cells
 */
const growing = (grow: number, min: number, max: number) =>
  `flex-grow: ${grow}; flex-basis: 0px; min-width: ${min}px; max-width: ${max}px;`
/** Horadric Cube owned, in the inventory */
const BOX = rec('box', 'inventory', 9, 3, 'box')

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('layout of the items of a character', () => {
  it('shows the equipment, the inventory and the stash, each with its items and its width', () => {
    const w = layout({
      items: [
        rec('e', 'equipped', 1),
        rec('i1', 'inventory', 2, 1),
        rec('i2', 'inventory', 0, 0),
        rec('s', 'stash', 9, 9),
      ],
    })
    expect(titles(w)).toEqual(['Equipment (1)', 'Inventory (2)', 'Personal stash (1)'])
    expect(w.findAll('.column').map((c) => c.attributes('style'))).toEqual([
      growing(8, 144, 272),
      growing(10, 180, 340),
      growing(10, 180, 340),
    ])
    const panels = w.findAll('section.grid-block')
    expect(panels.map((p) => p.attributes('style'))).toEqual([
      'width: calc(100% * 8 / 8);',
      'width: calc(100% * 10 / 10);',
      'width: calc(100% * 10 / 10);',
    ])
    expect(panels[0].get('.grid.doll').attributes('style')).toBe('--cols: 8; --rows: 7;')
    expect(panels[0].findAll('.slot').map((s) => s.attributes('style'))).toEqual([
      'grid-column: 1 / span 2; grid-row: 2 / span 4;',
      'grid-column: 4 / span 2; grid-row: 1 / span 2;',
      'grid-column: 6 / span 1; grid-row: 2 / span 1;',
      'grid-column: 4 / span 2; grid-row: 3 / span 3;',
      'grid-column: 7 / span 2; grid-row: 2 / span 4;',
      'grid-column: 1 / span 2; grid-row: 6 / span 2;',
      'grid-column: 3 / span 1; grid-row: 6 / span 1;',
      'grid-column: 4 / span 2; grid-row: 6 / span 1;',
      'grid-column: 6 / span 1; grid-row: 6 / span 1;',
      'grid-column: 7 / span 2; grid-row: 6 / span 2;',
    ])
    expect(panels[0].findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet e'])
    expect(panels[1].get('.grid.cells').attributes('style')).toBe('--cols: 10; --rows: 4;')
    expect(panels[1].findAll('.tile').map((b) => [b.attributes('title'), b.attributes('style')])).toEqual([
      ['Objet i1', 'grid-column: 3 / span 1; grid-row: 2 / span 1;'],
      ['Objet i2', 'grid-column: 1 / span 1; grid-row: 1 / span 1;'],
    ])
    expect(panels[2].get('.grid.cells').attributes('style')).toBe('--cols: 10; --rows: 10;')
    expect(panels[2].findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet s'])
    expect(w.find('.hidden-cell').exists()).toBe(false)
    expect(w.find('.spot').exists()).toBe(false)
  })

  it('ends with the summary that its parent gives, and is unchanged without one', () => {
    const w = mount(CharacterLayout, { props: { name: 'Azula', items: [] }, slots: { summary: '<p>Life</p>' } })
    expect(w.classes()).toEqual(['layout-panels', 'with-summary'])
    expect([...w.element.children].map((c) => c.tagName)).toEqual(['DIV', 'DIV', 'DIV', 'P'])
    expect(columns(w)).toEqual(columns(layout({ items: [] })))
    expect(layout({ items: [] }).classes()).toEqual(['layout-panels'])
  })

  it('names the grids in French', () => {
    store.status = { language: 'fr' } as Status
    const w = layout({ items: [rec('m', 'mercenary', 1)] })
    expect(titles(w)).toEqual(['Équipement (0)', 'Mercenaire (1)', 'Inventaire (0)', 'Coffre personnel (0)'])
  })

  it('shows the empty doll of the mercenary when the character has one', () => {
    const w = layout({ items: [], hasMercenary: true })
    expect(titles(w)).toEqual(['Equipment (0)', 'Mercenary (0)', 'Inventory (0)', 'Personal stash (0)'])
    const merc = w.findAll('section.grid-block')[1]
    // under the equipment: its cells of the same size, 6 columns out of the 8 of the doll of the character
    expect(merc.attributes('style')).toBe('width: calc(100% * 6 / 8);')
    expect(merc.get('.grid.doll').attributes('style')).toBe('--cols: 6; --rows: 5;')
    expect(merc.findAll('.slot').map((s) => s.attributes('title'))).toEqual([
      'Right hand',
      'Head',
      'Body armor',
      'Left hand',
    ])
  })

  it('switches to the full doll when an item of the mercenary is outside its four slots', () => {
    const w = layout({ items: [rec('a', 'mercenary', 4), rec('b', 'mercenary', 2)] })
    const merc = w.findAll('section.grid-block')[1]
    expect(merc.attributes('style')).toBe('width: calc(100% * 8 / 8);')
    expect(merc.get('.grid.doll').attributes('style')).toBe('--cols: 8; --rows: 7;')
    expect(merc.findAll('.slot')).toHaveLength(10)
    expect(merc.findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet a', 'Objet b'])
  })

  it('counts in the title of the equipment the items of both weapon sets, whatever the set shown', async () => {
    const w = layout({ items: [rec('main', 'equipped', 4), rec('swap', 'equipped', 11), rec('i', 'inventory', 0)] })
    const count = () => w.findAll('section.grid-block')[0].get('.panel-title .faint').text()
    expect(count()).toBe('(2)')
    await w.findAll('.swap button')[1].trigger('click')
    expect(count()).toBe('(2)')
  })

  it('shows the weapon sets I and II, and switches on click', async () => {
    const w = layout({ items: [rec('main', 'equipped', 4), rec('swap', 'equipped', 11)] })
    const buttons = w.findAll('.swap button')
    expect(w.get('.swap [role="group"]').attributes('aria-label')).toBe('Weapon set')
    expect(buttons.map((b) => [b.text(), b.attributes('title'), b.classes('on')])).toEqual([
      ['I', 'Weapon set I', true],
      ['II', 'Weapon set II', false],
    ])
    const doll = () => w.findAll('section.grid-block')[0]
    expect(doll().findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet main'])
    await buttons[1].trigger('click')
    expect(w.findAll('.swap button').map((b) => b.classes('on'))).toEqual([false, true])
    expect(doll().findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet swap'])
    await buttons[0].trigger('click')
    expect(doll().findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet main'])
  })

  it('announces the chosen weapon set to the parent, which can also set it', async () => {
    const w = layout({ items: [rec('main', 'equipped', 4), rec('swap', 'equipped', 11)] })
    await w.findAll('.swap button')[1].trigger('click')
    expect(w.emitted('update:weaponSet')).toEqual([[1]])
    const shown = layout({ items: [rec('main', 'equipped', 4), rec('swap', 'equipped', 11)], weaponSet: 1 })
    expect(shown.findAll('.swap button').map((b) => b.classes('on'))).toEqual([false, true])
  })

  it('leaves the choice of the weapon set to its parent on request, the set shown still followed', () => {
    const items = [rec('main', 'equipped', 4), rec('swap', 'equipped', 11)]
    const w = layout({ items, weaponSet: 1, hideWeaponSets: true })
    expect(w.find('.view-selector').exists()).toBe(false)
    expect(w.findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet swap'])
  })

  it('offers the weapon sets even when the set II is empty, in French', () => {
    store.status = { language: 'fr' } as Status
    const w = layout({ items: [rec('main', 'equipped', 4)] })
    expect(w.findAll('.swap button').map((b) => b.attributes('title'))).toEqual(["Jeu d'armes I", "Jeu d'armes II"])
    expect(w.get('.swap [role="group"]').attributes('aria-label')).toBe("Jeu d'armes")
  })

  it('hatches the hidden cells and highlights the free spots of each grid', () => {
    const w = layout({
      items: [],
      hidden: [
        { location: 'inventory', x: 1, y: 2, width: 1, height: 1 },
        { location: 'stash', x: 3, y: 4, width: 1, height: 1 },
        { location: 'belt', x: 0, y: 0, width: 1, height: 1 },
      ],
      highlight: [
        { location: 'stash', x: 0, y: 0, w: 2, h: 3 },
        { location: 'inventory', x: 5, y: 1, w: 1, h: 2 },
      ],
    })
    const [inv, stash] = w.findAll('section.grid-block').slice(1)
    expect(inv.findAll('.hidden-cell').map((c) => c.attributes('style'))).toEqual([
      'grid-column: 2 / span 1; grid-row: 3 / span 1;',
    ])
    expect(stash.findAll('.hidden-cell').map((c) => c.attributes('style'))).toEqual([
      'grid-column: 4 / span 1; grid-row: 5 / span 1;',
    ])
    expect(inv.findAll('.spot').map((c) => c.attributes('style'))).toEqual([
      'grid-column: 6 / span 1; grid-row: 2 / span 2;',
    ])
    expect(stash.findAll('.spot').map((c) => c.attributes('style'))).toEqual([
      'grid-column: 1 / span 2; grid-row: 1 / span 3;',
    ])
  })

  it('draws each potion in its place with its image, without counting it nor hatching its cell', () => {
    const potion = (id: string, location: string, x: number, y: number, code: string) => ({
      ...rec(id, location, x, y, code),
      item: { ...rec(id, location, x, y, code).item, name: `Potion ${id}`, category: 'poti' },
    })
    const potions = [potion('p1', 'inventory', 1, 2, 'hp5'), potion('p2', 'stash', 3, 4, 'elx')]
    const w = layout({
      items: [rec('i', 'inventory', 0)],
      hiddenItems: potions,
      hidden: [
        { location: 'inventory', x: 1, y: 2, width: 1, height: 1 },
        { location: 'stash', x: 3, y: 4, width: 1, height: 1 },
        // hidden cell without a served potion: stays hatched
        { location: 'stash', x: 7, y: 7, width: 1, height: 1 },
      ],
    })
    expect(titles(w)).toEqual(['Equipment (0)', 'Inventory (1)', 'Personal stash (0)'])
    const [inv, stash] = w.findAll('section.grid-block').slice(1)
    const p1 = inv.findAll('.tile')[1]
    expect([p1.attributes('title'), p1.attributes('style')]).toEqual([
      'Potion p1',
      'grid-column: 2 / span 1; grid-row: 3 / span 1;',
    ])
    expect(p1.get('img').attributes('src')).toMatch(/\/bases\/superhealing\.png$/)
    // elixir without an image: the pictogram of the potions
    const p2 = stash.get('.tile')
    expect(p2.attributes('title')).toBe('Potion p2')
    expect(p2.find('img').exists()).toBe(false)
    expect(p2.findAll('svg path')).toHaveLength(2)
    expect(inv.findAll('.hidden-cell')).toHaveLength(0)
    expect(stash.findAll('.hidden-cell').map((c) => c.attributes('style'))).toEqual([
      'grid-column: 8 / span 1; grid-row: 8 / span 1;',
    ])
  })

  it('draws an equipped hidden item (quiver) on the doll, in its weapon set, without counting it', async () => {
    const quiver = (id: string, slot: number) => ({
      ...rec(id, 'equipped', slot, 0, 'aqv'),
      item: { ...rec(id, 'equipped', slot, 0, 'aqv').item, name: `Carquois ${id}`, category: 'misc' },
    })
    const w = layout({
      items: [rec('e', 'equipped', 4)],
      hiddenItems: [quiver('q1', 5), quiver('q2', 12)],
      unusable: [['q1'], []],
    })
    const doll = () => w.findAll('section.grid-block')[0]
    expect(doll().get('.panel-title').text()).toMatch(/^Equipment \(1\)/)
    expect(doll().findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet e', 'Carquois q1'])
    expect(doll().findAll('.tile.unusable').map((b) => b.attributes('title'))).toEqual(['Carquois q1'])
    await doll().findAll('.swap button')[1].trigger('click')
    expect(doll().findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Carquois q2'])
    await doll().findAll('.tile')[0].trigger('click')
    expect(w.emitted('select')![0][0]).toMatchObject({ id: 'q2' })
  })

  it('marks the selected item and emits the clicked item, whatever its grid', async () => {
    const items = [rec('e', 'equipped', 1), rec('m', 'mercenary', 1), rec('i', 'inventory', 0), rec('s', 'stash', 0)]
    const w = layout({ items, selectedId: 'm' })
    const tiles = w.findAll('.tile')
    expect(tiles.map((b) => [b.attributes('title'), b.classes('sel')])).toEqual([
      ['Objet e', false],
      ['Objet m', true],
      ['Objet i', false],
      ['Objet s', false],
    ])
    for (const b of tiles) await b.trigger('click')
    expect(w.emitted('select')).toEqual([[items[0]], [items[1]], [items[2]], [items[3]]])
  })
})

describe('frame of the grids', () => {
  it('gives a grid its title alone, without the frame of a window nor the border of a panel', () => {
    const w = layout({ hasMercenary: true, items: [BOX] })
    expect(w.findAll('section')).toHaveLength(5)
    expect(w.find('.panel, .window').exists()).toBe(false)
    for (const s of w.findAll('section')) expect(s.element.firstElementChild!.className).toMatch(/^panel-title/)
  })
})

describe('a doll alone (blocks of the character and of the mercenary of the sheet)', () => {
  const dispatch = (el: Element, type: string) => el.dispatchEvent(new Event(type, { bubbles: true, cancelable: true }))
  const items = [
    rec('e', 'equipped', 1),
    rec('swap', 'equipped', 11),
    rec('m', 'mercenary', 1),
    rec('i', 'inventory', 0),
    BOX,
  ]

  it('shows only the equipment of the character, with its weapon sets', async () => {
    const w = layout({ items, part: 'equipment', hasMercenary: true })
    expect(columns(w)).toEqual([['Equipment (2)']])
    expect(w.findAll('.column').map((c) => c.attributes('style'))).toEqual([growing(8, 144, 272)])
    await w.findAll('.swap button')[1].trigger('click')
    expect(w.emitted('update:weaponSet')).toEqual([[1]])
  })

  it('shows only the equipment of the mercenary, under the title "Equipment"', () => {
    const w = layout({ items, part: 'mercenary', hasMercenary: true })
    expect(columns(w)).toEqual([['Equipment (1)']])
    expect(w.findAll('.column').map((c) => c.attributes('style'))).toEqual([growing(6, 108, 204)])
    expect(w.findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet m'])
  })

  it('shows nothing for the mercenary without a mercenary nor an item of a mercenary', () => {
    const w = layout({ items: [rec('e', 'equipped', 1)], part: 'mercenary' })
    expect(w.findAll('.column')).toHaveLength(0)
  })

  it('emits the selection, the drag, the hovering and the drop of each doll as before', async () => {
    const own = layout({ items, part: 'equipment', movable: true, selectedId: 'e' })
    const merc = layout({ items, part: 'mercenary', movable: true, hasMercenary: true })
    for (const w of [own, merc]) {
      const tile = w.get('.tile')
      await tile.trigger('click')
      await tile.trigger('mouseenter')
      await tile.trigger('dragstart', { dataTransfer: new DataTransfer() })
      dispatch(w.findAll('.slot')[0].element, 'drop')
    }
    expect(own.get('.tile').classes('sel')).toBe(true)
    for (const [w, r] of [
      [own, items[0]],
      [merc, items[2]],
    ] as const) {
      expect(w.emitted('select')).toEqual([[r]])
      expect(w.emitted('hover')).toEqual([[r]])
      expect(w.emitted('drag')).toEqual([[r]])
    }
    expect(own.emitted('drop')).toEqual([[{ place: 'equipped', slot: 4 }]])
    expect(merc.emitted('drop')).toEqual([[{ place: 'mercenary', slot: 4 }]])
  })
})

describe('unusable items (requirements not met, red background of the game)', () => {
  const items = [
    rec('e', 'equipped', 1),
    rec('main', 'equipped', 4),
    rec('swap', 'equipped', 11),
    rec('c', 'inventory', 0),
    rec('s', 'stash', 0),
    rec('m', 'mercenary', 1),
  ]
  /** titles of the tiles marked unusable */
  const marked = (w: ReturnType<typeof layout>) => w.findAll('.tile.unusable').map((b) => b.attributes('title'))

  it('marks those of the weapon set shown, charms of the inventory included, and follows the I / II switch', async () => {
    const w = layout({ items, hasMercenary: true, unusable: [['e', 'c'], ['swap']] })
    expect(marked(w)).toEqual(['Objet e', 'Objet c'])
    await w.findAll('.swap button')[1].trigger('click')
    expect(marked(w)).toEqual(['Objet swap'])
  })

  it('marks those of the mercenary on its doll, alone or in the whole view', () => {
    const props = { items, hasMercenary: true, mercenaryUnusable: ['m'] }
    expect(marked(layout(props))).toEqual(['Objet m'])
    expect(marked(layout({ ...props, part: 'mercenary' }))).toEqual(['Objet m'])
  })

  it('marks nothing without a list or with empty lists', () => {
    expect(marked(layout({ items, hasMercenary: true }))).toEqual([])
    expect(marked(layout({ items, hasMercenary: true, unusable: [[], []], mercenaryUnusable: [] }))).toEqual([])
  })
})

describe('filter of the tiles', () => {
  const named = (id: string, location: string, x: number, properties: string[] = []) => {
    const r = rec(id, location, x)
    return { ...r, item: { ...r.item, baseName: 'Base', properties } } as ItemRecord
  }
  const items = [
    named('helm', 'equipped', 1),
    named('spear', 'mercenary', 4, ['+1 to Prayer']),
    named('charm', 'inventory', 0),
    named('ring', 'stash', 0, ['+1 to Prayer']),
  ]
  const hiddenItems = [named('tome', 'inventory', 5)]
  const dimmed = (filter?: string) =>
    layout({ items, hiddenItems, filter })
      .findAll('.tile.dimmed')
      .map((b) => b.attributes('title'))

  it('dims, on every doll and every grid, the items that do not match, hidden ones included', () => {
    expect(dimmed('prayer')).toEqual(['Objet helm', 'Objet charm', 'Objet tome'])
    expect(dimmed('nothing')).toHaveLength(5)
  })

  it('also filters a doll alone, which receives no hidden item', () => {
    const w = layout({ items, part: 'mercenary', filter: 'helm' })
    expect(w.findAll('.tile').map((b) => [b.attributes('title'), b.classes('dimmed')])).toEqual([['Objet spear', true]])
  })

  it('dims nothing without a text', () => {
    expect(dimmed()).toEqual([])
    expect(dimmed('  ')).toEqual([])
  })
})

describe('Horadric Cube', () => {
  it('shows the cube, 3 × 4 cells, with its items and its hidden cells, when the character owns one', () => {
    const items = [rec('c', 'cube', 2, 3), rec('i', 'inventory', 0), BOX]
    const hidden = [{ location: 'cube', x: 0, y: 1, width: 1, height: 1 }]
    const w = layout({ items, hidden })
    expect(columns(w)).toEqual([['Equipment (0)'], ['Inventory (2)', 'Horadric Cube (1)'], ['Personal stash (0)']])
    const cube = w.findAll('section.grid-block')[2]
    // same size of cell as the inventory: 3 columns out of its 10
    expect(cube.attributes('style')).toBe('width: calc(100% * 3 / 10);')
    expect(cube.get('.grid.cells').attributes('style')).toBe('--cols: 3; --rows: 4;')
    expect(cube.findAll('.tile').map((b) => [b.attributes('title'), b.attributes('style')])).toEqual([
      ['Objet c', 'grid-column: 3 / span 1; grid-row: 4 / span 1;'],
    ])
    expect(cube.findAll('.hidden-cell')).toHaveLength(1)
  })

  it('also shows the cube kept in the personal stash', () => {
    const w = layout({ items: [rec('box', 'stash', 0, 0, 'box')] })
    expect(columns(w)).toEqual([['Equipment (0)'], ['Inventory (0)', 'Horadric Cube (0)'], ['Personal stash (1)']])
  })

  it('shows no cube when the character owns none', () => {
    const w = layout({ items: [rec('c', 'cube', 0), rec('i', 'inventory', 0)], movable: true })
    expect(titles(w)).toEqual(['Equipment (0)', 'Inventory (1)', 'Personal stash (0)'])
  })

  it('never shows a cube for a mule, with drag and drop (nor equipment) as on its sheet', () => {
    store.status = { language: 'en', muleRegex: '^Mule' } as Status
    expect(titles(layout({ name: 'MuleBox', items: [BOX] }))).toEqual([
      'Inventory (1)',
      'Personal stash (0)',
    ])
    expect(titles(layout({ name: 'MuleBox', items: [BOX], movable: true }))).toEqual([
      'Inventory (1)',
      'Personal stash (0)',
    ])
    expect(titles(layout({ name: 'Azula', items: [BOX] }))).toContain('Horadric Cube (0)')
  })

  it('on the sheet (Overview), also places the mercenary under the equipment, the cube under the inventory', () => {
    const w = layout({ items: [BOX], hasMercenary: true })
    expect(columns(w)).toEqual([
      ['Equipment (0)', 'Mercenary (0)'],
      ['Inventory (1)', 'Horadric Cube (0)'],
      ['Personal stash (0)'],
    ])
    expect(w.findAll('.column').map((c) => c.attributes('style'))).toEqual([
      growing(8, 144, 272),
      growing(10, 180, 340),
      growing(10, 180, 340),
    ])
  })

  it('on the sheet, shows no doll for a mule, even with a mercenary', () => {
    store.status = { language: 'en', muleRegex: '^Mule' } as Status
    const w = layout({ name: 'MuleBox', items: [rec('e', 'equipped', 1), rec('m', 'mercenary', 1)], hasMercenary: true })
    expect(columns(w)).toEqual([['Inventory (0)'], ['Personal stash (0)']])
    expect(w.find('.doll').exists()).toBe(false)
  })
})

describe('drag and drop (Transfer tab)', () => {
  const dispatch = (el: Element, type: string) => el.dispatchEvent(new Event(type, { bubbles: true, cancelable: true }))

  it('without drag and drop, no tile can be dragged', () => {
    const w = layout({ items: [rec('e', 'equipped', 1), rec('i', 'inventory', 0), BOX] })
    expect(w.findAll('.tile').map((b) => b.attributes('draggable'))).toEqual(['false', 'false', 'false'])
    expect(w.find('.drop-cell').exists()).toBe(false)
  })

  it('has two columns: the mercenary under the equipment; the personal stash then the cube under the inventory', () => {
    const w = layout({ items: [BOX], movable: true, hasMercenary: true })
    expect(columns(w)).toEqual([
      ['Equipment (0)', 'Mercenary (0)'],
      ['Inventory (1)', 'Personal stash (0)', 'Horadric Cube (0)'],
    ])
  })

  it('hides the equipment of a mule but keeps its mercenary, where items can be dropped', () => {
    store.status = { language: 'en', muleRegex: '^Mule' } as Status
    const w = layout({ name: 'MuleBox', items: [rec('e', 'equipped', 1)], movable: true, hasMercenary: true })
    expect(columns(w)).toEqual([['Mercenary (0)'], ['Inventory (0)', 'Personal stash (0)']])
    dispatch(w.findAll('.slot')[1].element, 'drop')
    expect(w.emitted('drop')).toEqual([[{ place: 'mercenary', slot: 1 }]])
  })

  it('sends the item dragged in any grid', async () => {
    const items = [rec('e', 'equipped', 1), rec('m', 'mercenary', 1), rec('i', 'inventory', 0), BOX]
    const w = layout({ items: [...items, rec('s', 'stash', 0), rec('c', 'cube', 0)], movable: true })
    for (const b of w.findAll('.tile')) await b.trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(w.emitted('drag')).toEqual([...items, rec('s', 'stash', 0), rec('c', 'cube', 0)].map((r) => [r]))
  })

  it('sends the place of the drop: slot of the character or of the mercenary, cell of each grid', () => {
    const w = layout({ items: [BOX], movable: true, hasMercenary: true })
    const [doll, merc, inv, stash, cube] = w.findAll('section.grid-block')
    dispatch(doll.findAll('.slot')[0].element, 'drop')
    dispatch(merc.findAll('.slot')[1].element, 'drop')
    dispatch(inv.findAll('.drop-cell')[13].element, 'drop')
    dispatch(stash.findAll('.drop-cell')[99].element, 'drop')
    dispatch(cube.findAll('.drop-cell')[4].element, 'drop')
    expect(w.emitted('drop')).toEqual([
      [{ place: 'equipped', slot: 4 }],
      [{ place: 'mercenary', slot: 1 }],
      [{ place: 'inventory', cell: { x: 3, y: 1 } }],
      [{ place: 'stash', cell: { x: 9, y: 9 } }],
      [{ place: 'cube', cell: { x: 1, y: 1 } }],
    ])
  })

  it('sets the width of each column by the cell of its window, wrapped', () => {
    const w = layout({ items: [BOX], movable: true, hasMercenary: true })
    expect(w.findAll('.column').map((c) => c.attributes('style'))).toEqual([
      'flex-shrink: 0; flex-basis: calc(8 * var(--cell));',
      'flex-shrink: 0; flex-basis: calc(10 * var(--cell));',
    ])
    // equipment 8 cells, mercenary 6, inventory 10, personal stash 10, cube 3
    expect(w.findAll('section.grid-block').map((p) => p.attributes('style'))).toEqual([
      'width: calc(100% * 8 / 8);',
      'width: calc(100% * 6 / 8);',
      'width: calc(100% * 10 / 10);',
      'width: calc(100% * 10 / 10);',
      'width: calc(100% * 3 / 10);',
    ])
  })

  it('gives the mercenary with a full doll the width of the equipment', () => {
    const w = layout({ items: [rec('a', 'mercenary', 2)], movable: true })
    expect(columns(w)[0]).toEqual(['Equipment (0)', 'Mercenary (1)'])
    expect(w.findAll('section.grid-block')[1].attributes('style')).toBe(
      'width: calc(100% * 8 / 8);',
    )
  })

  it('sends the slot of the second weapon set when it is shown', async () => {
    const w = layout({ items: [rec('swap', 'equipped', 11)], movable: true })
    await w.findAll('.swap button')[1].trigger('click')
    dispatch(w.findAll('section.grid-block')[0].findAll('.slot')[0].element, 'drop')
    expect(w.emitted('drop')).toEqual([[{ place: 'equipped', slot: 11 }]])
  })

  it('sends the item hovered in any grid', async () => {
    const items = [rec('e', 'equipped', 1), rec('m', 'mercenary', 1), rec('i', 'inventory', 0), BOX]
    const all = [...items, rec('s', 'stash', 0), rec('c', 'cube', 0)]
    const w = layout({ items: all, movable: true })
    for (const b of w.findAll('.tile')) await b.trigger('mouseenter')
    expect(w.emitted('hover')).toEqual(all.map((r) => [r]))
  })
})

describe('refused drop (Transfer tab)', () => {
  /** titles of the panels that say "refused here" */
  const refusedAt = (w: ReturnType<typeof layout>) =>
    w.findAll('.panel-title').filter((p) => p.find('.refused-here').exists()).map(titleText)

  it('writes "refused here" next to the title of the place that refused the drop, and there only', async () => {
    const w = layout({ items: [rec('s', 'stash', 0)], hasMercenary: true, movable: true })
    expect(refusedAt(w)).toEqual([])
    const places = { equipped: 'Equipment (0)', mercenary: 'Mercenary (0)', stash: 'Personal stash (1)' }
    for (const [refusedAtPlace, title] of Object.entries(places)) {
      await w.setProps({ refusedAt: refusedAtPlace })
      expect(refusedAt(w)).toEqual([`${title} refused here`])
    }
    expect(w.get('.refused-here').classes()).toContain('error-text')
    store.status = { language: 'fr' } as Status
    await w.vm.$nextTick()
    expect(w.get('.refused-here').text()).toBe('refusé ici')
  })
})

describe('layout of a backup copy, read-only', () => {
  it('passes read-only to each doll and to each grid (no buffer mark, no favourite mark)', () => {
    const items = [rec('h', 'equipped', 1), rec('m', 'mercenary', 1), rec('i', 'inventory', 0), BOX]
    const props = (w: ReturnType<typeof layout>) =>
      [...w.findAllComponents({ name: 'EquipmentDoll' }), ...w.findAllComponents({ name: 'ItemGrid' })].map((c) =>
        c.props('readOnly'),
      )
    expect(props(layout({ items, readOnly: true }))).toEqual([true, true, true, true, true])
    expect(props(layout({ items }))).toEqual([false, false, false, false, false])
  })
})
