import { DOMWrapper, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { vi } from 'vitest'
import {
  api,
  type AuraOption,
  type BufferedItem,
  type BufferView,
  type CharacterExperience,
  type CharacterInfo,
  type CharacterStats,
  type ItemRecord,
  type MercenaryInfo,
  type MercenaryStats,
  type Status,
} from './api'
import CharacterDetail from './components/character-sheet/CharacterDetail.vue'
import { favourites } from './favourites'
import { moveBuffer } from './moveBuffer'
import { advancedLine, breakdown, characterStats, detailedValue, statValues, TWO_WEAPONS } from './statValues.fixture'
import { mercenarySkills } from './selectedSkills.fixture'
import { store } from './store'

// Shared test data of the character sheet: the sheet (CharacterDetail) and its tabs (SheetOverview, SheetCharacter,
// SheetMercenary, SheetItems), whose tests all open the whole sheet. Not part of the application.

export const CHARACTER = {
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
export const STATS = stats([100, 50], [120, 60])
/** sheet without an item returned by the API */
export const EMPTY_SHEET = {
  items: [],
  hiddenCells: [],
  hiddenItems: [],
  inventoryCarryConflicts: [],
  weaponSetInHand: 1,
  stats: STATS,
  mercenaryStats: null,
  mercenary: null,
  experience: null,
  quests: [],
  skills: { trees: [], itemSkills: [], bonuses: [[], []] },
  auras: [],
}

/** view of the buffer returned by the API */
export const bufferView = (over: Partial<BufferView> = {}): BufferView => ({
  entries: [],
  removed: [],
  unverified: [],
  ...over,
})
/** item of the buffer that has this id */
export const buffered = (itemId: string, name: string) => ({ reference: `ref|${itemId}`, name, itemId }) as BufferedItem

/** before each test: English interface, sheet without an item, empty buffer and no favourites */
export function resetSheet() {
  store.status = { language: 'en', muleRegex: '' } as Status
  store.toasts.splice(0)
  moveBuffer.entries = []
  vi.spyOn(api, 'character').mockResolvedValue({ ...EMPTY_SHEET } as never)
  vi.spyOn(api, 'buffer').mockResolvedValue(bufferView())
  favourites.lists = []
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
}

/** layout of a part of the sheet: doll of the character or of the mercenary */
export const layoutPart = (w: VueWrapper, part: 'equipment' | 'mercenary') =>
  w.findAllComponents({ name: 'CharacterLayout' }).find((c) => c.props('part') === part)!
/** whole layout of the Overview: dolls, inventory and cube, personal stash */
export const overviewLayout = (w: VueWrapper) =>
  w.findAllComponents({ name: 'CharacterLayout' }).find((c) => c.props('part') === undefined)!

/** labels of the tabs of the sheet, in order */
export const tabLabels = (w: VueWrapper) => w.findAll('[role="tablist"] [role="tab"]').map((b) => b.text())
/** tab of the sheet that has this label */
export const tabButton = (w: VueWrapper, label: string) => w.findAll('[role="tab"]').find((b) => b.text() === label)!
/** label of the tab shown */
export const currentTab = (w: VueWrapper) => w.get('[role="tab"][aria-selected="true"]').text()
/** shows a tab of the sheet */
export async function openTab(w: VueWrapper, label: string) {
  await tabButton(w, label).trigger('click')
  await flushPromises()
}
/** panel of the tab shown */
export const tabPanel = (w: VueWrapper) => w.get('[role="tabpanel"]')

/** components replaced by stubs: those of the display, tested on their own */
export const STUBS = [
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
export const full = (id: string, location: string, over: Partial<ItemRecord['item']> = {}, locationLabel = location) =>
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

export const ITEMS = [
  full('Shako', 'equipped', { baseName: 'Shako', quality: 'unique' }, 'Equipment — Head'),
  full('potion', 'belt'),
  full('Épée', 'inventory', { baseName: 'Long Sword', properties: ['+50% Enhanced Damage'] }),
  full('Anneau', 'inventory', { properties: ['+1 to All Skills'] }),
  full('Jah', 'cube'),
]

/** weapon of the second set */
export const SECOND_WEAPON = { ...full('Arc', 'equipped'), x: 11, y: 0 } as ItemRecord
/** choice of the weapon set, in the bar under the tabs */
export const weaponSetChoice = (w: VueWrapper) => w.find('.sheet-bar .view-selector')
/** shows a weapon set of the sheet */
export async function chooseWeaponSet(w: VueWrapper, set: 'I' | 'II') {
  const button = weaponSetChoice(w)
    .findAll('button')
    .find((b) => b.text() === set)!
  await button.trigger('click')
}

/** sheet opened then the tab `tab` shown (Items by default, the one of the list) */
export async function sheet(character: CharacterInfo = CHARACTER, extra: Record<string, unknown> = {}, tab = 'Items') {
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
export const overview = (character: CharacterInfo = CHARACTER) => sheet(character, {}, 'Overview')
export type W = Awaited<ReturnType<typeof sheet>>
/** text shown, its spaces grouped, without the chevron of the group titles */
export const text = (s: string) => s.replace(/^▾\s*/, '').replace(/\s+/g, ' ')
export const groupTitles = (w: W) => w.findAll('.list .group-title').map((b) => text(b.text()))
export const listed = (w: W) => w.findAll('.list .item .item-text > span:first-child').map((s) => s.text())
export const groupButton = (w: W, label: string) =>
  w.findAll('.list .group-title').find((b) => text(b.text()).startsWith(label))!
export const tooltipItem = (w: W) => w.findComponent({ name: 'ItemTooltip' })

// Character and Mercenary tabs

const line = (value: number) => ({ kind: 'item' as const, name: 'Shako', pieces: null, itemId: null, value })
const SET_I = statValues({ strength: 45 })
const SET_II = statValues({ strength: 60 })
export const WEARER_STATS: CharacterStats = {
  unusedStatPoints: 5,
  unusedSkillPoints: 1,
  base: statValues(),
  equipped: [SET_I, SET_II],
  equippedSources: [breakdown({ strength: [line(45)] }), breakdown({ strength: [line(60)] })],
  unusableItems: [['Shako'], ['Épée']],
  defense: [detailedValue(5, 383), detailedValue(5, 259)],
  attackRating: [detailedValue(70, 209), detailedValue(70, 180)],
  damage: [
    [{ kind: 'physical', min: 1, max: 4, seconds: null, sources: [] }],
    [{ kind: 'physical', min: 2, max: 6, seconds: null, sources: [] }],
  ],
  advanced: [
    [advancedLine()],
    [advancedLine({ stat: 'item_fastercastrate', text: '+20% Faster Cast Rate', value: 20 })],
  ],
  withSkills: [null, null],
  passiveChances: [[], []],
  passiveSkills: [[], []],
  timedSkills: [[], []],
  mercenaryTimedSkills: [],
  skillButtons: [null, null],
}
export const MERC: MercenaryStats = {
  level: 72,
  base: statValues({ strength: 100 }),
  equipped: statValues({ strength: 130 }),
  equippedSources: breakdown({ strength: [line(130)] }),
  defense: detailedValue(200, 450),
  attackRating: detailedValue(2506, 7137),
  damage: [{ kind: 'cold', min: 5, max: 12, seconds: null, sources: [] }],
  unusableItems: ['Insight'],
  advanced: [
    advancedLine({ stat: 'item_aura', layer: 120, text: 'Level 12 Meditation Aura When Equipped', value: 12 }),
  ],
  withSkills: [null, null],
  skills: mercenarySkills(),
}
/** a Barbarian with two swords, as the API answers: no damage of its own, one attack rating and one damage per sword */
export const MERC_TWO_SWORDS: MercenaryStats = {
  ...MERC,
  damage: null,
  twoWeapons: TWO_WEAPONS.map((sword) => ({ ...sword, withSkills: [null, null] })),
}
export const INFO: MercenaryInfo = {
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
export const MERC_ITEM = full('Insight', 'mercenary')
export const WITH_MERC = { ...CHARACTER, hasMercenary: true }
export type Answer = {
  stats?: CharacterStats
  mercenaryStats?: MercenaryStats | null
  mercenary?: MercenaryInfo | null
  auras?: AuraOption[]
  items?: ItemRecord[]
  weaponSetInHand?: number
  experience?: CharacterExperience | null
}
export const answer = (over: Answer = {}) =>
  vi.spyOn(api, 'character').mockResolvedValue({
    ...EMPTY_SHEET,
    items: ITEMS,
    stats: WEARER_STATS,
    mercenaryStats: null,
    mercenary: null,
    ...over,
  } as never)
export const wearer = (w: W, who: 'character' | 'mercenary') => tabPanel(w).find(`.wearer.${who}`)
/** subtitles of the statistics columns of a wearer, column by column */
export const columns = (w: W, who: 'character' | 'mercenary') =>
  wearer(w, who)
    .findAll('.stats-column')
    .map((c) => c.findAll('.panel-title').map((h) => h.text()))
/** blocks of the Character tab, side by side, or rows of the Mercenary tab (those of its `.merc-body`), each one the
 * list of its cells: the doll ("doll") or the subtitles of a statistics column */
export const rows = (w: W, who: 'character' | 'mercenary' = 'character') =>
  [...(who === 'character' ? wearer(w, who) : wearer(w, who).get('.merc-body')).element.children].map((row) =>
    [row, ...row.querySelectorAll('*')]
      .filter((c) => c.matches('.wearer-doll, .stats-column'))
      .map((c) =>
        c.classList.contains('wearer-doll')
          ? 'doll'
          : [...c.querySelectorAll('.panel-title')].map((h) => h.textContent).join(' + '),
      ),
  )
/** part of the statistics under a subtitle: the subtitle and its table */
export const column = (w: W, who: 'character' | 'mercenary', title: string) =>
  new DOMWrapper(
    wearer(w, who)
      .findAll('.panel-title')
      .find((h) => h.text() === title)!.element.parentElement!,
  )
/** base strength and strength with items of a column */
export const strength = (w: W, who: 'character' | 'mercenary', title: string) =>
  column(w, who, title)
    .findAll('tbody tr')[0]
    .findAll('td')
    .map((c) => c.text())
/** rows of the defence, of the attack rating and of the damage of a wearer: [label, values…] */
export const combat = (w: W, who: 'character' | 'mercenary') =>
  wearer(w, who)
    .findAll('table.combat tbody tr')
    .map((tr) => tr.findAll('th, td').map((c) => c.text()))
/** texts of the advanced statistics of a wearer */
export const advanced = (w: W, who: 'character' | 'mercenary') =>
  column(w, who, 'Advanced statistics')
    .findAll('li')
    .map((l) => l.text())
