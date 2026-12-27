<script setup lang="ts">
import OverlayTexture from './OverlayTexture.vue'

/**
 * Framed surface of the overlay: its head (the title, or the slot `title` in its place, then the buttons of the slot
 * `tools`) and its content. The panel has the gold frame of a window, a card the rounded corners of what floats and a
 * head that moves it (event `press`). Its width is the one of its window. `bare`: nothing reaches the surface, so it
 * draws neither its buttons nor its grip. `fixed`: a card whose window does not move, without a grip.
 */
defineProps<{ kind: 'panel' | 'card'; title: string; bare?: boolean; fixed?: boolean }>()
const emit = defineEmits<{ press: [e: PointerEvent] }>()
</script>

<template>
  <section class="overlay-surface" :class="[kind === 'panel' ? 'window' : 'floats', { bare }]" :aria-label="title">
    <header class="overlay-head" :class="{ grip: kind === 'card' && !bare && !fixed }" @pointerdown="emit('press', $event)">
      <OverlayTexture :tile="kind === 'panel' ? 'metal' : 'ornament'" />
      <slot name="title"
        ><h2 class="window-title">{{ title }}</h2></slot
      >
      <slot name="tools" />
    </header>
    <div class="overlay-content">
      <OverlayTexture :tile="kind === 'panel' ? 'stone' : 'dark-stone'" />
      <slot />
    </div>
  </section>
</template>

<style scoped>
.overlay-surface {
  --window-pad: 0px;
}
.overlay-surface.window {
  width: 640px;
}
/* the rounded corners cut the textures */
.overlay-surface.floats {
  width: 304px;
  /* never wider nor higher than its window: what its content cannot show scrolls inside it (OverlayCard). The window
     rounds its height down to a pixel of the screen: without one more pixel, a scroll bar would show for nothing */
  max-width: 100%;
  max-height: calc(var(--screen-height) + 1px);
  display: flex;
  flex-direction: column;
  overflow: clip;
}
.overlay-head,
.overlay-content {
  position: relative;
  isolation: isolate;
}
.overlay-head {
  display: flex;
  align-items: center;
  gap: 6px;
  min-height: 48px;
  padding: 6px 10px 6px 16px;
}
/* room for the mark of the grip, drawn or not */
.floats .overlay-head {
  flex: none;
  padding-left: 20px;
}
/* the game shows through this head: light dots with a dark rim, bigger than on the cards of the application */
.overlay-head.grip::before {
  left: 4px;
  width: 12px;
  height: 18px;
  background: radial-gradient(circle, var(--gold-pale) 1.2px, var(--black) 1.7px 2.3px, transparent 2.8px) 0 0 /
    6px 6px;
}
/* the pin and the ✕, for the same reason; a pinned pin and a button under the pointer keep their own colour */
.overlay-head.grip :deep(.tools button) {
  filter: drop-shadow(1px 0 0 var(--black)) drop-shadow(-1px 0 0 var(--black)) drop-shadow(0 1px 0 var(--black))
    drop-shadow(0 -1px 0 var(--black));
}
.overlay-head.grip :deep(.tools button:not(:hover, [aria-pressed='true'])) {
  color: var(--gold-pale);
}
/* no plate on hover: it would be an opaque surface over the game */
.overlay-head :deep(button.ghost:hover:not(:disabled)) {
  border-color: transparent;
  background: none;
}
/* hidden, a button keeps its room: neither the text nor the copies of a card move when the panel folds or opens */
.overlay-surface.bare :deep(button) {
  visibility: hidden;
}
.window-title {
  flex: 1;
  font-size: 15px;
  letter-spacing: 0.1em;
  color: var(--gold-pale);
}
.overlay-content {
  min-height: 120px;
  padding: 12px;
}
/* a card is as high as its text, whose blocks have their own margins */
.floats .overlay-content {
  container-type: inline-size;
  display: flex;
  flex-direction: column;
  min-height: 0;
  padding: 0;
}
</style>
