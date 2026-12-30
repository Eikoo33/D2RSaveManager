<script setup lang="ts">
import { t } from '../../../i18n'

/** drop that moved nothing: its message, which names the item, and the warnings that stopped it */
export interface DropRefusal {
  text: string
  /** none when the drop was refused outright: the text then holds the reason */
  warnings: string[]
}

/** Message of the last drop that moved nothing, in the Transfer tab, with the cross that closes it. */
defineProps<{ refusal: DropRefusal }>()
const emit = defineEmits<{ close: [] }>()
</script>

<template>
  <div class="drop-result">
    <div class="message">
      <template v-if="refusal.warnings.length">
        <p class="not-moved">{{ refusal.text }}</p>
        <ul class="warnings">
          <li v-for="(w, i) in refusal.warnings" :key="i">{{ w }}</li>
        </ul>
      </template>
      <p v-else class="refused error-text">{{ refusal.text }}</p>
    </div>
    <button
      type="button"
      class="ghost small close"
      :title="t('toast.close')"
      :aria-label="t('toast.close')"
      @click="emit('close')"
    >
      <!-- its own element: the colour of a ghost button wins over .error-text on the button -->
      <span class="error-text">✕</span>
    </button>
  </div>
</template>

<style scoped>
/* red frame, thicker on the left; the cross at the right of the text, level with its first line */
.drop-result {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  padding: 6px 6px 6px 10px;
  border: 1px solid var(--red);
  border-left-width: 3px;
}
.message {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}
p {
  margin: 0;
}
.warnings {
  margin: 4px 0 0;
  padding-left: 18px;
  color: var(--warn);
}
/* 6 px higher than a line of the text: the margins take them from the padding of the frame, which stays compact */
.close {
  flex: none;
  margin: -3px 0;
}
</style>
