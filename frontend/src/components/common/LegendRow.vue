<script setup lang="ts">
import { t } from '../../i18n'

/**
 * Legend row: the word Legend before the samples of the slot, so that the small squares and marks read as samples and
 * not as boxes to tick. The slot `help` ends the row with a sentence that says what a click does.
 */
defineSlots<{ default(): unknown; help?(): unknown }>()
</script>

<template>
  <div class="legend-row" role="note" :aria-label="t('legend.title')">
    <span class="legend-title">{{ t('legend.title') }}</span>
    <slot />
    <span v-if="$slots.help" class="help"><slot name="help" /></span>
  </div>
</template>

<style scoped>
.legend-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 16px;
  padding: 6px 0;
  border-top: 1px solid var(--border);
  border-bottom: 1px solid var(--border);
  font-size: 12.5px;
  color: var(--muted);
}
.legend-title {
  padding-right: 12px;
  border-right: 1px solid var(--border);
  font-size: 12px;
  letter-spacing: 0.12em;
  text-transform: uppercase;
  color: var(--gold-pale);
}
/* a sample and its text stay on one line */
.legend-row > :slotted(*) {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  white-space: nowrap;
}
/* at the right end of the row, or on the next line when it does not fit */
.help {
  margin-left: auto;
}
</style>
