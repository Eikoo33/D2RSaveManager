<script setup lang="ts">
import { itemIcon } from '../itemIcons'
import { computed, nextTick, ref, watch } from 'vue'
import { api, type ItemRecord, type OccupiedCells, type StashInfo } from '../api'
import { qualityClass, toastError } from '../store'
import { formatDate, formatNumber, t, tCount } from '../i18n'
import { normalizeSearchText } from '../searchText'
import ItemFavouriteLists from './ItemFavouriteLists.vue'
import ItemTooltip from './ItemTooltip.vue'
import ItemSize from './ItemSize.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'
import ItemBadges from './ItemBadges.vue'
import SetPanel from './SetPanel.vue'
import UniquePanel from './UniquePanel.vue'
import RunewordPanel from './RunewordPanel.vue'
import ItemGrid from './ItemGrid.vue'
import { unservedCells } from '../hiddenItems'
import { useCollapsedGroups } from '../collapsedGroups'
import { useListKeys } from '../listKeys'
import MoveSelectionBar from './MoveSelectionBar.vue'
import { isPicked, prunePicks, togglePick } from '../selection'
import { followBuffer } from '../moveBuffer'
import BufferMark from './BufferMark.vue'
import BufferToggle from './BufferToggle.vue'
import ItemFavourites from './ItemFavourites.vue'
import { followFavourites } from '../favourites'
import DuplicateMark from './DuplicateMark.vue'
import FavouriteMark from './FavouriteMark.vue'

const props = defineProps<{
  stash: StashInfo
  /** item to select (navigation from another screen): its tab is opened */
  focus?: { itemId: string; seq: number } | null
}>()
const emit = defineEmits<{ close: [] }>()

const items = ref<ItemRecord[]>([])
/** hidden items of the normal tabs: in the layout only, never in the list nor the counts */
const hiddenItems = ref<ItemRecord[]>([])
/** cells of the normal tabs taken by the hidden items */
const hiddenCells = ref<OccupiedCells[]>([])
const loading = ref(false)
const selected = ref<ItemRecord | null>(null)
const filter = ref('')
/** '' = all the tabs, otherwise the location key ("stash-tab-1"…) */
const tab = ref('')

// folded groups of the list, remembered separately from those of the character sheet; none by default
const { isCollapsed, toggle: toggleGroup, forceOpen, clearForced } = useCollapsedGroups(
  () => 'd2r.collapsedGroups.stash',
  () => [],
  () => !!filter.value.trim(),
)

// buffer button and mark on each row
followBuffer()
// favourite buttons (★ and +) on each row
followFavourites()

/** changes the tab (click of the user): the selected item is deselected */
function selectTab(key: string) {
  if (tab.value === key) return
  tab.value = key
  selected.value = null
}

async function load() {
  loading.value = true
  try {
    const res = await api.stash(props.stash.id)
    items.value = res.items
    hiddenItems.value = res.hiddenItems
    hiddenCells.value = res.hiddenCells
    const all = [...res.items, ...res.hiddenItems]
    prunePicks(props.stash.id, all)
    if (selected.value && !all.some((r) => r.id === selected.value!.id)) selected.value = null
  } catch (e) {
    toastError(e)
  } finally {
    loading.value = false
  }
}

// the parent replaces the stash object on each reload
watch(() => props.stash, load, { immediate: true })
watch(
  () => props.stash.id,
  () => {
    tab.value = ''
    selected.value = null
    clearForced()
  },
)

/** opens the tab of the requested item, selects it and scrolls it into view */
let appliedFocus = 0
function applyFocus() {
  const f = props.focus
  if (!f || f.seq === appliedFocus || loading.value) return
  const r = items.value.find((x) => x.id === f.itemId)
  if (!r) return
  appliedFocus = f.seq
  filter.value = ''
  tab.value = r.location
  forceOpen(r.location)
  // the stacks of the Runes / Gems / Materials tabs cannot be selected
  if (!isSpecial(r.location)) selected.value = r
  void nextTick(() => document.querySelector('.drawer .item.sel')?.scrollIntoView({ block: 'nearest' }))
}
watch(() => props.focus, applyFocus)
watch(items, applyFocus)

/** true if an item of this stash is chosen: all the checkboxes of the list then stay visible */
const checking = computed(() => items.value.some((r) => isPicked(r.id)))

/** Ctrl+click on an item of the list (all movable): chooses it or removes it without showing it; otherwise shows it */
function clickItem(e: MouseEvent, r: ItemRecord) {
  if (e.ctrlKey) togglePick(r)
  else selected.value = r
}

// special tabs of the materials tab (Reign of the Warlock), after the classic tabs
const SPECIAL_TABS = ['stash-runes', 'stash-gems', 'stash-materials']
const SPECIAL_KEYS = ['stash.runes', 'stash.gems', 'stash.materials'] as const
const isSpecial = (location: string) => SPECIAL_TABS.includes(location)
const NORMAL_TAB = /^stash-tab-(\d+)$/
const isNormal = (location: string) => NORMAL_TAB.test(location)
/** order of the tabs: normal ones by number, then Runes / Gems / Materials, then the unknown locations */
const tabOrder = (location: string) => {
  if (isSpecial(location)) return 1000 + SPECIAL_TABS.indexOf(location)
  const normal = NORMAL_TAB.exec(location)
  return normal ? Number(normal[1]) : 2000
}

const stackIcon = itemIcon

/** Runes / Gems / Materials tab alone: no preview, the list takes the full width */
const specialOnly = computed(() => isSpecial(tab.value))

/**
 * layout of the normal tabs (grids of 10 × 10): the chosen tab, or all; nothing for Runes / Gems / Materials nor for an
 * unknown location
 */
const STASH_COLS = 10
const STASH_ROWS = 10
const layoutOpen = ref(localStorage.getItem('stashLayout') !== 'closed')
function toggleLayout() {
  layoutOpen.value = !layoutOpen.value
  localStorage.setItem('stashLayout', layoutOpen.value ? 'open' : 'closed')
}
const layoutTabs = computed(() =>
  tabs.value
    .filter((g) => isNormal(g.key) && (!tab.value || g.key === tab.value))
    .map((g) => {
      const inTab = (r: { location: string }) => r.location === g.key
      return {
        ...g,
        items: items.value.filter(inTab),
        hiddenItems: hiddenItems.value.filter(inTab),
        hidden: unservedCells(hiddenCells.value, hiddenItems.value).filter(inTab),
      }
    }),
)

// order of the game: runes r01 (El) → r33 (Zod); gems by type then quality (chipped → perfect)
const GEM_TYPES = ['v', 'y', 'b', 'g', 'r', 'w']
const GEM_GRADES = ['c', 'f', 's', 'l', 'p']
const SKULLS = ['skc', 'skf', 'sku', 'skl', 'skz']
// materials, in display order, by sub-category
const MATERIALS: Record<string, string[]> = {
  keys: ['pk1', 'pk2', 'pk3'],
  organs: ['mbr', 'dhn', 'bey'],
  essences: ['tes', 'ceh', 'bet', 'fed', 'toa'],
  shards: ['xa1', 'xa2', 'xa3', 'xa4', 'xa5'],
  statues: ['ua1', 'ua2', 'ua3', 'ua4', 'ua5'],
}
const MATERIAL_ORDER = Object.values(MATERIALS).flat()
const GEM_TYPE_KEYS: Record<string, string> = {
  v: 'amethyst',
  y: 'topaz',
  b: 'sapphire',
  g: 'emerald',
  r: 'ruby',
  w: 'diamond',
}
/** order of the sub-categories: gems by type, then families of materials */
const SUBGROUP_ORDER = [...Object.values(GEM_TYPE_KEYS), 'skull', ...Object.keys(MATERIALS), 'other']

function stackOrder(code: string): number {
  if (/^r\d\d$/.test(code)) return Number(code.slice(1))
  if (SKULLS.includes(code)) return 700 + SKULLS.indexOf(code)
  if (code === 'gzv') return 100 + 3 // flawless amethyst
  if (/^g[cfslp][vybgrw]$/.test(code)) return 100 * (GEM_TYPES.indexOf(code[2]) + 1) + GEM_GRADES.indexOf(code[1])
  const m = MATERIAL_ORDER.indexOf(code)
  return m >= 0 ? 1000 + m : 10000
}

/** sub-category of a stack (null for the runes, shown without a sub-category) */
function subgroupOf(code: string): string | null {
  if (/^r\d\d$/.test(code)) return null
  if (SKULLS.includes(code)) return 'skull'
  if (code === 'gzv') return 'amethyst'
  const gem = /^g[cfslp]([vybgrw])$/.exec(code)
  if (gem) return GEM_TYPE_KEYS[gem[1]]
  return Object.keys(MATERIALS).find((k) => MATERIALS[k].includes(code)) ?? 'other'
}

type Stack = ItemRecord
interface Subgroup {
  key: string
  label: string
  total: number
  items: Stack[]
}

function subgroups(list: Stack[]): Subgroup[] {
  const map = new Map<string, Stack[]>()
  for (const r of list) {
    const key = subgroupOf(r.item.code) ?? ''
    map.set(key, [...(map.get(key) ?? []), r])
  }
  return [...map.entries()]
    .sort(([a], [b]) => SUBGROUP_ORDER.indexOf(a) - SUBGROUP_ORDER.indexOf(b))
    .map(([key, items]) => ({
      key,
      label: key ? t(`stash.sub.${key}` as Parameters<typeof t>[0]) : '',
      total: items.reduce((sum, r) => sum + r.item.quantity!, 0),
      items,
    }))
}

/**
 * tabs in order, with their number of items; the empty normal tabs are kept to follow the numbering of the game; an
 * item of an unexpected location (tab beyond normalTabs, unknown location) has its own tab
 */
const tabs = computed(() => {
  const map = new Map<string, { key: string; label: string; count: number }>()
  for (let n = 1; n <= props.stash.normalTabs; n++) {
    map.set(`stash-tab-${n}`, { key: `stash-tab-${n}`, label: t('stash.tabN', { n }), count: 0 })
  }
  if (props.stash.materialsTab) {
    SPECIAL_TABS.forEach((key, i) => map.set(key, { key, label: t(SPECIAL_KEYS[i]), count: 0 }))
  }
  for (const r of items.value) {
    const e = map.get(r.location) ?? { key: r.location, label: '', count: 0 }
    map.set(r.location, e)
    e.label = r.locationLabel
    e.count++
  }
  return [...map.values()].sort((a, b) => tabOrder(a.key) - tabOrder(b.key))
})

const groups = computed(() => {
  const terms = normalizeSearchText(filter.value.trim()).split(/\s+/).filter(Boolean)
  return tabs.value
    .filter((g) => !tab.value || g.key === tab.value)
    .map((g) => {
      const list = items.value.filter((r) => {
        if (r.location !== g.key) return false
        if (!terms.length) return true
        const text = normalizeSearchText([r.item.name, r.item.baseName, ...r.item.properties].join(' '))
        return terms.every((term) => text.includes(term))
      })
      const special = isSpecial(g.key)
      if (special) {
        list.sort((a, b) => stackOrder(a.item.code) - stackOrder(b.item.code) || a.item.name.localeCompare(b.item.name))
      }
      const total = list.reduce((sum, r) => sum + (r.item.quantity ?? 1), 0)
      return { ...g, special, total, items: list, subgroups: special ? subgroups(list) : [] }
    })
    .filter((g) => g.items.length > 0)
})

/** summary of a tab of stacks (runes, gems, materials): number of types and total quantity */
const stackSummary = (types: number, total: number) =>
  tCount('stash.stackSummary', types, { types, total: formatNumber(total) })

/** selectable items of the unfolded groups, in the order shown (the stacks of the special tabs are not selectable) */
const navigable = () => groups.value.flatMap((g) => (g.special || isCollapsed(g.key) ? [] : g.items))
const listEl = ref<HTMLElement | null>(null)
/** up / down arrows, listened to on the whole sheet, filter included */
const onKey = useListKeys(navigable, selected, listEl, '.item.sel')
</script>

<template>
  <section class="detail scroll" @keydown="onKey">
    <header>
      <div class="title">
        <h2>{{ stash.name }}</h2>
        <div class="sub muted">
          {{ tCount('count.tabs', stash.tabCount, { n: stash.tabCount }) }} ·
          {{ tCount('count.items', stash.itemCount, { n: stash.itemCount }) }}
        </div>
        <div class="badges">
          <span class="badge">{{ stash.file }}</span>
          <span class="badge">{{ t('stash.gold', { gold: formatNumber(stash.gold) }) }}</span>
        </div>
      </div>
      <button class="ghost close" :title="t('close')" @click="emit('close')">✕</button>
    </header>

    <div class="actions">
      <div class="chips">
        <button class="chip" :class="{ on: tab === '' }" @click="selectTab('')">
          {{ t('stash.allTabs') }} <span class="n">{{ items.length }}</span>
        </button>
        <button v-for="g in tabs" :key="g.key" class="chip" :class="{ on: tab === g.key, empty: g.count === 0 }" @click="selectTab(g.key)">
          {{ g.label }} <span class="n">{{ g.count }}</span>
        </button>
      </div>
      <input v-model="filter" type="search" :placeholder="t('detail.filter')" class="filter" />
    </div>

    <MoveSelectionBar />

    <p v-if="stash.error" class="partial error-text">{{ t('detail.partial', { error: stash.error }) }}</p>

    <div class="files faint">{{ t('stash.modified', { date: formatDate(stash.lastModified) }) }}</div>

    <!-- sheet wide enough: two columns from top to bottom, on the left the layout then the list, on the right the card
         of the item; otherwise the layout takes the full width above, the list and the card of the item side by side
         below -->
    <div class="body" :class="{ full: specialOnly }">
      <div v-if="layoutTabs.length" class="layout">
        <button type="button" class="layout-title" :class="{ folded: !layoutOpen }" :aria-expanded="layoutOpen" @click="toggleLayout">
          <span class="chevron">▾</span>
          {{ t('layout.title') }}
        </button>
        <div v-if="layoutOpen" class="layout-grids" :class="{ single: layoutTabs.length === 1 }">
          <section v-for="g in layoutTabs" :key="g.key" class="layout-tab">
            <button type="button" class="layout-tab-title" :title="g.label" @click="selectTab(g.key)">
              {{ g.label }} <span class="faint">({{ g.items.length }})</span>
            </button>
            <ItemGrid
              :items="[...g.items, ...g.hiddenItems]"
              :cols="STASH_COLS"
              :rows="STASH_ROWS"
              :hidden="g.hidden"
              :selected-id="selected?.id"
              @select="selected = $event"
            />
          </section>
        </div>
      </div>
      <div ref="listEl" class="list scroll" :class="{ checking }">
        <div v-if="loading && !items.length" class="empty">{{ t('loading') }}</div>
        <div v-else-if="groups.length === 0" class="empty">{{ t('detail.noItems') }}</div>
        <div v-for="g in groups" :key="g.key" class="group">
          <button
            type="button"
            class="group-title"
            :class="{ folded: isCollapsed(g.key) }"
            :aria-expanded="!isCollapsed(g.key)"
            @click="toggleGroup(g.key)"
          >
            <span class="chevron">▾</span>
            {{ g.label }}
            <span class="faint">
              ({{ g.special ? stackSummary(g.items.length, g.total) : g.items.length }})
            </span>
          </button>
          <template v-if="g.special && !isCollapsed(g.key)">
            <div v-for="sg in g.subgroups" :key="sg.key" class="subgroup">
              <div v-if="sg.label" class="subgroup-title">
                {{ sg.label }} <span class="faint">({{ formatNumber(sg.total) }})</span>
              </div>
              <div class="stacks">
                <div v-for="r in sg.items" :key="r.id" class="stack" :title="r.item.name">
                  <img v-if="stackIcon(r.item.code)" class="stack-icon" :src="stackIcon(r.item.code)" alt="" />
                  <span :class="qualityClass(r.item.quality, r.item.runeword, r.item.category)" class="stack-name">{{ r.item.name }}</span>
                  <span class="qty">×{{ formatNumber(r.item.quantity!) }}</span>
                </div>
              </div>
            </div>
          </template>
          <div
            v-for="r in g.special || isCollapsed(g.key) ? [] : g.items"
            :key="r.id"
            class="row hover-check-host"
            :class="{ picked: isPicked(r.id) }"
          >
            <!-- all the items of the normal tabs can be moved -->
            <input
              type="checkbox"
              class="pick hover-check"
              :checked="isPicked(r.id)"
              :aria-label="t('pick.toggle')"
              :title="t('pick.toggle')"
              @click="togglePick(r)"
            />
            <button class="item" :class="{ sel: selected?.id === r.id }" @click="clickItem($event, r)">
              <ItemTypeIcon :item="r.item" small />
              <span class="item-text">
                <span :class="qualityClass(r.item.quality, r.item.runeword, r.item.category)">
                  {{ r.item.name }}
                  <span v-if="r.item.quantity && r.item.quantity > 1" class="faint">×{{ r.item.quantity }}</span>
                  <BufferMark :item-id="r.id" />
                  <FavouriteMark :item-id="r.id" />
                  <DuplicateMark v-if="r.duplicateId" />
                </span>
                <span class="faint small">
                  {{ r.item.baseName !== r.item.name ? r.item.baseName : r.item.categoryLabel }}
                </span>
              </span>
              <ItemBadges class="item-badges" :item="r.item" />
            </button>
            <BufferToggle :item="r" />
            <ItemFavourites :item="r" />
          </div>
        </div>
      </div>
      <div v-if="!specialOnly" class="preview-column">
        <div class="preview">
          <ItemTooltip v-if="selected" :item="selected.item" />
          <ItemSize v-if="selected" :item="selected.item" />
          <ItemFavouriteLists v-if="selected" :item-id="selected.id" />
          <SetPanel v-if="selected" :item="selected.item" :item-id="selected.id" />
          <UniquePanel v-if="selected" :item="selected.item" :item-id="selected.id" />
          <RunewordPanel v-if="selected" :item="selected.item" :item-id="selected.id" />
          <div v-else class="empty faint">{{ t('detail.pick') }}</div>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
/* the whole sheet scrolls when it is taller than the window; query container: the card of the item, stuck at the top,
   never exceeds the visible part (cqh), and the width of its content, the one of .body, chooses the arrangement of the
   layout (@container stash-sheet) */
.detail {
  display: flex;
  flex-direction: column;
  gap: 10px;
  height: 100%;
  min-height: 0;
  padding: 16px 18px;
  container: stash-sheet / size;
}
header {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}
.title {
  flex: 1;
}
h2 {
  font-size: 22px;
  color: var(--gold);
}
.sub {
  margin-top: 2px;
}
.badges {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 8px;
}
.actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  align-items: center;
}
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}
.chip {
  padding: 3px 9px;
  font-size: 12.5px;
  border-radius: 999px;
  background: var(--panel-2);
  border-color: var(--border);
}
.chip.on {
  border-color: var(--gold);
  background: #3a2b1c;
  color: var(--gold);
}
.chip.empty:not(.on) {
  opacity: 0.55;
}
.chip .n {
  color: var(--faint);
  font-size: 11px;
  margin-left: 2px;
}
.filter {
  flex: 1;
  min-width: 160px;
}
.files {
  font-size: 12px;
}
.partial {
  margin: 0;
}
.layout {
  flex: none;
}
.layout-title {
  display: flex;
  align-items: center;
  gap: 5px;
  background: none;
  border: 0;
  padding: 2px 0;
  margin: 0 0 6px;
  cursor: pointer;
  font-family: var(--display);
  font-weight: 600;
  font-size: 11.5px;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
}
.layout-title .chevron {
  display: inline-block;
  transition: transform 0.15s;
}
.layout-title.folded .chevron {
  transform: rotate(-90deg);
}
/* tabs side by side, cells of the same size; a single tab: limited width */
.layout-grids {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
  gap: 12px;
  margin-bottom: 10px;
}
.layout-grids.single {
  grid-template-columns: minmax(0, 340px);
}
/* narrow sheet: the layout over the full width above, the list and the card of the item side by side below */
.body > .layout {
  grid-column: 1 / -1;
  grid-row: 1;
}
.body > .list {
  grid-column: 1;
  grid-row: 2;
}
.body > .preview-column {
  grid-column: 2;
  grid-row: 2;
}
/* sheet wide enough for two grids of tabs on the left of the card of the item: 2 × 190 px + 12 px of gap
   (.layout-grids) + 14 px (column-gap of .body) + 360 px (--preview-width) = 766 px; the layout then the list in the
   left column, the card of the item on the right, over the full height, from the top. Same threshold with a single tab,
   so that the arrangement does not change when going from one tab to all; under a window of 1200 px (item card of 300
   px), the drawer never reaches this width */
@container stash-sheet (width >= 766px) {
  .body > .layout {
    grid-column: 1;
  }
  .body > .preview-column {
    grid-row: 1 / -1;
  }
}
.layout-tab-title {
  display: block;
  background: none;
  border: 0;
  padding: 0;
  margin-bottom: 4px;
  cursor: pointer;
  font-family: var(--display);
  font-weight: 600;
  font-size: 11.5px;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
}
.layout-tab-title:hover {
  color: var(--gold);
}
.body {
  --preview-width: 360px;
  /* all the free height of the sheet, never less than its content (the list counting for --list-min-height): in a
     window that is too low, the whole sheet scrolls */
  flex: 1 0 auto;
  display: grid;
  /* the list takes the room, the card of the item has the width of the one of the character sheet */
  grid-template-columns: minmax(0, 1fr) var(--preview-width);
  grid-template-rows: auto minmax(var(--list-min-height), 1fr);
  column-gap: 14px;
}
.body.full {
  grid-template-columns: minmax(0, 1fr);
}
/* 12 px on the right: the scrollbar does not touch the buffer button; its height is the one of its row, never the one
   of its content (contain: size), otherwise the sheet would grow by the whole list */
.list {
  contain: size;
  min-height: 0;
  padding-right: 12px;
}
.group {
  margin-bottom: 12px;
}
.group-title {
  display: flex;
  align-items: center;
  gap: 5px;
  width: 100%;
  background: none;
  border: 0;
  padding: 2px 0;
  cursor: pointer;
  text-align: left;
  font-family: var(--display);
  font-weight: 600;
  font-size: 11.5px;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
  margin: 4px 0 4px;
}
.group-title:hover:not(:disabled) {
  background: none;
  border-color: transparent;
  color: var(--text);
}
.group-title .chevron {
  display: inline-block;
  width: 10px;
  font-size: 10px;
  transition: transform 0.15s;
}
.group-title.folded .chevron {
  transform: rotate(-90deg);
}
.item {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  text-align: left;
  padding: 5px 8px;
}
.item-text {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  flex: 1;
  min-width: 0;
}
.item-badges {
  flex: none;
  max-width: 45%;
}
/* the whole row (checkbox, item, buffer button) carries the frame: hover, selection, checked item */
.row {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 0 4px;
  border: 1px solid transparent;
  border-radius: 6px;
}
.row .item,
.row .item:hover:not(:disabled) {
  min-width: 0;
  border: 0;
  background: transparent;
}
/* selection checkbox, or its empty place to keep the rows aligned */
.pick {
  flex: none;
  width: 16px;
  margin: 0;
}
.row:hover {
  background: var(--panel-3);
}
.row:has(> .item.sel) {
  background: #2a2118;
}
.row:has(> .item.sel):not(.picked) {
  border-color: var(--gold-dim);
}
.row.picked {
  border-color: var(--gold);
}
.small {
  font-size: 12px;
}
.subgroup {
  margin-bottom: 10px;
}
.subgroup-title {
  font-family: var(--display);
  font-weight: 600;
  font-size: 13.5px;
  color: var(--gold);
  margin: 2px 0 5px;
  padding-bottom: 3px;
  border-bottom: 1px solid var(--border);
}
.stacks {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
  gap: 4px;
}
.stack {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 5px 8px;
  border-radius: 6px;
  background: var(--panel-2);
  border: 1px solid var(--border);
  text-align: left;
}
.stack-icon {
  width: 28px;
  height: 28px;
  flex: none;
  object-fit: contain;
  image-rendering: auto;
}
.stack-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.qty {
  flex: none;
  font-weight: 700;
  color: var(--gold);
  font-variant-numeric: tabular-nums;
}
/* the column of the item card takes the height of its rows without enlarging them (contain: size); the card sticks to
   the top of the visible part when the whole sheet scrolls, and scrolls in itself if it is longer */
.preview-column {
  contain: size;
  min-height: 0;
}
.preview {
  position: sticky;
  top: 0;
  max-height: min(100%, 100cqh);
  overflow: auto;
}
@media (max-width: 1200px) {
  .body {
    --preview-width: 300px;
  }
}
</style>
