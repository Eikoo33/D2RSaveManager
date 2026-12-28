<script setup lang="ts">
import { computed } from 'vue'
import { freeCellsText, type GridSpace, type Spot } from '../../freeSpace'
import { t } from '../../i18n'

/** Small drawing of a grid of a character: its taken cells, and the free spots of a size, dashed in green. */
const props = defineProps<{ grid: GridSpace; spots: Spot[] }>()

/** side of a cell, its line at the left or at the top included. One more pixel closes the grid */
const CELL = 8
const width = computed(() => props.grid.cols * CELL + 1)
const height = computed(() => props.grid.rows * CELL + 1)
const taken = computed(() =>
  props.grid.taken
    .flatMap((row, y) => row.map((isTaken, x) => (isTaken ? `M${x * CELL + 1} ${y * CELL + 1}h7v7h-7z` : '')))
    .join(''),
)
const label = computed(
  () => `${t(props.grid.key === 'inventory' ? 'layout.inventory' : 'layout.stash')}: ${freeCellsText(props.grid)}`,
)
</script>

<template>
  <svg class="room-grid" role="img" :aria-label="label" :width="width" :height="height">
    <path class="taken" :d="taken" />
    <rect
      v-for="{ x, y, w, h } in spots"
      :key="`${x},${y}`"
      class="spot"
      :x="x * CELL + 0.5"
      :y="y * CELL + 0.5"
      :width="w * CELL"
      :height="h * CELL"
    />
  </svg>
</template>

<style scoped>
/* the lines of the cells, over the dark background of a field */
.room-grid {
  display: block;
  background:
    linear-gradient(to right, var(--black) 1px, transparent 1px) 0 0 / 8px 8px,
    linear-gradient(var(--black) 1px, transparent 1px) 0 0 / 8px 8px,
    var(--overlay-veil);
}
.taken {
  fill: var(--gold-dim);
  fill-opacity: 0.8;
}
.spot {
  fill: color-mix(in srgb, var(--spot-line) 45%, transparent);
  stroke: var(--ok);
  stroke-dasharray: 3 2;
}
</style>
