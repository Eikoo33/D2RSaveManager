<script setup lang="ts">
import { ref, watch } from 'vue'
import { api, type ItemRecord } from '../api'
import { qualityClass } from '../store'
import { t } from '../i18n'
import { recordPlace } from '../ownerLabel'
import { noSaveInMode } from '../gameMode'
import ItemTypeIcon from './ItemTypeIcon.vue'

/**
 * Search of items to add to a favourite list: the engine of the Items tab (first page), each copy of a group on its
 * row, which carries the id of the copy (`data-item-id`). The whole row is a button: a click (or Enter, Space) emits
 * `pick` with the copy. `exclude` gives the reason to refuse an item (row disabled, the reason as its hint); by
 * default, a compact item is refused. `marked` gives the reason to mark an item (✓ followed by the reason, at the end
 * of the row and as its hint): the row is not greyed, but its click emits nothing. `hover` emits the copy hovered or
 * taken by the keyboard, then `null` when it is left or when a search starts. `disabled` closes the field. `shownId`
 * marks the row of the item whose card is shown. Nothing is remembered.
 */
const props = withDefaults(
  defineProps<{
    placeholder?: string
    exclude?: (record: ItemRecord) => string | null
    marked?: (record: ItemRecord) => string | null
    disabled?: boolean
    shownId?: string
  }>(),
  {
    placeholder: undefined,
    exclude: (record: ItemRecord) => (record.compact ? t('favourite.cannot') : null),
    marked: () => null,
  },
)
const emit = defineEmits<{ pick: [record: ItemRecord]; hover: [record: ItemRecord | null] }>()

const PAGE_SIZE = 20

const q = ref('')
const results = ref<ItemRecord[]>([])
/** a search has answered for the text typed ("no result" only makes sense afterwards) */
const searched = ref(false)
const error = ref('')
let requestId = 0
let timer: number | undefined

async function search() {
  const id = ++requestId
  const text = q.value.trim()
  error.value = ''
  results.value = []
  searched.value = false
  emit('hover', null)
  if (!text) return
  try {
    const page = await api.items({ q: text, page: 0, size: PAGE_SIZE })
    if (id !== requestId) return
    results.value = page.entries.flatMap((g) => g.items)
    searched.value = true
  } catch (e) {
    if (id === requestId) error.value = (e as Error).message
  }
}

watch(q, () => {
  clearTimeout(timer)
  timer = window.setTimeout(() => search(), 220)
})

const pickLabel = (r: ItemRecord) => props.exclude(r) ?? props.marked(r) ?? t('favourite.add')

/** a marked row is not added */
function pick(r: ItemRecord) {
  if (!props.marked(r)) emit('pick', r)
}
</script>

<template>
  <div class="item-picker">
    <input
      v-model="q"
      type="search"
      :disabled="disabled"
      :placeholder="placeholder ?? t('items.search')"
      :aria-label="t('items.searchLabel')"
    />
    <div v-if="error" class="error-text">{{ error }}</div>
    <div v-else-if="searched && results.length === 0" class="empty faint">{{ noSaveInMode ?? t('items.none') }}</div>
    <ul v-else class="results">
      <li
        v-for="r in results"
        :key="r.id"
        class="result"
        :class="{ shown: r.id === shownId }"
        :aria-current="r.id === shownId || undefined"
        :data-item-id="r.id"
        @mouseenter="emit('hover', r)"
        @mouseleave="emit('hover', null)"
        @focusin="emit('hover', r)"
        @focusout="emit('hover', null)"
      >
        <button
          type="button"
          class="pick"
          :disabled="!!exclude(r)"
          :title="pickLabel(r)"
          :aria-disabled="marked(r) ? 'true' : undefined"
          @click="pick(r)"
        >
          <ItemTypeIcon :item="r.item" small />
          <span class="col-name">
            <span :class="qualityClass(r.item.quality, r.item.runeword, r.item.category)" class="item-name">{{ r.item.name }}</span>
            <span class="place faint small">{{ recordPlace(r) }}</span>
          </span>
          <span v-if="marked(r)" class="mark small"><span aria-hidden="true">✓</span> {{ marked(r) }}</span>
        </button>
      </li>
    </ul>
  </div>
</template>

<style scoped>
.item-picker {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-height: 0;
}
input {
  width: 100%;
}
.results {
  list-style: none;
  margin: 0;
  padding: 0;
}
.result {
  border-bottom: 1px solid var(--border);
}
/* the whole row is the button, without a frame nor a background of its own (like the item button of the sheet rows) */
.pick {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  padding: 3px 4px;
  border: none;
  border-radius: 0;
  background: transparent;
  text-align: left;
}
.pick:hover:not(:disabled, [aria-disabled='true']) {
  background: var(--panel-3);
}
/* item already in the list: the row stays readable, ✓ and the reason at its end, a click does nothing */
.pick[aria-disabled='true'] {
  cursor: default;
}
.mark {
  flex: none;
  color: var(--gold);
  white-space: nowrap;
}
.col-name {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
}
.item-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.small {
  font-size: 11.5px;
}
.empty {
  padding: 6px 4px;
}
</style>
