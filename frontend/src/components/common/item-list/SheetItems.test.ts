/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type CharacterInfo, type FavouriteItem, type ItemRecord, type Status } from '../../../api'
import {
  CHARACTER,
  STATS,
  EMPTY_SHEET,
  bufferView,
  buffered,
  resetSheet,
  openTab,
  tabPanel,
  STUBS,
  full,
  ITEMS,
  sheet,
  type W,
  text,
  groupTitles,
  listed,
  groupButton,
} from '../../../characterSheet.fixture'
import { favourites } from '../../../favourites'
import { clearPicks, togglePick } from '../../../selection'
import { store } from '../../../store'
import CharacterDetail from '../../character-sheet/CharacterDetail.vue'

// the views that follow the favourites close after each test: the next one reads them again when it opens
enableAutoUnmount(afterEach)
beforeEach(resetSheet)

/** minimal item: the display components are replaced by stubs */
const record = (id: string, location: string) =>
  ({
    id,
    location,
    locationLabel: location,
    item: { name: id, baseName: id, properties: [], invWidth: 1, invHeight: 1 },
  }) as unknown as ItemRecord

describe('keyboard navigation in the list of the items', () => {
  const STUBS = [
    'ItemTypeIcon',
    'ItemBadges',
    'ItemTooltip',
    'ItemSize',
    'SetPanel',
    'UniquePanel',
    'RunewordPanel',
    'CharacterLayout',
  ]
  let scrolled: Element[]

  beforeEach(() => {
    localStorage.clear()
    scrolled = []
    Element.prototype.scrollIntoView = function (this: Element) {
      scrolled.push(this)
    }
    // belt folded by default: its items are not part of the navigation
    vi.spyOn(api, 'character').mockResolvedValue({
      items: [
        record('casque', 'equipped'),
        record('potion', 'belt'),
        record('épée', 'inventory'),
        record('anneau', 'inventory'),
      ],
      hiddenCells: [],
      auras: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      weaponSetInHand: 1,
      stats: STATS,
      mercenaryStats: null,
    } as never)
  })

  async function sheet() {
    const w = mount(CharacterDetail, { props: { character: CHARACTER, folders: [] }, global: { stubs: STUBS } })
    await flushPromises()
    await openTab(w, 'Items')
    return w
  }
  const press = async (w: Awaited<ReturnType<typeof sheet>>, key: string, target = w.find('.list')) => {
    await target.trigger('keydown', { key })
    await flushPromises()
  }
  const selectedName = (w: Awaited<ReturnType<typeof sheet>>) => w.find('.item.sel .item-text > span').text()

  it('↓ selects the first item, then the next one, skipping the folded group', async () => {
    const w = await sheet()
    await press(w, 'ArrowDown')
    expect(selectedName(w)).toBe('casque')
    expect(w.findComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'casque' })
    expect(w.findComponent({ name: 'ItemFavouriteLists' }).props('itemId')).toBe('casque')
    // the block of the favourite lists, there once a list holds the item, comes after the line of the size
    favourites.lists = [{ name: 'Build', entries: [{ id: 'g', copies: [{ id: 'casque' }] }] }] as never
    await flushPromises()
    const size = w.getComponent({ name: 'ItemSize' }).element
    const lists = w.get('.item-favourite-lists').element
    expect(size.compareDocumentPosition(lists) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
    await press(w, 'ArrowDown')
    expect(selectedName(w)).toBe('épée')
  })

  it('↑ goes back, down to the first item', async () => {
    const w = await sheet()
    await press(w, 'ArrowDown')
    await press(w, 'ArrowDown')
    await press(w, 'ArrowUp')
    expect(selectedName(w)).toBe('casque')
    await press(w, 'ArrowUp')
    expect(selectedName(w)).toBe('casque')
  })

  it('↓ stops at the last item', async () => {
    const w = await sheet()
    for (let i = 0; i < 5; i++) await press(w, 'ArrowDown')
    expect(selectedName(w)).toBe('anneau')
  })

  it('↑ without a selection takes the first item', async () => {
    const w = await sheet()
    await press(w, 'ArrowUp')
    expect(selectedName(w)).toBe('casque')
  })

  it('prevents the native scrolling and brings the selected row into view', async () => {
    const w = await sheet()
    const ev = new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true })
    w.find('.list').element.dispatchEvent(ev)
    await flushPromises()
    expect(ev.defaultPrevented).toBe(true)
    expect(scrolled).toEqual([w.find('.item.sel').element])
  })

  it('listens to the arrows on the whole sheet (from the filter too)', async () => {
    const w = await sheet()
    await press(w, 'ArrowDown', w.find('input.filter'))
    expect(selectedName(w)).toBe('casque')
  })

  it('ignores the other keys and an empty list', async () => {
    const w = await sheet()
    await press(w, 'Enter')
    expect(w.find('.item.sel').exists()).toBe(false)
    vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET } as never)
    const empty = await sheet()
    await press(empty, 'ArrowDown')
    expect(empty.find('.item.sel').exists()).toBe(false)
    expect(scrolled).toEqual([])
  })

  it('reacts to the arrows in the Items tab only', async () => {
    const w = await sheet()
    await openTab(w, 'Overview')
    await press(w, 'ArrowDown', w.find('[role="tabpanel"]'))
    expect(w.findComponent({ name: 'ItemTooltip' }).exists()).toBe(false)
  })
})

describe('Items tab', () => {
  beforeEach(() => {
    localStorage.clear()
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS } as never)
  })

  it('describes each row: its base when it is not its name, otherwise its category', async () => {
    const w = await sheet()
    const subs = w.findAll('.list .item .item-text .faint').map((s) => text(s.text()))
    expect(subs).toEqual(['Cat', 'Long Sword', 'Cat', 'Cat'])
    expect(w.get('.list .item .item-text > span').classes()).toContain('q-unique')
  })

  it('writes the place of each item: its slot, or its column and its row; nothing elsewhere', async () => {
    const at = (r: ItemRecord, x: number, y: number) => ({ ...r, x, y })
    const items = [
      at(full('Shako', 'equipped'), 1, 0),
      at(full('Insight', 'mercenary'), 4, 0),
      at(full('Ring', 'inventory'), 3, 1),
      at(full('Corpse axe', 'corpse'), 0, 0),
    ]
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items } as never)
    const w = await sheet()
    const places = w.findAll('.list .item').map((row) => row.findAll('.place').map((place) => place.text()))
    expect(places).toEqual([['Head'], ['Right hand'], ['column 4, row 2'], []])
  })

  describe('card of the chosen item', () => {
    /** what the tab shows side by side */
    const beside = (w: W) => [...tabPanel(w).element.children].map((e) => e.classList[0])
    const card = (w: W) => w.find('.card-column')
    const close = (w: W) => card(w).get('button.close').trigger('click')
    const row = (w: W, name: string) => w.findAll('.list .item').find((b) => b.text().includes(name))!
    let page: HTMLElement
    beforeEach(() => {
      page = document.body.appendChild(document.createElement('div'))
    })
    afterEach(() => page.remove())

    it('is a square column docked at the right of the list, which has the whole width without it', async () => {
      const w = await sheet()
      expect(tabPanel(w).classes()).toContain('card-beside')
      expect(beside(w)).toEqual(['filtered-list'])
      await row(w, 'Shako').trigger('click')
      expect(beside(w)).toEqual(['filtered-list', 'card-column'])
      expect(card(w).classes()).not.toContain('floating')
      expect(w.find('.preview-column').exists()).toBe(false)
    })

    it('names the owner and the place of the item, like the card of the Items tab of the application', async () => {
      const w = await sheet()
      await row(w, 'Shako').trigger('click')
      expect(card(w).get('.where').text()).toContain('Location: Equipment — Head')
    })

    it('closes with its cross: the row takes the focus, and the arrows go on from it', async () => {
      const w = await sheet(CHARACTER, { attach: page })
      await row(w, 'Long Sword').trigger('click')
      await close(w)
      expect(card(w).exists()).toBe(false)
      expect(w.find('.item.sel').exists()).toBe(false)
      expect(document.activeElement).toBe(row(w, 'Long Sword').element)
      await row(w, 'Long Sword').trigger('keydown', { key: 'ArrowDown' })
      expect(w.get('.item.sel').text()).toContain('Anneau')
    })

    it('gives the focus to the list when the row of its item is not shown', async () => {
      const w = await sheet(CHARACTER, { attach: page })
      await row(w, 'Shako').trigger('click')
      await groupButton(w, 'Equipment').trigger('click')
      await close(w)
      expect(document.activeElement).toBe(w.get('.list').element)
    })
  })

  describe('filter', () => {
    const filter = async (w: W, text: string) => {
      await w.get('input.filter').setValue(text)
    }

    it('searches the name, the base and the properties, without accents nor case, every word', async () => {
      const w = await sheet()
      expect(w.get('input.filter').attributes('placeholder')).toBe('Filter items…')
      await filter(w, 'epee')
      expect(listed(w)).toEqual(['Épée'])
      await filter(w, '  LONG  enhanced ')
      expect(listed(w)).toEqual(['Épée'])
      await filter(w, 'skills')
      expect(listed(w)).toEqual(['Anneau'])
      await filter(w, 'long skills')
      expect(listed(w)).toEqual([])
      expect(w.get('.list .empty').text()).toBe('No items')
    })

    it('unfolds every group during a search', async () => {
      const w = await sheet()
      await filter(w, 'potion')
      expect(groupTitles(w)).toEqual(['Belt (1)'])
      expect(listed(w)).toEqual(['potion'])
      await filter(w, ' ')
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Anneau', 'Jah'])
    })
  })

  describe('folded groups', () => {
    it('folds and unfolds a group on a click, and remembers the choice', async () => {
      const w = await sheet()
      const inventory = groupButton(w, 'Inventory')
      expect(inventory.attributes('aria-expanded')).toBe('true')
      await inventory.trigger('click')
      expect(groupButton(w, 'Inventory').classes()).toContain('folded')
      expect(groupButton(w, 'Inventory').attributes('aria-expanded')).toBe('false')
      expect(listed(w)).toEqual(['Shako', 'Jah'])
      expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups')!)).toEqual(['belt', 'inventory'])
      await groupButton(w, 'Belt').trigger('click')
      expect(listed(w)).toEqual(['Shako', 'potion', 'Jah'])
      expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups')!)).toEqual(['inventory'])
    })

    it('takes the remembered groups again, ignoring the values that are not names', async () => {
      localStorage.setItem('d2r.collapsedGroups', JSON.stringify(['inventory', 3]))
      const w = await sheet()
      expect(listed(w)).toEqual(['Shako', 'potion', 'Jah'])
    })

    it('keeps the default when the remembered value cannot be read', async () => {
      localStorage.setItem('d2r.collapsedGroups', '{')
      let w = await sheet()
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Anneau', 'Jah'])
      localStorage.setItem('d2r.collapsedGroups', '"inventory"')
      w = await sheet()
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Anneau', 'Jah'])
    })

    it('also folds the equipment of a mule, and remembers its groups apart', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const w = await sheet({ ...CHARACTER, name: 'MuleA' })
      expect(listed(w)).toEqual(['Épée', 'Anneau', 'Jah'])
      await groupButton(w, 'Horadric Cube').trigger('click')
      expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups.mule')!)).toEqual(['belt', 'equipped', 'cube'])
      expect(localStorage.getItem('d2r.collapsedGroups')).toBeNull()
    })

    it('changes the remembered groups when the character becomes a mule', async () => {
      const w = await sheet()
      expect(listed(w)).toContain('Shako')
      store.status = { language: 'en', muleRegex: '^Azu' } as Status
      await flushPromises()
      expect(listed(w)).not.toContain('Shako')
    })
  })

  describe('arrows after a click on the title of a place, with nothing chosen', () => {
    let page: HTMLElement
    beforeEach(() => {
      page = document.body.appendChild(document.createElement('div'))
    })
    afterEach(() => page.remove())

    /** the tab in the document, for the focus: these places folded, then a click on the title of `place` */
    const clicked = async (place: string, folded: string[]) => {
      localStorage.setItem('d2r.collapsedGroups', JSON.stringify(folded))
      const w = await sheet(CHARACTER, { attach: page })
      await clickTitle(w, place)
      return w
    }
    /** a browser gives the focus to the title that is clicked */
    const clickTitle = async (w: W, place: string) => {
      ;(groupButton(w, place).element as HTMLElement).focus()
      await groupButton(w, place).trigger('click')
    }
    const press = (w: W, key: string) => w.get('.list').trigger('keydown', { key })
    const chosen = (w: W) => w.get('.item.sel .item-text > span').text()
    const open = (w: W) => w.findAll('.group-title').map((b) => b.attributes('aria-expanded') === 'true')

    it.each([
      { place: 'Inventory', state: 'opened', folded: ['belt', 'inventory'], arrow: 'ArrowDown', next: 'Épée' },
      { place: 'Inventory', state: 'opened', folded: ['belt', 'inventory'], arrow: 'ArrowUp', next: 'Shako' },
      { place: 'Inventory', state: 'closed', folded: [], arrow: 'ArrowDown', next: 'potion' },
      { place: 'Inventory', state: 'closed', folded: ['belt'], arrow: 'ArrowDown', next: 'Jah' },
      { place: 'Inventory', state: 'closed', folded: ['belt'], arrow: 'ArrowUp', next: 'Shako' },
      { place: 'Equipment', state: 'opened', folded: ['equipped'], arrow: 'ArrowUp', next: 'Shako' },
      { place: 'Equipment', state: 'closed', folded: [], arrow: 'ArrowUp', next: 'Épée' },
      { place: 'Horadric Cube', state: 'closed', folded: [], arrow: 'ArrowDown', next: 'potion' },
      { place: 'Horadric Cube', state: 'closed', folded: [], arrow: 'ArrowUp', next: 'potion' },
    ])('from $place just $state, $folded folded before, $arrow goes to $next', async (c) => {
      const w = await clicked(c.place, c.folded)
      const before = open(w)
      await press(w, c.arrow)
      expect(chosen(w)).toBe(c.next)
      expect(open(w)).toEqual(before)
    })

    const row = (w: W, name: string) => w.findAll('.list .item').find((b) => b.text().includes(name))!
    const choose = (w: W, name: string) => row(w, name).trigger('click')
    const close = (w: W) => w.get('.card-column button.close').trigger('click')
    const filterField = (w: W) => w.get<HTMLInputElement>('input.filter')

    it('goes on from the place when the filter has the focus', async () => {
      const w = await clicked('Inventory', ['belt'])
      filterField(w).element.focus()
      await press(w, 'ArrowDown')
      expect(chosen(w)).toBe('Jah')
    })

    it('starts at the first item when the filter leaves nothing of the place', async () => {
      const w = await clicked('Horadric Cube', [])
      filterField(w).element.focus()
      await filterField(w).setValue('skills')
      await press(w, 'ArrowDown')
      expect(chosen(w)).toBe('Anneau')
    })

    it('goes on from the row that takes the focus after the click', async () => {
      const w = await clicked('Horadric Cube', ['belt', 'cube'])
      ;(row(w, 'Shako').element as HTMLElement).focus()
      await press(w, 'ArrowDown')
      expect(chosen(w)).toBe('Épée')
    })

    it('goes on from the folded place of the chosen item once the cross has closed its card', async () => {
      const w = await clicked('Belt', [])
      await choose(w, 'Épée')
      await clickTitle(w, 'Inventory')
      await close(w)
      await press(w, 'ArrowDown')
      expect(chosen(w)).toBe('Jah')
    })

    it.each([
      { place: 'Inventory', item: 'Anneau', arrow: 'ArrowDown', next: 'Jah' },
      { place: 'Inventory', item: 'Anneau', arrow: 'ArrowUp', next: 'Shako' },
      { place: 'Horadric Cube', item: 'Jah', arrow: 'ArrowDown', next: 'Anneau' },
      { place: 'Horadric Cube', item: 'Jah', arrow: 'ArrowUp', next: 'Anneau' },
      { place: 'Equipment', item: 'Shako', arrow: 'ArrowUp', next: 'Épée' },
    ])('with $item chosen in $place just folded, its card open, $arrow goes to $next', async (c) => {
      const w = await clicked('Belt', [])
      await choose(w, c.item)
      await clickTitle(w, c.place)
      expect(w.find('.card-column').exists()).toBe(true)
      const before = open(w)
      await press(w, c.arrow)
      expect(chosen(w)).toBe(c.next)
      expect(open(w)).toEqual(before)
    })

    it('goes on from the folded place of the chosen item, not from the title clicked after it', async () => {
      const w = await clicked('Belt', [])
      await choose(w, 'Épée')
      await clickTitle(w, 'Inventory')
      await clickTitle(w, 'Equipment')
      await clickTitle(w, 'Equipment')
      await press(w, 'ArrowDown')
      expect(chosen(w)).toBe('Jah')
    })

    it('starts at the first item when the filter hides the chosen item, whatever title was clicked', async () => {
      const w = await clicked('Belt', [])
      await choose(w, 'Anneau')
      await clickTitle(w, 'Horadric Cube')
      await filterField(w).setValue('h')
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Jah'])
      await press(w, 'ArrowDown')
      expect(chosen(w)).toBe('Shako')
    })

    it('forgets the place once the cross has given the focus back to the row of the item', async () => {
      const w = await clicked('Horadric Cube', ['belt', 'cube'])
      await choose(w, 'Shako')
      await clickTitle(w, 'Horadric Cube')
      await close(w)
      filterField(w).element.focus()
      await press(w, 'ArrowDown')
      expect(chosen(w)).toBe('Shako')
    })

    it('forgets the place once the item chosen after the click has left the character', async () => {
      const w = await clicked('Horadric Cube', ['belt', 'cube'])
      await choose(w, 'Shako')
      vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS.slice(1) } as never)
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(w.find('.item.sel').exists()).toBe(false)
      await press(w, 'ArrowDown')
      expect(chosen(w)).toBe('Épée')
    })
  })
})

describe('choice of the items to move, on the character sheet', () => {
  /** item of the API, of its owner */
  const owned = (id: string, name: string, location: string, ownerId = '/Azula') =>
    ({ ...full(name, location), id, ownerId }) as ItemRecord
  const AZULA_ITEMS = [
    owned('/Azula#1', 'Shako', 'equipped'),
    owned('/Azula#2', 'Insight', 'mercenary'),
    owned('/Azula#3', 'potion', 'belt'),
    owned('/Azula#4', 'Épée', 'inventory'),
    owned('/Azula#5', 'Anneau', 'stash'),
    owned('/Azula#6', 'Jah', 'cube'),
  ]
  const OTHER = { ...CHARACTER, id: '/Bob', name: 'Bob' }
  const BOB_ITEMS = [owned('/Bob#1', 'Lance', 'inventory', '/Bob')]

  beforeEach(() => {
    // every group unfolded, the belt included
    localStorage.setItem('d2r.collapsedGroups', '[]')
    vi.spyOn(api, 'character').mockImplementation(async (_folder, name) =>
      ({ ...EMPTY_SHEET, items: name === 'Bob' ? BOB_ITEMS : AZULA_ITEMS }) as never,
    )
  })
  afterEach(() => {
    clearPicks()
    localStorage.clear()
  })

  /** sheet opened on the Items tab, the one of the list */
  async function sheet(character: CharacterInfo = CHARACTER) {
    const w = mount(CharacterDetail, { props: { character, folders: [] }, global: { stubs: STUBS } })
    await flushPromises()
    await openTab(w, 'Items')
    return w
  }
  type W = Awaited<ReturnType<typeof sheet>>
  /** row of the list that shows the item with this name */
  const row = (w: W, name: string) => w.findAll('.list .row').find((r) => r.find('.item-text').text().startsWith(name))
  const box = (w: W, name: string) => row(w, name)?.find('input[type="checkbox"]')
  const bar = (w: W) => w.find('.move-selection')

  it('no longer offers the buffer in the selection bar', async () => {
    const w = await sheet()
    expect(box(w, 'Épée')?.exists()).toBe(true)
    await box(w, 'Épée')!.trigger('click')
    expect(bar(w).findAll('button').map((b) => b.text())).not.toContain('Put in the buffer')
  })

  it('puts the selection bar at the top of the left column, above the tab, only once, in each tab', async () => {
    const w = await sheet()
    await box(w, 'Épée')!.trigger('click')
    for (const label of ['Overview', 'Character', 'Items']) {
      await openTab(w, label)
      expect(w.findAll('.move-selection'), label).toHaveLength(1)
      expect(w.get('.tabs-column').element.firstElementChild, label).toBe(bar(w).element)
      expect(bar(w).element.nextElementSibling, label).toBe(tabPanel(w).element)
    }
  })

  it('offers a checkbox for each item that can be moved, not for the belt', async () => {
    const w = await sheet()
    for (const name of ['Shako', 'Insight', 'Épée', 'Anneau', 'Jah']) {
      expect(box(w, name)?.exists(), name).toBe(true)
      expect(box(w, name)!.attributes('aria-label')).toBe('Select for moving')
    }
    expect(row(w, 'potion')?.exists()).toBe(true)
    expect(box(w, 'potion')!.exists()).toBe(false)
  })

  it('picks and marks the item when its box is ticked, without changing the item shown', async () => {
    const w = await sheet()
    expect(bar(w).exists()).toBe(false)
    expect(box(w, 'Épée')?.exists()).toBe(true)

    await box(w, 'Épée')!.trigger('click')

    expect(bar(w).exists()).toBe(true)
    expect(bar(w).find('.count').text()).toBe('1 item selected')
    expect((box(w, 'Épée')!.element as HTMLInputElement).checked).toBe(true)
    expect((box(w, 'Jah')!.element as HTMLInputElement).checked).toBe(false)
    expect(w.find('.item.sel').exists()).toBe(false)
  })

  it('removes the item from the selection when its box is unticked', async () => {
    const w = await sheet()
    expect(box(w, 'Épée')?.exists()).toBe(true)
    await box(w, 'Épée')!.trigger('click')
    await box(w, 'Jah')!.trigger('click')
    expect(bar(w).find('.count').text()).toBe('2 items selected')

    await box(w, 'Épée')!.trigger('click')

    expect(bar(w).find('.count').text()).toBe('1 item selected')
    expect((box(w, 'Épée')!.element as HTMLInputElement).checked).toBe(false)
  })

  it('"Unselect all" unticks every box', async () => {
    const w = await sheet()
    expect(box(w, 'Épée')?.exists()).toBe(true)
    await box(w, 'Épée')!.trigger('click')
    await box(w, 'Shako')!.trigger('click')

    await bar(w).get('button').trigger('click')

    expect(bar(w).exists()).toBe(false)
    expect(w.findAll('.list input[type="checkbox"]').some((b) => (b.element as HTMLInputElement).checked)).toBe(false)
  })

  describe('checkboxes shown on hover', () => {
    const list = (w: W) => w.get('.list')

    it('keeps each box in place and reachable with the keyboard, with the classes of the hover', async () => {
      const w = await sheet()
      expect(box(w, 'Épée')?.exists()).toBe(true)
      expect(row(w, 'Épée')!.classes()).toContain('hover-check-host')
      expect(box(w, 'Épée')!.classes()).toContain('hover-check')
      expect(box(w, 'Épée')!.attributes('tabindex')).toBeUndefined()
      expect((box(w, 'Épée')!.element as HTMLInputElement).disabled).toBe(false)
    })

    it('shows every box as soon as an item of the list is ticked, no longer when none is', async () => {
      const w = await sheet()
      expect(list(w).classes()).not.toContain('checking')

      await box(w, 'Épée')!.trigger('click')
      expect(list(w).classes()).toContain('checking')

      await box(w, 'Épée')!.trigger('click')
      expect(list(w).classes()).not.toContain('checking')
    })

    it('does not show the boxes for an item ticked on the sheet of another character', async () => {
      togglePick(BOB_ITEMS[0])
      const w = await sheet()
      expect(list(w).classes()).not.toContain('checking')
    })

    it('Ctrl+click on the row ticks then unticks the item, without changing the item shown', async () => {
      const w = await sheet()
      await row(w, 'Épée')!.get('button.item').trigger('click', { ctrlKey: true })

      expect(bar(w).find('.count').text()).toBe('1 item selected')
      expect((box(w, 'Épée')!.element as HTMLInputElement).checked).toBe(true)
      expect(w.find('.item.sel').exists()).toBe(false)

      await row(w, 'Épée')!.get('button.item').trigger('click', { ctrlKey: true })
      expect(bar(w).exists()).toBe(false)
      expect(w.find('.item.sel').exists()).toBe(false)
    })

    it('Ctrl+click on an item that cannot be moved shows it, without picking it', async () => {
      const w = await sheet()
      await row(w, 'potion')!.get('button.item').trigger('click', { ctrlKey: true })
      expect(bar(w).exists()).toBe(false)
      expect(w.get('.list .item.sel').text()).toContain('potion')
    })

    it('a simple click on the row shows the item, without picking it', async () => {
      const w = await sheet()
      await row(w, 'Épée')!.get('button.item').trigger('click')
      expect(bar(w).exists()).toBe(false)
      expect(w.get('.list .item.sel').text()).toContain('Épée')
    })
  })

  it('keeps the selection when going to another character, and completes it there', async () => {
    const w = await sheet()
    expect(box(w, 'Épée')?.exists()).toBe(true)
    await box(w, 'Épée')!.trigger('click')

    await w.setProps({ character: OTHER })
    await flushPromises()
    expect(bar(w).find('.count').text()).toBe('1 item selected')
    await openTab(w, 'Items')
    await box(w, 'Lance')!.trigger('click')
    expect(bar(w).find('.count').text()).toBe('2 items selected')

    await w.setProps({ character: { ...CHARACTER } })
    await flushPromises()
    await openTab(w, 'Items')
    expect((box(w, 'Épée')!.element as HTMLInputElement).checked).toBe(true)
    expect(bar(w).find('.count').text()).toBe('2 items selected')
  })

  it('keeps the selection after a new reading where the picked items are still there', async () => {
    const w = await sheet()
    expect(box(w, 'Épée')?.exists()).toBe(true)
    await box(w, 'Épée')!.trigger('click')

    await w.setProps({ character: { ...CHARACTER } })
    await flushPromises()

    expect(bar(w).find('.count').text()).toBe('1 item selected')
    expect((box(w, 'Épée')!.element as HTMLInputElement).checked).toBe(true)
  })

  it('keeps the selection after a new reading where the potion picked (Transfer tab) is still there', async () => {
    const potion = owned('/Azula#7', 'Super Healing Potion', 'inventory')
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: AZULA_ITEMS, hiddenItems: [potion] } as never)
    togglePick(potion)

    const w = await sheet()

    expect(bar(w).find('.count').text()).toBe('1 item selected')
  })

  it('empties the selection after a new reading where a picked item is gone', async () => {
    const w = await sheet()
    expect(box(w, 'Épée')?.exists()).toBe(true)
    await box(w, 'Épée')!.trigger('click')
    await box(w, 'Jah')!.trigger('click')

    vi.mocked(api.character).mockResolvedValue({
      items: AZULA_ITEMS.filter((r) => r.id !== '/Azula#6'),
      hiddenCells: [],
      auras: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      weaponSetInHand: 1,
      stats: STATS,
      mercenaryStats: null,
    } as never)
    await w.setProps({ character: { ...CHARACTER } })
    await flushPromises()

    expect(bar(w).exists()).toBe(false)
    expect((box(w, 'Épée')!.element as HTMLInputElement).checked).toBe(false)
  })

  it('marks with an orange "⧉", after its name, the item with a duplicated game identifier, and only it', async () => {
    const items = AZULA_ITEMS.map((r) => ({ ...r, duplicateId: r.id === '/Azula#4' }))
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items } as never)
    const w = await sheet()
    expect(row(w, 'Épée')!.find('.item-text .duplicate-mark').exists()).toBe(true)
    expect(w.findAll('.list .duplicate-mark')).toHaveLength(1)
  })

  it('does not offer the buffer to a compact item (rune, gem…), but keeps its checkbox', async () => {
    const items = AZULA_ITEMS.map((r) => ({ ...r, compact: r.id === '/Azula#6' }))
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items } as never)
    const w = await sheet()
    expect(row(w, 'Jah')!.find('button.buffer-toggle').exists()).toBe(false)
    expect(row(w, 'Jah')!.find('input[type="checkbox"]').exists()).toBe(true)
    expect(row(w, 'Épée')!.find('button.buffer-toggle').exists()).toBe(true)
  })

  describe('buffer, from the row of each item', () => {
    const toggle = (w: W, name: string) => row(w, name)?.find('button.buffer-toggle')
    const mark = (w: W, name: string) => row(w, name)?.find('.item-text .buffer-mark')

    it('offers a button for each item that the buffer accepts, not for the belt', async () => {
      const w = await sheet()
      for (const name of ['Shako', 'Insight', 'Épée', 'Anneau', 'Jah']) {
        expect(toggle(w, name)?.exists(), name).toBe(true)
        expect(toggle(w, name)!.attributes('title'), name).toBe('Put in the buffer')
      }
      expect(row(w, 'potion')?.exists()).toBe(true)
      expect(toggle(w, 'potion')!.exists()).toBe(false)
    })

    it('puts the item in the buffer, confirms it and marks it next to its name, the item shown unchanged', async () => {
      const view = bufferView({ entries: [buffered('/Azula#4', 'Épée')] })
      const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(view)
      const w = await sheet()
      expect(mark(w, 'Épée')?.exists()).toBe(false)

      await toggle(w, 'Épée')!.trigger('click')
      await flushPromises()

      expect(add).toHaveBeenCalledWith('/Azula#4')
      expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['ok', 'Épée put in the buffer']])
      expect(mark(w, 'Épée')!.attributes('title')).toBe('In the buffer')
      expect(toggle(w, 'Épée')!.attributes('title')).toBe('Remove from the buffer')
      expect(mark(w, 'Jah')!.exists()).toBe(false)
      expect(w.find('.item.sel').exists()).toBe(false)
    })

    it('removes from the buffer, by its reference, the item that is in it', async () => {
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Azula#6', 'Jah')] }))
      const remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(bufferView())
      const w = await sheet()
      await toggle(w, 'Jah')!.trigger('click')
      await flushPromises()
      expect(remove).toHaveBeenCalledWith('ref|/Azula#6')
      expect(mark(w, 'Jah')!.exists()).toBe(false)
    })

    it('reads the buffer when the sheet opens, and again when the saves change', async () => {
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Azula#6', 'Jah')] }))
      const w = await sheet()
      expect(api.buffer).toHaveBeenCalledOnce()
      expect(mark(w, 'Jah')!.exists()).toBe(true)
      expect(mark(w, 'Épée')!.exists()).toBe(false)

      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Azula#4', 'Épée')] }))
      store.revision++
      await flushPromises()
      expect(mark(w, 'Jah')!.exists()).toBe(false)
      expect(mark(w, 'Épée')!.exists()).toBe(true)
      w.unmount()
    })
  })

  describe('favourites, from the row of each item', () => {
    /** item of a list, held by these items of the sheet */
    const entry = (id: string, ...copies: string[]) =>
      ({ id, copies: copies.map((c) => ({ id: c })) }) as unknown as FavouriteItem
    const LISTS = {
      lists: [
        { name: 'Build', entries: [entry('0000aaaa', '/Azula#4')] },
        { name: 'Runes', entries: [] },
      ],
    }
    const buttons = (w: W, name: string) => row(w, name)!.find('.favourite-buttons')

    beforeEach(() => {
      vi.mocked(api.favourites).mockResolvedValue(LISTS)
      Element.prototype.scrollIntoView = () => {}
    })

    it('shows a star at the end of each row, after the buffer: a golden ★ when the item is in a list', async () => {
      const w = await sheet()
      // a single reading, although the sheet and its selection bar both follow them
      expect(api.favourites).toHaveBeenCalledOnce()
      const last = row(w, 'Épée')!.element.lastElementChild!
      expect(last.classList.contains('favourite-buttons')).toBe(true)
      expect(last.previousElementSibling!.classList.contains('buffer-toggle')).toBe(true)
      expect(buttons(w, 'Épée').find('.star').attributes('title')).toBe('In: Build')
      expect(buttons(w, 'Jah').find('.star').attributes('title')).toBe('Add to a favourite list')
    })

    it('marks with a golden ★, after the mark of the buffer, the name of an item of a list, and only it', async () => {
      vi.mocked(api.buffer).mockResolvedValue(bufferView({ entries: [buffered('/Azula#4', 'Épée')] }))
      const w = await sheet()
      const mark = row(w, 'Épée')!.get('.item-text .favourite-mark')
      expect(mark.attributes('title')).toBe('In: Build')
      expect(mark.element.previousElementSibling!.classList.contains('buffer-mark')).toBe(true)
      expect(row(w, 'Jah')!.find('.favourite-mark').exists()).toBe(false)
    })

    it('disables it on a compact item', async () => {
      const items = AZULA_ITEMS.map((r) => ({ ...r, compact: r.id === '/Azula#6' }))
      vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items } as never)
      const w = await sheet()
      expect(buttons(w, 'Jah').find('.star').attributes('disabled')).toBeDefined()
      expect(buttons(w, 'Épée').find('.star').attributes('disabled')).toBeUndefined()
    })

    it('opens the menu of the lists, without selecting the item', async () => {
      const w = await sheet()
      await buttons(w, 'Épée').find('.star').trigger('click')
      expect(buttons(w, 'Épée').find('[role="menu"]').exists()).toBe(true)
      expect(w.find('.item.sel').exists()).toBe(false)
    })

    it('removes the item from the unticked list, by the game identifier of the list', async () => {
      const remove = vi.spyOn(api, 'removeFavourite').mockResolvedValue(LISTS)
      const w = await sheet()
      await buttons(w, 'Épée').find('.star').trigger('click')
      await buttons(w, 'Épée').findAll('.menu input[type="checkbox"]')[0].setValue(false)
      await flushPromises()
      expect(remove).toHaveBeenCalledWith('Build', '0000aaaa')
    })

    it('creates a list and adds the item to it', async () => {
      const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue(LISTS)
      const add = vi.spyOn(api, 'addFavourite').mockResolvedValue(LISTS)
      const w = await sheet()
      await buttons(w, 'Jah').find('.star').trigger('click')
      await buttons(w, 'Jah').find('.create-form input').setValue('Neuve')
      await buttons(w, 'Jah').find('.create-form').trigger('submit')
      await flushPromises()
      expect(create).toHaveBeenCalledWith('Neuve')
      expect(add).toHaveBeenCalledWith('Neuve', '/Azula#6')
    })
  })
})
