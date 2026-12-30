<script setup lang="ts">
import type { DescribedItem } from '../../../api'
import { t, tCount } from '../../../i18n'
import BandCount from './BandCount.vue'
import RollsList from './RollsList.vue'

/** Block of the rolls of an item on its card (`ItemCardColumn`); nothing for an item without any. */
defineProps<{ item: DescribedItem }>()
</script>

<template>
  <section v-if="item.rolls" class="card-block rolls-panel">
    <div class="card-band">
      <h4 class="title">{{ t('rolls.title') }}</h4>
      <BandCount :n="item.rolls.length" :label="tCount('rolls.count', item.rolls.length, { n: item.rolls.length })" />
    </div>
    <RollsList :item="item" />
  </section>
</template>

<style scoped>
.title {
  margin: 0;
  font: inherit;
}
</style>
