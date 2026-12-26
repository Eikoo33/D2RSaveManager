<script setup lang="ts">
import type { CardTab } from '../cardTabs'
import { t } from '../i18n'

/**
 * Tab bar of the card of an item, in the application (`ItemCardColumn`) and in the overlay (`OverlayCard`). There is no
 * bar for a single tab. In the overlay, the mouse alone chooses a tab: the window of the card never takes the keyboard.
 * While the panel is folded, OverlaySurface hides the tabs like every button of the card.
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
      {{ t(`itemCard.tab.${tab}`) }}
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
