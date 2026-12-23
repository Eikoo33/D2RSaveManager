<script setup lang="ts">
import type { ItemRecord, OccupiedCells, StashInfo } from '../api'
import StashGrids from './StashGrids.vue'

/** Overview of the sheet of a shared stash: the grids of its normal tabs, all together, as in the Transfer tab. */
defineProps<{
  stash: StashInfo
  items: ItemRecord[]
  /** hidden items of the normal tabs: drawn, never counted */
  hiddenItems: ItemRecord[]
  /** cells taken by the hidden items */
  hidden: OccupiedCells[]
  /** the stash has been read */
  read: boolean
  selectedId?: string
}>()
const emit = defineEmits<{ select: [item: ItemRecord] }>()
</script>

<template>
  <div class="overview-panel" role="tabpanel">
    <StashGrids
      :stash="stash"
      :items="items"
      :hidden-items="hiddenItems"
      :hidden="hidden"
      :read="read"
      :selected-id="selectedId"
      @select="emit('select', $event)"
    />
  </div>
</template>

<style scoped>
/* query container of the width: it sizes the cells of StashGrids */
.overview-panel {
  container-type: inline-size;
}
/* on the left, like the layout of the character sheet */
.overview-panel > .stash-grids {
  justify-content: start;
}
</style>
