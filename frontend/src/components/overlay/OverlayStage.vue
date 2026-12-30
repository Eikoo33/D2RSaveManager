<script setup lang="ts">
import { watch } from 'vue'
import { fakeShell, showView } from '../../overlayFakeShell'
import { isReference, type OverlayView } from '../../overlayViews'
import OverlayBand from './OverlayBand.vue'
import OverlayCard from './OverlayCard.vue'
import OverlayCopiesList from './OverlayCopiesList.vue'
import OverlayPanel from './OverlayPanel.vue'
import OverlayReferenceCard from './OverlayReferenceCard.vue'
import OverlaySettings from './OverlaySettings.vue'

/**
 * Overlay in an ordinary browser: every surface in one page, at the place of its window above the game. The fake shell
 * says which ones are open.
 */
const props = defineProps<{ view: OverlayView }>()

watch(() => props.view, showView, { immediate: true })
</script>

<template>
  <div v-if="!fakeShell.stopped" class="stage">
    <OverlayBand />
    <template v-if="fakeShell.open">
      <OverlaySettings v-if="fakeShell.content === 'settings'" />
      <OverlayPanel v-else />
      <div v-if="fakeShell.copies !== null" class="copies-list"><OverlayCopiesList :item-id="fakeShell.copies" /></div>
    </template>
    <!-- a pinned card stays once folded, but nothing reaches it any more -->
    <div class="cards" :inert="!fakeShell.open">
      <div v-for="card in fakeShell.cards" :key="JSON.stringify([card.itemId, card.copy, card.with])" class="card">
        <OverlayReferenceCard v-if="isReference(card.itemId)" :item-id="card.itemId" :pinned="card.pinned" />
        <OverlayCard
          v-else
          :item-id="card.itemId"
          :copy-id="card.copy!"
          :compared-with="card.with"
          :pinned="card.pinned"
        />
      </div>
    </div>
  </div>
</template>

<style scoped>
/* the width of the panel, in the middle of the top edge; the cards are side by side at its right, the list of the
   copies is at its left, where no card goes */
.stage {
  position: relative;
  display: grid;
  justify-items: center;
  width: 640px;
  margin: 0 auto;
}
/* the room under its top edge stands for the height of its window */
.cards .card :deep(.overlay-surface),
.copies-list :deep(.overlay-surface) {
  max-height: calc(var(--screen-height) - 60px);
}
.copies-list {
  position: absolute;
  top: 60px;
  right: calc(100% + 16px);
}
.cards {
  position: absolute;
  top: 60px;
  left: calc(100% + 16px);
  display: flex;
  align-items: flex-start;
  gap: 16px;
}
</style>
