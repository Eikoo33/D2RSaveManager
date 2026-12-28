<script setup lang="ts">
import { t } from '../../i18n'
import { overlayPanelView as view } from '../../overlayPanelView'
import OverlayBuffer from './OverlayBuffer.vue'
import OverlayFavourites from './OverlayFavourites.vue'
import OverlayParts from './OverlayParts.vue'

/**
 * View Lists of the panel of the overlay: the favourite lists, or the move buffer. The user sees the items and removes
 * them. The rest is done in the application.
 */
</script>

<template>
  <OverlayParts
    v-model="view.part"
    class="lists"
    :label="t('overlay.tab.lists')"
    :parts="[
      { id: 'favourites', label: 'favourites.panelTitle', component: OverlayFavourites },
      { id: 'buffer', label: 'overlay.part.buffer', component: OverlayBuffer },
    ]"
  />
</template>
