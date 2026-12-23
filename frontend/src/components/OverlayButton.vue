<script setup lang="ts">
/** Icon button of the head of a surface of the overlay; its label is its tip too. */
const PATHS = {
  fold: 'M6 15l6-6 6 6',
  search: 'M4 10.5a6.5 6.5 0 1 0 13 0a6.5 6.5 0 1 0 -13 0M15.5 15.5L21 21',
  settings: 'M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4',
}

defineProps<{ icon: keyof typeof PATHS; label: string }>()
</script>

<template>
  <button type="button" class="ghost overlay-button" :title="label" :aria-label="label">
    <svg viewBox="0 0 24 24" aria-hidden="true"><path :d="PATHS[icon]" /></svg>
  </button>
</template>

<style scoped>
.overlay-button {
  display: grid;
  place-items: center;
  width: 36px;
  height: 36px;
  padding: 0;
}
/* no plate on hover either: it would be an opaque surface over the game */
.overlay-button,
.overlay-button:hover:not(:disabled) {
  border-color: transparent;
  background: none;
  color: var(--gold);
}
.overlay-button:hover:not(:disabled) {
  color: var(--gold-pale);
}
svg {
  width: 20px;
  height: 20px;
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
