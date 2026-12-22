<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { api, type ItemGroup, type ItemPage, type ItemRecord } from '../api'
import { qualityClass, store, toastError } from '../store'
import { t, tCount } from '../i18n'
import { type ItemFilterValues, NO_FILTER } from '../itemFilters'
import ItemCardColumn from './ItemCardColumn.vue'
import OwnerLink from './OwnerLink.vue'
import ItemFilters from './ItemFilters.vue'
import ItemResultRow from './ItemResultRow.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'
import ExportMenu from './ExportMenu.vue'
import BufferMark from './BufferMark.vue'
import { followFavourites } from '../favourites'
import DuplicateMark from './DuplicateMark.vue'
import FavouriteMark from './FavouriteMark.vue'
import { followBuffer, moveBuffer } from '../moveBuffer'
import { useListKeys } from '../listKeys'
import { noSaveInMode } from '../gameMode'

const PAGE_SIZE = 150

const query = reactive({ ...NO_FILTER, sort: 'name' })

const result = ref<ItemPage | null>(null)
const entries = ref<ItemGroup[]>([])
/** unfolded groups (group key) */
const expanded = ref(new Set<string>())
const page = ref(0)
const loading = ref(false)
const selected = ref<ItemRecord | null>(null)
const listEl = ref<HTMLElement | null>(null)
let requestId = 0
let timer: number | undefined

async function search(reset = true) {
  const id = ++requestId
  loading.value = true
  try {
    const p = reset ? 0 : page.value + 1
    const res = await api.items({ ...query, page: p, size: PAGE_SIZE })
    if (id !== requestId) return
    result.value = res
    page.value = p
    entries.value = reset ? res.entries : [...entries.value, ...res.entries]
    if (reset) {
      expanded.value = new Set()
      if (selected.value && !res.entries.some((g) => g.items.some((r) => r.id === selected.value!.id))) {
        selected.value = null
      }
    }
  } catch (e) {
    if (id === requestId) toastError(e)
  } finally {
    if (id === requestId) loading.value = false
  }
}

watch(
  () => query.q,
  () => {
    clearTimeout(timer)
    timer = window.setTimeout(() => search(), 220)
  },
)
watch(
  () => {
    const { code, quality, scope, owner, ethereal, buffered, minSockets, sort } = query
    return [code, quality, scope, owner, ethereal, buffered, minSockets, sort]
  },
  () => search(),
)
watch(() => store.revision, () => search())
// "In the buffer only": an item that enters or leaves the buffer changes the results
watch(
  () => moveBuffer.entries.map((e) => e.itemId).join('|'),
  () => {
    if (query.buffered) search()
  },
)

onMounted(() => search())

// changing the category clears the base type, in a single search
watch(
  () => query.category,
  () => {
    if (query.code) query.code = ''
    else search()
  },
)

function change(filters: Partial<ItemFilterValues>) {
  Object.assign(query, filters)
}

/** a banner groups the copies of the same unique / set item; a click opens or closes it */
function toggleGroup(g: ItemGroup) {
  const next = new Set(expanded.value)
  if (next.delete(g.key)) {
    if (selected.value && g.items.some((r) => r.id === selected.value!.id)) selected.value = g.items[0]
  } else {
    next.add(g.key)
    selected.value = g.items[0]
  }
  expanded.value = next
}
const isGroup = (g: ItemGroup) => g.items.length > 1
/** base type of the banner, only if all the copies share it (a runeword can have different bases) */
function bannerBase(g: ItemGroup): string {
  const first = g.items[0].item
  if (first.baseName === first.name) return ''
  return g.items.every((r) => r.item.baseName === first.baseName) ? first.baseName : ''
}
const groupSelected = (g: ItemGroup) => !!selected.value && g.items.some((r) => r.id === selected.value!.id)
/** owners of a group, without duplicates, for the summary of the banner (the first 3, then "+N") */
function ownersSummary(g: ItemGroup) {
  const seen = new Map<string, ItemRecord>()
  for (const r of g.items) if (!seen.has(r.ownerId)) seen.set(r.ownerId, r)
  const owners = [...seen.values()]
  return { shown: owners.slice(0, 3), more: Math.max(0, owners.length - 3) }
}
/** items found and rows that show them: a group is one row, whatever its copies unfolded */
const counts = computed(() => {
  if (!result.value) return t('items.count', { n: '…' })
  const { total, entryTotal } = result.value
  return `${tCount('items.count', total, { n: total })} · ${tCount('items.rows', entryTotal, { n: entryTotal })}`
})

/** visible selectable rows, for the keyboard navigation */
const navigable = computed(() =>
  entries.value.flatMap((g) => (isGroup(g) && expanded.value.has(g.key) ? g.items : [g.items[0]])),
)

/** keyboard arrows on the results; the drop-down lists of the tab keep their own */
const onKey = useListKeys(() => navigable.value, selected, listEl, '.row.sel')

// buffer button and mark on each result
followBuffer()
// favourite buttons (★ and +) on each result
followFavourites()
</script>

<template>
  <div class="layout" @keydown="onKey">
    <ItemFilters :filters="query" :facets="result" @change="change" @reset="change(NO_FILTER)" />

    <main class="results window">
      <h2 class="window-title">{{ t('tab.items') }}</h2>
      <div class="toolbar">
        <div>
          {{ counts }}
          <span v-if="loading" class="faint"> · {{ t('items.searching') }}</span>
        </div>
        <div class="spacer" />
        <label class="muted">
          {{ t('items.sortBy') }}
          <select v-model="query.sort">
            <option value="name">{{ t('sort.name') }}</option>
            <option value="quality">{{ t('sort.quality') }}</option>
            <option value="owner">{{ t('sort.owner') }}</option>
            <option value="level">{{ t('sort.levelReq') }}</option>
          </select>
        </label>
        <ExportMenu />
      </div>
      <div class="card-beside">
        <div ref="listEl" class="list scroll">
          <div v-if="!loading && entries.length === 0" class="empty">{{ noSaveInMode ?? t('items.none') }}</div>
          <template v-for="g in entries" :key="g.key">
            <button
              v-if="isGroup(g)"
              class="row group-row"
              :class="{ sel: groupSelected(g) && !expanded.has(g.key), open: expanded.has(g.key) }"
              :aria-expanded="expanded.has(g.key)"
              @click="toggleGroup(g)"
            >
              <div class="col-icon"><ItemTypeIcon :item="g.items[0].item" /></div>
              <div class="col-name">
                <div :class="qualityClass(g.items[0].item.quality, g.items[0].item.runeword, g.items[0].item.category)" class="item-name">
                  <svg class="chevron" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg
                  >{{ g.items[0].item.name }}
                  <BufferMark :item-id="g.items.map((r) => r.id)" />
                  <FavouriteMark :item-id="g.items.map((r) => r.id)" />
                  <DuplicateMark v-if="g.items.some((r) => r.duplicateId)" />
                </div>
                <div class="faint small">
                  {{ bannerBase(g) ? bannerBase(g) + ' · ' : '' }}{{ g.items[0].item.qualityLabel }}
                </div>
              </div>
              <div class="col-props" />
              <div class="col-owner">
                <div><span class="badge copies">{{ t('items.copies', { n: g.items.length }) }}</span></div>
                <div class="faint small owners-summary">
                <template v-for="(o, i) in ownersSummary(g).shown" :key="o.ownerId">
                  <template v-if="i">, </template>
                  <OwnerLink :owner-type="o.ownerType" :owner-id="o.ownerId" :name="o.ownerName" />
                </template>
                <template v-if="ownersSummary(g).more"> +{{ ownersSummary(g).more }}</template>
              </div>
              </div>
            </button>
            <ItemResultRow
              v-for="r in isGroup(g) ? (expanded.has(g.key) ? g.items : []) : g.items"
              :key="r.id"
              :record="r"
              :selected="selected?.id === r.id"
              :child="isGroup(g)"
              @select="selected = r"
            />
          </template>
          <div v-if="result && entries.length < result.entryTotal" class="more">
            <button :disabled="loading" @click="search(false)">
              {{ tCount('items.more', result.entryTotal - entries.length, { n: result.entryTotal - entries.length }) }}
            </button>
          </div>
        </div>
        <ItemCardColumn
          v-if="selected"
          :item="selected.item"
          :item-id="selected.id"
          :place="selected"
          @close="selected = null"
        />
      </div>
    </main>
  </div>
</template>

<style scoped src="./itemRow.css"></style>
<style scoped>
.layout {
  display: grid;
  grid-template-columns: 264px minmax(0, 1fr);
  gap: var(--window-gap);
  height: 100%;
  min-height: 0;
  padding: var(--window-gap);
}
.toolbar {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 16px;
  border-bottom: 1px solid var(--border);
}
.spacer {
  flex: 1;
}
.group-row:hover,
.group-row.open {
  background: var(--panel-2);
}
/* chevron of the banner, drawn: the character "▾" fell small on the baseline and read as a comma once rotated */
.chevron {
  width: 14px;
  height: 14px;
  vertical-align: middle;
  fill: none;
  stroke: var(--faint);
  stroke-width: 2.5;
  margin-right: 2px;
  stroke-linecap: round;
  stroke-linejoin: round;
  transform: rotate(-90deg);
  transition: transform 0.15s;
}
.group-row.open .chevron {
  transform: none;
}
.badge.copies {
  color: var(--gold);
  border-color: var(--gold-dim);
}
.owners-summary {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.more {
  padding: 16px;
  text-align: center;
}
/* the window of the card takes the height of its content, without exceeding the tab: the card then scrolls in it */
.preview-window {
  align-self: start;
  max-height: 100%;
}
.preview {
  min-height: 0;
  padding: 12px;
}
</style>
