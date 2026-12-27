<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import type { ItemRecord, MoveDestination, OccupiedCells, StashInfo } from '../../../api'
import { freeCellsText, stashSpace } from '../../../freeSpace'
import { formatNumber, t } from '../../../i18n'
import { itemDrag } from '../../../itemDrag'
import StashGrids from '../../common/item-layout/StashGrids.vue'

/**
 * Normal tabs of a shared stash in the Transfer tab: a row of tabs over their grids (`StashGrids`). The first one, open
 * at first, is the overview: every grid together. Each of the others gives its number of free cells and shows its grid
 * alone. A click opens a tab; so does an item dragged over it.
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
  /** item whose card was shown last: its tile is marked in gold */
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

/** key of the open tab, '' for the overview */
const open = ref('')
watch(open, async () => {
  // the grids of the former tab have then given their place
  await nextTick()
  emit('moved')
})

/** the overview, then the normal tabs of the stash, empty ones included; `freeText`: once the stash is read */
const tabs = computed(() => {
  const space = stashSpace(props.stash.normalTabs, props.items, props.hidden)
  return [
    { key: '', label: t('stash.overview'), free: undefined, freeText: freeCellsText(space) },
    ...space.tabs.map((tab, i) => ({
      key: tab.key,
      label: t('stash.tabN', { n: i + 1 }),
      free: formatNumber(tab.free),
      freeText: freeCellsText(tab),
    })),
  ]
})

/** an item is dragged over a tab: it opens */
function dragOver(tab: string) {
  if (itemDrag.item) open.value = tab
}
</script>

<template>
  <div class="tabs">
    <div class="subtabs" role="tablist">
      <button
        v-for="g in tabs"
        :key="g.key"
        type="button"
        role="tab"
        :aria-selected="open === g.key"
        :title="read ? g.freeText : undefined"
        @click="open = g.key"
        @dragenter="dragOver(g.key)"
      >
        <span class="name">{{ g.label }}</span>
        <span v-if="read && g.free" class="free faint">{{ g.free }}</span>
      </button>
    </div>
    <StashGrids
      role="tabpanel"
      :stash="stash"
      :items="items"
      :hidden-items="hiddenItems"
      :hidden="hidden"
      :read="read"
      :alone="open"
      :refused-at="refusedAt"
      :selected-id="selectedId"
      movable
      @select="emit('select', $event)"
      @drag="emit('drag', $event)"
      @hover="emit('hover', $event)"
      @drop="emit('drop', $event)"
    />
  </div>
</template>

<style scoped>
.tabs {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
/* tight tabs: in English, the overview and five tabs stay on one line at 1440 px; in French, they take two lines */
.subtabs {
  --tab-side: 8px;
}
/* free cells of a tab, after its name */
.free {
  margin-left: 6px;
}
</style>
