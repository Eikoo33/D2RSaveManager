<script setup lang="ts">
import { t } from '../../../i18n'

/**
 * Mark of an item whose game identifier is duplicated (`ItemRecord.duplicateId`, `BufferedItem.duplicateId`): a small
 * orange "⧉", explained in its tooltip. The parent only puts it on such an item.
 */
</script>

<template>
  <span class="duplicate-mark" role="img" :title="t('badge.duplicateId')" :aria-label="t('badge.duplicateId')">⧉</span>
</template>

<style scoped>
.duplicate-mark {
  color: var(--duplicate);
  font-size: 12px;
  line-height: 1;
  vertical-align: middle;
}
</style>
