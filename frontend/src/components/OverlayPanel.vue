<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { noSaveInMode } from '../gameMode'
import { t, tCount } from '../i18n'
import { overlaySearch as search, searchOverlay } from '../overlaySearch'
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
  () => {
    clearTimeout(timer)
    timer = window.setTimeout(searchOverlay, 220)
  },
)
watch(
  () => store.offline,
  (offline) => {
    if (!offline) void searchOverlay()
  },
)

function clearText() {
  search.q = ''
  takeKeyboard()
}

const failure = computed(() => (store.offline ? t('offline') : search.error))
/** text in place of the rows, empty while the first answer is awaited */
const message = computed(() => {
  if (!search.q.trim()) return t('favourites.searchHelp')
  return search.results?.entries.length === 0 ? (noSaveInMode.value ?? t('items.none')) : ''
})
</script>

<template>
  <OverlaySurface kind="panel" :title="t('items.searchLabel')">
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

    <p v-if="failure" class="failure error-text" role="alert">{{ failure }}</p>
    <p v-else-if="message" class="empty">{{ message }}</p>
    <ul v-if="search.results?.entries.length" class="results" role="listbox" :aria-label="t('tab.items')">
      <OverlayResult v-for="g in search.results.entries" :key="g.key" :group="g" />
    </ul>
    <footer v-if="search.results && search.results.entryTotal > search.results.entries.length" class="foot">
      <span class="rows-shown">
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
