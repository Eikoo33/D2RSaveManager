<script setup lang="ts">
import { computed } from 'vue'
import type { ItemRecord, MoveDestination, OccupiedCells, StashInfo } from '../../../api'
import { freeCellsText, stashSpace } from '../../../freeSpace'
import { unservedCells } from '../../../hiddenItems'
import { formatNumber, t, tCount } from '../../../i18n'
import ItemGrid from './ItemGrid.vue'
import RefusedHere from './RefusedHere.vue'

/**
 * Grids of the normal tabs of a shared stash: all of them together, in smaller cells and on rows (overview), or one
 * tab alone at its full size. The free cells of what is shown are written above; in the overview, the title of each
 * grid gives its own. Every grid works the same way in both.
 * The items are dragged and dropped only with `movable` (Transfer tab).
 * The grids that are not shown stay in the page: removing the tile that is dragged would lose the end of its drag.
 * The parent is inside a query container of the width (`container-type: inline-size`), which sizes the cells of the
 * overview; `--cell` is the size of a cell of a tab alone.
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
  /** key of the only tab shown (`stash-tab-<n>`); without it, the overview */
  alone?: string
  /** tab that refused the last drop: "refused here" is written next to its title */
  refusedAt?: string
  /** item whose card was shown last: its tile is marked in gold */
  selectedId?: string
  /** ids of the items left out by a filter: dimmed, still clickable */
  dimmed?: string[]
  /** drag and drop: tiles to drag, cells where to drop */
  movable?: boolean
}>()
const emit = defineEmits<{
  select: [item: ItemRecord]
  /** item held */
  drag: [item: ItemRecord]
  /** item hovered */
  hover: [item: ItemRecord]
  /** tab and cell where the item is dropped */
  drop: [target: Omit<MoveDestination, 'owner'>]
}>()

const space = computed(() => stashSpace(props.stash.normalTabs, props.items, props.hidden))
/** normal tabs of the stash, empty ones included */
const tabs = computed(() =>
  space.value.tabs.map((tab, i) => {
    const inTab = (r: { location: string }) => r.location === tab.key
    return {
      ...tab,
      label: t('stash.tabN', { n: i + 1 }),
      freeLabel: tCount('stash.freeCells', tab.free, { n: formatNumber(tab.free) }),
      items: props.items.filter(inTab),
      hiddenItems: props.hiddenItems.filter(inTab),
      hatched: unservedCells(props.hidden, props.hiddenItems).filter(inTab),
    }
  }),
)
</script>

<template>
  <div class="stash-grids" :class="{ overview: !alone }">
    <p v-if="read" class="free-line">{{ freeCellsText(tabs.find((g) => g.key === alone) ?? space) }}</p>
    <section v-for="g in tabs" v-show="!alone || alone === g.key" :key="g.key" class="grid-block">
      <div class="panel-title">
        {{ g.label }} <span class="faint">({{ g.items.length }})</span>
        <span v-if="read && !alone" class="faint" :title="freeCellsText(g)">{{ ' ' }}{{ g.freeLabel }}</span>
        <RefusedHere v-if="refusedAt === g.key" />
      </div>
      <ItemGrid
        :items="[...g.items, ...g.hiddenItems]"
        :cols="g.cols"
        :rows="g.rows"
        :hidden="g.hatched"
        :selected-id="selectedId"
        :dimmed="dimmed"
        :movable="movable"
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
/* one column as wide as its grid, in the middle; `safe` puts it back on the left when it is wider than the window, so
   that the horizontal scroll reaches its left edge */
.stash-grids {
  display: grid;
  justify-content: safe center;
}
.free-line {
  grid-column: 1 / -1;
  margin: 0 0 8px;
}
/* a query container, to know the size of its cells */
.grid-block {
  width: calc(10 * var(--cell));
  container: stash-grid / inline-size;
}
/* the tabs together: three on a row as long as a cell keeps 16 px, then two, then one. Out of the width: the gaps, 10 px
   for the scroll bar, which 100cqi counts, and 2 px for the rounding. The grids of a row are level, even when a title
   takes two lines */
.stash-grids.overview {
  --columns: 3;
  --cell: clamp(16px, calc((100cqi - 12px - (var(--columns) - 1) * 16px) / (10 * var(--columns))), 34px);
  grid-template-columns: repeat(var(--columns), auto);
  align-items: end;
  gap: 12px 16px;
}
.overview .free-line {
  margin-bottom: 0;
}
/* a tall image takes the height of its tile, instead of being cut */
.overview .grid-block :deep(.tile) {
  grid-template: 100% / 100%;
}
@container (width < 524px) {
  .stash-grids.overview {
    --columns: 2;
  }
}
@container (width < 348px) {
  .stash-grids.overview {
    --columns: 1;
  }
}
/* cells under 24 px: the image takes the whole tile, and the marks of its corners leave it in view */
@container stash-grid (width < 240px) {
  .grid-block :deep(.tile) {
    padding: 0;
  }
  .grid-block :deep(.corner) {
    scale: 0.6;
    transform-origin: right top;
  }
  .grid-block :deep(.corner-left) {
    transform-origin: left top;
  }
  .grid-block :deep(.corner-bottom) {
    transform-origin: right bottom;
  }
  .grid-block :deep(.corner-left.corner-bottom) {
    transform-origin: left bottom;
  }
}
</style>
