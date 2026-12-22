<script setup lang="ts">
/**
 * Bar of the percentage found of a collection or of one of its categories, filled in dark gold, in the green of a
 * success at 100% (everything is found: collectionPercent only rounds to 100 in that case).
 */
defineProps<{
  /** name of what is measured, for the screen reader */
  label: string
  /** percentage found, integer from 0 to 100 */
  percent: number
}>()
</script>

<template>
  <div
    class="collection-bar"
    :class="{ complete: percent === 100 }"
    role="progressbar"
    aria-valuemin="0"
    aria-valuemax="100"
    :aria-valuenow="percent"
    :aria-label="label"
  >
    <div class="fill" :style="{ width: `${percent}%` }" />
  </div>
</template>

<style scoped>
/* like the experience bar: background of the badges, filled in dark gold; in the green of a success when complete */
.collection-bar {
  height: 6px;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  background: var(--panel-2);
  overflow: hidden;
}
.fill {
  height: 100%;
  background: var(--gold-dim);
}
.complete .fill {
  background: var(--ok);
}
</style>
