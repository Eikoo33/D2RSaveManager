/** @module-tag component */
import { mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import type { BufferedItem, DescribedItem, FavouriteList, ItemRecord, Status } from '../../../api'
import { favourites } from '../../../favourites'
import { moveBuffer } from '../../../moveBuffer'
import { endItemDrag } from '../../../itemDrag'
import { itemTypeIcon } from '../../../itemTypeIcons'
import { store } from '../../../store'
import { clearPicks, togglePick } from '../../../selection'
import { MERC_COLS, MERC_ROWS, MERC_SLOTS, SLOTS as CHARACTER_SLOTS } from '../../../dollSlots'
import EquipmentDoll, { type DollSlot } from './EquipmentDoll.vue'
import ItemGrid from './ItemGrid.vue'

/** item equipped in the slot `x` of the game; by default an axe, which goes in the hands (4, 5, 11, 12) */
function equipped(id: string, x: number, over: Partial<DescribedItem> = {}): ItemRecord {
  const item = {
    name: `Item ${id}`,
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
  extra: {
    weaponSet?: number
    selectedId?: string
    arriving?: string[]
    unusable?: string[]
    dimmed?: string[]
    readOnly?: boolean
    exchanged?: boolean
  } = {},
) =>
  mount(EquipmentDoll, { props: { items, slots: SLOTS, cols: 8, rows: 7, ...extra } })

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('equipment doll', () => {
  it('draws each slot at its place, an empty one with its name as tooltip', () => {
    const w = doll([])
    expect(w.get('.grid.doll').attributes('style')).toBe('--cols: 8; --rows: 7;')
    expect(w.findAll('.slot').map((s) => [s.attributes('style'), s.attributes('title')])).toEqual([
      ['grid-column: 4 / span 2; grid-row: 1 / span 2;', 'Head'],
      ['grid-column: 1 / span 2; grid-row: 2 / span 4;', 'Right hand'],
      ['grid-column: 6 / span 1; grid-row: 2 / span 1;', 'Amulet'],
    ])
    expect(w.find('button').exists()).toBe(false)
  })

  it('names the empty slots in French', () => {
    store.status = { language: 'fr' } as Status
    expect(doll([]).findAll('.slot').map((s) => s.attributes('title'))).toEqual(['Tête', 'Main droite', 'Amulette'])
  })

  it('shows the equipped item with its name, quality and image, and selects it on click', async () => {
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
    expect(tile.attributes('title')).toBe('Item h')
    expect(tile.classes()).toEqual(['tile', 'q-set', 'sel', 'eth'])
    // inventory size equal to the slot: the whole room
    expect(tile.attributes('style')).toBe('width: 100%; height: 100%;')
    expect(tile.find('img').exists()).toBe(false)
    const helmIcon = itemTypeIcon('zzz', 'helm')
    const paths = tile.findAll('svg path').map((p) => p.attributes('d'))
    expect(paths).toEqual(helmIcon.kind === 'svg' ? helmIcon.paths : [])
    await tile.trigger('click')
    expect(w.emitted('select')).toEqual([[helm]])
  })

  it('keeps the inventory size of a weapon smaller than the hand slot, centred', () => {
    const w = doll([equipped('a', 4)])
    const tile = w.findAll('.slot')[1].get('button.tile')
    expect(tile.classes()).toEqual(['tile', 'q-unique'])
    expect(tile.attributes('style')).toBe(
      'width: calc((100% - 3px) / 2 * 1 + 0px); height: calc((100% - 9px) / 4 * 3 + 6px);',
    )
    expect(tile.get('img').attributes('src')).toMatch(/\/bases\/handaxe\.png$/)
  })

  it('fills the slot for an item of unknown size or too large', () => {
    const amulet = equipped('n', 2, { invWidth: null, invHeight: 5 })
    const tile = doll([amulet]).findAll('.slot')[2].get('button.tile')
    expect(tile.attributes('style')).toBe('width: 100%; height: 100%;')
  })

  it('shows the weapons of the chosen weapon set; a slot without a second set keeps its item', () => {
    const items = [equipped('a', 4), equipped('b', 11, { runeword: true }), equipped('h', 1)]
    const titles = (ws?: number) =>
      doll(items, ws === undefined ? {} : { weaponSet: ws })
        .findAll('button.tile')
        .map((b) => b.attributes('title'))
    expect(titles()).toEqual(['Item h', 'Item a'])
    expect(titles(0)).toEqual(['Item h', 'Item a'])
    expect(titles(1)).toEqual(['Item h', 'Item b'])
    expect(doll(items, { weaponSet: 1 }).findAll('button.tile')[1].classes()).toContain('q-runeword')
  })
})

describe('items picked for a move, on the doll', () => {
  afterEach(clearPicks)

  it('marks the picked equipped item, and only it', async () => {
    const head = equipped('h', 1)
    const weapon = equipped('a', 4)
    const w = doll([head, weapon])
    expect(w.findAll('.tile.picked')).toHaveLength(0)

    togglePick({ ...head, ownerId: '/Azula' })
    await w.vm.$nextTick()

    expect(w.findAll('.tile.picked').map((t) => t.attributes('title'))).toEqual(['Item h'])
  })

  it('ticks the picked item in its bottom left corner, and tells it apart from the item shown', () => {
    const head = equipped('h', 1)
    togglePick({ ...head, ownerId: '/Azula' })
    const w = doll([head, equipped('a', 4)], { selectedId: 'a' })
    const tiles = w.findAll('.tile')
    expect(tiles.map((t) => [t.attributes('aria-pressed'), t.attributes('aria-current')])).toEqual([
      ['true', undefined],
      ['false', 'true'],
    ])
    expect(tiles.map((t) => t.find('.pick-mark').exists())).toEqual([true, false])
    expect(w.get('.pick-mark').classes()).toEqual(expect.arrayContaining(['corner', 'corner-left', 'corner-bottom']))
  })

  it('shows no pick on a read-only doll (backup copy), whose items have the ids of the live ones', () => {
    const head = equipped('h', 1)
    togglePick({ ...head, ownerId: '/Azula' })
    const w = doll([head], { readOnly: true })
    expect(w.find('.pick-mark').exists()).toBe(false)
    expect(w.get('.tile').classes()).not.toContain('picked')
    expect(w.get('.tile').attributes('aria-pressed')).toBe('false')
  })
})

describe('drag and drop on the doll (Transfer tab)', () => {
  const dispatch = (el: Element, type: string) => {
    const e = new Event(type, { bubbles: true, cancelable: true })
    el.dispatchEvent(e)
    return e
  }

  it('has no draggable item and refuses the hovering of its slots without drag and drop', () => {
    const w = doll([equipped('h', 1)])
    expect(w.get('button.tile').attributes('draggable')).toBe('false')
    expect(dispatch(w.findAll('.slot')[1].element, 'dragover').defaultPrevented).toBe(false)
  })

  it('makes the equipped item draggable and sends the item held, its id in the data of the drag', async () => {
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

  it('accepts the hovering of a slot, even a taken one, and sends the number of the slot of the drop', () => {
    const w = mount(EquipmentDoll, {
      props: { items: [equipped('h', 1)], slots: SLOTS, cols: 8, rows: 7, movable: true },
    })
    const [head, rhand] = w.findAll('.slot')
    expect(dispatch(head.element, 'dragover').defaultPrevented).toBe(true)
    // dropped on the item that takes it: the event bubbles up to the slot
    expect(dispatch(head.get('button.tile').element, 'drop').defaultPrevented).toBe(true)
    dispatch(rhand.element, 'drop')
    expect(w.emitted('drop')).toEqual([[1], [4]])
  })

  it('sends the slot of the weapon set shown', () => {
    const w = mount(EquipmentDoll, {
      props: { items: [], slots: SLOTS, cols: 8, rows: 7, weaponSet: 1, movable: true },
    })
    dispatch(w.findAll('.slot')[1].element, 'drop')
    dispatch(w.findAll('.slot')[2].element, 'drop')
    expect(w.emitted('drop')).toEqual([[11], [2]])
  })

  it('sends the hovered equipped item', async () => {
    const helm = equipped('h', 1)
    const w = mount(EquipmentDoll, { props: { items: [helm], slots: SLOTS, cols: 8, rows: 7, movable: true } })
    await w.get('button.tile').trigger('mouseenter')
    expect(w.emitted('hover')).toEqual([[helm]])
  })
})

describe('items of the buffer, on the doll', () => {
  afterEach(() => (moveBuffer.entries = []))

  it('marks the equipped item that is in the buffer with a small icon, and only it', async () => {
    const w = doll([equipped('h', 1), equipped('a', 4)])
    expect(w.findAll('.tile .buffer-mark')).toHaveLength(0)

    moveBuffer.entries = [{ reference: 'ref-h', name: 'Item h', itemId: 'h' } as BufferedItem]
    await w.vm.$nextTick()

    const marked = w.findAll('button.tile').filter((t) => t.find('.buffer-mark').exists())
    expect(marked.map((t) => t.attributes('title'))).toEqual(['Item h'])
    expect(marked[0].get('.buffer-mark').attributes('title')).toBe('In the buffer')
  })
})

describe('items of the favourite lists, on the doll', () => {
  afterEach(() => {
    favourites.lists = []
    moveBuffer.entries = []
  })
  const runes = { name: 'Runes', entries: [{ id: 'gh', copies: [{ id: 'h' }] }] } as FavouriteList

  it('marks the equipped item of a list with a gold ★ in its bottom right corner, and only it', async () => {
    const w = doll([equipped('h', 1), equipped('a', 4)])
    expect(w.findAll('.tile .favourite-mark')).toHaveLength(0)

    favourites.lists = [runes]
    await w.vm.$nextTick()

    const marked = w.findAll('button.tile').filter((t) => t.find('.favourite-mark').exists())
    expect(marked.map((t) => t.attributes('title'))).toEqual(['Item h'])
    expect(marked[0].get('.favourite-mark').attributes('title')).toBe('In: Runes')
    expect(marked[0].get('.favourite-mark').classes()).toContain('corner-bottom')
  })

  it('marks neither the favourites nor the buffer when read only (backup copy)', () => {
    favourites.lists = [runes]
    moveBuffer.entries = [{ reference: 'ref-h', name: 'Item h', itemId: 'h' } as BufferedItem]
    const w = doll([equipped('h', 1)], { readOnly: true })
    expect(w.find('.tile .favourite-mark').exists()).toBe(false)
    expect(w.find('.tile .buffer-mark').exists()).toBe(false)
  })
})

describe('duplicated game identifier, on the doll', () => {
  it('marks the equipped item whose identifier is duplicated with an orange ⧉, and only it', () => {
    const w = doll([{ ...equipped('h', 1), duplicateId: true }, equipped('a', 4)])
    const marked = w.findAll('button.tile').filter((t) => t.find('.duplicate-mark').exists())
    expect(marked.map((t) => t.attributes('title'))).toEqual(['Item h'])
    expect(marked[0].get('.duplicate-mark').classes()).toContain('corner-left')
  })
})

describe('arriving items, on the doll (preview of "Move to…")', () => {
  it('tells apart the arriving item in its slot, and only it', () => {
    const w = doll([equipped('h', 1), equipped('a', 4)], { arriving: ['a'] })
    expect(w.findAll('button.tile').map((b) => [b.attributes('title'), b.classes('arriving')])).toEqual([
      ['Item h', false],
      ['Item a', true],
    ])
  })

  it('tells no tile apart without an arriving item', () => {
    expect(doll([equipped('h', 1)]).find('.tile.arriving').exists()).toBe(false)
  })
})

describe('unusable items, on the doll (requirements not met, red background of the game)', () => {
  it('marks the unusable item in its slot, and only it, the selected one included', () => {
    const w = doll([equipped('h', 1), equipped('a', 4), equipped('n', 2)], { unusable: ['h', 'a'], selectedId: 'a' })
    expect(w.findAll('button.tile').map((b) => [b.attributes('title'), b.classes('unusable'), b.classes('sel')])).toEqual(
      [
        ['Item h', true, false],
        ['Item a', true, true],
        ['Item n', false, false],
      ],
    )
  })

  it('marks no tile without a list', () => {
    expect(doll([equipped('h', 1)]).find('.tile.unusable').exists()).toBe(false)
  })
})

describe('items dimmed by a filter, on the doll', () => {
  it('dims the items listed in their slot, and only them', () => {
    const w = doll([equipped('h', 1), equipped('n', 2)], { dimmed: ['n'] })
    expect(w.findAll('.tile.dimmed').map((b) => b.attributes('title'))).toEqual(['Item n'])
  })

  it('dims no item without a list', () => {
    expect(doll([equipped('h', 1)]).findAll('.tile.dimmed')).toHaveLength(0)
  })
})

describe('footprint of the dragged item, on the doll', () => {
  afterEach(endItemDrag)

  const HELM = equipped('h', 1, { invWidth: 2, invHeight: 2, equipSlots: [1] })
  const SWORD = equipped('s', 4)
  /** slots of the doll where to drag: those of the other tests, and the left hand */
  const DROP_SLOTS: DollSlot[] = [...SLOTS, { key: 'lhand', locations: [5, 12], x: 6, y: 1, w: 2, h: 4 }]
  const movable = (items: ItemRecord[], weaponSet = 0) =>
    mount(EquipmentDoll, { props: { items, slots: DROP_SLOTS, cols: 8, rows: 7, weaponSet, movable: true } })
  const grab = (w: VueWrapper, title: string) =>
    w.get(`button.tile[title="${title}"]`).trigger('dragstart', { dataTransfer: new DataTransfer() })
  /** item of a 10 × 4 grid, to hold and drag onto a doll */
  const fromGrid = (over: Partial<DescribedItem> = {}) =>
    mount(ItemGrid, { props: { items: [equipped('g', 0, over)], cols: 10, rows: 4, movable: true } })
  /** outlined slots of a doll whose slots are `slots`: their key, and whether they are red */
  const outlinedIn = (w: VueWrapper, slots: DollSlot[]) =>
    w.findAll('.slot').flatMap((s, i) =>
      s.classes().includes('footprint') ? [[slots[i].key, s.classes().includes('bad')]] : [],
    )
  const outlined = (w: VueWrapper) => outlinedIn(w, DROP_SLOTS)

  it('outlines in white the free hovered slot that accepts the item, in red if it is taken', async () => {
    const w = movable([HELM, SWORD])
    const [head, rhand, , lhand] = w.findAll('.slot')
    await grab(w, 'Item s')
    // its own slot: it leaves it
    await rhand.trigger('dragenter')
    expect(outlined(w)).toEqual([['rhand', false]])
    await lhand.trigger('dragenter')
    await rhand.trigger('dragleave')
    expect(outlined(w)).toEqual([['lhand', false]])
    await head.trigger('dragenter')
    await lhand.trigger('dragleave')
    expect(outlined(w)).toEqual([['head', true]])
  })

  it('keeps the outline when passing over the item of the slot', async () => {
    const w = movable([HELM, SWORD])
    const rhand = w.findAll('.slot')[1]
    await grab(w, 'Item h')
    await rhand.trigger('dragenter')
    await rhand.get('button.tile').trigger('dragenter')
    await rhand.trigger('dragleave')
    expect(outlined(w)).toEqual([['rhand', true]])
  })

  it('judges whether the slot is taken in the weapon set shown', async () => {
    // a weapon held from a grid: the right hand of set I holds the sword, the one of set II is free
    const grid = fromGrid()
    const first = movable([SWORD], 0)
    const second = movable([SWORD], 1)
    await grab(grid, 'Item g')
    await first.findAll('.slot')[1].trigger('dragenter')
    expect(outlined(first)).toEqual([['rhand', true]])
    await second.findAll('.slot')[1].trigger('dragenter')
    expect(outlined(second)).toEqual([['rhand', false]])
  })

  it('disappears when leaving the doll, on the drop and at the end of the drag', async () => {
    const w = movable([HELM])
    const neck = w.findAll('.slot')[2]
    await grab(w, 'Item h')
    await neck.trigger('dragenter')
    await neck.trigger('dragleave')
    expect(outlined(w)).toEqual([])

    await neck.trigger('dragenter')
    await neck.trigger('drop')
    expect(outlined(w)).toEqual([])
    expect(w.emitted('drop')).toEqual([[2]])
    await neck.trigger('dragenter')
    expect(outlined(w)).toEqual([])

    await grab(w, 'Item h')
    await neck.trigger('dragenter')
    await w.get('button.tile').trigger('dragend')
    expect(outlined(w)).toEqual([])
  })

  it('outlines nothing without drag and drop, nor for a drag that does not come from an item', async () => {
    const still = doll([SWORD])
    const w = movable([HELM])
    await still.findAll('.slot')[0].trigger('dragenter')
    await w.findAll('.slot')[2].trigger('dragenter')
    expect(outlined(w)).toEqual([])
    await grab(w, 'Item h')
    await still.findAll('.slot')[0].trigger('dragenter')
    expect(outlined(still)).toEqual([])
  })

  it('gives the size of the item held from the doll to its footprint on a grid', async () => {
    const w = movable([HELM])
    const grid = mount(ItemGrid, { props: { items: [], cols: 10, rows: 4, movable: true } })
    await grab(w, 'Item h')
    await grid.findAll('.drop-cell')[13].trigger('dragenter')
    expect(grid.findAll('.footprint').map((f) => f.attributes('style'))).toEqual([
      'grid-column: 4 / span 2; grid-row: 2 / span 2;',
    ])
    expect(outlined(w)).toEqual([])
  })

  it('outlines in red the hovered slot that does not accept the item held, free or taken', async () => {
    const w = movable([HELM, SWORD])
    const [head, rhand, neck] = w.findAll('.slot')
    await grab(w, 'Item h')
    await head.trigger('dragenter')
    expect(outlined(w)).toEqual([['head', false]])
    await neck.trigger('dragenter')
    expect(outlined(w)).toEqual([['neck', true]])
    await rhand.trigger('dragenter')
    expect(outlined(w)).toEqual([['rhand', true]])
    endItemDrag()

    await grab(w, 'Item s')
    await rhand.trigger('dragenter')
    expect(outlined(w)).toEqual([['rhand', false]])
    await neck.trigger('dragenter')
    expect(outlined(w)).toEqual([['neck', true]])
  })

  it('judges the slots accepted by an item held from a grid', async () => {
    const grid = fromGrid({ code: 'amu', category: 'amul', invWidth: 1, invHeight: 1, equipSlots: [2] })
    const w = movable([])
    await grab(grid, 'Item g')
    await w.findAll('.slot')[2].trigger('dragenter')
    expect(outlined(w)).toEqual([['neck', false]])
    await w.findAll('.slot')[0].trigger('dragenter')
    expect(outlined(w)).toEqual([['head', true]])
  })

  it('judges the accepted slot in the weapon set shown', async () => {
    // item that only goes in slot 11 (right hand of weapon set II)
    const grid = fromGrid({ equipSlots: [11] })
    const first = movable([], 0)
    const second = movable([], 1)
    await grab(grid, 'Item g')
    await second.findAll('.slot')[1].trigger('dragenter')
    expect(outlined(second)).toEqual([['rhand', false]])
    await first.findAll('.slot')[1].trigger('dragenter')
    expect(outlined(first)).toEqual([['rhand', true]])
  })

  it('outlines in red the slot of another owner for a compact item (it stays in its file)', async () => {
    const amulet = equipped('g', 0, { invWidth: 1, invHeight: 1, equipSlots: [2] })
    const compact = { ...amulet, ownerId: '/Azula', compact: true }
    const grid = mount(ItemGrid, { props: { items: [compact], cols: 10, rows: 4, movable: true } })
    const props = { items: [], slots: DROP_SLOTS, cols: 8, rows: 7, movable: true }
    const own = mount(EquipmentDoll, { props: { ...props, owner: '/Azula' } })
    const other = mount(EquipmentDoll, { props: { ...props, owner: '/Bob' } })
    await grab(grid, 'Item g')
    await other.findAll('.slot')[2].trigger('dragenter')
    expect(outlined(other)).toEqual([['neck', true]])
    await own.findAll('.slot')[2].trigger('dragenter')
    expect(outlined(own)).toEqual([['neck', false]])
  })

  it('judges the slots of the doll of the mercenary the same way', async () => {
    const grid = fromGrid({ code: 'cap', category: 'helm', invWidth: 2, invHeight: 2, equipSlots: [1] })
    const merc = mount(EquipmentDoll, {
      props: { items: [], slots: MERC_SLOTS, cols: MERC_COLS, rows: MERC_ROWS, movable: true },
    })
    const [rhand, head, torso] = merc.findAll('.slot')
    await grab(grid, 'Item g')
    await head.trigger('dragenter')
    expect(outlinedIn(merc, MERC_SLOTS)).toEqual([['head', false]])
    await torso.trigger('dragenter')
    expect(outlinedIn(merc, MERC_SLOTS)).toEqual([['torso', true]])
    await rhand.trigger('dragenter')
    expect(outlinedIn(merc, MERC_SLOTS)).toEqual([['rhand', true]])
  })
})

describe('two weapons exchanged for display', () => {
  const sword = equipped('sword', 4)
  const club = equipped('club', 5, { invHeight: 2 })
  const helm = equipped('helm', 1)
  const second = [equipped('axe', 11), equipped('mace', 12)]
  const exchangedDoll = (weaponSet: number, exchanged = true) =>
    mount(EquipmentDoll, {
      props: { items: [sword, club, helm, ...second], slots: CHARACTER_SLOTS, cols: 8, rows: 7, weaponSet, exchanged },
    })
  /** ids of the items drawn in the slots of the right hand, of the left hand and of the head */
  const drawn = (w: VueWrapper) =>
    ['rhand', 'lhand', 'head'].map((key) => {
      const slot = w.findAll('.slot')[CHARACTER_SLOTS.findIndex((s) => s.key === key)]!
      return slot.get('.tile').attributes('data-item-id')
    })
  const outlined = (w: VueWrapper) => w.findAll('.tile.exchanged').map((tile) => tile.attributes('data-item-id'))

  it('draws each weapon of the set shown in the cell of the other one, outlined, at its own size', () => {
    const w = exchangedDoll(0)
    expect(drawn(w)).toEqual(['club', 'sword', 'helm'])
    expect(outlined(w).sort()).toEqual(['club', 'sword'])
    const heights = w.findAll<HTMLElement>('.tile.exchanged').map((tile) => tile.element.style.height)
    expect(heights).toEqual(['calc((100% - 9px) / 4 * 2 + 3px)', 'calc((100% - 9px) / 4 * 3 + 6px)'])
    expect(drawn(exchangedDoll(1))).toEqual(['mace', 'axe', 'helm'])
  })

  it('leaves the weapons in their cells, without an outline, when they are not exchanged', () => {
    const w = exchangedDoll(0, false)
    expect(drawn(w)).toEqual(['sword', 'club', 'helm'])
    expect(outlined(w)).toEqual([])
  })

  it('selects the item of the tile clicked, with its real slot', async () => {
    const w = exchangedDoll(0)
    await w.get('[data-item-id="sword"]').trigger('click')
    expect(w.emitted('select')).toEqual([[sword]])
    expect(sword.x).toBe(4)
  })
})
