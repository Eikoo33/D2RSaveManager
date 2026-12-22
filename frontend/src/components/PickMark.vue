<script setup lang="ts">
/**
 * Tick of an item picked for a move, on its tile: the item shown has the same gold mark, only a picked item has the
 * tick. The parent places it, only on such an item, and tells the state to screen readers by the `aria-pressed` of the
 * tile.
 */
</script>

<template>
  <span class="pick-mark" aria-hidden="true"><span class="plate">✓</span></span>
</template>

<style scoped>
.pick-mark {
  display: inline-flex;
}
/* gold plate, the dark background of the corner around it */
.plate {
  display: grid;
  place-items: center;
  width: 11px;
  height: 11px;
  font-size: 10px;
  font-weight: 700;
  line-height: 1;
  color: #1a1408;
  background: var(--gold-pale);
}
</style>
