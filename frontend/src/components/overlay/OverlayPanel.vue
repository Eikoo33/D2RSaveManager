<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, useTemplateRef } from 'vue'
import { formatDate, formatDayOf, formatHour, t, tCount } from '../../i18n'
import { usePostedHeight } from '../../overlayHeight'
import { overlaySearch as search } from '../../overlaySearch'
import { sendToShell } from '../../overlayShell'
import { store } from '../../store'
import OverlayButton from './OverlayButton.vue'
import OverlaySearch from './OverlaySearch.vue'
import OverlaySurface from './OverlaySurface.vue'

/** Open overlay: the field of the search, then the search. The field keeps the keyboard, whatever is clicked. */
const field = ref<HTMLInputElement | null>(null)
const takeKeyboard = () => field.value!.focus()
// the page stays loaded while its window is hidden: the window gets the keyboard again each time it shows
onMounted(() => {
  takeKeyboard()
  window.addEventListener('focus', takeKeyboard)
})
onUnmounted(() => window.removeEventListener('focus', takeKeyboard))

const results = useTemplateRef('results')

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
  <OverlaySurface ref="surface" kind="panel" :title="t('items.searchLabel')" @click="takeKeyboard">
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
          :placeholder="t('items.search')"
          :aria-label="t('items.searchLabel')"
          role="combobox"
          aria-autocomplete="list"
          aria-controls="overlay-results"
          :aria-expanded="results?.expanded"
          :aria-activedescendant="results?.activeLine"
          @keydown="results!.onKey"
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

    <OverlaySearch ref="results" />
    <footer class="foot">
      <span v-if="readAt" class="read-at">{{ readAt }}</span>
      <span v-if="search.results && search.results.entryTotal > search.results.entries.length" class="rows-shown">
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
