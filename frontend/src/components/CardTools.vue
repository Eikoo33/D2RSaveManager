<script setup lang="ts">
import { t } from '../i18n'

/**
 * Buttons in the top right corner of a card, whose band is positioned: the pin, gold and filled while the card is
 * pinned, then the ✕. A card without any of the two has no box.
 */
defineProps<{ pinnable?: boolean; pinned?: boolean; closable?: boolean }>()
const emit = defineEmits<{ pin: []; close: [] }>()
</script>

<template>
  <span v-if="pinnable || closable" class="tools">
    <button
      v-if="pinnable"
      type="button"
      class="ghost pin"
      :title="t(pinned ? 'itemCard.unpin' : 'itemCard.pin')"
      :aria-label="t(pinned ? 'itemCard.unpin' : 'itemCard.pin')"
      :aria-pressed="pinned"
      @click="emit('pin')"
    >
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path d="M5 2h6M6 2v4L4 9.5h8L10 6V2M8 9.5V14.5" />
      </svg>
    </button>
    <button
      v-if="closable"
      type="button"
      class="ghost close"
      :title="t('close')"
      :aria-label="t('close')"
      @click="emit('close')"
    >
      ✕
    </button>
  </span>
</template>

<style scoped>
.tools {
  position: absolute;
  top: 2px;
  right: 2px;
  display: flex;
}
.pin {
  display: grid;
  place-items: center;
  padding: 6px;
}
.pin svg {
  width: 14px;
  height: 14px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
/* pinned: the pin is gold and filled */
.pin[aria-pressed='true'],
.pin[aria-pressed='true']:hover:not(:disabled) {
  color: var(--gold);
}
.pin[aria-pressed='true'] svg {
  fill: currentColor;
}
</style>
