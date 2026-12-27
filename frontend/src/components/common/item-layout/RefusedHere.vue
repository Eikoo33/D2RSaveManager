<script setup lang="ts">
import { t } from '../../../i18n'

/** Mark next to the title of the grid, the doll or the tab that refused the last drop, in the Transfer tab. */
</script>

<template>
  <span class="refused-here error-text">{{ ' ' }}{{ t('moveView.refusedHere') }}</span>
</template>

<style scoped>
/* plain text, unlike the title it follows */
.refused-here {
  margin-left: 4px;
  font-family: var(--body);
  font-size: 12.5px;
  font-weight: 400;
  letter-spacing: 0;
  text-transform: none;
}
</style>
