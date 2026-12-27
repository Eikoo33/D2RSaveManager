<script setup lang="ts">
import { computed } from 'vue'
import type { ItemRecord, OccupiedCells, StashInfo } from '../../api'
import { formatNumber, t, tCount } from '../../i18n'
import { leftOut } from '../../itemMatch'
import LayoutLegend from '../common/item-layout/LayoutLegend.vue'
import StashGrids from '../common/item-layout/StashGrids.vue'

/**
 * Overview of the sheet of a shared stash: the grids of its normal tabs, all together, as in the Transfer tab. The
 * filter dims the tiles that it leaves out and says in which tabs the others are.
 */
const props = defineProps<{
  stash: StashInfo
  /** items of the normal tabs, or of an unknown place */
  items: ItemRecord[]
  /** hidden items of the normal tabs: drawn, never counted */
  hiddenItems: ItemRecord[]
  /** cells taken by the hidden items */
  hidden: OccupiedCells[]
  /** places that hold the items, in their order */
  places: { key: string; label: string }[]
  /** the stash has been read */
  read: boolean
  selectedId?: string
}>()
const emit = defineEmits<{ select: [item: ItemRecord] }>()
/** text of the filter, shared by the tabs of the sheet */
const filter = defineModel<string>('filter', { required: true })

const dimmed = computed(() => leftOut(filter.value, [...props.items, ...props.hiddenItems]))
/** what the filter has found; nothing without a filter nor before the stash is read */
const foundText = computed(() => {
  if (!props.read || !filter.value.trim()) return ''
  const found = props.items.filter((r) => !dimmed.value.includes(r.id))
  if (!found.length) return t('detail.noItems')
  const places = props.places.filter((p) => found.some((r) => r.location === p.key)).map((p) => p.label)
  return tCount('stash.found', found.length, { n: formatNumber(found.length), places: places.join(', ') })
})
</script>

<template>
  <div class="overview-panel" role="tabpanel">
    <div class="filter-line">
      <input v-model="filter" type="search" :placeholder="t('detail.filter')" class="filter" />
      <p v-if="foundText" class="help-line">{{ foundText }}</p>
    </div>
    <LayoutLegend no-wearer />
    <StashGrids
      :stash="stash"
      :items="items"
      :hidden-items="hiddenItems"
      :hidden="hidden"
      :read="read"
      :selected-id="selectedId"
      :dimmed="dimmed"
      @select="emit('select', $event)"
    />
  </div>
</template>

<style scoped>
/* query container of the width: it sizes the cells of StashGrids */
.overview-panel {
  display: flex;
  flex-direction: column;
  gap: 10px;
  container-type: inline-size;
}
.filter-line {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.filter {
  flex: 0 1 220px;
  min-width: 160px;
}
/* on the left, like the layout of the character sheet */
.overview-panel > .stash-grids {
  justify-content: start;
}
</style>
