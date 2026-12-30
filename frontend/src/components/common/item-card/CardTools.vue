<script setup lang="ts">
import { t } from '../../../i18n'

/**
 * Buttons in the top right corner of a card, whose band is positioned: the chevron that folds the card, turned over
 * while it is folded; the pin, gold and filled while the card is pinned; the ✕. A card without any of them has no box.
 */
defineProps<{
  foldable?: boolean
  folded?: boolean
  pinnable?: boolean
  pinned?: boolean
  closable?: boolean
}>()
const emit = defineEmits<{ fold: []; pin: []; close: [] }>()
</script>

<template>
  <span v-if="foldable || pinnable || closable" class="tools">
    <button
      v-if="foldable"
      type="button"
      class="ghost drawn fold-card"
      :title="t(folded ? 'itemCard.unfold' : 'itemCard.fold')"
      :aria-label="t(folded ? 'itemCard.unfold' : 'itemCard.fold')"
      :aria-expanded="!folded"
      @click="emit('fold')"
    >
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path :d="folded ? 'M3.5 5.5L8 10.5L12.5 5.5' : 'M3.5 10.5L8 5.5L12.5 10.5'" />
      </svg>
    </button>
    <button
      v-if="pinnable"
      type="button"
      class="ghost drawn pin"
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
  top: 8px;
  right: 2px;
  display: flex;
  height: 21px;
}
.tools button {
  padding-block: 0;
}
/* button whose icon is drawn */
.drawn {
  display: grid;
  place-items: center;
  padding: 6px;
}
.drawn svg {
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
