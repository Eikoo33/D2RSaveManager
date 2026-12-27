<script setup lang="ts">
import { computed } from 'vue'
import { listsOf } from '../../../favourites'
import { t } from '../../../i18n'

/**
 * Mark of an item that is in at least one favourite list, made like the one of the buffer (`BufferMark`): a small gold
 * ★, with the lists that hold the item in its tooltip ("In: …"). For grouped copies (a list of ids), it counts the ones
 * that are in a list (×N) and names each list once. It shows nothing when no copy is in a list. The view that shows it
 * follows the favourites (`followFavourites()`).
 */
const props = defineProps<{ itemId: string | string[] }>()

const ids = computed(() => [props.itemId].flat())
const count = computed(() => ids.value.filter((id) => listsOf(id).length).length)
const label = computed(() => t('favourite.in', { lists: [...new Set(ids.value.flatMap(listsOf))].join(', ') }))
</script>

<template>
  <span v-if="count" class="favourite-mark" role="img" :title="label" :aria-label="label"
    ><span class="glyph" aria-hidden="true">★</span><template v-if="Array.isArray(itemId)">×{{ count }}</template></span
  >
</template>

<style scoped>
.favourite-mark {
  display: inline-flex;
  align-items: center;
  gap: 1px;
  color: var(--gold);
  font-size: 11px;
  line-height: 1;
  vertical-align: middle;
}
.glyph {
  font-size: 13px;
  line-height: 13px;
}
</style>
