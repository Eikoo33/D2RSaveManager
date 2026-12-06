<script setup lang="ts">
import { computed } from 'vue'
import type { DescribedItem } from '../api'
import { qualityClass } from '../store'
import { itemTypeIcon } from '../itemTypeIcons'

/**
 * Icône du type d'objet (image réelle ou pictogramme de catégorie), teintée selon la qualité.
 * Avec un objet décrit (`item`), ou avec son code, sa catégorie et sa qualité (objets d'un set, par exemple).
 */
const props = defineProps<{
  item?: DescribedItem
  code?: string
  category?: string
  categoryLabel?: string
  quality?: string
  /** variante compacte, pour les listes étroites */
  small?: boolean
}>()

const code = computed(() => props.item?.code ?? props.code ?? '')
const category = computed(() => props.item?.category ?? props.category ?? 'misc')
const label = computed(() => props.item?.categoryLabel ?? props.categoryLabel ?? '')
const tint = computed(() => qualityClass(props.item?.quality ?? props.quality ?? 'normal', props.item?.runeword ?? false))
const icon = computed(() => itemTypeIcon(code.value, category.value))
</script>

<template>
  <span class="type-icon" :class="[tint, { small }]" :title="label" role="img" :aria-label="label">
    <img v-if="icon.kind === 'image'" :src="icon.src" alt="" />
    <svg v-else viewBox="0 0 24 24" aria-hidden="true">
      <path v-for="(d, i) in icon.paths" :key="i" :d="d" />
    </svg>
  </span>
</template>

<style scoped>
.type-icon {
  display: inline-grid;
  place-items: center;
  flex: none;
  width: 32px;
  height: 32px;
  border-radius: 6px;
  border: 1px solid var(--border);
  background: rgba(8, 7, 6, 0.55);
}
.type-icon.small {
  width: 26px;
  height: 26px;
  border-radius: 5px;
}
img {
  width: 82%;
  height: 82%;
  object-fit: contain;
}
svg {
  width: 62%;
  height: 62%;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
