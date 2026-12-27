<script setup lang="ts">
import type { CatalogueMatch } from '../../api'
import OverlayCopies from './OverlayCopies.vue'
import OverlayEntry from './OverlayEntry.vue'

/**
 * Line of the panel of the overlay that answers "do I own it?" for an entry of the catalogue that is not one row of the
 * results. With `opens`, a click opens a card.
 */
defineProps<{ entry: CatalogueMatch; opens?: boolean }>()
</script>

<template>
  <OverlayEntry :entry="entry" :class="{ opens }"><OverlayCopies :entry="entry" /></OverlayEntry>
</template>

<style scoped>
.opens {
  cursor: pointer;
}
.opens:hover {
  background: color-mix(in srgb, var(--gold) 12%, transparent);
}
</style>
