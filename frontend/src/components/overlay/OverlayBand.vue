<script setup lang="ts">
import { computed, useId } from 'vue'
import { t } from '../../i18n'
import { panelOpen } from '../../overlayOrders'
import { sendToShell } from '../../overlayShell'
import { store } from '../../store'
import OverlayTexture from './OverlayTexture.vue'

/**
 * Band of the overlay, at the top of the screen, whether the panel is open or not: a dot that tells whether the game
 * runs, an arrow that opens or folds the panel, and the place of a count, not read yet.
 */
const id = useId()
/** null before the first status */
const game = computed(() => {
  if (!store.status) return null
  return store.status.gameRunning
    ? { dot: 'on', text: t('overlay.gameRunning') }
    : { dot: 'off', text: t('overlay.gameStopped') }
})
const click = computed(() =>
  // folded until the window says otherwise
  panelOpen.value
    ? { label: t('overlay.fold'), arrow: 'M6 15l6-6 6 6' }
    : { label: t('overlay.open'), arrow: 'M6 9l6 6 6-6' },
)
</script>

<template>
  <button
    type="button"
    class="overlay-band"
    :title="click.label"
    :aria-label="click.label"
    :aria-describedby="id"
    @click="sendToShell({ type: 'toggle' })"
  >
    <OverlayTexture tile="metal" />
    <span :id="id" class="dot" :class="game?.dot" :title="game?.text" />
    <svg viewBox="0 0 24 24" aria-hidden="true"><path :d="click.arrow" /></svg>
    <span class="count" aria-hidden="true">–</span>
  </button>
</template>

<style scoped>
.overlay-band {
  position: relative;
  isolation: isolate;
  /* the arrow stays in the middle, whatever the count */
  display: grid;
  grid-template-columns: 1fr 18px 1fr;
  align-items: center;
  width: 148px;
  height: 26px;
  padding: 0 12px;
  border-color: var(--gold-dim);
  border-top: 0;
  font-size: 13px;
  color: var(--gold-pale);
}
/* the plate of the other buttons would hide the game */
.overlay-band,
.overlay-band:hover:not(:disabled) {
  background: none;
}
.dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--muted);
}
.dot.on {
  background: var(--ok);
}
.dot.off {
  background: var(--error);
}
svg {
  width: 18px;
  height: 18px;
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.count {
  text-align: right;
}
</style>
