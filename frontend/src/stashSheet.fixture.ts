import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { vi } from 'vitest'
import {
  api,
  type BufferView,
  type ItemRecord,
  type StashDetail as StashContent,
  type StashInfo,
  type Status,
} from './api'
import StashDetail from './components/stash/StashDetail.vue'
import { favourites } from './favourites'
import { moveBuffer } from './moveBuffer'
import { store } from './store'

/** Sheet of a shared stash for the tests of its component and of the ones of its tabs. */

export const STASH: StashInfo = {
  id: '/SharedStashSoftCoreV2.d2i',
  name: 'Softcore',
  file: 'SharedStashSoftCoreV2.d2i',
  gameKind: 'expansion',
  hardcore: false,
  lastModified: 0,
  tabCount: 3,
  itemCount: 0,
  error: null,
  normalTabs: 3,
  materialsTab: false,
  gold: 2500000,
  runes: 0,
  gems: 0,
  materials: 0,
  uniques: 0,
  sets: 0,
  runewords: 0,
}
/** stash of Reign of the Warlock: two normal tabs and the tab of the materials */
export const MODERN: StashInfo = { ...STASH, normalTabs: 2, materialsTab: true, tabCount: 5, itemCount: 14 }

/** detail of the stash returned by the API: its listed items, without a hidden item */
export const stashOf = (items: ItemRecord[]): StashContent => ({ items, hiddenCells: [], hiddenItems: [] })

/** view of the buffer returned by the API */
export const bufferView = (over: Partial<BufferView> = {}): BufferView => ({
  entries: [],
  removed: [],
  unverified: [],
  ...over,
})

const LABELS: Record<string, string> = {
  'stash-tab-1': 'Tab 1',
  'stash-tab-2': 'Tab 2',
  'stash-runes': 'Runes',
  'stash-gems': 'Gems',
  'stash-materials': 'Materials',
}

/** item of the stash: a name, a code, a quantity (stack); in the top left corner of its tab */
export const rec = (
  id: string,
  location: string,
  item: Partial<ItemRecord['item']> = {},
  over: Partial<ItemRecord> = {},
) =>
  ({
    id,
    ownerId: STASH.id,
    location,
    locationLabel: LABELS[location],
    x: 0,
    y: 0,
    item: {
      name: id,
      baseName: id,
      code: 'xxx',
      properties: [],
      quality: 'normal',
      runeword: false,
      categoryLabel: 'Misc',
      quantity: null,
      invWidth: 1,
      invHeight: 1,
      ...item,
    },
    ...over,
  }) as unknown as ItemRecord

export const ITEMS = [
  rec('Shako', 'stash-tab-1', { quality: 'unique', categoryLabel: 'Helm' }),
  rec('Épée', 'stash-tab-1', { baseName: 'Long Sword', properties: ['+50% Enhanced Damage'] }, { x: 3, y: 1 }),
  rec('Clé', 'stash-tab-1', { quantity: 5 }, { x: 9, y: 9 }),
  rec('Lem Rune', 'stash-runes', { code: 'r10', quantity: 2 }),
  rec('El Rune', 'stash-runes', { code: 'r01', quantity: 3 }),
  rec('Perfect Amethyst', 'stash-gems', { code: 'gpv', quantity: 1 }),
  rec('Perfect Skull', 'stash-gems', { code: 'skz', quantity: 2 }),
  rec('Chipped Topaz', 'stash-gems', { code: 'gcy', quantity: 1 }),
  rec('Flawless Amethyst', 'stash-gems', { code: 'gzv', quantity: 4 }),
  rec('Zeta', 'stash-materials', { code: 'zzz', quantity: 1 }),
  rec('Key of Hate', 'stash-materials', { code: 'pk2', quantity: 1 }),
  rec('Alpha', 'stash-materials', { code: 'zza', quantity: 1 }),
  rec("Mephisto's Brain", 'stash-materials', { code: 'mbr', quantity: 1 }),
  rec('Key of Terror', 'stash-materials', { code: 'pk1', quantity: 3 }),
]

/** components replaced by stubs: those of the display, tested on their own */
const STUBS = [
  'ItemTypeIcon',
  'ItemBadges',
  'ItemTooltip',
  'ItemSize',
  'SetPanel',
  'UniquePanel',
  'RunewordPanel',
  'ItemGrid',
]

/** before each test: English interface, stash that holds `items`, empty buffer and no favourites */
export function resetStashSheet(items: ItemRecord[]) {
  localStorage.clear()
  store.status = { language: 'en', muleRegex: '' } as Status
  store.toasts.splice(0)
  moveBuffer.entries = []
  vi.spyOn(api, 'stash').mockResolvedValue(stashOf(items))
  vi.spyOn(api, 'buffer').mockResolvedValue(bufferView())
  favourites.lists = []
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
}

/** text shown, its spaces grouped, without the chevron of the group titles */
export const text = (s: string) => s.replace(/^▾\s*/, '').replace(/\s+/g, ' ').trim()

const tabs = (w: VueWrapper) => w.findAll('[role="tablist"] [role="tab"]')
/** tabs of the sheet, in order: the name and the number of items of each one */
export const tabLabels = (w: VueWrapper) => tabs(w).map((b) => text(b.text()))
/** the tab shown */
export const currentTab = (w: VueWrapper) => text(w.get('[role="tab"][aria-selected="true"]').text())
/** shows the tab of this name */
export async function openTab(w: VueWrapper, name: string) {
  await tabs(w).find((b) => b.text().startsWith(name))!.trigger('click')
  await flushPromises()
}
/** panel of the tab shown */
export const tabPanel = (w: VueWrapper) => w.get('[role="tabpanel"]')

interface Opening {
  /** page that holds the sheet, for the focus */
  attachTo?: HTMLElement
  /** components drawn although the display ones are replaced by stubs */
  real?: string[]
}
/** sheet of a stash, opened, on this tab */
export async function sheet(stash = MODERN, tab = 'Overview', { attachTo, real = [] }: Opening = {}) {
  const w = mount(StashDetail, {
    props: { stash },
    global: { stubs: STUBS.filter((s) => !real.includes(s)) },
    attachTo,
  })
  await flushPromises()
  await openTab(w, tab)
  return w
}
export type W = Awaited<ReturnType<typeof sheet>>

export const groupTitles = (w: W) => w.findAll('.list .group-title').map((g) => text(g.text()))
/** names of the rows of the Items tab */
export const listed = (w: W) => w.findAll('.list .item .item-text > span:first-child').map((s) => text(s.text()))
