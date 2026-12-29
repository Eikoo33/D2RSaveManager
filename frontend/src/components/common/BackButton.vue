<script setup lang="ts">
/**
 * Button that goes back to what was shown before (the summary, every backup, every list): the arrow with two right
 * angles, then its text (slot). The parent listens to its `click`, and places it with a class. A button that closes,
 * undoes or turns a page does not use it.
 */
</script>

<template>
  <button type="button" class="back small">
    <svg
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      stroke-width="1.6"
      stroke-linecap="square"
      stroke-linejoin="miter"
      aria-hidden="true"
    >
      <path d="M6 2.8L2.8 6L6 9.2M3.2 6H13V13H6.5" />
    </svg>
    <slot />
  </button>
</template>

<style scoped>
.back {
  display: inline-flex;
  align-items: center;
  gap: 7px;
}
svg {
  flex: none;
  width: 15px;
  height: 15px;
}
</style>
