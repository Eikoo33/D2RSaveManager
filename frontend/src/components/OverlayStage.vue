<script setup lang="ts">
import { watch } from 'vue'
import { fakeShell, showView } from '../overlayFakeShell'
import type { OverlayView } from '../overlayViews'
import OverlayBand from './OverlayBand.vue'
import OverlayCard from './OverlayCard.vue'
import OverlayPanel from './OverlayPanel.vue'
import OverlaySettings from './OverlaySettings.vue'

/**
 * Overlay in an ordinary browser: every surface in one page, at the place of its window above the game. The fake shell
 * says which ones are open.
 */
const props = defineProps<{ view: OverlayView }>()

watch(() => props.view, showView, { immediate: true })
</script>

<template>
  <div class="stage">
    <OverlayBand />
    <template v-if="fakeShell.open">
      <OverlaySettings v-if="fakeShell.content === 'settings'" />
      <OverlayPanel v-else />
      <div v-if="fakeShell.card" class="card"><OverlayCard :item-id="fakeShell.card" /></div>
    </template>
  </div>
</template>

<style scoped>
/* the width of the panel, in the middle of the top edge; the card is beside it */
.stage {
  position: relative;
  display: grid;
  justify-items: center;
  width: 640px;
  margin: 0 auto;
}
.card {
  position: absolute;
  top: 60px;
  left: calc(100% + 16px);
}
</style>
