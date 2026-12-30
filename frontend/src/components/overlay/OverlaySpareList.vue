<script setup lang="ts">
import { computed } from 'vue'
import { followFoundItems, foundItems } from '../../foundItems'
import { noSaveInMode } from '../../gameMode'
import { t } from '../../i18n'
import { listFilter } from '../../overlaySearch'
import { followSpareCopies, spareCopies } from '../../spareCopies'
import { store } from '../../store'

/**
 * Frame of a part of the view Mules that shows a list of the spare copies (`spareCopies`): the sentence that says what
 * the list is, why the reading or the last action failed, then the list. The default slot is the list, once it is read:
 * the rows that the text of the field finds. Every part shows the same reading.
 */
const props = defineProps<{ help: string; errors?: Iterable<string> }>()
followSpareCopies()
followFoundItems(listFilter)

const messages = computed(() => {
  const own = [spareCopies.error, foundItems.error, store.offline ? t('offline') : null]
  return new Set([...(props.errors ?? []), ...own.filter((message) => message !== null)])
})
</script>

<template>
  <p class="note">{{ help }}</p>
  <p v-for="message in messages" :key="message" class="error-text">{{ message }}</p>
  <template v-if="spareCopies.lists">
    <p v-if="noSaveInMode" class="empty">{{ noSaveInMode }}</p>
    <slot v-else :lists="spareCopies.lists" />
  </template>
  <p v-else-if="!spareCopies.error" class="empty">{{ t('loading') }}</p>
</template>

<style scoped src="./overlayListPart.css"></style>
