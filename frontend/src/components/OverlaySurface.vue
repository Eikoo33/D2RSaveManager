<script setup lang="ts">
import OverlayTexture from './OverlayTexture.vue'

/**
 * Framed surface of the overlay: its head (the title, then the buttons of the slot `tools`) and its content. The slot
 * `title` takes the place of the written title, which stays the name of the surface for a screen reader. The panel has
 * the gold frame of a window, a card the rounded corners of what floats. Its width is the one of its window.
 */
defineProps<{ kind: 'panel' | 'card'; title: string }>()
</script>

<template>
  <section class="overlay-surface" :class="kind === 'panel' ? 'window' : 'floats'" :aria-label="title">
    <header class="overlay-head">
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
  overflow: hidden;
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
/* no plate on hover: it would be an opaque surface over the game */
.overlay-head :deep(button.ghost:hover:not(:disabled)) {
  border-color: transparent;
  background: none;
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
</style>
