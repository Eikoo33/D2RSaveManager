import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, GridSize, ItemRecord, OccupiedCells, Status } from '../api'
import type { Spot } from '../freeSpace'
import { store } from '../store'
import CharacterLayout from './CharacterLayout.vue'

/** objet `id` à l'emplacement `location`, en (x, y) ; `code` : type de l'objet (`box` : cube horadrique) */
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
  readOnly?: boolean
  personalStashSize?: GridSize | null
}
/** coffre personnel de 10 × 10 (Expansion, Reign of the Warlock) sauf mention contraire */
const layout = (props: Props) =>
  mount(CharacterLayout, { props: { name: 'Azula', personalStashSize: { width: 10, height: 10 }, ...props } })

const titles = (w: ReturnType<typeof layout>) => w.findAll('.panel-title').map((p) => p.text())
/** titres des panneaux, colonne par colonne */
const columns = (w: ReturnType<typeof layout>) =>
  w.findAll('.column').map((c) => c.findAll('.panel-title').map((p) => p.text()))
/**
 * style attendu d'une colonne hors glisser-déposer : elle part du cadre du panneau (`--panel-frame`) et grandit de
 * `grow`, entre `min` et `max` px de cases plus le cadre
 */
const growing = (grow: number, min: number, max: number) =>
  `flex-grow: ${grow}; flex-basis: var(--panel-frame); min-width: calc(${min}px + var(--panel-frame)); ` +
  `max-width: calc(${max}px + var(--panel-frame));`
/** cube horadrique possédé, dans l'inventaire */
const BOX = rec('box', 'inventory', 9, 3, 'box')

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('disposition des objets du personnage', () => {
  it("montre l'équipement, l'inventaire et le coffre, chacun avec ses objets et sa largeur", () => {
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
    const panels = w.findAll('section.panel')
    expect(panels.map((p) => p.attributes('style'))).toEqual([
      'width: calc((100% - var(--panel-frame)) * 8 / 8 + var(--panel-frame));',
      'width: calc((100% - var(--panel-frame)) * 10 / 10 + var(--panel-frame));',
      'width: calc((100% - var(--panel-frame)) * 10 / 10 + var(--panel-frame));',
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
    expect(w.find('.swap').exists()).toBe(false)
    expect(w.find('.hidden-cell').exists()).toBe(false)
    expect(w.find('.spot').exists()).toBe(false)
  })

  it('dessine le coffre personnel à la taille du personnage : 6 × 4 en Classique', () => {
    const w = layout({ items: [rec('s', 'stash', 5, 3)], personalStashSize: { width: 6, height: 4 } })
    const stash = w.findAll('section.panel')[2]
    expect(stash.get('.panel-title').text()).toBe('Personal stash (1)')
    expect(stash.get('.grid.cells').attributes('style')).toBe('--cols: 6; --rows: 4;')
    expect(w.findAll('.column')[2].attributes('style')).toBe(growing(6, 108, 204))
  })

  it("sans taille connue du coffre personnel (fiche pas encore lue), ne le dessine pas", () => {
    const w = layout({ items: [], personalStashSize: null })
    expect(titles(w)).toEqual(['Equipment (0)', 'Inventory (0)'])
  })

  it('nomme les panneaux en français', () => {
    store.status = { language: 'fr' } as Status
    const w = layout({ items: [rec('m', 'mercenary', 1)] })
    expect(titles(w)).toEqual(['Équipement (0)', 'Mercenaire (1)', 'Inventaire (0)', 'Coffre personnel (0)'])
  })

  it('montre la poupée vide du mercenaire quand le personnage en a un', () => {
    const w = layout({ items: [], hasMercenary: true })
    expect(titles(w)).toEqual(['Equipment (0)', 'Mercenary (0)', 'Inventory (0)', 'Personal stash (0)'])
    const merc = w.findAll('section.panel')[1]
    // sous l'équipement : ses cases de la même taille, 6 colonnes sur les 8 de la poupée du personnage
    expect(merc.attributes('style')).toBe('width: calc((100% - var(--panel-frame)) * 6 / 8 + var(--panel-frame));')
    expect(merc.get('.grid.doll').attributes('style')).toBe('--cols: 6; --rows: 5;')
    expect(merc.findAll('.slot').map((s) => s.attributes('title'))).toEqual([
      'Right hand',
      'Head',
      'Body armor',
      'Left hand',
    ])
  })

  it("passe à la poupée complète quand un objet du mercenaire est hors de ses quatre emplacements", () => {
    const w = layout({ items: [rec('a', 'mercenary', 4), rec('b', 'mercenary', 2)] })
    const merc = w.findAll('section.panel')[1]
    expect(merc.attributes('style')).toBe('width: calc((100% - var(--panel-frame)) * 8 / 8 + var(--panel-frame));')
    expect(merc.get('.grid.doll').attributes('style')).toBe('--cols: 8; --rows: 7;')
    expect(merc.findAll('.slot')).toHaveLength(10)
    expect(merc.findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet a', 'Objet b'])
  })

  it("compte dans le titre de l'équipement les objets des deux jeux d'armes, quel que soit le jeu affiché", async () => {
    const w = layout({ items: [rec('main', 'equipped', 4), rec('swap', 'equipped', 11), rec('i', 'inventory', 0)] })
    const count = () => w.findAll('section.panel')[0].get('.panel-title .faint').text()
    expect(count()).toBe('(2)')
    await w.findAll('.swap button')[1].trigger('click')
    expect(count()).toBe('(2)')
  })

  it("affiche les jeux d'armes I et II quand une arme secondaire existe, et bascule au clic", async () => {
    const w = layout({ items: [rec('main', 'equipped', 4), rec('swap', 'equipped', 11)] })
    const buttons = w.findAll('.swap button')
    expect(buttons.map((b) => [b.text(), b.attributes('title'), b.classes('on')])).toEqual([
      ['I', 'Weapon set I', true],
      ['II', 'Weapon set II', false],
    ])
    const doll = () => w.findAll('section.panel')[0]
    expect(doll().findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet main'])
    await buttons[1].trigger('click')
    expect(w.findAll('.swap button').map((b) => b.classes('on'))).toEqual([false, true])
    expect(doll().findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet swap'])
    await buttons[0].trigger('click')
    expect(doll().findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet main'])
  })

  it("annonce le jeu d'armes choisi au parent, qui peut aussi l'imposer", async () => {
    const w = layout({ items: [rec('main', 'equipped', 4), rec('swap', 'equipped', 11)] })
    await w.findAll('.swap button')[1].trigger('click')
    expect(w.emitted('update:weaponSet')).toEqual([[1]])
    const shown = layout({ items: [rec('main', 'equipped', 4), rec('swap', 'equipped', 11)], weaponSet: 1 })
    expect(shown.findAll('.swap button').map((b) => b.classes('on'))).toEqual([false, true])
  })

  it("propose aussi les jeux d'armes pour un bouclier secondaire, en français", () => {
    store.status = { language: 'fr' } as Status
    const w = layout({ items: [rec('bouclier', 'equipped', 12)] })
    expect(w.findAll('.swap button').map((b) => b.attributes('title'))).toEqual(["Jeu d'armes I", "Jeu d'armes II"])
  })

  it('hachure les cases cachées et surligne les emplacements libres de chaque grille', () => {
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
    const [inv, stash] = w.findAll('section.panel').slice(1)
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

  it("dessine chaque potion à sa place avec son image, sans la compter ni hachurer sa case", () => {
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
        // case cachée sans potion servie : reste hachurée
        { location: 'stash', x: 7, y: 7, width: 1, height: 1 },
      ],
    })
    expect(titles(w)).toEqual(['Equipment (0)', 'Inventory (1)', 'Personal stash (0)'])
    const [inv, stash] = w.findAll('section.panel').slice(1)
    const p1 = inv.findAll('.tile')[1]
    expect([p1.attributes('title'), p1.attributes('style')]).toEqual([
      'Potion p1',
      'grid-column: 2 / span 1; grid-row: 3 / span 1;',
    ])
    expect(p1.get('img').attributes('src')).toMatch(/\/bases\/superhealing\.png$/)
    // élixir sans image : le pictogramme des potions
    const p2 = stash.get('.tile')
    expect(p2.attributes('title')).toBe('Potion p2')
    expect(p2.find('img').exists()).toBe(false)
    expect(p2.findAll('svg path')).toHaveLength(2)
    expect(inv.findAll('.hidden-cell')).toHaveLength(0)
    expect(stash.findAll('.hidden-cell').map((c) => c.attributes('style'))).toEqual([
      'grid-column: 8 / span 1; grid-row: 8 / span 1;',
    ])
  })

  it("dessine un objet caché équipé (carquois) sur la poupée, dans son jeu d'armes, sans le compter", async () => {
    const quiver = (id: string, slot: number) => ({
      ...rec(id, 'equipped', slot, 0, 'aqv'),
      item: { ...rec(id, 'equipped', slot, 0, 'aqv').item, name: `Carquois ${id}`, category: 'misc' },
    })
    const w = layout({
      items: [rec('e', 'equipped', 4)],
      hiddenItems: [quiver('q1', 5), quiver('q2', 12)],
      unusable: [['q1'], []],
    })
    const doll = () => w.findAll('section.panel')[0]
    expect(doll().get('.panel-title').text()).toMatch(/^Equipment \(1\)/)
    expect(doll().findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet e', 'Carquois q1'])
    expect(doll().findAll('.tile.unusable').map((b) => b.attributes('title'))).toEqual(['Carquois q1'])
    // le carquois du jeu d'armes II rend le choix du jeu d'armes visible
    await doll().findAll('.swap button')[1].trigger('click')
    expect(doll().findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Carquois q2'])
    await doll().findAll('.tile')[0].trigger('click')
    expect(w.emitted('select')![0][0]).toMatchObject({ id: 'q2' })
  })

  it("marque l'objet sélectionné et émet l'objet cliqué, quel que soit son panneau", async () => {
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

describe('une poupée seule (blocs du personnage et du mercenaire de la fiche)', () => {
  const dispatch = (el: Element, type: string) => el.dispatchEvent(new Event(type, { bubbles: true, cancelable: true }))
  const items = [
    rec('e', 'equipped', 1),
    rec('swap', 'equipped', 11),
    rec('m', 'mercenary', 1),
    rec('i', 'inventory', 0),
    BOX,
  ]

  it("ne montre que l'équipement du personnage, avec ses jeux d'armes", async () => {
    const w = layout({ items, part: 'equipment', hasMercenary: true })
    // titre suivi des boutons I et II
    expect(columns(w)).toEqual([['Equipment (2)III']])
    expect(w.findAll('.column').map((c) => c.attributes('style'))).toEqual([growing(8, 144, 272)])
    await w.findAll('.swap button')[1].trigger('click')
    expect(w.emitted('update:weaponSet')).toEqual([[1]])
  })

  it("ne montre que l'équipement du mercenaire, sous le titre « Equipment »", () => {
    const w = layout({ items, part: 'mercenary', hasMercenary: true })
    expect(columns(w)).toEqual([['Equipment (1)']])
    expect(w.findAll('.column').map((c) => c.attributes('style'))).toEqual([growing(6, 108, 204)])
    expect(w.findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Objet m'])
  })

  it('ne montre rien pour le mercenaire sans mercenaire ni objet de mercenaire', () => {
    const w = layout({ items: [rec('e', 'equipped', 1)], part: 'mercenary' })
    expect(w.findAll('.column')).toHaveLength(0)
  })

  it('émet la sélection, la saisie, le survol et le dépôt de chaque poupée comme avant', async () => {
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

describe('objets inutilisables (conditions non remplies, fond rouge du jeu)', () => {
  const items = [
    rec('e', 'equipped', 1),
    rec('main', 'equipped', 4),
    rec('swap', 'equipped', 11),
    rec('c', 'inventory', 0),
    rec('s', 'stash', 0),
    rec('m', 'mercenary', 1),
  ]
  /** titres des tuiles marquées inutilisables */
  const marked = (w: ReturnType<typeof layout>) => w.findAll('.tile.unusable').map((b) => b.attributes('title'))

  it("marque ceux du jeu d'armes affiché, charmes de l'inventaire compris, et suit la bascule I / II", async () => {
    const w = layout({ items, hasMercenary: true, unusable: [['e', 'c'], ['swap']] })
    expect(marked(w)).toEqual(['Objet e', 'Objet c'])
    await w.findAll('.swap button')[1].trigger('click')
    expect(marked(w)).toEqual(['Objet swap'])
  })

  it('marque ceux du mercenaire sur sa poupée, seule ou dans la vue entière', () => {
    const props = { items, hasMercenary: true, mercenaryUnusable: ['m'] }
    expect(marked(layout(props))).toEqual(['Objet m'])
    expect(marked(layout({ ...props, part: 'mercenary' }))).toEqual(['Objet m'])
  })

  it('ne marque rien sans liste ou avec des listes vides', () => {
    expect(marked(layout({ items, hasMercenary: true }))).toEqual([])
    expect(marked(layout({ items, hasMercenary: true, unusable: [[], []], mercenaryUnusable: [] }))).toEqual([])
  })
})

describe('cube horadrique, sous l’inventaire', () => {
  it('montre le cube, 3 × 4 cases, avec ses objets et ses cases cachées, quand le personnage en possède un', () => {
    const items = [rec('c', 'cube', 2, 3), rec('i', 'inventory', 0), BOX]
    const hidden = [{ location: 'cube', x: 0, y: 1, width: 1, height: 1 }]
    const w = layout({ items, hidden })
    expect(columns(w)).toEqual([['Equipment (0)'], ['Inventory (2)', 'Horadric Cube (1)'], ['Personal stash (0)']])
    const cube = w.findAll('section.panel')[2]
    // même taille de case que l'inventaire : 3 colonnes sur 10 de son contenu, hors cadre du panneau
    expect(cube.attributes('style')).toBe('width: calc((100% - var(--panel-frame)) * 3 / 10 + var(--panel-frame));')
    expect(cube.get('.grid.cells').attributes('style')).toBe('--cols: 3; --rows: 4;')
    expect(cube.findAll('.tile').map((b) => [b.attributes('title'), b.attributes('style')])).toEqual([
      ['Objet c', 'grid-column: 3 / span 1; grid-row: 4 / span 1;'],
    ])
    expect(cube.findAll('.hidden-cell')).toHaveLength(1)
  })

  it('montre aussi le cube rangé dans le coffre personnel', () => {
    const w = layout({ items: [rec('box', 'stash', 0, 0, 'box')] })
    expect(columns(w)).toEqual([['Equipment (0)'], ['Inventory (0)', 'Horadric Cube (0)'], ['Personal stash (1)']])
  })

  it("ne montre pas de cube quand le personnage n'en possède pas", () => {
    const w = layout({ items: [rec('c', 'cube', 0), rec('i', 'inventory', 0)], movable: true })
    expect(titles(w)).toEqual(['Equipment (0)', 'Inventory (1)', 'Personal stash (0)'])
  })

  it("ne montre jamais de cube pour une mule, en glisser-déposer (ni équipement) comme sur sa fiche", () => {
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

  it('sur la fiche (Vue globale), place aussi le mercenaire sous l’équipement, le cube sous l’inventaire', () => {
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

  it('sur la fiche, ne montre aucune poupée pour une mule, même avec un mercenaire', () => {
    store.status = { language: 'en', muleRegex: '^Mule' } as Status
    const w = layout({ name: 'MuleBox', items: [rec('e', 'equipped', 1), rec('m', 'mercenary', 1)], hasMercenary: true })
    expect(columns(w)).toEqual([['Inventory (0)'], ['Personal stash (0)']])
    expect(w.find('.doll').exists()).toBe(false)
  })
})

describe('glisser-déposer (onglet Transfert)', () => {
  const dispatch = (el: Element, type: string) => el.dispatchEvent(new Event(type, { bubbles: true, cancelable: true }))

  it("sans glisser-déposer, aucune tuile n'est déplaçable", () => {
    const w = layout({ items: [rec('e', 'equipped', 1), rec('i', 'inventory', 0), BOX] })
    expect(w.findAll('.tile').map((b) => b.attributes('draggable'))).toEqual(['false', 'false', 'false'])
    expect(w.find('.drop-cell').exists()).toBe(false)
  })

  it('place le mercenaire sous l’équipement et le cube sous l’inventaire, le coffre personnel à côté', () => {
    const w = layout({ items: [BOX], movable: true, hasMercenary: true })
    expect(columns(w)).toEqual([
      ['Equipment (0)', 'Mercenary (0)'],
      ['Inventory (1)', 'Horadric Cube (0)'],
      ['Personal stash (0)'],
    ])
  })

  it("masque l'équipement d'une mule mais garde son mercenaire, où déposer", () => {
    store.status = { language: 'en', muleRegex: '^Mule' } as Status
    const w = layout({ name: 'MuleBox', items: [rec('e', 'equipped', 1)], movable: true, hasMercenary: true })
    expect(columns(w)).toEqual([['Mercenary (0)'], ['Inventory (0)'], ['Personal stash (0)']])
    dispatch(w.findAll('.slot')[1].element, 'drop')
    expect(w.emitted('drop')).toEqual([[{ place: 'mercenary', slot: 1 }]])
  })

  it("envoie l'objet saisi dans n'importe quel panneau", async () => {
    const items = [rec('e', 'equipped', 1), rec('m', 'mercenary', 1), rec('i', 'inventory', 0), BOX]
    const w = layout({ items: [...items, rec('c', 'cube', 0), rec('s', 'stash', 0)], movable: true })
    for (const b of w.findAll('.tile')) await b.trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(w.emitted('drag')).toEqual([...items, rec('c', 'cube', 0), rec('s', 'stash', 0)].map((r) => [r]))
  })

  it('envoie la place du dépôt : emplacement du personnage ou du mercenaire, case de chaque grille', () => {
    const w = layout({ items: [BOX], movable: true, hasMercenary: true })
    const [doll, merc, inv, cube, stash] = w.findAll('section.panel')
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

  it('fixe la largeur de chaque colonne et de chaque panneau : cases de 34 px, passage à la ligne', () => {
    const w = layout({ items: [BOX], movable: true, hasMercenary: true })
    expect(w.findAll('.column').map((c) => c.attributes('style'))).toEqual([
      'flex-shrink: 0; flex-basis: calc(272px + var(--panel-frame));',
      'flex-shrink: 0; flex-basis: calc(340px + var(--panel-frame));',
      'flex-shrink: 0; flex-basis: calc(340px + var(--panel-frame));',
    ])
    // contenu (hors cadre) : équipement 272 px, mercenaire 204, inventaire 340, cube 102, coffre personnel 340
    expect(w.findAll('section.panel').map((p) => p.attributes('style'))).toEqual([
      'width: calc((100% - var(--panel-frame)) * 8 / 8 + var(--panel-frame));',
      'width: calc((100% - var(--panel-frame)) * 6 / 8 + var(--panel-frame));',
      'width: calc((100% - var(--panel-frame)) * 10 / 10 + var(--panel-frame));',
      'width: calc((100% - var(--panel-frame)) * 3 / 10 + var(--panel-frame));',
      'width: calc((100% - var(--panel-frame)) * 10 / 10 + var(--panel-frame));',
    ])
  })

  it('donne au mercenaire en poupée complète la largeur de l’équipement', () => {
    const w = layout({ items: [rec('a', 'mercenary', 2)], movable: true })
    expect(columns(w)[0]).toEqual(['Equipment (0)', 'Mercenary (1)'])
    expect(w.findAll('section.panel')[1].attributes('style')).toBe(
      'width: calc((100% - var(--panel-frame)) * 8 / 8 + var(--panel-frame));',
    )
  })

  it("envoie l'emplacement du second jeu d'armes quand il est affiché", async () => {
    const w = layout({ items: [rec('swap', 'equipped', 11)], movable: true })
    await w.findAll('.swap button')[1].trigger('click')
    dispatch(w.findAll('section.panel')[0].findAll('.slot')[0].element, 'drop')
    expect(w.emitted('drop')).toEqual([[{ place: 'equipped', slot: 11 }]])
  })

  it("envoie l'objet survolé dans n'importe quel panneau", async () => {
    const items = [rec('e', 'equipped', 1), rec('m', 'mercenary', 1), rec('i', 'inventory', 0), BOX]
    const all = [...items, rec('c', 'cube', 0), rec('s', 'stash', 0)]
    const w = layout({ items: all, movable: true })
    for (const b of w.findAll('.tile')) await b.trigger('mouseenter')
    expect(w.emitted('hover')).toEqual(all.map((r) => [r]))
  })
})

describe("disposition d'une copie de sauvegarde, en lecture seule", () => {
  it('passe la lecture seule à chaque poupée et à chaque grille (ni marque du tampon ni marque des favoris)', () => {
    const items = [rec('h', 'equipped', 1), rec('m', 'mercenary', 1), rec('i', 'inventory', 0), BOX]
    const props = (w: ReturnType<typeof layout>) =>
      [...w.findAllComponents({ name: 'EquipmentDoll' }), ...w.findAllComponents({ name: 'ItemGrid' })].map((c) =>
        c.props('readOnly'),
      )
    expect(props(layout({ items, readOnly: true }))).toEqual([true, true, true, true, true])
    expect(props(layout({ items }))).toEqual([false, false, false, false, false])
  })
})
