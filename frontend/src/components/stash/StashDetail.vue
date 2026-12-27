<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { api, type ItemRecord, type OccupiedCells, type StashInfo } from '../../api'
import { useCollapsedGroups } from '../../collapsedGroups'
import { followFavourites } from '../../favourites'
import { formatDate, formatNumber, t, tCount } from '../../i18n'
import { followBuffer } from '../../moveBuffer'
import { prunePicks } from '../../selection'
import { useSheetCards } from '../../sheetCards'
import { toastError } from '../../store'
import GoldLine from '../common/owner/GoldLine.vue'
import ItemCardColumn from '../common/item-card/ItemCardColumn.vue'
import MoveSelectionBar from '../common/item-move/MoveSelectionBar.vue'
import SheetItems from '../common/item-list/SheetItems.vue'
import StashOverview from './StashOverview.vue'
import StashStacks from './StashStacks.vue'

/**
 * Sheet of a shared stash, in tabs like the one of a character: the grids together, the list of the items, then the
 * stacks of the runes, of the gems and of the materials (Reign of the Warlock).
 */
const props = defineProps<{
  stash: StashInfo
  /** item to show (navigation from another screen): its tab is opened */
  focus?: { itemId: string; seq: number } | null
}>()

const items = ref<ItemRecord[]>([])
/** hidden items of the normal tabs: in the grids only, never in the list nor the counts */
const hiddenItems = ref<ItemRecord[]>([])
/** cells of the normal tabs taken by the hidden items */
const hiddenCells = ref<OccupiedCells[]>([])
const loading = ref(false)
/** a reading has succeeded: the items and the free cells can be counted */
const read = ref(false)
/** what the floating cards are measured from: the tab bar, the body that places them */
const bar = ref<HTMLElement | null>(null)
const body = ref<HTMLElement | null>(null)
/** cards of the items: floating on the Overview, docked on the Items tab; `selected` is the chosen item of both */
const { cards, selected, closeDocked, tabChanged, reread, bind: bindCard } = useSheetCards(body, bar)
/** text of the filter, shared by every tab */
const filter = ref('')

type Tab = 'overview' | 'items' | StackTab
/** tabs of the stacks, each with the location of its items: the three parts of the tab of the materials */
const STACK_TABS = { runes: 'stash-runes', gems: 'stash-gems', materials: 'stash-materials' } as const
type StackTab = keyof typeof STACK_TABS
const STACK_KEYS = Object.keys(STACK_TABS) as StackTab[]
/** tab of the stacks of this location, undefined for an item that has a row and a place in a grid */
const stackTab = (location: string) => STACK_KEYS.find((k) => STACK_TABS[k] === location)

/** chosen tab: the overview when the sheet opens and on each change of stash (not remembered) */
const tab = ref<Tab>('overview')
watch(tab, tabChanged)
/** items that are not in a stack, an unknown place included: the ones of the Items tab */
const listedItems = computed(() => items.value.filter((r) => !stackTab(r.location)))
const stacksOf = (key: StackTab) => items.value.filter((r) => r.location === STACK_TABS[key])
const tabs = computed(() => [
  { key: 'overview' as const, label: t('stash.overview'), count: listedItems.value.length },
  { key: 'items' as const, label: t('detail.tab.items'), count: listedItems.value.length },
  ...(props.stash.materialsTab ? STACK_KEYS : []).map((key) => ({
    key,
    label: t(`stash.${key}`),
    count: stacksOf(key).length,
  })),
])

const NORMAL_TAB = /^stash-tab-(\d+)$/
/** order of the places: the normal tabs by number, then the unknown ones */
const placeOrder = (location: string) => Number(NORMAL_TAB.exec(location)?.[1] ?? Number.MAX_SAFE_INTEGER)
/** tabs of the stash that hold items, with the name sent by the API: the groups of the list */
const places = computed(() =>
  [...new Map(listedItems.value.map((r) => [r.location, r.locationLabel]))]
    .map(([key, label]) => ({ key, label }))
    .sort((a, b) => placeOrder(a.key) - placeOrder(b.key)),
)

// folded groups of the list, remembered separately from those of the character sheet; none by default
const { isCollapsed, toggle: toggleGroup, forceOpen, clearForced } = useCollapsedGroups(
  () => 'd2r.collapsedGroups.stash',
  () => [],
  () => !!filter.value.trim(),
)

// buffer button and mark, star of the favourite lists on each row
followBuffer()
followFavourites()

async function load() {
  loading.value = true
  try {
    const res = await api.stash(props.stash.id)
    items.value = res.items
    hiddenItems.value = res.hiddenItems
    hiddenCells.value = res.hiddenCells
    read.value = true
    const all = [...res.items, ...res.hiddenItems]
    prunePicks(props.stash.id, all)
    reread(all)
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
    tab.value = 'overview'
    clearForced()
  },
)

/** shows the item asked by another screen, once per request, once the items are read: its stack, or its row */
let appliedFocus = 0
function applyFocus() {
  const f = props.focus
  if (!f || f.seq === appliedFocus || loading.value) return
  const r = items.value.find((x) => x.id === f.itemId)
  if (!r) return
  appliedFocus = f.seq
  filter.value = ''
  const stack = stackTab(r.location)
  tab.value = stack ?? 'items'
  if (stack) return
  forceOpen(r.location)
  selected.value = r
  void nextTick(() => body.value!.querySelector('.item.sel')!.scrollIntoView({ block: 'nearest' }))
}
watch(() => props.focus, applyFocus)
watch(items, applyFocus)
</script>

<template>
  <section class="detail scroll">
    <header>
      <h2 class="sheet-name">{{ stash.name }}</h2>
      <div class="sub muted">
        {{ tCount('count.tabs', stash.tabCount, { n: stash.tabCount }) }} ·
        {{ tCount('count.items', stash.itemCount, { n: stash.itemCount }) }}
      </div>
      <GoldLine class="gold" place="stash" :amount="stash.gold" />
    </header>

    <p v-if="stash.error" class="partial error-text">{{ t('detail.partial', { error: stash.error }) }}</p>

    <!-- one short line: the file of the stash is in its tooltip -->
    <div class="files faint" :title="stash.file">
      {{ t('detail.modified', { date: formatDate(stash.lastModified) }) }}
    </div>

    <div ref="bar" class="subtabs" role="tablist">
      <button
        v-for="g in tabs"
        :key="g.key"
        type="button"
        role="tab"
        :aria-selected="tab === g.key"
        @click="tab = g.key"
      >
        {{ g.label }}{{ ' ' }}<span v-if="read" class="count">{{ formatNumber(g.count) }}</span>
      </button>
    </div>

    <div ref="body" class="body" :class="{ 'own-scroll': tab !== 'overview' }">
      <!-- bar of the selection of items to move: above the tab, whatever it is -->
      <MoveSelectionBar />
      <StashOverview
        v-if="tab === 'overview'"
        v-model:filter="filter"
        :stash="stash"
        :items="listedItems"
        :places="places"
        :hidden-items="hiddenItems"
        :hidden="hiddenCells"
        :read="read"
        :selected-id="selected?.id"
        @select="selected = $event"
      />
      <SheetItems
        v-else-if="tab === 'items'"
        v-model:filter="filter"
        :items="listedItems"
        :places="places"
        quantities
        :loading="!read && loading"
        :is-collapsed="isCollapsed"
        :selected="selected"
        @select="selected = $event"
        @close="closeDocked"
        @toggle-group="toggleGroup"
      />
      <StashStacks v-else v-model:filter="filter" :items="stacksOf(tab)" :loading="!read && loading" />
      <!-- above the grids, which stay drawn while the stash is read again -->
      <div v-if="tab === 'overview'" class="item-cards">
        <ItemCardColumn
          v-for="card in cards"
          :key="card.item.id"
          class="item-card"
          :item="card.item.item"
          :item-id="card.item.id"
          :place="card.item"
          floating
          v-bind="bindCard(card)"
        />
      </div>
    </div>
  </section>
</template>

<style scoped>
/* the whole sheet scrolls when it is taller than the window, except in the tabs that hold a list */
.detail {
  display: flex;
  flex-direction: column;
  gap: 10px;
  height: 100%;
  min-height: 0;
  padding: 16px 18px;
}
h2 {
  font-size: 22px;
  color: var(--gold);
}
.sub {
  margin-top: 2px;
}
.gold {
  margin-top: 8px;
}
.partial {
  margin: 0;
}
.files {
  font-size: 12px;
}
/* number of items of a tab, after its name */
.count {
  margin-left: 4px;
  font-family: var(--body);
  font-size: 12px;
  letter-spacing: normal;
  color: var(--muted);
}
/* all the free height of the sheet, never less than its content */
.body {
  /* the floating cards count their place from here */
  position: relative;
  flex: 1 0 auto;
  display: flex;
  flex-direction: column;
  gap: 10px;
}
/* tabs that hold a list: exactly the height left by the header, which stays in view; the list and the card of the item
   scroll apart in it. In a very low window, it keeps the filter, its gap (48 px) and the smallest list, and the whole
   sheet scrolls */
.body.own-scroll {
  flex: 1 1 0;
  min-height: calc(var(--list-min-height) + 48px);
}
/* floating item cards, as on the character sheet: above the grids and below the menus and the windows. The place and
   the order of each card are computed (floatingCards.ts) */
.item-cards {
  position: absolute;
  z-index: 5;
  top: 0;
  left: 0;
}
.item-card {
  position: absolute;
  width: 300px;
}
.item-card:focus {
  outline: none;
}
@media (max-width: 1300px) {
  .item-card {
    width: 268px;
  }
}
@media (max-width: 1200px) {
  .detail {
    padding-inline: 10px;
  }
}
</style>
