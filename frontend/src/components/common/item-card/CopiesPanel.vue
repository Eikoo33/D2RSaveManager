<script setup lang="ts">
import type { SetOwner } from '../../../api'
import { t } from '../../../i18n'
import CopyList from './CopyList.vue'

/**
 * Block of the copies of an item (unique, runeword, piece of a set) under its card: the title band (the icon in the
 * default slot, the name in the quality colour `tone`, `count` discreet), the sentence `only` when it is the only one,
 * then the copies (`CopyList`). `info` is null as long as the answer is not there.
 */
defineProps<{
  loading: boolean
  info: { name: string; owners: SetOwner[] } | null
  count: string
  /** nothing for a piece of a set, whose single copy has no block */
  only?: string
  tone: 'unique' | 'runeword' | 'set'
  itemId?: string
  readOnly?: boolean
}>()
</script>

<template>
  <section class="copies-panel card-block">
    <div v-if="loading && !info" class="note faint">{{ t('loading') }}</div>
    <template v-else-if="info">
      <div class="title card-band">
        <span class="name">
          <slot />
          <span :class="`q-${tone}`">{{ info.name }}</span>
        </span>
        <span class="faint">{{ count }}</span>
      </div>
      <div v-if="info.owners.length === 1" class="note faint">{{ only }}</div>
      <CopyList :owners="info.owners" :item-id="itemId" :read-only="readOnly" />
    </template>
  </section>
</template>

<style scoped>
.name {
  display: inline-flex;
  align-items: center;
  gap: 7px;
}
/* loading, or the only copy */
.note {
  padding: 7px 12px 0;
  font-size: 12px;
}
.note:last-child {
  padding-bottom: 7px;
}
</style>
