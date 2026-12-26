<script setup lang="ts">
import type { DescribedItem } from '../api'
import { t, tCount } from '../i18n'
import RollsList from './RollsList.vue'

/** Block of the rolls of a unique or set item on its card (`ItemCardColumn`); nothing for an item without any. */
defineProps<{ item: DescribedItem }>()
</script>

<template>
  <section v-if="item.rolls" class="card-block rolls-panel">
    <div class="card-band">
      <h4 class="title">{{ t('rolls.title') }}</h4>
      <span class="faint">{{ tCount('rolls.count', item.rolls.length, { n: item.rolls.length }) }}</span>
    </div>
    <RollsList :item="item" />
  </section>
</template>

<style scoped>
.title {
  margin: 0;
  font: inherit;
}
.faint {
  font-family: var(--body);
  letter-spacing: normal;
}
</style>
