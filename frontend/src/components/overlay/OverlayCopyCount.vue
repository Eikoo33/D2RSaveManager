<script setup lang="ts">
import { computed } from 'vue'
import { t } from '../../i18n'
import { openCopiesList } from '../../overlayOrders'
import { overlaySearch } from '../../overlaySearch'
import { copiesId } from '../../overlayViews'

/**
 * Number of copies at the end of a line of the panel of the overlay. With `listOf`, the key of a row with several
 * copies, it is a button marked while the list of these copies is open. Its click is the one of its row, which opens
 * this list or closes it (OverlayPanel).
 */
const props = defineProps<{ text: string; listOf?: string }>()

const isOpen = computed(() => openCopiesList.value === copiesId(props.listOf!, overlaySearch.q.trim()))
</script>

<template>
  <button v-if="listOf" type="button" class="link" :title="t('overlay.copiesList')" :aria-expanded="isOpen">
    {{ text }}
  </button>
  <span v-else>{{ text }}</span>
</template>

<style scoped>
/* dots under what a click opens, like a value of the character sheet that has a detail */
.link {
  justify-self: end;
  text-align: right;
  text-decoration: underline dotted;
  text-decoration-color: currentColor;
  text-underline-offset: 3px;
}
.link:focus-visible {
  outline: 1px solid var(--gold);
}
/* its list is open: the veil of a chosen row, with room around the text */
.link[aria-expanded='true'],
.link[aria-expanded='true']:hover:not(:disabled) {
  background: color-mix(in srgb, var(--gold) 28%, transparent);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--gold) 28%, transparent);
}
</style>
