<script setup lang="ts">
import PickMark from '../common/item-layout/PickMark.vue'

/**
 * Button that ticks an item found of a favourite list, in the two sub-tabs of Transfer: transparent, stretched over the
 * whole entry, whose links and buttons stay above it, since a button cannot hold another one. Named after the item for
 * screen readers. A ticked item has the tick of the picked items of the grids in its bottom left corner; its gold is
 * the one of the entry (`picked`, style.css). The parent positions the entry, and handles the click.
 */
defineProps<{ name: string; ticked: boolean }>()
</script>

<template>
  <button type="button" class="pick" :aria-label="name" :aria-pressed="ticked">
    <PickMark v-if="ticked" class="corner" />
  </button>
</template>

<style scoped>
.pick {
  position: absolute;
  z-index: 1;
  inset: 0;
  padding: 0;
  border: 0;
  border-radius: var(--radius-float);
  background: transparent;
}
.pick:hover:not(:disabled) {
  background: transparent;
}
/* inside the entry: a list that scrolls would cut an outline around it */
.pick:focus-visible {
  outline-offset: -4px;
}
/* clear of the rounded corner of the entry */
.corner {
  position: absolute;
  bottom: 4px;
  left: 4px;
  padding: 1px;
  background: var(--mark-bg);
}
</style>
