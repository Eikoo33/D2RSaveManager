<script setup lang="ts">
import type { SetOwner } from '../../../api'
import { t } from '../../../i18n'
import BandCount from './BandCount.vue'
import CopyList from './CopyList.vue'

/**
 * Block of the copies of an item (unique, runeword, piece of a set) under its card: the header (its title, the number
 * of copies, `count` for a screen reader), the sentence `only` when it is the only one, then the copies (`CopyList`).
 * `note` goes before the number. `info` is null as long as the answer is not there.
 */
defineProps<{
  loading: boolean
  info: { owners: SetOwner[] } | null
  count: string
  /** nothing for a piece of a set, whose single copy has no block */
  only?: string
  note?: string
  itemId?: string
  readOnly?: boolean
}>()
</script>

<template>
  <section class="copies-panel card-block">
    <div v-if="loading && !info" class="note faint">{{ t('loading') }}</div>
    <template v-else-if="info">
      <div class="title card-band">
        <span>{{ t('copies.title') }}</span>
        <BandCount :n="info.owners.length" :label="count" :note="note" />
      </div>
      <div v-if="info.owners.length === 1" class="note faint">{{ only }}</div>
      <CopyList :owners="info.owners" :item-id="itemId" :read-only="readOnly" />
    </template>
  </section>
</template>

<style scoped>
/* loading, or the only copy */
.note {
  padding: 7px 12px 0;
  font-size: 12px;
}
.note:last-child {
  padding-bottom: 7px;
}
</style>
