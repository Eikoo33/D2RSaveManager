<script setup lang="ts">
import { t } from '../i18n'
import { sendToShell } from '../overlayShell'
import OverlayTexture from './OverlayTexture.vue'

/** Folded overlay, at the top of the screen: a dot, an arrow and the place of a count, not read yet. */
</script>

<template>
  <button
    type="button"
    class="overlay-band"
    :title="t('overlay.toggle')"
    :aria-label="t('overlay.toggle')"
    @click="sendToShell({ type: 'toggle' })"
  >
    <OverlayTexture tile="metal" />
    <span class="dot" />
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 15l6-6 6 6" /></svg>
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
  background: var(--ok);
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
