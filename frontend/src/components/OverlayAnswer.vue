<script setup lang="ts">
import { computed } from 'vue'
import type { CatalogueMatch } from '../api'
import { t, tCount } from '../i18n'
import OverlayEntry from './OverlayEntry.vue'

/**
 * Line of the panel of the overlay that answers "do I own it?" for an entry of the catalogue: its copies in the saves,
 * and whether the Collection found it once. A Collection that is not started or cannot be read says nothing. With
 * `opens`, a click opens its card.
 */
const props = defineProps<{ entry: CatalogueMatch; opens: boolean }>()

/** "3 copies, 1 of them socketed" */
const copies = computed(() => {
  const { copyCount, socketedCount } = props.entry
  const count = tCount('unique.copies', copyCount, { n: copyCount })
  return socketedCount ? `${count}, ${tCount('overlay.answer.socketed', socketedCount, { n: socketedCount })}` : count
})
</script>

<template>
  <OverlayEntry :entry="entry" :class="{ opens }">
    <span class="count" :class="{ none: !entry.copyCount }">{{ copies }}</span>
    <span v-if="entry.state" class="collection">
      {{ t(entry.state === 'missing' ? 'overlay.answer.neverFound' : 'overlay.answer.alreadyFound') }}
    </span>
  </OverlayEntry>
</template>

<style scoped>
.opens {
  cursor: pointer;
}
.opens:hover {
  background: color-mix(in srgb, var(--gold) 12%, transparent);
}
.count {
  font-weight: 600;
  color: var(--gold-pale);
}
.count.none,
.collection {
  color: var(--muted);
}
</style>
