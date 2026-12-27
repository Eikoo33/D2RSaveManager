<script setup lang="ts">
import { t } from '../../i18n'
import SlottedText from '../common/SlottedText.vue'

// What an import of the data replaces and what it keeps, in a frame with a red edge: nothing is kept of what is
// replaced. Shown in the Data tab before a file is chosen, then at the top of the import window.
</script>

<template>
  <p class="replaces">
    <SlottedText :text="t('data.import.rules')">
      <template #noCopy><b>{{ t('data.import.noCopy') }}</b></template>
    </SlottedText>
  </p>
</template>

<style scoped>
.replaces {
  margin: 0;
  padding: 8px 12px;
  border: 1px solid color-mix(in srgb, var(--game-red) 45%, transparent);
  background: color-mix(in srgb, var(--game-red) 6%, transparent);
  box-shadow: inset 3px 0 0 var(--game-red);
}
b {
  font-weight: 600;
}
</style>
