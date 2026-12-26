<script setup lang="ts">
import { t } from '../i18n'

/** what a tab of the card shows: the copies of the item, its rolls, or the pieces of its set */
export type CardTab = 'copies' | 'rolls' | 'set'

/**
 * Tab bar of the card of the overlay, under its buttons. The mouse alone chooses a tab: the window of the card never
 * takes the keyboard. While the panel is folded, OverlaySurface hides the tabs like every button of the card.
 */
defineProps<{ tabs: CardTab[] }>()
const open = defineModel<CardTab>()
</script>

<template>
  <div v-if="tabs.length > 1" class="subtabs" role="tablist">
    <button
      v-for="tab in tabs"
      :key="tab"
      type="button"
      role="tab"
      :aria-selected="tab === open"
      @click="open = tab"
    >
      {{ t(`overlay.cardTab.${tab}`) }}
    </button>
  </div>
</template>

<style scoped>
/* the tabs share the whole width, up to four of them; a longer name takes more */
.subtabs {
  --tab-side: 6px;
  --tab-spacing: 0.03em;
  flex: none;
  display: grid;
  grid-auto-flow: column;
  grid-auto-rows: 36px;
  padding: 0 14px;
  white-space: nowrap;
}
</style>
