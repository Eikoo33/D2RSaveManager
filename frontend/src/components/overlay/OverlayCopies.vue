<script setup lang="ts">
import { computed } from 'vue'
import type { CatalogueMatch } from '../../api'
import { t, tCount } from '../../i18n'
import OverlayCopyCount from './OverlayCopyCount.vue'

/**
 * End of a line of the panel of the overlay that says "do I own it?" for an entry of the catalogue: its copies in the
 * saves, and whether the Collection found it once. A Collection that is not started or cannot be read says nothing.
 * With `listOf`, the key of a row with several copies, the number opens the list of the `found` ones. When the search
 * leaves out some copies, the number counts the found ones only, like the list.
 */
const props = defineProps<{ entry: CatalogueMatch; listOf?: string; found?: number }>()

/** "3 copies, 1 of them socketed". The search finds no copy set in a socket: only the other ones can be left out */
const copies = computed(() => {
  const { copyCount, socketedCount } = props.entry
  const countOf = (n: number) => tCount('unique.copies', n, { n })
  if (props.listOf && props.found! < copyCount - socketedCount) return countOf(props.found!)
  const count = countOf(copyCount)
  return socketedCount ? `${count}, ${tCount('overlay.answer.socketed', socketedCount, { n: socketedCount })}` : count
})
</script>

<template>
  <span class="owned">
    <OverlayCopyCount class="count" :class="{ none: !entry.copyCount }" :text="copies" :list-of="listOf" />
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
