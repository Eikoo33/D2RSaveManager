<script setup lang="ts">
import { computed, useTemplateRef } from 'vue'
import type { CardPair } from '../../cardPair'
import { t } from '../../i18n'
import CardTools from '../common/item-card/CardTools.vue'
import ComparedCards from '../common/item-card/ComparedCards.vue'
import OverlayCardActions from './OverlayCardActions.vue'
import OverlayPlace from './OverlayPlace.vue'

/**
 * Two copies of an item side by side (`ComparedCards`) in one window of the overlay: OverlayCard shows it in place of
 * the card of a single copy, and gives its events to the window. Either band moves it. `bare`: nothing reaches the
 * window, so the buttons and the grips are not drawn. The buttons of the buffer and of the favourite lists are those of
 * the copy `copyId`, the one of the row, on its card alone.
 */
defineProps<{ pair: CardPair; copyId: string; pinned: boolean; bare: boolean }>()
const emit = defineEmits<{ press: [down: PointerEvent]; pin: []; close: [] }>()

const compared = useTemplateRef('compared')
/** both cards, whatever the window leaves them */
defineExpose({ cards: computed(() => compared.value?.cards) })
</script>

<template>
  <section class="overlay-surface overlay-pair" :class="{ bare }" :aria-label="t('itemCard.pair')">
    <ComparedCards ref="compared" :pair="pair" @press="emit('press', $event)">
      <template #tools>
        <CardTools pinnable :pinned="pinned" closable @pin="emit('pin')" @close="emit('close')" />
      </template>
      <template #place="{ copy }"><OverlayPlace :copy="copy" /></template>
      <template #lists="{ copy }">
        <OverlayCardActions v-if="copy.id === copyId" class="card-block" :item="copy" />
      </template>
    </ComparedCards>
  </section>
</template>

<style scoped>
/* never wider nor higher than its window, like the card of a single copy (OverlaySurface) */
.overlay-pair {
  display: flex;
  flex-direction: column;
  width: 618px;
  max-width: 100%;
  max-height: calc(var(--screen-height) + 1px);
}
/* the window would cut a shadow */
.overlay-pair > :deep(.compared-cards) {
  display: flex;
  flex-direction: column;
  min-height: 0;
  filter: none;
}
.overlay-pair :deep(.scroll) {
  min-height: 0;
}
.overlay-pair :deep(.where) {
  padding: 6px 14px;
  border-bottom: 1px solid var(--border);
}
.card-actions.card-block {
  padding-top: 10px;
}
/* hidden, the buttons keep their room in the band */
.bare :deep(.tools),
.bare :deep(.grip::before) {
  visibility: hidden;
}
</style>
