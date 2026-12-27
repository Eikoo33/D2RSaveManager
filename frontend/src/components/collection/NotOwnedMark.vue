<script setup lang="ts">
/** Mark of a collection entry found but no longer owned: a small crossed circle, on its tile and in the legend. */
</script>

<template>
  <svg class="not-owned-mark" viewBox="0 0 12 12" aria-hidden="true">
    <circle cx="6" cy="6" r="4.5" />
    <path d="M2.8 9.2 9.2 2.8" />
  </svg>
</template>

<style scoped>
.not-owned-mark {
  width: 12px;
  height: 12px;
  fill: none;
  stroke: var(--muted);
  stroke-width: 1.3;
}
</style>
