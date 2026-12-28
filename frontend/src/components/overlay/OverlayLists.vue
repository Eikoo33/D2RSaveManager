<script setup lang="ts">
import type { Component } from 'vue'
import { type Key, t } from '../../i18n'
import { type ListsPart, overlayPanelView as view } from '../../overlayPanelView'
import OverlayBuffer from './OverlayBuffer.vue'
import OverlayFavourites from './OverlayFavourites.vue'

/**
 * View Lists of the panel of the overlay: the favourite lists, or the move buffer. The user sees the items and removes
 * them. The rest is done in the application.
 */
const PARTS: Record<ListsPart, { label: Key; component: Component }> = {
  favourites: { label: 'favourites.panelTitle', component: OverlayFavourites },
  buffer: { label: 'overlay.part.buffer', component: OverlayBuffer },
}
</script>

<template>
  <!-- the press of the mouse does not take the keyboard from the field -->
  <div class="lists" @mousedown.prevent>
    <div class="parts" role="group" :aria-label="t('overlay.tab.lists')">
      <button
        v-for="({ label }, part) in PARTS"
        :key="part"
        type="button"
        class="chip"
        :aria-pressed="part === view.part"
        @click="view.part = part"
      >
        {{ t(label) }}
      </button>
    </div>
    <component :is="PARTS[view.part].component" />
  </div>
</template>

<style scoped src="./overlayChip.css"></style>
<style scoped>
/* the panel is never higher than its window (544 px): the rows give the height that the rest takes */
.lists {
  display: flex;
  flex-direction: column;
  max-height: 390px;
}
.parts {
  flex: none;
  display: flex;
  gap: 6px;
  margin-bottom: 8px;
}
</style>
