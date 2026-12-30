<script setup lang="ts">
import { computed } from 'vue'
import type { DescribedItem } from '../../../api'
import type { ImageHints } from '../../../itemIcons'
import { itemTypeIcon } from '../../../itemTypeIcons'

/** Picture above the name of an item in its description: an owned item (`ItemTooltip`) or a reference one. */
const props = defineProps<{
  item: Pick<DescribedItem, 'code' | 'category' | 'invWidth' | 'invHeight'> & ImageHints
}>()

/** size of an inventory cell for the image of the item */
const CELL_PX = 28

/** real image (scaled to its size in the inventory) or pictogram of its category */
const picture = computed(() => {
  const { code, category, invWidth, invHeight } = props.item
  const icon = itemTypeIcon(code, category, props.item)
  const style =
    icon.kind === 'image'
      ? { width: `${(invWidth ?? 1) * CELL_PX}px`, height: `${(invHeight ?? 1) * CELL_PX}px` }
      : { width: `${CELL_PX * 1.5}px`, height: `${CELL_PX * 1.5}px` }
  return { icon, style }
})
</script>

<template>
  <div class="picture" :style="picture.style" aria-hidden="true">
    <img v-if="picture.icon.kind === 'image'" :src="picture.icon.src" alt="" />
    <svg v-else viewBox="0 0 24 24">
      <path v-for="(d, i) in picture.icon.paths" :key="i" :d="d" />
    </svg>
  </div>
</template>

<style scoped>
.picture {
  display: flex;
  align-items: center;
  justify-content: center;
  margin: 0 auto 4px;
}
.picture img {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
}
.picture svg {
  width: 100%;
  height: 100%;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.3;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
