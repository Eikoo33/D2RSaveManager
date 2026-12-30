<script setup lang="ts">
import { t } from '../../i18n'

/**
 * Button "Unselect all" of a selection: the list of the characters and the bar of the picked items.
 * An empty box comes before the label. With `ticked`, the button is "Select all", with a ticked box.
 * The tooltip, the disabled state and the click come from the parent.
 */
defineProps<{ ticked?: boolean }>()
</script>

<template>
  <button type="button" class="small select-all">
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <rect x="1.5" y="1.5" width="13" height="13" rx="2" fill="none" stroke="currentColor" stroke-width="1.5" />
      <path v-if="ticked" d="M4.5 8.2l2.4 2.4 4.6-5" fill="none" stroke="currentColor" stroke-width="1.8" />
    </svg>
    {{ ticked ? t('chars.selectAll') : t('chars.unselectAll') }}
  </button>
</template>

<style scoped>
/* icon before the label, on one line, at the height of the lists next to it */
button.select-all {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 7px 10px;
  white-space: nowrap;
}
</style>
