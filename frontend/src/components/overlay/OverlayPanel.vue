<script setup lang="ts">
import { type Component, computed, onMounted, onUnmounted, ref, useTemplateRef } from 'vue'
import { formatDate, formatDayOf, formatHour, type Key, t, tCount } from '../../i18n'
import { usePostedHeight } from '../../overlayHeight'
import { type OverlayTab, overlayPanelView as view } from '../../overlayPanelView'
import { isCommand, overlaySearch as search } from '../../overlaySearch'
import { sendToShell } from '../../overlayShell'
import { store } from '../../store'
import OverlayButton from './OverlayButton.vue'
import OverlayLists from './OverlayLists.vue'
import OverlayMules from './OverlayMules.vue'
import OverlaySearch from './OverlaySearch.vue'
import OverlaySurface from './OverlaySurface.vue'
import OverlayTabs from './OverlayTabs.vue'

/**
 * Open overlay: the field, the tabs, then the view of the open tab. The text of the field is searched in the first tab,
 * and filters the list of the other ones. The field keeps the keyboard, whatever is clicked. The search stays in the
 * page behind another view: it keeps its choice, and follows the saves.
 */

/** the tabs, in order. Each one but the search gives the component of its view */
const TABS: { id: OverlayTab; label: Key; component?: Component }[] = [
  { id: 'search', label: 'items.searchLabel' },
  { id: 'mules', label: 'chars.mules', component: OverlayMules },
  { id: 'lists', label: 'overlay.tab.lists', component: OverlayLists },
]
const tab = computed(() => TABS.find(({ id }) => id === view.tab)!)
const isSearch = computed(() => view.tab === 'search')

const field = ref<HTMLInputElement | null>(null)
const takeKeyboard = () => field.value!.focus()
// the page stays loaded while its window is hidden: the window gets the keyboard again each time it shows
onMounted(() => {
  takeKeyboard()
  window.addEventListener('focus', takeKeyboard)
})
onUnmounted(() => window.removeEventListener('focus', takeKeyboard))

const results = useTemplateRef('results')
/** the keys of the lines and the marks of the chosen one, only while the search shows */
const shownResults = computed(() => (isSearch.value ? results.value : null))
/** the search lists the commands, whatever view shows */
function showCommands() {
  if (isCommand(search.q.trim())) view.tab = 'search'
}
/** what the text filters, by part of the view shown; none for the search */
const filtered = computed(() => ({ search: null, mules: view.mulesPart, lists: view.part })[view.tab])
const fieldText = (forSearch: Key) => t(filtered.value ? `overlay.filterBy.${filtered.value}` : forSearch)

/** when the data were read: the time alone when it was today */
const readAt = computed(() => {
  const at = store.status?.scannedAt
  if (!at) return ''
  return formatDayOf(at) === formatDayOf(Date.now())
    ? t('overlay.readAt', { time: formatHour(at) })
    : t('overlay.readOn', { date: formatDate(at) })
})

const surface = useTemplateRef('surface')
usePostedHeight(computed(() => surface.value!.$el as HTMLElement))
</script>

<template>
  <OverlaySurface ref="surface" kind="panel" :title="t(tab.label)" @click="takeKeyboard">
    <template #title>
      <div class="search-field">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <circle cx="10.5" cy="10.5" r="6.5" />
          <path d="M15.5 15.5L21 21" />
        </svg>
        <!-- of type "text": the browser empties a field of type "search" on Escape, which closes the list of the copies
             or folds the overlay here -->
        <input
          ref="field"
          v-model="search.q"
          type="text"
          autocomplete="off"
          spellcheck="false"
          :placeholder="fieldText('items.search')"
          :aria-label="fieldText('items.searchLabel')"
          role="combobox"
          aria-autocomplete="list"
          aria-controls="overlay-results"
          :aria-expanded="shownResults?.expanded ?? false"
          :aria-activedescendant="shownResults?.activeLine"
          @input="showCommands"
          @keydown="shownResults?.onKey"
        />
        <button
          v-if="search.q"
          type="button"
          class="ghost"
          :title="t('items.clearSearch')"
          :aria-label="t('items.clearSearch')"
          @click="search.q = ''"
        >
          ✕
        </button>
      </div>
    </template>
    <template #tools>
      <OverlayButton icon="settings" :label="t('settings')" @click="sendToShell({ type: 'openSettings' })" />
    </template>

    <OverlayTabs v-model="view.tab" :tabs="TABS" />
    <div v-show="isSearch" role="tabpanel" :aria-label="t('items.searchLabel')"><OverlaySearch ref="results" /></div>
    <div v-if="tab.component" role="tabpanel" :aria-label="t(tab.label)">
      <!-- the press of the mouse does not take the keyboard from the field -->
      <component :is="tab.component" class="tab-view" @mousedown.prevent />
    </div>
    <footer class="foot">
      <span v-if="readAt" class="read-at">{{ readAt }}</span>
      <span v-if="isSearch && search.results && search.results.entryTotal > search.results.entries.length" class="rows-shown">
        {{
          tCount('items.rowsShown', search.results.entryTotal, {
            shown: search.results.entries.length,
            total: search.results.entryTotal,
          })
        }}
      </span>
    </footer>
  </OverlaySurface>
</template>

<style scoped>
.search-field {
  display: flex;
  flex: 1;
  align-items: center;
  gap: 9px;
  height: 40px;
  padding: 0 6px 0 12px;
  border: 1px solid var(--gold-dim);
  background: var(--overlay-veil);
}
.search-field:focus-within {
  border-color: var(--gold);
}
.search-field svg {
  flex: none;
  width: 17px;
  height: 17px;
  fill: none;
  stroke: var(--muted);
  stroke-width: 2;
  stroke-linecap: round;
}
/* the frame around it is the one of the field */
.search-field input {
  flex: 1;
  min-width: 0;
  padding: 0;
  border: 0;
  outline: 0;
  background: none;
  font-size: 16px;
}
/* the panel is never higher than its window (544 px): the rows of the view give the height that the rest takes */
.tab-view {
  display: flex;
  flex-direction: column;
  max-height: 390px;
}
.foot {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 28px;
  margin-top: 8px;
  padding-top: 8px;
  border-top: 1px solid var(--border);
  font-size: 13px;
  color: var(--muted);
}
.rows-shown {
  margin-left: auto;
}
</style>
