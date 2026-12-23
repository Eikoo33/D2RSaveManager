<script setup lang="ts">
/**
 * Background of a surface of the overlay, on its own layer: only this layer takes the opacity chosen by the user, never
 * the texts over it. Its parent is positioned and isolated (`isolation: isolate`). The tiles are in textures.css.
 */
defineProps<{ tile: 'metal' | 'ornament' | 'stone' | 'dark-stone' }>()
</script>

<template>
  <div class="overlay-texture" :class="tile" aria-hidden="true" />
</template>

<style scoped>
.overlay-texture {
  position: absolute;
  inset: 0;
  z-index: -1;
  opacity: var(--overlay-opacity);
  pointer-events: none;
}
</style>
