<script setup lang="ts">
import { computed } from 'vue'
import type { ItemRecord } from '../../../api'
import { t } from '../../../i18n'
import { BUFFER_ICON, bufferEntryOf, isBufferable, toggleBuffer } from '../../../moveBuffer'

/**
 * Buffer button on the row of an item: puts it in the buffer, or removes it if it is there (cyan). Only for an item
 * that the buffer accepts: the same locations as the selection checkbox, and never a compact item (rune, gem, potion…),
 * which does not leave its file. The click does not select the row.
 * `toggle` replaces the click, on a page without toasts (the overlay).
 * Framed icon button (`small`), an exception to the rule of the `ghost` icon buttons.
 */
const props = defineProps<{ item: ItemRecord; toggle?: (item: ItemRecord) => unknown }>()

/** the item is in the buffer */
const inBuffer = computed(() => !!bufferEntryOf(props.item.id))
const label = computed(() => (inBuffer.value ? t('buffer.remove') : t('buffer.put')))
</script>

<template>
  <button
    v-if="isBufferable(item)"
    type="button"
    class="small buffer-toggle"
    :class="{ on: inBuffer }"
    :title="label"
    :aria-label="label"
    :aria-pressed="inBuffer"
    @click.stop="(toggle ?? toggleBuffer)(item)"
  >
    <svg viewBox="0 0 24 24" aria-hidden="true"><path v-for="d in BUFFER_ICON" :key="d" :d="d" /></svg>
  </button>
</template>

<style scoped>
/* framed like a button (background and border of style.css): 18 px of icon + 4 px of padding + border = 28 px */
.buffer-toggle {
  flex: none;
  display: grid;
  place-items: center;
  padding: 4px 6px;
  color: var(--muted);
}
.buffer-toggle:hover:not(:disabled) {
  color: var(--text);
}
.buffer-toggle.on,
.buffer-toggle.on:hover:not(:disabled) {
  color: var(--buffer);
  border-color: var(--buffer);
}
svg {
  width: 18px;
  height: 18px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
