<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import type { ItemRecord, MoveDestination, OccupiedCells, StashInfo } from '../api'
import { gridSpace } from '../freeSpace'
import { unservedCells } from '../hiddenItems'
import { formatNumber, t, tCount } from '../i18n'
import { itemDrag } from '../itemDrag'
import ItemGrid from './ItemGrid.vue'
import RefusedHere from './RefusedHere.vue'

/**
 * Normal tabs of a shared stash in the Transfer tab: a row of tabs, each with its number of free cells, and one grid
 * shown at a time, the first one at first. A click opens a tab; so does an item dragged over it, to be dropped in its
 * grid. The free cells of the open tab are written in full above its grid.
 * The grids of the closed tabs stay in the page: removing the tile that is dragged would lose the end of its drag.
 */
const props = defineProps<{
  stash: StashInfo
  items: ItemRecord[]
  /** hidden items: drawn, picked and dragged like items, never counted */
  hiddenItems: ItemRecord[]
  /** cells taken by the hidden items, served or not */
  hidden: OccupiedCells[]
  /** the stash has been read: its free cells are known */
  read: boolean
  /** tab that refused the last drop: "refused here" is written next to its title */
  refusedAt?: string
  /** item whose card is shown: its tile is marked in gold */
  selectedId?: string
}>()
const emit = defineEmits<{
  select: [item: ItemRecord]
  /** item held */
  drag: [item: ItemRecord]
  /** item hovered */
  hover: [item: ItemRecord]
  /** tab and cell where the item is dropped */
  drop: [target: Omit<MoveDestination, 'owner'>]
  /** another tab is open: its grid is drawn in the place of the former one */
  moved: []
}>()

const STASH_COLS = 10
const STASH_ROWS = 10

/** position of the open tab */
const open = ref(0)
watch(open, async () => {
  // `v-show` has then hidden the grid of the former tab
  await nextTick()
  emit('moved')
})

/** normal tabs of the stash, empty ones included; `free`: their free cells, once the stash is read */
const tabs = computed(() =>
  Array.from({ length: props.stash.normalTabs }, (_, i) => {
    const key = `stash-tab-${i + 1}`
    const inTab = (r: { location: string }) => r.location === key
    const { free, total } = gridSpace({ key, cols: STASH_COLS, rows: STASH_ROWS }, props.items, props.hidden)
    return {
      key,
      label: t('stash.tabN', { n: i + 1 }),
      items: props.items.filter(inTab),
      hiddenItems: props.hiddenItems.filter(inTab),
      hatched: unservedCells(props.hidden, props.hiddenItems).filter(inTab),
      free: props.read ? formatNumber(free) : undefined,
      freeText: props.read
        ? tCount('mule.free', free, { n: formatNumber(free), total: formatNumber(total) })
        : undefined,
    }
  }),
)

/** an item is dragged over a tab: it opens */
function dragOver(tab: number) {
  if (itemDrag.item) open.value = tab
}
</script>

<template>
  <div class="tabs">
    <div class="subtabs" role="tablist">
      <button
        v-for="(g, i) in tabs"
        :key="g.key"
        type="button"
        role="tab"
        :aria-selected="open === i"
        :title="g.freeText"
        @click="open = i"
        @dragenter="dragOver(i)"
      >
        <span class="name">{{ g.label }}</span>
        <span v-if="g.free" class="free faint">{{ g.free }}</span>
      </button>
    </div>
    <section v-for="(g, i) in tabs" v-show="open === i" :key="g.key" class="grid-block" role="tabpanel">
      <p v-if="g.freeText && open === i" class="free-line">{{ g.freeText }}</p>
      <div class="panel-title">
        {{ g.label }} <span class="faint">({{ g.items.length }})</span>
        <RefusedHere v-if="refusedAt === g.key" />
      </div>
      <ItemGrid
        :items="[...g.items, ...g.hiddenItems]"
        :cols="STASH_COLS"
        :rows="STASH_ROWS"
        :hidden="g.hatched"
        :selected-id="selectedId"
        movable
        :owner="stash.id"
        @select="emit('select', $event)"
        @drag="emit('drag', $event)"
        @hover="emit('hover', $event)"
        @drop="emit('drop', { place: g.key, cell: $event })"
      />
    </section>
  </div>
</template>

<style scoped>
.tabs {
  display: flex;
  flex-direction: column;
  align-items: safe center;
  gap: 12px;
}
.subtabs {
  align-self: stretch;
}
/* free cells of a tab, after its name */
.free {
  margin-left: 6px;
}
.free-line {
  margin: 0 0 8px;
}
/* the size of the cells comes from the window of the owner (OwnerPanel), as for the grids of a character */
.grid-block {
  width: calc(10 * var(--cell));
}
</style>
