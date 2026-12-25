<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, useTemplateRef, watch } from 'vue'
import { noSaveInMode } from '../gameMode'
import { formatDate, formatDayOf, formatHour, t, tCount, tItem } from '../i18n'
import { useListKeys } from '../listKeys'
import { overlaySearch as search, QUICK_FILTERS, type QuickFilter, searchOverlay } from '../overlaySearch'
import { usePostedHeight } from '../overlayHeight'
import { sendToShell } from '../overlayShell'
import { store } from '../store'
import OverlayButton from './OverlayButton.vue'
import OverlayResult from './OverlayResult.vue'
import OverlaySurface from './OverlaySurface.vue'

/** Open overlay: the search of an item. The field keeps the keyboard, whatever is clicked. */
const field = ref<HTMLInputElement | null>(null)
const takeKeyboard = () => field.value!.focus()
// the page stays loaded while its window is hidden: the window gets the keyboard again each time it shows
onMounted(() => {
  takeKeyboard()
  window.addEventListener('focus', takeKeyboard)
})
onUnmounted(() => window.removeEventListener('focus', takeKeyboard))

let timer: number | undefined
watch(
  () => search.q,
  (q) => {
    clearTimeout(timer)
    // a blank text has nothing to wait for: the rows or the reason of a failure leave at once
    if (q.trim()) timer = window.setTimeout(searchOverlay, 220)
    else void searchOverlay()
  },
)
watch([() => search.filter, () => store.revision], () => void searchOverlay())
// a failed search is tried again at each status that the backend answers: the revision does not change when it comes
// back with the same saves
watch(
  () => store.status,
  () => {
    if (search.error) void searchOverlay()
  },
)
// the saves may have changed while the panel was closed
onMounted(searchOverlay)

function clearText() {
  search.q = ''
  takeKeyboard()
}

const filters = (Object.keys(QUICK_FILTERS) as QuickFilter[]).map((id) => ({
  id,
  // a quality is written in the language of the items, like on the rows
  label: () => (id === 'all' ? t('items.all') : tItem(`overlay.filter.${id}`)),
}))
function filterBy(id: QuickFilter) {
  search.filter = id
  takeKeyboard()
}

const rows = computed(() => search.results?.entries ?? [])
const list = ref<HTMLElement | null>(null)
const selectedRow = computed(() => rows.value.findIndex((g) => g.key === search.selected))
/** arrows on the rows, each one held by its first copy; without a chosen row, they take the first one */
const moveChoice = useListKeys(
  () => rows.value.map((g) => g.items[0]),
  computed({
    get: () => rows.value[selectedRow.value]?.items[0] ?? null,
    set: (record) => (search.selected = rows.value.find((g) => g.items[0].id === record!.id)!.key),
  }),
  list,
  '[aria-selected="true"]',
  () => -1,
)

function choose(key: string) {
  search.selected = key
  sendToShell({ type: 'openCard', itemId: key })
}
function onKey(e: KeyboardEvent) {
  if (e.key === 'Enter' && selectedRow.value !== -1) choose(rows.value[selectedRow.value].key)
  else moveChoice(e)
}

/** when the data were read: the time alone when it was today */
const readAt = computed(() => {
  const at = store.status?.scannedAt
  if (!at) return ''
  return formatDayOf(at) === formatDayOf(Date.now())
    ? t('overlay.readAt', { time: formatHour(at) })
    : t('overlay.readOn', { date: formatDate(at) })
})

const failure = computed(() => search.error || (store.offline ? t('offline') : ''))
/** text in place of the rows, empty while the first answer is awaited */
const message = computed(() => {
  if (!search.q.trim()) return t('favourites.searchHelp')
  return search.results && !rows.value.length ? (noSaveInMode.value ?? t('items.none')) : ''
})

const surface = useTemplateRef('surface')
usePostedHeight(computed(() => surface.value!.$el as HTMLElement))
</script>

<template>
  <OverlaySurface ref="surface" kind="panel" :title="t('items.searchLabel')">
    <template #title>
      <div class="search-field">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <circle cx="10.5" cy="10.5" r="6.5" />
          <path d="M15.5 15.5L21 21" />
        </svg>
        <!-- of type "text": the browser empties a field of type "search" on Escape, which only folds the overlay -->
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
          :aria-expanded="rows.length > 0"
          :aria-activedescendant="selectedRow === -1 ? undefined : `overlay-result-${selectedRow}`"
          @keydown="onKey"
        />
        <button
          v-if="search.q"
          type="button"
          class="ghost"
          :title="t('items.clearSearch')"
          :aria-label="t('items.clearSearch')"
          @click="clearText"
        >
          ✕
        </button>
      </div>
    </template>
    <template #tools>
      <OverlayButton icon="settings" :label="t('settings')" @click="sendToShell({ type: 'openSettings' })" />
      <OverlayButton icon="fold" :label="t('overlay.fold')" @click="sendToShell({ type: 'fold' })" />
    </template>

    <div class="filters" role="group" :aria-label="t('items.quality')">
      <button
        v-for="{ id, label } in filters"
        :key="id"
        type="button"
        class="chip"
        :aria-pressed="search.filter === id"
        @click="filterBy(id)"
      >
        {{ label() }}
      </button>
    </div>
    <p v-if="failure" class="failure error-text" role="alert">{{ failure }}</p>
    <p v-else-if="message" class="empty">{{ message }}</p>
    <!-- the press of the mouse on a row does not take the keyboard from the field -->
    <ul
      v-show="rows.length"
      id="overlay-results"
      ref="list"
      class="results"
      role="listbox"
      :aria-label="t('tab.items')"
      @mousedown.prevent
    >
      <OverlayResult
        v-for="(g, i) in rows"
        :id="`overlay-result-${i}`"
        :key="g.key"
        :group="g"
        :selected="i === selectedRow"
        @click="choose(g.key)"
      />
    </ul>
    <footer class="foot">
      <span v-if="readAt" class="read-at">{{ readAt }}</span>
      <span v-if="search.results && search.results.entryTotal > rows.length" class="rows-shown">
        {{
          tCount('items.rowsShown', search.results.entryTotal, {
            shown: rows.length,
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
.filters {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-bottom: 8px;
}
.chip,
.chip:hover:not(:disabled) {
  height: 30px;
  padding: 0 12px;
  background: var(--overlay-veil);
  font-size: 13.5px;
}
.chip[aria-pressed='true'],
.chip[aria-pressed='true']:hover:not(:disabled) {
  border-color: var(--gold);
  background: color-mix(in srgb, var(--gold) 28%, transparent);
  color: var(--gold-pale);
}
.failure {
  margin: 0;
  padding: 10px 8px;
}
.results {
  max-height: 370px;
  margin: 0 -6px;
  padding: 0;
  overflow-y: auto;
  list-style: none;
}
/* room for the message above the rows, in the height of the window */
.failure ~ .results {
  max-height: 330px;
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
