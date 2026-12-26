<script setup lang="ts">
import { computed } from 'vue'
import type { CatalogueMatch } from '../api'
import { t, tCount } from '../i18n'

/**
 * End of a line of the panel of the overlay that says "do I own it?" for an entry of the catalogue: its copies in the
 * saves, and whether the Collection found it once. A Collection that is not started or cannot be read says nothing.
 */
const props = defineProps<{ entry: CatalogueMatch }>()

/** "3 copies, 1 of them socketed" */
const copies = computed(() => {
  const { copyCount, socketedCount } = props.entry
  const count = tCount('unique.copies', copyCount, { n: copyCount })
  return socketedCount ? `${count}, ${tCount('overlay.answer.socketed', socketedCount, { n: socketedCount })}` : count
})
</script>

<template>
  <span class="owned">
    <span class="count" :class="{ none: !entry.copyCount }">{{ copies }}</span>
    <span v-if="entry.state" class="collection">
      {{ t(entry.state === 'missing' ? 'overlay.answer.neverFound' : 'overlay.answer.alreadyFound') }}
    </span>
  </span>
</template>

<style scoped>
.owned {
  display: grid;
  text-align: right;
  font-size: 13px;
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
