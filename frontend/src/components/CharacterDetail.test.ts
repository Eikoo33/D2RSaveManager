import { DOMWrapper, enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type BufferedItem,
  type BufferView,
  type CharacterExperience,
  type CharacterInfo,
  type CharacterStats,
  type FavouriteItem,
  type ItemRecord,
  type MercenaryInfo,
  type MercenaryStats,
  type Status,
} from '../api'
import { breakdown, characterStats, statValues } from '../statValues.fixture'
import { favourites } from '../favourites'
import { moveBuffer } from '../moveBuffer'
import { store } from '../store'
import { clearPicks, pickCount, togglePick } from '../selection'
import { CLASS_IMAGE } from '../classIcons'
import CharacterDetail from './CharacterDetail.vue'
import FolderBadge from './FolderBadge.vue'

const CHARACTER = {
  id: '/Azula',
  name: 'Azula',
  folder: '',
  archived: false,
  classId: 1,
  className: 'Sorceress',
  level: 80,
  hardcore: false,
  dead: false,
  ladder: false,
  gameVersion: 2,
  gameVersionLabel: 'LoD',
  gameKind: 'expansion',
  saveVersion: 99,
  lastModified: 0,
  gold: 1234,
  stashGold: 49756,
  itemCount: 0,
  files: [],
  error: null,
  hasMercenary: false,
  hasCube: false,
  homonymFolders: [],
} as CharacterInfo

/** statistics of the API: only the strength and the dexterity of each weapon set matter here */
const stats = (...sets: [number, number][]): CharacterStats => ({
  ...characterStats(),
  equipped: sets.map(([strength, dexterity]) => statValues({ strength, dexterity })),
})
const STATS = stats([100, 50], [120, 60])
/** sheet without an item returned by the API */
const EMPTY_SHEET = {
  items: [],
  hiddenCells: [],
  hiddenItems: [],
  inventoryCarryConflicts: [],
  stats: STATS,
  mercenaryStats: null,
  mercenary: null,
  experience: null,
  quests: [],
  skills: { trees: [], itemSkills: [], bonuses: [[], []] },
}

/** view of the buffer returned by the API */
const bufferView = (over: Partial<BufferView> = {}): BufferView => ({ entries: [], removed: [], unverified: [], ...over })
/** item of the buffer that has this id */
const buffered = (itemId: string, name: string) => ({ reference: `ref|${itemId}`, name, itemId }) as BufferedItem

// the views that follow the favourites close after each test: the next one reads them again when it opens
enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en', muleRegex: '' } as Status
  store.toasts.splice(0)
  moveBuffer.entries = []
  vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET } as never)
  vi.spyOn(api, 'buffer').mockResolvedValue(bufferView())
  favourites.lists = []
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
})

async function detail() {
  const w = mount(CharacterDetail, { props: { character: CHARACTER, folders: [] } })
  await flushPromises()
  return w
}

const badges = (w: Awaited<ReturnType<typeof detail>>) => w.findAll('header .badges .badge').map((b) => b.text())
/** gold lines of the header, their numbers with plain spaces */
const goldLines = (w: Awaited<ReturnType<typeof detail>>) =>
  w.findAll('header .badges.gold .gold-line').map((line) => line.text().replace(/\s/g, ' '))

describe('gold of the character sheet', () => {
  it('shows apart the gold on the character and the gold of the personal stash', async () => {
    const w = await detail()
    expect(goldLines(w)).toEqual(['Character: 1,234', 'Personal stash: 49,756'])
  })

  it('in French', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = await detail()
    expect(goldLines(w)).toEqual(['Personnage : 1 234', 'Coffre personnel : 49 756'])
  })
})

describe('status badges of the character sheet', () => {
  const veteran = { ...CHARACTER, hardcore: true, ladder: true }

  it('in English, "Ladder"; hardcore: the banner of the top right corner, named "Hardcore"', async () => {
    const w = mount(CharacterDetail, { props: { character: veteran, folders: [] } })
    await flushPromises()
    expect(badges(w)).toEqual(expect.arrayContaining(['Ladder']))
    expect(w.get('header .hc-banner').attributes('aria-label')).toBe('Hardcore')
  })

  it('in French, the words of the game: "Extrême" and "Tournoi"', async () => {
    store.status = { language: 'fr', muleRegex: '' } as Status
    const w = mount(CharacterDetail, { props: { character: veteran, folders: [] } })
    await flushPromises()
    expect(badges(w)).toEqual(expect.arrayContaining(['Tournoi']))
    expect(w.get('header .hc-banner').attributes('aria-label')).toBe('Extrême')
  })
})

describe('row of the gold', () => {
  it('puts the gold under the state badges of an archived mule, in a row of its own', async () => {
    store.status = { language: 'en', muleRegex: '^Mule' } as Status
    const character = { ...CHARACTER, name: 'MuleA', archived: true, folder: 'old' }
    const w = mount(CharacterDetail, { props: { character, folders: [] } })
    await flushPromises()
    const rows = w.findAll('header .badges')
    expect(rows).toHaveLength(2)
    expect(rows[0].classes()).not.toContain('gold')
    expect(rows[0].text()).toContain('Mule')
    expect(rows[0].getComponent(FolderBadge).text()).toBe('Archived: old')
    expect(rows[0].find('.gold-line').exists()).toBe(false)
    expect(rows[1].classes()).toContain('gold')
    expect(goldLines(w)).toEqual(['Character: 1,234', 'Personal stash: 49,756'])
  })

  it('shows only the row of the gold without a state badge', async () => {
    const w = await detail()
    const rows = w.findAll('header .badges')
    expect(rows).toHaveLength(1)
    expect(rows[0].classes()).toContain('gold')
  })

  it('marks a character present in other folders, alone in the row of the states', async () => {
    const character = { ...CHARACTER, homonymFolders: ['old'] }
    const w = mount(CharacterDetail, { props: { character, folders: [] } })
    await flushPromises()
    const rows = w.findAll('header .badges')
    expect(rows).toHaveLength(2)
    const badge = rows[0].get('.badge.homonym')
    expect(badge.text()).toBe('⧉ 2 copies')
    expect(badge.attributes('title')).toBe('Also in: old')
  })
})

/** layout of a part of the sheet: doll of the character or of the mercenary */
const layoutPart = (w: VueWrapper, part: 'equipment' | 'mercenary') =>
  w.findAllComponents({ name: 'CharacterLayout' }).find((c) => c.props('part') === part)!
/** whole layout of the Overview: dolls, inventory and cube, personal stash */
const overviewLayout = (w: VueWrapper) =>
  w.findAllComponents({ name: 'CharacterLayout' }).find((c) => c.props('part') === undefined)!

/** labels of the tabs of the sheet, in order */
const tabLabels = (w: VueWrapper) => w.findAll('[role="tablist"] [role="tab"]').map((b) => b.text())
/** tab of the sheet that has this label */
const tabButton = (w: VueWrapper, label: string) => w.findAll('[role="tab"]').find((b) => b.text() === label)!
/** label of the tab shown */
const currentTab = (w: VueWrapper) => w.get('[role="tab"][aria-selected="true"]').text()
/** shows a tab of the sheet */
async function openTab(w: VueWrapper, label: string) {
  await tabButton(w, label).trigger('click')
  await flushPromises()
}
/** panel of the tab shown */
const tabPanel = (w: VueWrapper) => w.get('[role="tabpanel"]')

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
      hiddenItems: [],
      inventoryCarryConflicts: [],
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

  it('leaves the arrows to the "Move to…" list', async () => {
    const w = await sheet()
    const ev = new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true })
    w.find('select').element.dispatchEvent(ev)
    await flushPromises()
    expect(ev.defaultPrevented).toBe(false)
    expect(w.find('.item.sel').exists()).toBe(false)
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

const STUBS = [
  'ItemTypeIcon',
  'ItemBadges',
  'ItemTooltip',
  'ItemSize',
  'SetPanel',
  'UniquePanel',
  'RunewordPanel',
  'CharacterLayout',
  'FreeSpacePanel',
]

/** item with a name, a base, properties and a category */
const full = (id: string, location: string, over: Partial<ItemRecord['item']> = {}, locationLabel = location) =>
  ({
    id,
    location,
    locationLabel,
    item: {
      name: id,
      baseName: id,
      properties: [],
      quality: 'normal',
      runeword: false,
      categoryLabel: 'Cat',
      invWidth: 1,
      invHeight: 1,
      ...over,
    },
  }) as unknown as ItemRecord

const ITEMS = [
  full('Shako', 'equipped', { baseName: 'Shako', quality: 'unique' }, 'Equipment — Head'),
  full('potion', 'belt'),
  full('Épée', 'inventory', { baseName: 'Long Sword', properties: ['+50% Enhanced Damage'] }),
  full('Anneau', 'inventory', { properties: ['+1 to All Skills'] }),
  full('Jah', 'cube'),
]

describe('sheet of the character', () => {
  let scrolled: Element[]

  beforeEach(() => {
    localStorage.clear()
    store.toasts.splice(0)
    scrolled = []
    Element.prototype.scrollIntoView = function (this: Element) {
      scrolled.push(this)
    }
    vi.spyOn(api, 'character').mockResolvedValue({
      items: ITEMS,
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      stats: STATS,
      mercenaryStats: null,
      skills: { trees: [], itemSkills: [], bonuses: [[], []] },
    } as never)
  })

  /** sheet opened then the tab `tab` shown (Items by default, the one of the list) */
  async function sheet(character: CharacterInfo = CHARACTER, extra: Record<string, unknown> = {}, tab = 'Items') {
    const w = mount(CharacterDetail, {
      props: { character, folders: [], ...extra },
      global: { stubs: STUBS },
      ...(extra.attach ? { attachTo: extra.attach as HTMLElement } : {}),
    })
    await flushPromises()
    if (tab !== 'Overview') await openTab(w, tab)
    return w
  }
  /** sheet opened on the tab shown by default */
  const overview = (character: CharacterInfo = CHARACTER) => sheet(character, {}, 'Overview')
  type W = Awaited<ReturnType<typeof sheet>>
  /** text shown, its spaces grouped, without the chevron of the group titles */
  const text = (s: string) => s.replace(/^▾\s*/, '').replace(/\s+/g, ' ')
  const groupTitles = (w: W) => w.findAll('.list .group-title').map((b) => text(b.text()))
  const listed = (w: W) => w.findAll('.list .item .item-text > span:first-child').map((s) => s.text())
  const groupButton = (w: W, label: string) => w.findAll('.list .group-title').find((b) => text(b.text()).startsWith(label))!
  const tooltipItem = (w: W) => w.findComponent({ name: 'ItemTooltip' })

  it('scrolls as a whole when it is taller than the window, the list keeping its own scrolling', async () => {
    const w = await sheet()
    expect(w.get('section.detail').classes()).toContain('scroll')
    expect(w.get('[role="tabpanel"] > .list').classes()).toContain('scroll')
    // the card of the item sticks to the top of the scrolled sheet, in its column
    expect(w.find('.body > .preview-column > .preview').exists()).toBe(true)
  })

  it('puts the tab bar across the whole sheet, under its header and above the two columns', async () => {
    const w = await sheet()
    const bar = w.get('[role="tablist"]').element
    const columns = w.get('.body').element
    expect(bar.parentElement).toBe(w.get('section.detail').element)
    expect(bar.nextElementSibling).toBe(columns)
    expect([...columns.children].map((c) => c.className)).toEqual(['tabs-column', 'preview-column'])
    const header = w.get('header').element
    expect(header.compareDocumentPosition(bar) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
  })

  describe('tabs', () => {
    const MERC_SHEET = { ...EMPTY_SHEET, items: [...ITEMS, full('Insight', 'mercenary')] }
    const WITH_MERC = { ...CHARACTER, hasMercenary: true }

    it('opens the sheet on the Overview: a single whole layout, without a list nor an action bar', async () => {
      const w = await overview()
      expect(tabLabels(w)).toEqual(['Overview', 'Character', 'Skills', 'Quests and Waypoints', 'Items'])
      expect(currentTab(w)).toBe('Overview')
      expect(w.findAll('[role="tab"]').map((b) => b.attributes('aria-selected'))).toEqual([
        'true',
        'false',
        'false',
        'false',
        'false',
      ])
      const parts = w.findAllComponents({ name: 'CharacterLayout' }).map((c) => c.props('part'))
      expect(parts).toEqual([undefined])
      expect(overviewLayout(w).props()).toMatchObject({ name: 'Azula', items: ITEMS, hasMercenary: false })
      expect(w.find('.list').exists()).toBe(false)
      expect(w.find('.actions').exists()).toBe(false)
      expect(w.find('input.filter').exists()).toBe(false)
      expect(w.findComponent({ name: 'StatsPanel' }).exists()).toBe(false)
    })

    it('also shows the doll of the mercenary, in the same layout, and its tab', async () => {
      vi.spyOn(api, 'character').mockResolvedValue(MERC_SHEET as never)
      const w = await overview(WITH_MERC)
      expect(tabLabels(w)).toEqual(['Overview', 'Character', 'Mercenary', 'Skills', 'Quests and Waypoints', 'Items'])
      expect(w.findAllComponents({ name: 'CharacterLayout' })).toHaveLength(1)
      expect(overviewLayout(w).props()).toMatchObject({ items: MERC_SHEET.items, hasMercenary: true })
    })

    it('shows "Loading…" during the reading, without a doll nor grids', async () => {
      vi.spyOn(api, 'character').mockReturnValue(new Promise(() => {}))
      const w = await overview()
      expect(tabPanel(w).text()).toBe('Loading…')
      expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
    })

    it('puts the action bar and the filter in the Items tab only, above the list', async () => {
      const w = await overview()
      for (const label of ['Overview', 'Character']) {
        await openTab(w, label)
        expect(w.find('.actions').exists(), label).toBe(false)
      }
      await openTab(w, 'Items')
      expect(currentTab(w)).toBe('Items')
      const panel = tabPanel(w).element
      expect(panel.firstElementChild).toBe(w.get('.actions').element)
      expect(w.get('.actions').element.nextElementSibling).toBe(w.get('.list').element)
      expect(w.find('.actions input.filter').exists()).toBe(true)
      expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
    })

    it('keeps the selected item when the tab changes', async () => {
      const w = await sheet()
      await w.findAll('.list .item')[2].trigger('click')
      await openTab(w, 'Overview')
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Anneau' })
      expect(overviewLayout(w).props('selectedId')).toBe('Anneau')
      await openTab(w, 'Items')
      expect(w.get('.list .item.sel').text()).toContain('Anneau')
    })

    it('goes back to the Overview when another character is shown, not when the same one is read again', async () => {
      const w = await sheet()
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(currentTab(w)).toBe('Items')
      await w.setProps({ character: { ...CHARACTER, id: '/Bob', name: 'Bob' } })
      await flushPromises()
      expect(currentTab(w)).toBe('Overview')
    })

    it('hides the Mercenary tab without a mercenary, and goes back to the Overview if it was open', async () => {
      vi.spyOn(api, 'character').mockResolvedValue(MERC_SHEET as never)
      const w = await sheet(WITH_MERC, {}, 'Mercenary')
      expect(currentTab(w)).toBe('Mercenary')
      vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS } as never)
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(tabLabels(w)).toEqual(['Overview', 'Character', 'Skills', 'Quests and Waypoints', 'Items'])
      expect(currentTab(w)).toBe('Overview')
      expect(overviewLayout(w).exists()).toBe(true)
    })

    it('in French', async () => {
      store.status = { language: 'fr', muleRegex: '' } as Status
      vi.spyOn(api, 'character').mockResolvedValue(MERC_SHEET as never)
      const w = await overview(WITH_MERC)
      expect(tabLabels(w)).toEqual([
        'Vue globale',
        'Personnage',
        'Mercenaire',
        'Compétences',
        'Quêtes et points de passage',
        'Objets',
      ])
    })

    describe('Skills tab', () => {
      const SKILLS = {
        trees: [{ name: 'Fire Spells', skills: [] }],
        itemSkills: [],
        bonuses: [[], []],
      }
      const skillsPanel = (w: W) => tabPanel(w).getComponent({ name: 'SkillTreesPanel' })

      it('shows the skill trees read with the sheet, for the weapon set shown', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, skills: SKILLS } as never)
        const w = await sheet(CHARACTER, {}, 'Skills')
        expect(currentTab(w)).toBe('Skills')
        expect(w.get('.body').classes()).toContain('beside-summary')
        expect(skillsPanel(w).props()).toEqual({ skills: SKILLS, weaponSet: 0, selectedId: null })
        expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
        expect(w.find('.list').exists()).toBe(false)
      })

      it('shares the weapon set with the other tabs', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, skills: SKILLS } as never)
        const w = await sheet(CHARACTER, {}, 'Skills')
        skillsPanel(w).vm.$emit('update:weaponSet', 1)
        await flushPromises()
        expect(skillsPanel(w).props('weaponSet')).toBe(1)
        await openTab(w, 'Overview')
        expect(overviewLayout(w).props('weaponSet')).toBe(1)
      })

      /** trees with a skill, and a skill of the items */
      const BOLT = {
        id: 36,
        name: 'Fire Bolt',
        icon: 'firebolt',
        row: 1,
        column: 2,
        requiredLevel: 1,
        requires: [],
        base: 1,
        levels: [1, 1],
        sources: [[], []],
      }
      const TELEPORT = { id: 54, name: 'Teleport', icon: 'teleport', aura: false, levels: [1, 0], sources: [[], []] }
      const FIRE = { name: 'Fire Spells', skills: [BOLT] }
      const WITH_SKILLS = { trees: [FIRE], itemSkills: [TELEPORT], bonuses: [[], []] }
      const withSkills = async (skills: unknown = WITH_SKILLS) => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, skills } as never)
        return sheet(CHARACTER, {}, 'Skills')
      }
      /** skill chosen in the trees */
      const choose = async (w: W, key: string | null) => {
        skillsPanel(w).vm.$emit('select', key)
        await flushPromises()
      }
      const detail = (w: W) => w.get('.preview').findComponent({ name: 'SkillDetails' })
      const summary = (w: W) => w.get('.preview').findComponent({ name: 'SkillsSummary' })

      it('without a chosen skill, the summary of the weapon set shown, never the card of the item', async () => {
        const w = await withSkills()
        await openTab(w, 'Overview')
        overviewLayout(w).vm.$emit('select', ITEMS[0])
        await flushPromises()
        expect(w.findComponent({ name: 'ItemTooltip' }).exists()).toBe(true)
        await openTab(w, 'Skills')
        expect(w.findComponent({ name: 'ItemTooltip' }).exists()).toBe(false)
        expect(w.find('.preview .empty').exists()).toBe(false)
        expect(detail(w).exists()).toBe(false)
        expect(summary(w).props()).toEqual({ skills: WITH_SKILLS, weaponSet: 0, classId: 1 })
        skillsPanel(w).vm.$emit('update:weaponSet', 1)
        await flushPromises()
        expect(summary(w).props('weaponSet')).toBe(1)
        await openTab(w, 'Character')
        expect(w.findComponent({ name: 'ItemTooltip' }).exists()).toBe(true)
      })

      it('the other tabs still invite to click an item', async () => {
        const w = await withSkills()
        await openTab(w, 'Character')
        expect(w.get('.preview .empty').text()).toBe('Click an item to see its properties.')
      })

      it('a chosen skill is detailed on the right with its tree and the weapon set shown', async () => {
        const w = await withSkills()
        await choose(w, 'tree-36')
        expect(skillsPanel(w).props('selectedId')).toBe('tree-36')
        expect(detail(w).props()).toEqual({ skill: BOLT, tree: FIRE, weaponSet: 0 })
        expect(w.get('.preview').findComponent({ name: 'SkillsSummary' }).exists()).toBe(false)
        skillsPanel(w).vm.$emit('update:weaponSet', 1)
        await flushPromises()
        expect(detail(w).props('weaponSet')).toBe(1)
      })

      it('a skill of the items is detailed without a tree', async () => {
        const w = await withSkills()
        await choose(w, 'item-54')
        expect(detail(w).props()).toMatchObject({ skill: TELEPORT, tree: null })
      })

      it('a skill and the aura of an item with the same id are each detailed apart', async () => {
        const bolt = { ...TELEPORT, id: 36, name: 'Fire Bolt' }
        const aura = { ...bolt, aura: true }
        const w = await withSkills({ ...WITH_SKILLS, itemSkills: [bolt, aura] })
        await choose(w, 'aura-36')
        expect(detail(w).props()).toMatchObject({ skill: aura, tree: null })
        await choose(w, 'item-36')
        expect(detail(w).props()).toMatchObject({ skill: bolt, tree: null })
        await choose(w, 'tree-36')
        expect(detail(w).props()).toMatchObject({ skill: BOLT, tree: FIRE })
      })

      it('a bonus from a charm of the sheet is coloured in the summary', async () => {
        const torch = full('Torch', 'inventory', { category: 'char', uniqueId: 400 })
        const source = (name: string, itemId: string) => ({
          kind: 'allSkills',
          value: 1,
          target: null,
          source: 'item',
          name,
          pieces: null,
          itemId,
        })
        const bonuses = [[source('Torch', 'Torch'), source('Shako', 'Shako')], []]
        vi.spyOn(api, 'character').mockResolvedValue({
          ...EMPTY_SHEET,
          items: [...ITEMS, torch],
          skills: { ...WITH_SKILLS, bonuses },
        } as never)
        const w = await sheet(CHARACTER, {}, 'Skills')
        const rows = summary(w).findAll('table.bonuses tr')
        expect(rows.map((r) => r.classes('tone-torch'))).toEqual([true, false])
      })

      it('choosing it again or "← Summary" goes back to the summary', async () => {
        const w = await withSkills()
        await choose(w, 'tree-36')
        await choose(w, null)
        expect(detail(w).exists()).toBe(false)
        expect(summary(w).exists()).toBe(true)
        await choose(w, 'tree-36')
        detail(w).vm.$emit('back')
        await flushPromises()
        expect(detail(w).exists()).toBe(false)
        expect(summary(w).exists()).toBe(true)
        expect(skillsPanel(w).props('selectedId')).toBeNull()
      })

      it('the choice is forgotten when the tab or the character changes', async () => {
        const w = await withSkills()
        await choose(w, 'tree-36')
        await openTab(w, 'Items')
        await openTab(w, 'Skills')
        expect(skillsPanel(w).props('selectedId')).toBeNull()
        await choose(w, 'tree-36')
        await w.setProps({ character: { ...CHARACTER, id: 'other', name: 'Other' } })
        await flushPromises()
        await openTab(w, 'Skills')
        expect(skillsPanel(w).props('selectedId')).toBeNull()
      })

      it('follows the sheet read again; a skill that is gone goes back to the summary', async () => {
        const w = await withSkills()
        await choose(w, 'tree-36')
        const raised = { ...BOLT, levels: [3, 3] }
        vi.spyOn(api, 'character').mockResolvedValue({
          ...EMPTY_SHEET,
          items: ITEMS,
          skills: { trees: [{ ...FIRE, skills: [raised] }], itemSkills: [], bonuses: [[], []] },
        } as never)
        await w.setProps({ character: { ...CHARACTER } })
        await flushPromises()
        expect(detail(w).props('skill')).toEqual(raised)
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, skills: SKILLS } as never)
        await w.setProps({ character: { ...CHARACTER } })
        await flushPromises()
        expect(detail(w).exists()).toBe(false)
        expect(summary(w).props('skills')).toEqual(SKILLS)
      })

      it('an item clicked in the column is shown in the Items tab, selected, its group unfolded', async () => {
        const w = await withSkills()
        summary(w).vm.$emit('pick', 'potion')
        await flushPromises()
        expect(currentTab(w)).toBe('Items')
        expect(w.get('.list .item.sel').text()).toContain('potion')
        expect(tooltipItem(w).props('item')).toMatchObject({ name: 'potion' })
        await openTab(w, 'Skills')
        await choose(w, 'tree-36')
        detail(w).vm.$emit('pick', 'Jah')
        await flushPromises()
        expect(currentTab(w)).toBe('Items')
        expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Jah' })
      })

      it('is not offered for a mule, and goes back to the Overview if it was open', async () => {
        const w = await sheet(CHARACTER, {}, 'Skills')
        store.status = { language: 'en', muleRegex: '^Azu' } as Status
        await flushPromises()
        expect(tabLabels(w)).not.toContain('Skills')
        expect(currentTab(w)).toBe('Overview')
        expect(w.findComponent({ name: 'SkillTreesPanel' }).exists()).toBe(false)
      })
    })

    describe('Quests and waypoints tab', () => {
      const QUESTS = [
        {
          act: 1,
          quests: [
            {
              id: 'a1q1',
              name: 'Den of Evil',
              difficulties: [
                { state: 'done', reward: null },
                { state: 'done', reward: null },
                { state: 'notStarted', reward: null },
              ],
            },
          ],
          waypoints: [],
        },
      ]

      it('shows the quests and the waypoints of the character read with the sheet', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        expect(currentTab(w)).toBe('Quests and Waypoints')
        expect(tabPanel(w).getComponent({ name: 'QuestsPanel' }).props('quests')).toEqual(QUESTS)
        expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
        expect(w.find('.list').exists()).toBe(false)
      })

      /** grid of the tab and right column: the chosen quest that they receive */
      const chosen = (w: W) => [
        w.getComponent({ name: 'QuestsPanel' }).props('selectedId'),
        w.getComponent({ name: 'QuestDetails' }).props('selectedId'),
      ]
      /** quest chosen in the grid */
      const choose = async (w: W, id: string | null) => {
        w.getComponent({ name: 'QuestsPanel' }).vm.$emit('select', id)
        await flushPromises()
      }

      it('the right column shows the summary of the quests in the place of the card of the item', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        const details = w.get('.preview').getComponent({ name: 'QuestDetails' })
        expect(details.props()).toEqual({ quests: QUESTS, selectedId: null })
        expect(w.find('.preview .empty').exists()).toBe(false)
      })

      it('a quest chosen in the grid is detailed on the right, until the return to the summary', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        await choose(w, 'a1q1')
        expect(chosen(w)).toEqual(['a1q1', 'a1q1'])
        await choose(w, null)
        expect(chosen(w)).toEqual([null, null])
        await choose(w, 'a1q1')
        w.getComponent({ name: 'QuestDetails' }).vm.$emit('back')
        await flushPromises()
        expect(chosen(w)).toEqual([null, null])
      })

      it('the choice is forgotten when the tab or the character changes', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS, quests: QUESTS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        await choose(w, 'a1q1')
        await openTab(w, 'Items')
        await openTab(w, 'Quests and Waypoints')
        expect(chosen(w)).toEqual([null, null])
        await choose(w, 'a1q1')
        await w.setProps({ character: { ...CHARACTER, id: 'other', name: 'Other' } })
        await flushPromises()
        await openTab(w, 'Quests and Waypoints')
        expect(chosen(w)).toEqual([null, null])
      })

      it('is not offered for a mule, and goes back to the Overview if it was open', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items: ITEMS } as never)
        const w = await sheet(CHARACTER, {}, 'Quests and Waypoints')
        store.status = { language: 'en', muleRegex: '^Azu' } as Status
        await flushPromises()
        expect(tabLabels(w)).toEqual(['Overview', 'Character', 'Items'])
        expect(currentTab(w)).toBe('Overview')
        expect(w.findComponent({ name: 'QuestsPanel' }).exists()).toBe(false)
      })
    })

    describe('Overview in three columns, like the Transfer tab', () => {
      const BOX = full('Horadric Cube', 'inventory', { code: 'box' })
      /** sheet rendered with its real layout; titles of the panels, column by column */
      async function columns(character: CharacterInfo, items: ItemRecord[]) {
        vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET, items } as never)
        const w = mount(CharacterDetail, {
          props: { character, folders: [] },
          global: { stubs: STUBS.filter((s) => s !== 'CharacterLayout') },
        })
        await flushPromises()
        return tabPanel(w)
          .findAll('.layout-panels > .column')
          .map((c) => c.findAll('.panel-title').map((t) => text(t.text())))
      }

      it('doll of the character then the one of the mercenary below, inventory and cube, personal stash', async () => {
        expect(await columns(WITH_MERC, [...ITEMS, BOX])).toEqual([
          ['Equipment (1)', 'Mercenary (0)'],
          ['Inventory (3)', 'Horadric Cube (1)'],
          ['Personal stash (0)'],
        ])
      })

      it('without a mercenary nor a cube, neither the doll of the mercenary nor the cube', async () => {
        expect(await columns(CHARACTER, ITEMS)).toEqual([['Equipment (1)'], ['Inventory (2)'], ['Personal stash (0)']])
      })

      it('for a mule, neither doll nor cube: its inventory, then its personal stash', async () => {
        store.status = { language: 'en', muleRegex: '^Mule' } as Status
        const mule = { ...WITH_MERC, name: 'MuleA' }
        expect(await columns(mule, [...ITEMS, BOX, full('Insight', 'mercenary')])).toEqual([
          ['Inventory (3)'],
          ['Personal stash (0)'],
        ])
      })
    })
  })

  describe('header', () => {
    it('shows the portrait of the class, the level and the version of the game', async () => {
      const w = await sheet()
      const img = w.get('header img.portrait')
      expect(img.attributes('alt')).toBe('Sorceress')
      expect(img.attributes('title')).toBe('Sorceress')
      expect(w.get('header h2').text()).toBe('Azula')
      expect(text(w.get('header .sub').text())).toBe('Sorceress level 80 · LoD')
    })

    it('adds no version of the game when it is unknown', async () => {
      const w = await sheet({ ...CHARACTER, gameVersionLabel: '' })
      expect(w.get('header .sub').text()).toBe('Sorceress level 80')
    })

    it('shows the abbreviation of the class when it has no image', async () => {
      const image = CLASS_IMAGE[7]
      CLASS_IMAGE[7] = undefined
      try {
        store.status = { language: 'fr', muleRegex: '' } as Status
        const w = await overview({ ...CHARACTER, classId: 7, className: 'Démoniste' })
        expect(w.find('header img.portrait').exists()).toBe(false)
        expect(w.get('header .portrait.abbr').text()).toBe('Dé')
      } finally {
        CLASS_IMAGE[7] = image
      }
    })

    it('shows the first two letters of the name sent for a class the front end does not know', async () => {
      const w = await sheet({ ...CHARACTER, classId: 8, className: 'Bard' })
      expect(w.find('header img.portrait').exists()).toBe(false)
      expect(w.get('header .portrait.abbr').text()).toBe('Ba')
    })

    it('shows "?" for an unknown class', async () => {
      const w = await sheet({ ...CHARACTER, classId: 42, className: '?' })
      expect(w.get('header .portrait.abbr').text()).toBe('?')
    })

    it('marks a hardcore character, dead or not, and a ladder one', async () => {
      // the hardcore banner, between the title and ✕, replaces the badge; the death stays a badge
      let w = await sheet({ ...CHARACTER, hardcore: true, ladder: true })
      expect(badges(w)).toEqual(['Ladder'])
      expect(w.get('header .hc-banner').element.nextElementSibling).toBe(w.get('header button.close').element)
      w = await sheet({ ...CHARACTER, hardcore: true, dead: true })
      expect(badges(w)).toEqual(['Dead'])
      expect(w.find('header .hc-banner').exists()).toBe(true)
      // hardcore, alive, without another state: no empty row of state badges
      w = await sheet({ ...CHARACTER, hardcore: true })
      expect(w.findAll('header .badges')).toHaveLength(1)
    })

    it('does not tell the death of a softcore character', async () => {
      const w = await sheet({ ...CHARACTER, dead: true })
      expect(badges(w)).not.toContain('Dead')
      expect(w.find('header .hc-banner').exists()).toBe(false)
    })

    it('closes with the ✕ button', async () => {
      const w = await sheet()
      const close = w.get('header button.close')
      expect(close.attributes('title')).toBe('Close')
      await close.trigger('click')
      expect(w.emitted('close')).toHaveLength(1)
    })

    it('shows the modification date on a short line, the files of the character in its tooltip', async () => {
      // local time, so that the day and the hour shown do not depend on the time zone of the machine
      const lastModified = new Date(2026, 11, 21, 8, 34).getTime()
      const character = { ...CHARACTER, lastModified, files: ['Azula.d2s', 'Azula.key'] }
      const line = async () => {
        const files = (await sheet(character, {}, 'Overview')).get('.files')
        return [text(files.text()), files.attributes('title')]
      }
      expect(await line()).toEqual(['modified 12/21/2026, 08:34 AM', 'Files: Azula.d2s, Azula.key'])
      store.status = { language: 'fr', muleRegex: '' } as Status
      expect(await line()).toEqual(['modifié le 21/12/2026 08:34', 'Fichiers : Azula.d2s, Azula.key'])
    })

    it('tells a partial reading', async () => {
      let w = await sheet()
      expect(w.find('.partial').exists()).toBe(false)
      w = await sheet({ ...CHARACTER, error: 'fin de fichier' })
      expect(w.get('p.partial.error-text').text()).toBe('⚠ Partial read: fin de fichier')
    })

    describe('items twice of a group "only one per inventory"', () => {
      const conflicts = (w: W) => w.findAll('p.carry-conflict').map((p) => p.text())

      it('shows nothing when the inventory has none twice', async () => {
        expect(conflicts(await sheet())).toEqual([])
      })

      it('warns, one line per group, with the names of the items', async () => {
        vi.spyOn(api, 'character').mockResolvedValue({
          items: ITEMS,
          hiddenCells: [],
          hiddenItems: [],
          inventoryCarryConflicts: [{ itemIds: ['Épée', 'Anneau'] }, { itemIds: ['Jah', 'Shako'] }],
          stats: STATS,
          mercenaryStats: null,
        } as never)
        expect(conflicts(await sheet())).toEqual([
          'Inventory: the game allows only one of these, this character holds several: Épée, Anneau.',
          'Inventory: the game allows only one of these, this character holds several: Jah, Shako.',
        ])
        store.status = { language: 'fr', muleRegex: '' } as Status
        expect(conflicts(await overview())[0]).toBe(
          'Inventaire : un seul de ce type est permis par le jeu, ce personnage en a plusieurs : Épée, Anneau.',
        )
      })
    })
  })

  describe('archiving and restoring', () => {
    const ARCHIVED = { ...CHARACTER, archived: true, folder: 'old' }

    /** button that puts the archived character back in the game, in the header of the sheet */
    const restoreButton = (w: W) => w.find('header button.restore')

    it('offers to archive an active character, without a button to put it back in the game', async () => {
      const w = await sheet()
      expect(restoreButton(w).exists()).toBe(false)
      expect(w.find('button.primary').exists()).toBe(false)
      expect(w.get('.actions select option').text()).toBe('Archive to…')
    })

    it('closes the sheet once the character is moved by the list', async () => {
      const w = await sheet()
      w.findComponent({ name: 'MoveMenu' }).vm.$emit('moved')
      expect(w.emitted('close')).toHaveLength(1)
    })

    it('shows the button of an archived one in the header, on the right of the name, from each tab', async () => {
      vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET } as never)
      const w = await overview(ARCHIVED)
      for (const tab of ['Overview', 'Character', 'Skills', 'Quests and Waypoints', 'Items']) {
        await openTab(w, tab)
        expect(currentTab(w)).toBe(tab)
        const button = restoreButton(w)
        expect(button.text()).toBe('Back to active characters')
        expect(button.classes()).toEqual(['primary', 'restore'])
        // after the title (name and badges), before ✕
        expect(button.element.previousElementSibling!.classList.contains('title')).toBe(true)
        expect(button.element.nextElementSibling!.classList.contains('close')).toBe(true)
      }
    })

    it('leaves "Move to…" in the Items tab alone, without a restore button in its bar', async () => {
      const w = await overview(ARCHIVED)
      expect(w.findComponent({ name: 'MoveMenu' }).exists()).toBe(false)
      await openTab(w, 'Items')
      expect(w.get('.actions select option').text()).toBe('Move to…')
      expect(w.find('.actions button').exists()).toBe(false)
    })

    it('names the active mules for an archived mule', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const w = await overview({ ...ARCHIVED, name: 'MuleA' })
      expect(restoreButton(w).text()).toBe('Back to active mules')
    })

    it('in French, the characters or the active mules', async () => {
      store.status = { language: 'fr', muleRegex: '^Mule' } as Status
      expect(restoreButton(await overview(ARCHIVED)).text()).toBe('Remettre dans les personnages actifs')
      expect(restoreButton(await overview({ ...ARCHIVED, name: 'MuleA' })).text()).toBe(
        'Remettre dans les mules actives',
      )
    })

    it('puts an archived character back in the game then closes the sheet', async () => {
      const move = vi.spyOn(api, 'move').mockResolvedValue({ moved: [{ name: 'Azula' }] } as never)
      vi.spyOn(api, 'status').mockResolvedValue({ language: 'en', muleRegex: '' } as Status)
      const w = await overview(ARCHIVED)
      await restoreButton(w).trigger('click')
      await flushPromises()
      expect(move).toHaveBeenCalledWith([{ folder: 'old', name: 'Azula' }], '', { createTarget: false, force: false })
      expect(w.emitted('close')).toHaveLength(1)
    })

    it('keeps the sheet open when the restoring fails', async () => {
      vi.spyOn(api, 'move').mockRejectedValue(new ApiError(500, 'IO', 'disque plein'))
      const w = await sheet(ARCHIVED)
      await restoreButton(w).trigger('click')
      await flushPromises()
      expect(w.emitted('close')).toBeUndefined()
      expect(store.toasts.map((t) => t.text)).toEqual(['disque plein'])
    })
  })

  describe('loading of the items', () => {
    it('shows "Loading…" during the reading', async () => {
      vi.spyOn(api, 'character').mockReturnValue(new Promise(() => {}))
      const w = await sheet()
      expect(w.get('.list .empty').text()).toBe('Loading…')
    })

    it('reads the items of the character, grouped in the order of the game', async () => {
      const w = await sheet({ ...CHARACTER, folder: 'old' })
      expect(api.character).toHaveBeenCalledWith('old', 'Azula')
      expect(groupTitles(w)).toEqual(['Equipment (1)', 'Inventory (2)', 'Belt (1)', 'Horadric Cube (1)'])
      // belt folded by default
      expect(listed(w)).toEqual(['Shako', 'Épée', 'Anneau', 'Jah'])
      expect(w.get('.preview .empty').text()).toBe('Click an item to see its properties.')
    })

    it('describes each row: base when not the name, else category, and the slot of the equipment', async () => {
      const w = await sheet()
      const subs = w.findAll('.list .item .item-text .faint').map((s) => text(s.text()))
      expect(subs).toEqual(['Cat · Head', 'Long Sword', 'Cat', 'Cat'])
      expect(w.get('.list .item .item-text > span').classes()).toContain('q-unique')
    })

    it('gives the hidden cells to the layout', async () => {
      const hidden = [{ location: 'belt', x: 0, y: 0, width: 1, height: 1 }]
      vi.spyOn(api, 'character').mockResolvedValue({
        items: ITEMS,
        hiddenCells: hidden,
        hiddenItems: [],
        inventoryCarryConflicts: [],
        stats: STATS,
        mercenaryStats: null,
      } as never)
      const w = await overview()
      expect(overviewLayout(w).props('hidden')).toEqual(hidden)
    })

    it('gives its hidden items to the layouts, without a row in the list; a click shows their card', async () => {
      const potion = full('Super Healing Potion', 'inventory', { categoryLabel: 'Potion' })
      const quiver = full('Arrows', 'equipped', { categoryLabel: 'Quiver' })
      vi.spyOn(api, 'character').mockResolvedValue({
        ...EMPTY_SHEET,
        items: ITEMS,
        hiddenItems: [potion, quiver],
      } as never)
      const w = await sheet()
      expect(listed(w)).not.toContain('Super Healing Potion')
      expect(groupTitles(w)).toContain('Inventory (2)')
      await openTab(w, 'Overview')
      const layout = overviewLayout(w)
      expect(layout.props('hiddenItems')).toEqual([potion, quiver])
      layout.vm.$emit('select', potion)
      await flushPromises()
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Super Healing Potion' })
      // the equipped quiver is also on the doll of the Character tab
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('hiddenItems')).toEqual([potion, quiver])
    })

    it('gives the name of the character to the layout (never a Horadric Cube for a mule)', async () => {
      const w = await overview()
      expect(overviewLayout(w).props('name')).toBe('Azula')
    })

    it('shows the error of the reading, without statistics in the Character tab', async () => {
      vi.spyOn(api, 'character').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'introuvable'))
      const w = await sheet()
      expect(store.toasts.map((t) => t.text)).toEqual(['introuvable'])
      expect(w.get('.list .empty').text()).toBe('No items')
      await openTab(w, 'Character')
      expect(tabPanel(w).text()).toBe('')
    })

    it('reads the items again, the chosen one staying chosen while it is there', async () => {
      const w = await sheet()
      await w.findAll('.list .item')[1].trigger('click')
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Épée' })
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(api.character).toHaveBeenCalledTimes(2)
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Épée' })
      vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: [ITEMS[0]] } as never)
      await w.setProps({ character: { ...CHARACTER } })
      await flushPromises()
      expect(tooltipItem(w).exists()).toBe(false)
    })
  })

  describe('selection', () => {
    it('shows the card of the item clicked in the list', async () => {
      const w = await sheet()
      await w.findAll('.list .item')[2].trigger('click')
      expect(w.get('.list .item.sel').text()).toContain('Anneau')
      for (const name of ['ItemTooltip', 'ItemSize', 'SetPanel', 'UniquePanel', 'RunewordPanel'])
        expect(w.findComponent({ name }).props('item')).toMatchObject({ name: 'Anneau' })
      expect(w.findComponent({ name: 'SetPanel' }).props('itemId')).toBe('Anneau')
      expect(w.findComponent({ name: 'RunewordPanel' }).props('itemId')).toBe('Anneau')
      // links to the owners
      for (const name of ['SetPanel', 'UniquePanel', 'RunewordPanel'])
        expect(w.findComponent({ name }).props('readOnly'), name).toBe(false)
      expect(w.find('.preview .empty').exists()).toBe(false)
    })

    it('or in the layout', async () => {
      const w = await overview()
      overviewLayout(w).vm.$emit('select', ITEMS[4])
      await flushPromises()
      await openTab(w, 'Items')
      expect(w.get('.list .item.sel').text()).toContain('Jah')
    })
  })

  describe('requirements of the items', () => {
    const MERC_ITEM = full('Insight', 'mercenary')
    const MERC_STATS: MercenaryStats = {
      level: 75,
      base: statValues(),
      equipped: statValues({ strength: 90, dexterity: 40 }),
      equippedSources: breakdown(),
      defense: { base: 0, withItems: 0, sources: [] },
      damage: [],
      unusableItems: [],
    }
    const wearer = (w: W) => tooltipItem(w).props('wearer')
    const pick = async (w: W, r: ItemRecord) => {
      overviewLayout(w).vm.$emit('select', r)
      await flushPromises()
    }
    const withMerc = (mercenaryStats: MercenaryStats | null) =>
      vi.spyOn(api, 'character').mockResolvedValue({
        ...EMPTY_SHEET,
        items: [...ITEMS, MERC_ITEM],
        mercenaryStats,
      } as never)

    it('judged for the character, with its items and the weapon set shown', async () => {
      const w = await overview()
      await pick(w, ITEMS[2])
      expect(wearer(w)).toEqual({ level: 80, strength: 100, dexterity: 50, classId: 1 })
      expect(overviewLayout(w).props('weaponSet')).toBe(0)
      overviewLayout(w).vm.$emit('update:weaponSet', 1)
      await flushPromises()
      expect(wearer(w)).toEqual({ level: 80, strength: 120, dexterity: 60, classId: 1 })
    })

    it('judged for the mercenary for its items, without a class', async () => {
      withMerc(MERC_STATS)
      const w = await overview()
      await pick(w, MERC_ITEM)
      expect(wearer(w)).toEqual({ level: 75, strength: 90, dexterity: 40, classId: null })
    })

    it('never judged for a mercenary without statistics', async () => {
      withMerc(null)
      const w = await overview()
      await pick(w, MERC_ITEM)
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Insight' })
      expect(wearer(w)).toBeUndefined()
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

  describe('Character and Mercenary tabs', () => {
    const line = (value: number) => ({ kind: 'item' as const, name: 'Shako', pieces: null, itemId: null, value })
    const SET_I = statValues({ strength: 45 })
    const SET_II = statValues({ strength: 60 })
    const STATS: CharacterStats = {
      unusedStatPoints: 5,
      unusedSkillPoints: 1,
      base: statValues(),
      equipped: [SET_I, SET_II],
      equippedSources: [breakdown({ strength: [line(45)] }), breakdown({ strength: [line(60)] })],
      unusableItems: [['Shako'], ['Épée']],
    }
    const MERC: MercenaryStats = {
      level: 72,
      base: statValues({ strength: 100 }),
      equipped: statValues({ strength: 130 }),
      equippedSources: breakdown({ strength: [line(130)] }),
      defense: { base: 200, withItems: 450, sources: [] },
      damage: [{ kind: 'cold', min: 5, max: 12, seconds: null, sources: [] }],
      unusableItems: ['Insight'],
    }
    const INFO: MercenaryInfo = {
      name: 'Hazade',
      kind: 'Desert Mercenary',
      act: 2,
      difficulty: 2,
      variant: 'Prayer',
      variantSkill: 'Prayer',
      variantSkillLevel: 15,
      variantSkillLevelWithItems: 15,
      variantSkillLevelSources: [{ kind: 'base', name: null, pieces: null, itemId: null, value: 15 }],
      auras: [],
      dead: false,
      level: 72,
      experience: 150,
      levelExperience: 100,
      nextLevelExperience: 200,
    }
    const MERC_ITEM = full('Insight', 'mercenary')
    const WITH_MERC = { ...CHARACTER, hasMercenary: true }
    type Answer = {
      mercenaryStats?: MercenaryStats | null
      mercenary?: MercenaryInfo | null
      items?: ItemRecord[]
      experience?: CharacterExperience | null
    }
    const answer = (over: Answer = {}) =>
      vi.spyOn(api, 'character').mockResolvedValue({
        ...EMPTY_SHEET,
        items: ITEMS,
        stats: STATS,
        mercenaryStats: null,
        mercenary: null,
        ...over,
      } as never)
    const wearer = (w: W, who: 'character' | 'mercenary') => tabPanel(w).find(`.wearer.${who}`)
    /** subtitles of the statistics columns of a wearer, column by column */
    const columns = (w: W, who: 'character' | 'mercenary') =>
      wearer(w, who)
        .findAll('.stats-column')
        .map((c) => c.findAll('.panel-title').map((h) => h.text()))
    /** rows of the tab of a wearer (those of the `.merc-body` block for the mercenary), each one the list of its
     * cells: the doll ("doll"), the subtitles of a statistics column, or the panel of the auras ("auras") */
    const rows = (w: W, who: 'character' | 'mercenary' = 'character') =>
      [...(who === 'character' ? wearer(w, who) : wearer(w, who).get('.merc-body')).element.children].map((row) =>
        row.classList.contains('merc-auras-row')
          ? ['auras']
          : [...row.querySelectorAll('.wearer-doll, .stats-column')].map((c) =>
              c.classList.contains('wearer-doll')
                ? 'doll'
                : [...c.querySelectorAll('.panel-title')].map((h) => h.textContent).join(' + '),
            ),
      )
    /** part of the statistics under a subtitle: the subtitle and its table */
    const column = (w: W, who: 'character' | 'mercenary', title: string) =>
      new DOMWrapper(
        wearer(w, who)
          .findAll('.panel-title')
          .find((h) => h.text() === title)!.element.parentElement!,
      )
    /** base strength and strength with items of a column */
    const strength = (w: W, who: 'character' | 'mercenary', title: string) =>
      column(w, who, title)
        .findAll('tbody tr')[0]
        .findAll('td')
        .map((c) => c.text())

    it('Character: its doll and its statistics, then below its resistances and the others side by side', async () => {
      answer()
      const w = await sheet(CHARACTER, {}, 'Character')
      expect(tabPanel(w).find('.group-title').exists()).toBe(false)
      expect(tabPanel(w).findAll('.wearer')).toHaveLength(1)
      const own = wearer(w, 'character')
      const doll = layoutPart(w, 'equipment')
      expect(own.get('.wearer-body').element.firstElementChild).toBe(doll.element)
      expect(doll.props()).toMatchObject({ name: 'Azula', items: ITEMS, weaponSet: 0 })
      expect(layoutPart(w, 'mercenary')).toBeUndefined()
      expect(rows(w)).toEqual([
        ['doll', 'Statistics'],
        ['Resistances', 'Other'],
      ])
      expect(strength(w, 'character', 'Statistics')).toEqual(['30', '45'])
      expect(column(w, 'character', 'Statistics').text()).toContain('Stat points remaining55')
      expect(column(w, 'character', 'Resistances').findAll('table.resistances tbody tr')).toHaveLength(4)
      expect(column(w, 'character', 'Other').get('.none').text()).toBe('—')
      doll.vm.$emit('update:weaponSet', 1)
      await flushPromises()
      expect(layoutPart(w, 'equipment').props('weaponSet')).toBe(1)
      expect(strength(w, 'character', 'Statistics')).toEqual(['30', '60'])
    })

    it('Character: its level and its experience bar at the top, above its doll and its statistics', async () => {
      answer({ experience: { experience: 150, levelExperience: 100, nextLevelExperience: 300 } })
      const w = await sheet(CHARACTER, {}, 'Character')
      const xp = tabPanel(w).get('.character-xp')
      expect(tabPanel(w).element.firstElementChild).toBe(xp.element)
      expect(xp.findComponent({ name: 'ExperienceBar' }).props()).toEqual({
        level: 80,
        experience: 150,
        levelExperience: 100,
        nextLevelExperience: 300,
      })
      expect(xp.get('.xp-level').text()).toBe('Level 80')
      expect(xp.get('.xp-text').text()).toBe('Experience: 150 (25%)')
    })

    it('Character: neither level nor experience bar without a known experience', async () => {
      answer()
      const w = await sheet(CHARACTER, {}, 'Character')
      expect(tabPanel(w).find('.character-xp').exists()).toBe(false)
      expect(tabPanel(w).find('[role="progressbar"]').exists()).toBe(false)
    })

    it('Character and Mercenary: each statistics column has the class of its part', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet(WITH_MERC, {}, 'Character')
      const parts = (who: 'character' | 'mercenary') =>
        wearer(w, who)
          .findAll('.stats-column')
          .map((c) => c.classes().filter((k) => k !== 'stats-column' && k !== 'panel'))
      expect(parts('character')).toEqual([['stats-main'], ['stats-resistances'], ['stats-others']])
      await openTab(w, 'Mercenary')
      expect(parts('mercenary')).toEqual([['stats-main'], ['stats-resistances'], ['stats-others']])
    })

    it('Character and Mercenary: each statistics column is a panel, its title inside', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet(WITH_MERC, {}, 'Character')
      /** title of each statistics column, read in the first child of its panel */
      const panels = (who: 'character' | 'mercenary') =>
        wearer(w, who)
          .findAll('.stats-column')
          .map((c) => {
            const title = c.element.firstElementChild!
            return [c.classes('panel'), title.className, title.textContent]
          })
      expect(panels('character')).toEqual([
        [true, 'panel-title', 'Statistics'],
        [true, 'panel-title', 'Resistances'],
        [true, 'panel-title', 'Other'],
      ])
      await openTab(w, 'Mercenary')
      expect(panels('mercenary')).toEqual([
        [true, 'panel-title', 'Statistics'],
        [true, 'panel-title', 'Resistances'],
        [true, 'panel-title', 'Other'],
      ])
    })

    it('the weapon set chosen on the Overview is the one of the Character tab', async () => {
      answer()
      const w = await overview()
      overviewLayout(w).vm.$emit('update:weaponSet', 1)
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('weaponSet')).toBe(1)
      expect(strength(w, 'character', 'Statistics')).toEqual(['30', '60'])
    })

    it('Mercenary: its card, its doll and its statistics, then below its resistances and the others', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
      const w = await sheet(WITH_MERC, {}, 'Mercenary')
      expect(tabPanel(w).findAll('.wearer')).toHaveLength(1)
      const merc = wearer(w, 'mercenary')
      const children = [...merc.element.children]
      const card = merc.findComponent({ name: 'MercenaryCard' })
      expect(card.props('mercenary')).toEqual(INFO)
      expect(children.indexOf(card.element)).toBe(0)
      // the two rows of statistics in a block at the width of the wider one, that the auras do not exceed
      const body = merc.get('.merc-body')
      expect(children.indexOf(body.element)).toBe(1)
      expect(rows(w, 'mercenary')).toEqual([
        ['doll', 'Statistics'],
        ['Resistances', 'Other'],
      ])
      expect(body.element.lastElementChild!.classList.contains('stats-row')).toBe(true)
      const doll = layoutPart(w, 'mercenary')
      expect(merc.get('.wearer-body').element.firstElementChild).toBe(doll.element)
      expect(doll.props()).toMatchObject({ name: 'Azula', items: [...ITEMS, MERC_ITEM], hasMercenary: true })
      expect(layoutPart(w, 'equipment')).toBeUndefined()
      expect(columns(w, 'mercenary')).toEqual([['Statistics'], ['Resistances'], ['Other']])
      expect(strength(w, 'mercenary', 'Statistics')).toEqual(['100', '130'])
      // its defence and its damage with its main statistics, only there; each panel shows its part
      const tables = (title: string) =>
        column(w, 'mercenary', title)
          .findAll('table')
          .map((t) => t.classes().join(' '))
      expect(tables('Statistics')).toEqual(['stats', 'stats combat'])
      expect(tables('Resistances')).toEqual(['resistances'])
      expect(tables('Other')).not.toContain('stats combat')
      const panels = w.findAllComponents({ name: 'StatsPanel' })
      expect(panels.map((p) => [p.props('only'), p.props('defense'), p.props('damage')])).toEqual([
        ['main', MERC.defense, MERC.damage],
        ['resistances', undefined, []],
        ['others', undefined, []],
      ])
      for (const p of panels)
        expect(p.props()).toMatchObject({
          base: MERC.base,
          equipped: MERC.equipped,
          sources: MERC.equippedSources,
        })
      expect(column(w, 'mercenary', 'Statistics').text()).not.toContain('points')
      expect(tabPanel(w).find('.group-title').exists()).toBe(false)
    })

    it('Mercenary: the auras of its items under the row of its doll; an item clicked there is chosen', async () => {
      const auras = [
        {
          skill: 'Meditation',
          name: 'Meditation',
          element: null,
          level: 17,
          sources: [{ kind: 'item' as const, name: 'Insight', pieces: null, itemId: 'Insight', value: 17 }],
        },
      ]
      answer({ mercenaryStats: MERC, mercenary: { ...INFO, auras }, items: [...ITEMS, MERC_ITEM] })
      const w = await sheet(WITH_MERC, {}, 'Mercenary')
      const merc = wearer(w, 'mercenary')
      const panel = merc.findComponent({ name: 'MercenaryAuras' })
      expect(panel.props('auras')).toEqual(auras)
      // under the two rows of statistics, in the block at their width: not wider than them
      expect(rows(w, 'mercenary')).toEqual([['doll', 'Statistics'], ['Resistances', 'Other'], ['auras']])
      expect(merc.get('.stats-row').element.nextElementSibling).toBe(panel.element)
      expect(panel.element.parentElement).toBe(merc.get('.merc-body').element)
      expect(panel.get('.panel-title').text()).toBe('Auras')
      await panel.get('button.link').trigger('click')
      expect(currentTab(w)).toBe('Mercenary')
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Insight' })
      expect(layoutPart(w, 'mercenary').props('selectedId')).toBe('Insight')
    })

    describe('aura of the mercenary detailed on the right', () => {
      /** Conviction of Infinity, for the item of the mercenary ("Insight" here) */
      const CONVICTION = {
        skill: 'Conviction',
        name: 'Conviction',
        element: null,
        level: 12,
        sources: [{ kind: 'item' as const, name: 'Insight', pieces: null, itemId: 'Insight', value: 12 }],
      }
      const withAura = (mercenary: MercenaryInfo | null = { ...INFO, auras: [CONVICTION] }) =>
        answer({ mercenaryStats: MERC, mercenary, items: [...ITEMS, MERC_ITEM] })
      const auras = (w: W) => tabPanel(w).getComponent({ name: 'MercenaryAuras' })
      const detail = (w: W) => w.get('.preview').findComponent({ name: 'SkillDetails' })
      /** aura chosen in the panel of the auras */
      const choose = async (w: W, skill: string | null) => {
        auras(w).vm.$emit('select', skill)
        await flushPromises()
      }

      it('a chosen aura is detailed on the right, in the place of the card of the chosen item', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        layoutPart(w, 'mercenary').vm.$emit('select', MERC_ITEM)
        await flushPromises()
        expect(auras(w).props('selectedId')).toBeNull()
        await choose(w, 'Conviction')
        expect(auras(w).props('selectedId')).toBe('Conviction')
        expect(detail(w).props('skill')).toEqual(CONVICTION)
        expect(tooltipItem(w).exists()).toBe(false)
        // the item is no longer chosen: closing the aura invites to click an item
        expect(layoutPart(w, 'mercenary').props('selectedId')).toBeUndefined()
        detail(w).vm.$emit('back')
        await flushPromises()
        expect(detail(w).exists()).toBe(false)
        expect(auras(w).props('selectedId')).toBeNull()
        expect(w.get('.preview .empty').text()).toBe('Click an item to see its properties.')
      })

      it('choosing it again goes back to the usual column', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        await choose(w, 'Conviction')
        await choose(w, null)
        expect(detail(w).exists()).toBe(false)
        expect(w.find('.preview .empty').exists()).toBe(true)
      })

      it('a chosen item (doll, link of the panel or of the detail) replaces the aura, the tab kept', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        const picks: (() => void)[] = [
          () => layoutPart(w, 'mercenary').vm.$emit('select', MERC_ITEM),
          () => auras(w).vm.$emit('pick', 'Insight'),
          () => detail(w).vm.$emit('pick', 'Insight'),
        ]
        for (const pick of picks) {
          await choose(w, 'Conviction')
          pick()
          await flushPromises()
          expect(currentTab(w)).toBe('Mercenary')
          expect(detail(w).exists()).toBe(false)
          expect(auras(w).props('selectedId')).toBeNull()
          expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Insight' })
          expect(layoutPart(w, 'mercenary').props('selectedId')).toBe('Insight')
        }
      })

      it('the choice is forgotten when the tab or the character changes', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        await choose(w, 'Conviction')
        await openTab(w, 'Character')
        expect(detail(w).exists()).toBe(false)
        await openTab(w, 'Mercenary')
        expect(auras(w).props('selectedId')).toBeNull()
        await choose(w, 'Conviction')
        await w.setProps({ character: { ...WITH_MERC, id: 'other', name: 'Other' } })
        await flushPromises()
        await openTab(w, 'Mercenary')
        expect(auras(w).props('selectedId')).toBeNull()
      })

      it('follows the sheet read again; an aura gone, or the mercenary, gives the usual column back', async () => {
        withAura()
        const w = await sheet(WITH_MERC, {}, 'Mercenary')
        await choose(w, 'Conviction')
        const raised = { ...CONVICTION, level: 15 }
        withAura({ ...INFO, auras: [raised] })
        await w.setProps({ character: { ...WITH_MERC } })
        await flushPromises()
        expect(detail(w).props('skill')).toEqual(raised)
        withAura({ ...INFO, auras: [] })
        await w.setProps({ character: { ...WITH_MERC } })
        await flushPromises()
        expect(detail(w).exists()).toBe(false)
        withAura({ ...INFO, auras: [raised] })
        await w.setProps({ character: { ...WITH_MERC } })
        await flushPromises()
        expect(detail(w).exists()).toBe(true)
        withAura(null)
        await w.setProps({ character: { ...WITH_MERC } })
        await flushPromises()
        expect(currentTab(w)).toBe('Mercenary')
        expect(detail(w).exists()).toBe(false)
        expect(w.find('.preview .empty').exists()).toBe(true)
      })
    })

    it('shows the tab of the mercenary as soon as it has a doll, items, statistics or a name', async () => {
      const merc = async (character: CharacterInfo, over: Answer) => {
        answer(over)
        const w = await sheet(character, {}, 'Mercenary')
        return {
          doll: layoutPart(w, 'mercenary') !== undefined,
          card: wearer(w, 'mercenary').findComponent({ name: 'MercenaryCard' }).exists(),
          stats: columns(w, 'mercenary').length,
        }
      }
      expect(await merc(WITH_MERC, {})).toEqual({ doll: true, card: false, stats: 0 })
      expect(await merc(CHARACTER, { items: [...ITEMS, MERC_ITEM] })).toEqual({ doll: true, card: false, stats: 0 })
      expect(await merc(CHARACTER, { mercenaryStats: MERC })).toEqual({ doll: true, card: false, stats: 3 })
      expect(await merc(CHARACTER, { mercenary: INFO })).toEqual({ doll: true, card: true, stats: 0 })
    })

    it('selects and marks the item clicked in each doll of the Overview', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
      const w = await overview(WITH_MERC)
      overviewLayout(w).vm.$emit('select', MERC_ITEM)
      await flushPromises()
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Insight' })
      expect(overviewLayout(w).props('selectedId')).toBe('Insight')
      overviewLayout(w).vm.$emit('select', ITEMS[0])
      await openTab(w, 'Items')
      expect(w.get('.list .item.sel').text()).toContain('Shako')
    })

    it('and in the dolls of the Character and Mercenary tabs', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
      const w = await sheet(WITH_MERC, {}, 'Mercenary')
      layoutPart(w, 'mercenary').vm.$emit('select', MERC_ITEM)
      await flushPromises()
      expect(layoutPart(w, 'mercenary').props('selectedId')).toBe('Insight')
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('selectedId')).toBe('Insight')
      layoutPart(w, 'equipment').vm.$emit('select', ITEMS[0])
      await flushPromises()
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Shako' })
    })

    it('gives each column the detail by source of its values, the one of the weapon set shown', async () => {
      answer({ mercenaryStats: MERC })
      const w = await sheet(CHARACTER, {}, 'Character')
      const sources = () => w.findAllComponents({ name: 'StatsPanel' }).map((p) => p.props('sources'))
      expect(sources()).toEqual(Array(3).fill(STATS.equippedSources[0]))
      layoutPart(w, 'equipment').vm.$emit('update:weaponSet', 1)
      await flushPromises()
      expect(sources()).toEqual(Array(3).fill(STATS.equippedSources[1]))
      await openTab(w, 'Mercenary')
      expect(sources()).toEqual(Array(3).fill(MERC.equippedSources))
    })

    it('gives the dolls of each tab the unusable items of the character and of the mercenary', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO, items: [...ITEMS, MERC_ITEM] })
      const w = await sheet(WITH_MERC, {}, 'Overview')
      expect(overviewLayout(w).props('unusable')).toEqual(STATS.unusableItems)
      expect(overviewLayout(w).props('mercenaryUnusable')).toEqual(['Insight'])
      await openTab(w, 'Character')
      expect(layoutPart(w, 'equipment').props('unusable')).toEqual(STATS.unusableItems)
      await openTab(w, 'Mercenary')
      expect(layoutPart(w, 'mercenary').props('mercenaryUnusable')).toEqual(['Insight'])
    })

    it('marks no item of the mercenary without its statistics, nor any item without a sheet read', async () => {
      answer()
      const w = await sheet(WITH_MERC, {}, 'Overview')
      expect(overviewLayout(w).props('mercenaryUnusable')).toBeUndefined()
      await openTab(w, 'Mercenary')
      expect(layoutPart(w, 'mercenary').props('mercenaryUnusable')).toBeUndefined()
      vi.spyOn(api, 'character').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'introuvable'))
      const failed = await sheet(WITH_MERC, {}, 'Overview')
      expect(overviewLayout(failed).props('unusable')).toBeUndefined()
    })

    it('gives the mercenary alone its defence and its damage, in its main statistics', async () => {
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet(WITH_MERC, {}, 'Character')
      const panels = () =>
        w.findAllComponents({ name: 'StatsPanel' }).map((p) => [p.props('defense'), p.props('damage')])
      expect(panels()).toEqual(Array(3).fill([undefined, []]))
      await openTab(w, 'Mercenary')
      expect(panels()).toEqual([[MERC.defense, MERC.damage], ...Array(2).fill([undefined, []])])
      expect(wearer(w, 'mercenary').get('table.combat tr:nth-child(2) td').text()).toBe('5–12')
    })

    it('in French', async () => {
      store.status = { language: 'fr' } as Status
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet(WITH_MERC, {}, 'Personnage')
      expect(rows(w)).toEqual([['doll', 'Statistiques'], ['Résistances', 'Autres']])
      await openTab(w, 'Mercenaire')
      expect(rows(w, 'mercenary')).toEqual([
        ['doll', 'Statistiques'],
        ['Résistances', 'Autres'],
      ])
    })

    it('for a mule: its statistics and the card of its mercenary, without a doll', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      answer({ mercenaryStats: MERC, mercenary: INFO })
      const w = await sheet({ ...WITH_MERC, name: 'MuleA' }, {}, 'Character')
      expect(rows(w)).toEqual([['Statistics'], ['Resistances', 'Other']])
      expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
      await openTab(w, 'Mercenary')
      expect(wearer(w, 'mercenary').findComponent({ name: 'MercenaryCard' }).exists()).toBe(true)
      expect(w.findComponent({ name: 'CharacterLayout' }).exists()).toBe(false)
      expect(rows(w, 'mercenary')).toEqual([['Statistics'], ['Resistances', 'Other']])
    })

    it('shows none during the reading', async () => {
      vi.spyOn(api, 'character').mockReturnValue(new Promise(() => {}))
      const w = await sheet(CHARACTER, {}, 'Character')
      expect(tabPanel(w).text()).toBe('Loading…')
      expect(w.find('.wearer').exists()).toBe(false)
    })
  })

  describe('free space of a mule', () => {
    it('is shown for a mule only', async () => {
      const w = await overview()
      expect(w.findComponent({ name: 'FreeSpacePanel' }).exists()).toBe(false)
    })

    it('in the Overview, above the grids that it highlights at the hovered spots', async () => {
      store.status = { language: 'en', muleRegex: '^Mule' } as Status
      const w = await overview({ ...CHARACTER, name: 'MuleA' })
      const panel = w.findComponent({ name: 'FreeSpacePanel' })
      expect(panel.element.parentElement).toBe(tabPanel(w).element)
      expect(panel.element.nextElementSibling).toBe(overviewLayout(w).element)
      expect(panel.props('items')).toEqual(ITEMS)
      const spots = [{ location: 'stash', x: 1, y: 2, width: 2, height: 3 }]
      panel.vm.$emit('highlight', spots)
      await flushPromises()
      expect(overviewLayout(w).props('highlight')).toEqual(spots)
      expect(w.findAllComponents({ name: 'CharacterLayout' })).toHaveLength(1)
      for (const label of ['Character', 'Items']) {
        await openTab(w, label)
        expect(w.findComponent({ name: 'FreeSpacePanel' }).exists(), label).toBe(false)
      }
    })
  })

  describe('item asked by another screen', () => {
    it('selects the item, unfolds its group, clears the filter and brings it into view', async () => {
      const drawer = document.createElement('div')
      drawer.className = 'drawer'
      document.body.appendChild(drawer)
      const w = await sheet(CHARACTER, { attach: drawer })
      await w.get('input.filter').setValue('Jah')
      await w.setProps({ focus: { itemId: 'potion', seq: 1 } })
      await flushPromises()
      expect((w.get('input.filter').element as HTMLInputElement).value).toBe('')
      expect(w.get('.list .item.sel').text()).toContain('potion')
      expect(scrolled).toEqual([w.get('.list .item.sel').element])
      w.unmount()
      drawer.remove()
    })

    it('goes to the Items tab to show it in the list', async () => {
      const w = await overview()
      await w.setProps({ focus: { itemId: 'Jah', seq: 1 } })
      await flushPromises()
      expect(currentTab(w)).toBe('Items')
      expect(w.get('.list .item.sel').text()).toContain('Jah')
      expect(tooltipItem(w).props('item')).toMatchObject({ name: 'Jah' })
    })

    it('waits for the reading of the items of another character to select it', async () => {
      let resolve!: (v: unknown) => void
      const w = await sheet()
      vi.spyOn(api, 'character').mockReturnValue(new Promise((r) => (resolve = r)) as never)
      await w.setProps({ character: { ...CHARACTER, id: '/Autre', name: 'Autre' }, focus: { itemId: 'Jah', seq: 1 } })
      expect(w.find('.item.sel').exists()).toBe(false)
      resolve({ ...EMPTY_SHEET, items: [...ITEMS] })
      await flushPromises()
      expect(w.get('.list .item.sel').text()).toContain('Jah')
    })

    it('ignores an absent item and a request already handled', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'absent', seq: 1 } })
      expect(w.find('.item.sel').exists()).toBe(false)
      await w.setProps({ focus: { itemId: 'Jah', seq: 2 } })
      await w.findAll('.list .item')[0].trigger('click')
      await w.setProps({ focus: { itemId: 'Jah', seq: 2 } })
      expect(w.get('.list .item.sel').text()).toContain('Shako')
      await w.setProps({ focus: null })
      expect(w.get('.list .item.sel').text()).toContain('Shako')
    })

    it('a click folds the group opened for the item when it is folded by default, not remembered', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'potion', seq: 1 } })
      expect(listed(w)).toContain('potion')
      await groupButton(w, 'Belt').trigger('click')
      expect(listed(w)).not.toContain('potion')
      expect(localStorage.getItem('d2r.collapsedGroups')).toBeNull()
    })

    it('a click folds the group opened for the item when it was unfolded, and remembers it', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'Jah', seq: 1 } })
      await groupButton(w, 'Horadric Cube').trigger('click')
      expect(listed(w)).not.toContain('Jah')
      expect(JSON.parse(localStorage.getItem('d2r.collapsedGroups')!)).toEqual(['belt', 'cube'])
    })

    it('forgets the groups opened by force when the character changes', async () => {
      const w = await sheet()
      await w.setProps({ focus: { itemId: 'potion', seq: 1 } })
      expect(listed(w)).toContain('potion')
      await w.setProps({ character: { ...CHARACTER, id: '/Autre', name: 'Autre' } })
      await flushPromises()
      expect(listed(w)).not.toContain('potion')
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
      hiddenItems: [],
      inventoryCarryConflicts: [],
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
      const add = vi.spyOn(api, 'addToBuffer').mockResolvedValue(bufferView({ entries: [buffered('/Azula#4', 'Épée')] }))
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

describe('item card of the Overview, floating beside the grids', () => {
  const CARD_STUBS = STUBS.filter((s) => s !== 'CharacterLayout')
  const at = (r: ItemRecord, x: number, y = 0) => ({ ...r, x, y })
  const HELM = at(full('Shako', 'equipped', {}, 'Equipment — Head'), 1)
  const SWORD = at(full('Épée', 'inventory', {}, 'Inventory'), 0)
  const RING = at(full('Anneau', 'inventory'), 3)
  const RUNE = at(full('Jah', 'stash'), 2)
  const POTION = at(full('potion', 'belt'), 0)
  const PLACED = [HELM, SWORD, RING, RUNE, POTION].map((r) => ({
    ...r,
    ownerType: 'character',
    ownerId: '/Azula',
    ownerName: 'Azula',
    ownerClass: 'Sorceress',
  })) as ItemRecord[]

  /**
   * what a browser would measure in a window of 1440 × 900 px: the doll scrolled above the tab bar, the inventory with
   * room on its right, the stash without
   */
  function rect(this: Element) {
    if (this.matches('.card-column')) return new DOMRect(0, 0, 300, 400)
    if (this.matches('.subtabs')) return new DOMRect(540, 220, 860, 40)
    if (this.matches('.body')) return new DOMRect(540, 260, 860, 600)
    if (this.matches('.layout-panels')) return new DOMRect(540, 350, 400, 400)
    if (this.matches('.doll')) return new DOMRect(540, 100, 100, 200)
    const rows = (this as HTMLElement).style.getPropertyValue('--rows')
    if (rows === '4') return new DOMRect(580, 380, 280, 110)
    if (rows === '10') return new DOMRect(880, 400, 280, 280)
    return new DOMRect()
  }

  beforeEach(() => {
    localStorage.clear()
    vi.stubGlobal('innerWidth', 1440)
    vi.stubGlobal('innerHeight', 900)
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(rect)
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: PLACED } as never)
  })
  afterEach(() => {
    vi.mocked(Element.prototype.getBoundingClientRect).mockRestore()
    vi.unstubAllGlobals()
    document.body.replaceChildren()
  })

  async function overview(props: Record<string, unknown> = {}) {
    const w = mount(CharacterDetail, {
      props: { character: CHARACTER, folders: [], ...props },
      global: { stubs: CARD_STUBS },
      attachTo: document.body,
    })
    await flushPromises()
    return w
  }
  type W = Awaited<ReturnType<typeof overview>>
  const tile = (w: W, name: string) => w.get<HTMLElement>(`.tile[title="${name}"]`)
  /** click of the pointer: the press, the focus that the browser gives or takes, then the click */
  async function click(el: Element) {
    el.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    const target = el.closest<HTMLElement>('button, input, [tabindex]')
    if (target) target.focus()
    else (document.activeElement as HTMLElement).blur()
    el.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()
  }
  const open = (w: W, name: string) => click(tile(w, name).element)
  const card = (w: W) => w.find<HTMLElement>('.card-column')
  const shown = (w: W) => w.findComponent({ name: 'ItemTooltip' }).props('item').name
  const place = (w: W) => {
    const { left, top, transform } = card(w).element.style
    return { left, top, transform }
  }
  async function drag(w: W) {
    const band = w.get('.where')
    await band.trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
    await band.trigger('pointermove', { clientX: 30, clientY: 25 })
    await band.trigger('pointerup')
  }

  it('leaves the whole width to the grids: no right column in the Overview, unlike the other tabs', async () => {
    const w = await overview()
    expect(w.find('.preview-column').exists()).toBe(false)
    expect(w.get('.body').classes()).toContain('whole')
    await openTab(w, 'Character')
    expect(w.find('.preview-column').exists()).toBe(true)
    expect(w.get('.body').classes()).not.toContain('whole')
  })

  it('floats, its band naming the owner, the place and the size of the item', async () => {
    const w = await overview()
    expect(card(w).exists()).toBe(false)
    await open(w, 'Épée')
    expect(card(w).classes()).toEqual(expect.arrayContaining(['floating', 'item-card']))
    // above the frames of the page, at the corner of the positioned element from which its place is measured
    expect(card(w).element.parentElement).toBe(w.get('.body > .item-cards').element)
    expect(shown(w)).toBe('Épée')
    expect(w.findAll('.where > div').map((d) => d.text())).toEqual(['Owner: Azula (Sorceress)', 'Location: Inventory'])
    expect(w.get('.where').findComponent({ name: 'ItemSize' }).props('item')).toMatchObject({ name: 'Épée' })
  })

  it.each([
    ['on the right of the grid of the item', 'Épée', { left: '330px', top: '120px' }],
    ['on the left of a grid without room on its right', 'Jah', { left: '30px', top: '140px' }],
    ['beside the equipment, never above the tab bar', 'Shako', { left: '110px', top: '-40px' }],
  ])('opens 10 px away, %s', async (_, name, expected) => {
    const w = await overview()
    await open(w, name)
    expect(place(w)).toMatchObject(expected)
  })

  it('keeps the place where it was moved while it shows the same item', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await drag(w)
    await open(w, 'Épée')
    expect(place(w)).toEqual({ left: '330px', top: '120px', transform: 'translate(20px, 15px)' })
  })

  it('opens again beside its grid for another item, the move forgotten, even in the same grid', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await drag(w)
    await open(w, 'Anneau')
    expect(shown(w)).toBe('Anneau')
    expect(place(w)).toEqual({ left: '330px', top: '120px', transform: '' })
    await open(w, 'Jah')
    expect(place(w)).toEqual({ left: '30px', top: '140px', transform: '' })
  })

  it('opens beside the whole layout for an item that has no tile, chosen in the Items tab', async () => {
    localStorage.setItem('d2r.collapsedGroups', '[]')
    const w = await overview()
    await openTab(w, 'Items')
    await w.findAll('.list .item').find((b) => b.text().includes('potion'))!.trigger('click')
    await openTab(w, 'Overview')
    expect(shown(w)).toBe('potion')
    expect(place(w)).toMatchObject({ left: '410px', top: '90px' })
    // nothing to give the focus back to
    await w.get('.where button.close').trigger('click')
    expect(card(w).exists()).toBe(false)
  })

  it('takes the focus of the tile that opens it, and gives it back when it is closed by its cross', async () => {
    const w = await overview()
    await open(w, 'Épée')
    expect(document.activeElement).toBe(card(w).element)
    await click(w.get('.where button.close').element)
    expect(card(w).exists()).toBe(false)
    expect(w.find('.tile.sel').exists()).toBe(false)
    expect(document.activeElement).toBe(tile(w, 'Épée').element)
  })

  it('leaves the focus on the tab that shows it again', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await click(tabButton(w, 'Character').element)
    await click(tabButton(w, 'Overview').element)
    expect(shown(w)).toBe('Épée')
    expect(document.activeElement).toBe(tabButton(w, 'Overview').element)
  })

  const press = async (el: Element, key: string) => {
    el.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }))
    await flushPromises()
  }

  it('is closed by Escape, wherever the focus is, and by no other key', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await press(card(w).element, 'Enter')
    expect(card(w).exists()).toBe(true)
    await press(document.body, 'Escape')
    expect(card(w).exists()).toBe(false)
    expect(document.activeElement).toBe(tile(w, 'Épée').element)
  })

  it('stays open when Escape closes a window or a menu', async () => {
    const w = await overview()
    await open(w, 'Épée')
    const dialog = document.createElement('div')
    dialog.setAttribute('aria-modal', 'true')
    const menu = document.createElement('div')
    menu.className = 'floats'
    for (const above of [dialog, menu]) {
      document.body.append(above)
      await press(above, 'Escape')
      expect(card(w).exists()).toBe(true)
    }
  })

  it('is closed by a click outside, which gives the focus back to the tile', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await click(w.get('.files').element)
    expect(card(w).exists()).toBe(false)
    expect(document.activeElement).toBe(tile(w, 'Épée').element)
  })

  it('leaves the focus to the control clicked outside', async () => {
    const w = await overview()
    const field = document.body.appendChild(document.createElement('input'))
    await open(w, 'Épée')
    await click(field)
    expect(card(w).exists()).toBe(false)
    expect(document.activeElement).toBe(field)
  })

  it('stays open for a press inside it, even released outside, as when a text is selected', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await click(w.get('.description').element)
    expect(card(w).exists()).toBe(true)
    w.get('.description').element.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    w.get('.body').element.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()
    expect(card(w).exists()).toBe(true)
  })

  it('shows another item chosen with the keyboard after a press on a scroll bar, which makes no click', async () => {
    const w = await overview()
    await open(w, 'Épée')
    w.get('.detail').element.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    tile(w, 'Anneau').element.click()
    await flushPromises()
    expect(shown(w)).toBe('Anneau')
  })

  it('stays the chosen item when another tab is opened', async () => {
    const w = await overview()
    await open(w, 'Épée')
    await click(tabButton(w, 'Items').element)
    expect(w.get('.list .item.sel').text()).toContain('Épée')
  })

  it('is closed by the choice of the other weapon set, which is outside the card', async () => {
    const bow = { ...at(full('Arc', 'equipped', {}, 'Equipment — Right hand'), 11), ownerId: '/Azula' }
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: [...PLACED, bow] } as never)
    const w = await overview()
    await open(w, 'Épée')
    await click(w.findAll('.swap button')[1].element)
    expect(w.find('.tile[title="Arc"]').exists()).toBe(true)
    expect(card(w).exists()).toBe(false)
  })

  it('leaves the card of the other tabs docked, without a cross, open after a click outside or Escape', async () => {
    const w = await overview()
    await click(tabButton(w, 'Character').element)
    await open(w, 'Shako')
    await click(w.get('.files').element)
    await press(document.body, 'Escape')
    expect(w.get('.preview .card-column').classes()).not.toContain('floating')
    expect(w.find('.preview button.close').exists()).toBe(false)
  })

  it('goes away while the character is read again', async () => {
    const w = await overview()
    await open(w, 'Épée')
    vi.mocked(api.character).mockReturnValue(new Promise(() => {}))
    await w.setProps({ character: { ...CHARACTER } })
    expect(card(w).exists()).toBe(false)
  })

  it('stops listening to the page once the sheet is closed', async () => {
    const removed = vi.spyOn(document, 'removeEventListener')
    const w = await overview()
    w.unmount()
    expect(removed.mock.calls.map(([type]) => type)).toEqual(expect.arrayContaining(['keydown', 'mousedown', 'click']))
    removed.mockRestore()
  })

  it('names the owner without a link on the sheet of a backup copy', async () => {
    vi.spyOn(api, 'backupCharacter').mockResolvedValue({ ...EMPTY_SHEET, items: PLACED } as never)
    const w = await overview({ backupDay: '20261216-ROTW' })
    await open(w, 'Épée')
    expect(w.get('.where').text()).toContain('Azula')
    expect(w.find('.where .owner-link').exists()).toBe(false)
  })

  describe('several cards at the same time', () => {
    const cards = (w: W) => w.findAll<HTMLElement>('.item-cards .card-column')
    /** names of the items of the cards, in the order of their opening */
    const names = (w: W) => w.findAllComponents({ name: 'ItemTooltip' }).map((c) => c.props('item').name)
    const pin = (w: W, i: number) => click(cards(w)[i].get('button.pin').element)
    const places = (w: W) => cards(w).map((c) => [c.element.style.left, c.element.style.top, c.element.style.transform])
    const chosen = (w: W) => w.findAll('.tile.sel').map((t) => t.attributes('title'))
    /** sheet with the cards of the sword, pinned, and of the ring */
    async function two(props: Record<string, unknown> = {}) {
      const w = await overview(props)
      await open(w, 'Épée')
      await pin(w, 0)
      await open(w, 'Anneau')
      return w
    }

    it('keeps the pinned card and opens the next one, shifted when their places are the same', async () => {
      const w = await two()
      expect(names(w)).toEqual(['Épée', 'Anneau'])
      expect(places(w)).toEqual([
        ['330px', '120px', ''],
        ['354px', '144px', ''],
      ])
      await open(w, 'Jah')
      expect(names(w)).toEqual(['Épée', 'Jah'])
    })

    it('marks only the tile of the card focused last', async () => {
      const w = await two()
      expect(chosen(w)).toEqual(['Anneau'])
      await click(cards(w)[0].get('.description').element)
      expect(chosen(w)).toEqual(['Épée'])
      await press(document.activeElement!, 'Escape')
      expect(names(w)).toEqual(['Anneau'])
      expect(chosen(w)).toEqual(['Anneau'])
    })

    it('gives the focus back to the tile of the closed card, whichever is in front', async () => {
      const w = await two()
      await cards(w)[0].get('button.close').trigger('click')
      expect(names(w)).toEqual(['Anneau'])
      expect(document.activeElement).toBe(tile(w, 'Épée').element)
    })

    it('finds the cards again after another tab, pinned and where they had been moved', async () => {
      const w = await two()
      await drag(w)
      const before = places(w)
      expect(before[0]).toEqual(['330px', '120px', 'translate(20px, 15px)'])
      await click(tabButton(w, 'Character').element)
      expect(cards(w)).toHaveLength(0)
      await press(document.body, 'Escape')
      await click(tabButton(w, 'Overview').element)
      expect(names(w)).toEqual(['Épée', 'Anneau'])
      expect(cards(w).map((c) => c.get('button.pin').attributes('aria-pressed'))).toEqual(['true', 'false'])
      // the ring takes the place that the sword has left
      expect(places(w)).toEqual([before[0], ['330px', '120px', '']])
    })

    it('judges the requirements of each item for its own wearer', async () => {
      const belt = { ...at(full('Ceinture', 'mercenary'), 1), ownerId: '/Azula' }
      vi.mocked(api.character).mockResolvedValue({
        ...EMPTY_SHEET,
        items: [...PLACED, belt],
        mercenaryStats: { level: 70, equipped: statValues({ strength: 90, dexterity: 80 }) },
      } as never)
      const w = await overview()
      await open(w, 'Épée')
      await pin(w, 0)
      await open(w, 'Ceinture')
      const wearers = w.findAllComponents({ name: 'ItemTooltip' }).map((c) => c.props('wearer').classId)
      expect(wearers).toEqual([1, null])
    })

    describe('after a new read of the sheet', () => {
      /** reads the sheet again, with these items */
      async function reread(w: W, items: ItemRecord[], character: Partial<CharacterInfo> = {}) {
        vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items } as never)
        await w.setProps({ character: { ...CHARACTER, ...character } })
        await flushPromises()
      }
      const pins = (w: W) => cards(w).map((c) => c.get('button.pin').attributes('aria-pressed'))

      it('keeps the cards of the items still there, their pins, their places and their order', async () => {
        const w = await two()
        await click(cards(w)[0].get('.description').element)
        const before = places(w)
        await reread(w, [...PLACED])
        expect(names(w)).toEqual(['Épée', 'Anneau'])
        expect(pins(w)).toEqual(['true', 'false'])
        // the ring was shifted to leave the sword visible: it stays there
        expect(before[1]).toEqual(['354px', '144px', ''])
        expect(places(w)).toEqual(before)
        expect(chosen(w)).toEqual(['Épée'])
        await press(document.body, 'Escape')
        expect(names(w)).toEqual(['Anneau'])
      })

      it('shows the item as it is now, at its new place in the save', async () => {
        const w = await two()
        const before = places(w)
        const moved = { ...PLACED[1], location: 'stash', locationLabel: 'Personal stash', x: 5 }
        await reread(w, [{ ...moved, item: { ...moved.item, name: 'Épée +1' } }, PLACED[2]])
        expect(names(w)).toEqual(['Épée +1', 'Anneau'])
        expect(cards(w)[0].get('.where').text()).toContain('Personal stash')
        expect(places(w)).toEqual(before)
      })

      it('closes only the card whose item is gone', async () => {
        const w = await two()
        await reread(w, [PLACED[2]])
        expect(names(w)).toEqual(['Anneau'])
      })

      it('keeps the card of a hidden item', async () => {
        vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: [], hiddenItems: [PLACED[1]] } as never)
        const w = await overview()
        await open(w, 'Épée')
        await w.setProps({ character: { ...CHARACTER } })
        await flushPromises()
        expect(names(w)).toEqual(['Épée'])
      })

      it('gives the focus back to the card that had it', async () => {
        const w = await two()
        cards(w)[0].element.focus()
        await reread(w, [...PLACED])
        expect(document.activeElement).toBe(cards(w)[0].element)
      })

      it('gives the focus back too when a second read starts before the end of the first', async () => {
        const w = await two()
        vi.mocked(api.character).mockReturnValue(new Promise(() => {}))
        await w.setProps({ character: { ...CHARACTER } })
        await reread(w, [...PLACED])
        expect(document.activeElement).toBe(cards(w)[1].element)
      })

      it('leaves the focus on the page when the card that had it is closed', async () => {
        const w = await two()
        expect(document.activeElement).toBe(cards(w)[1].element)
        await reread(w, [PLACED[1]])
        expect(names(w)).toEqual(['Épée'])
        expect(document.activeElement).toBe(document.body)
      })

      it('leaves the focus on what took it during the read', async () => {
        const w = await two()
        vi.mocked(api.character).mockImplementation(async () => {
          w.get<HTMLElement>('.subtabs button').element.focus()
          return { ...EMPTY_SHEET, items: PLACED } as never
        })
        await w.setProps({ character: { ...CHARACTER } })
        await flushPromises()
        expect(names(w)).toEqual(['Épée', 'Anneau'])
        expect(document.activeElement).toBe(tabButton(w, 'Overview').element)
      })

      it('closes every card when another character is read', async () => {
        const w = await two()
        const theirs = PLACED.map((r) => ({ ...r, ownerId: '/Bob' }))
        await reread(w, theirs, { id: '/Bob', name: 'Bob' })
        expect(cards(w)).toHaveLength(0)
      })
    })

    it('does the same on the sheet of a backup copy', async () => {
      vi.spyOn(api, 'backupCharacter').mockResolvedValue({ ...EMPTY_SHEET, items: PLACED } as never)
      expect(names(await two({ backupDay: '20261216-ROTW' }))).toEqual(['Épée', 'Anneau'])
    })

    it('has no pin on the docked card of the other tabs', async () => {
      const w = await two()
      await openTab(w, 'Items')
      expect(w.get('.preview .card-column').find('button.pin').exists()).toBe(false)
    })
  })
})

describe('sheet of a character of a backup copy, read-only', () => {
  const BACKUP_ITEMS = [
    { ...full('Shako', 'equipped'), id: '/Azula#1' },
    { ...full('Épée', 'inventory'), id: '/Azula#4' },
  ] as ItemRecord[]

  beforeEach(() => {
    localStorage.setItem('d2r.collapsedGroups', '[]')
    vi.spyOn(api, 'backupCharacter').mockResolvedValue({ ...EMPTY_SHEET, items: BACKUP_ITEMS } as never)
  })
  afterEach(() => {
    clearPicks()
    localStorage.clear()
  })

  /** sheet of the copy of 16 December 2026, opened on the Items tab */
  async function backupSheet(character: CharacterInfo = { ...CHARACTER, folder: 'old', archived: true }) {
    const w = mount(CharacterDetail, {
      props: { character, folders: [], backupDay: '20261216-ROTW' },
      global: { stubs: STUBS },
    })
    await flushPromises()
    await openTab(w, 'Items')
    return w
  }

  it('reads the sheet in the copy of that day, never the one of the saves', async () => {
    const w = await backupSheet()
    expect(api.backupCharacter).toHaveBeenCalledWith('20261216-ROTW', 'old', 'Azula')
    expect(api.character).not.toHaveBeenCalled()
    expect(w.findAll('.list .item .item-text > span:first-child').map((s) => s.text())).toEqual(['Shako', 'Épée'])
  })

  it('leaves room in its header for the marks and the actions of the window that shows it', async () => {
    const w = mount(CharacterDetail, {
      props: { character: { ...CHARACTER, hardcore: true }, folders: [], backupDay: '20261216-ROTW' },
      slots: { marks: '<span class="badge mine">That day</span>', actions: '<button class="mine">Act</button>' },
      global: { stubs: STUBS },
    })
    await flushPromises()
    // a character without any state of its own: the marks have the row of the states, before the gold
    expect(w.get('header .badges:not(.gold)').text()).toBe('That day')
    expect(w.get('header button.mine').element.previousElementSibling).toBe(w.get('header .title').element)
    expect(w.get('header button.mine').element.nextElementSibling).toBe(w.get('header .hc-banner').element)
    // without marks, no empty row
    expect((await backupSheet({ ...CHARACTER })).find('header .badges:not(.gold)').exists()).toBe(false)
  })

  it('offers no restoring, no moving, no picking, no buffer and no favourites', async () => {
    const w = await backupSheet()
    expect(w.find('header button.restore').exists()).toBe(false)
    expect(w.find('button.primary').exists()).toBe(false)
    expect(w.find('.actions button').exists()).toBe(false)
    expect(w.findComponent({ name: 'MoveMenu' }).exists()).toBe(false)
    expect(w.find('.list input.pick').exists()).toBe(false)
    expect(w.find('.list .pick').exists()).toBe(false)
    expect(w.find('.list button.buffer-toggle').exists()).toBe(false)
    expect(w.find('.list .favourite-buttons').exists()).toBe(false)
    expect(api.favourites).not.toHaveBeenCalled()
    // the filter stays
    expect(w.find('.actions input.filter').exists()).toBe(true)
  })

  it('ignores the selection, the buffer and the favourites of the saves, same ids included, untouched', async () => {
    // items picked and put in the buffer on the sheet of the character of the saves, which has the same id
    const live = (id: string) => ({ ...full('Épée', 'inventory'), id, ownerId: '/Azula' }) as ItemRecord
    togglePick(live('/Azula#4'))
    togglePick(live('/Azula#9'))
    moveBuffer.entries = [buffered('/Azula#4', 'Épée')]
    favourites.lists = [{ name: 'Build', entries: [{ id: '0000aaaa', copies: [live('/Azula#4')] }] }] as never
    const w = await backupSheet()
    expect(w.find('.move-selection').exists()).toBe(false)
    expect(w.find('.list .pick').exists()).toBe(false)
    expect(w.find('.list').classes()).not.toContain('checking')
    expect(w.find('.list .buffer-mark').exists()).toBe(false)
    expect(w.find('.list .favourite-mark').exists()).toBe(false)
    expect(api.buffer).not.toHaveBeenCalled()
    // the selection of the saves stays whole (/Azula#9 is not in the copy)
    expect(pickCount()).toBe(2)
  })

  const WITH_MERC_BACKUP = { ...CHARACTER, folder: 'old', archived: true, hasMercenary: true }

  it('makes its layouts read-only, those of the sheet of the saves not', async () => {
    const w = await backupSheet()
    await openTab(w, 'Overview')
    expect(overviewLayout(w).props('readOnly')).toBe(true)
    await openTab(w, 'Character')
    expect(layoutPart(w, 'equipment').props('readOnly')).toBe(true)
    const live = mount(CharacterDetail, { props: { character: CHARACTER, folders: [] }, global: { stubs: STUBS } })
    await flushPromises()
    expect(overviewLayout(live).props('readOnly')).toBe(false)
    await openTab(live, 'Character')
    expect(layoutPart(live, 'equipment').props('readOnly')).toBe(false)
    const merc = await backupSheet(WITH_MERC_BACKUP)
    await openTab(merc, 'Mercenary')
    expect(layoutPart(merc, 'mercenary').props('readOnly')).toBe(true)
  })

  it('Ctrl+click shows the card of the item without picking it', async () => {
    const w = await backupSheet()
    await w.findAll('.list .item')[1].trigger('click', { ctrlKey: true })
    expect(w.findComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'Épée' })
    expect(w.findComponent({ name: 'ItemSize' }).props('item')).toMatchObject({ name: 'Épée' })
    expect(pickCount()).toBe(0)
  })

  it('does not show the block of the favourite lists of the item read, which the character sheet shows', async () => {
    const lists = [{ name: 'Build', entries: [{ id: '0000aaaa', copies: [{ id: '/Azula#4' }] }] }] as never
    vi.mocked(api.favourites).mockResolvedValue({ lists })
    vi.mocked(api.character).mockResolvedValue({ ...EMPTY_SHEET, items: BACKUP_ITEMS } as never)
    favourites.lists = lists
    const live = mount(CharacterDetail, { props: { character: CHARACTER, folders: [] }, global: { stubs: STUBS } })
    await flushPromises()
    await openTab(live, 'Items')
    await live.findAll('.list .item')[1].trigger('click')
    expect(live.find('.item-favourite-lists').text()).toContain('Build')
    const w = await backupSheet()
    await w.findAll('.list .item')[1].trigger('click')
    expect(w.findComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'Épée' })
    expect(w.find('.item-favourite-lists').exists()).toBe(false)
  })

  it('shows the set and the copies of the unique without a link to the characters of the saves', async () => {
    const w = await backupSheet()
    await w.findAll('.list .item')[0].trigger('click')
    expect(w.findComponent({ name: 'ItemTooltip' }).props('item')).toMatchObject({ name: 'Shako' })
    for (const name of ['SetPanel', 'UniquePanel', 'RunewordPanel']) {
      expect(w.findComponent({ name }).props('item'), name).toMatchObject({ name: 'Shako' })
      expect(w.findComponent({ name }).props('readOnly'), name).toBe(true)
    }
  })
})
