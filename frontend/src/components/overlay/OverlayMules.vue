<script setup lang="ts">
import { t } from '../../i18n'
import { overlayPanelView as view } from '../../overlayPanelView'
import OverlayBetter from './OverlayBetter.vue'
import OverlayParts from './OverlayParts.vue'
import OverlayRooms from './OverlayRooms.vue'
import OverlaySpare from './OverlaySpare.vue'

/**
 * View Mules of the panel of the overlay: where an item of a given size still fits, what can be given away, or what is
 * better than a worn item.
 */
</script>

<template>
  <OverlayParts
    v-model="view.mulesPart"
    class="mules"
    :label="t('chars.mules')"
    :parts="[
      { id: 'room', label: 'overlay.part.room', component: OverlayRooms },
      { id: 'spare', label: 'transfer.tab.spare', component: OverlaySpare },
      { id: 'better', label: 'overlay.part.better', component: OverlayBetter },
    ]"
  />
</template>
