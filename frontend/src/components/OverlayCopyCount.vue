<script setup lang="ts">
import { computed } from 'vue'
import { t } from '../i18n'
import { openCopiesList } from '../overlayOrders'
import { rememberSearch } from '../overlayRecent'
import { overlaySearch } from '../overlaySearch'
import { sendToShell } from '../overlayShell'

/**
 * Number of copies at the end of a line of the panel of the overlay. With `listOf`, the key of a row with several
 * copies, a click opens the list of these copies beside the panel, or closes it: the window decides, and says when the
 * list closes. The rest of the row keeps its own click.
 */
const props = defineProps<{ text: string; listOf?: string }>()

const isOpen = computed(() => openCopiesList.value === props.listOf)
function askList(itemId: string) {
  rememberSearch(overlaySearch.q)
  openCopiesList.value = itemId
  sendToShell({ type: 'openCopies', itemId })
}
</script>

<template>
  <button
    v-if="listOf"
    type="button"
    class="link"
    :title="t('overlay.copiesList')"
    :aria-expanded="isOpen"
    @click.stop="askList(listOf)"
  >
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
