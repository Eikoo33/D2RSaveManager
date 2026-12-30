<script setup lang="ts">
import { computed, nextTick, onMounted, reactive, ref, watch } from 'vue'
import { api, type ItemGroup, type ItemPage, type ItemRecord } from '../../api'
import { qualityClass, store, toastError } from '../../store'
import { t, tCount } from '../../i18n'
import { useTabEscape } from '../../escape'
import { type ItemFilterValues, NO_FILTER } from '../../itemFilters'
import ItemCardColumn from '../common/item-card/ItemCardColumn.vue'
import OwnerLink from '../common/owner/OwnerLink.vue'
import ItemFilters from './ItemFilters.vue'
import ItemResultRow from './ItemResultRow.vue'
import ItemTypeIcon from '../common/item-list/ItemTypeIcon.vue'
import BufferMark from '../common/item-list/BufferMark.vue'
import { followFavourites } from '../../favourites'
import DuplicateMark from '../common/item-list/DuplicateMark.vue'
import FavouriteMark from '../common/item-list/FavouriteMark.vue'
import { copyDifferences } from '../../copyDifferences'
import { followBuffer, moveBuffer } from '../../moveBuffer'
import { useListKeys } from '../../listKeys'
import { useNearEnd } from '../../nearEnd'
import { rereadItem } from '../../rereadItem'
import { noSaveInMode } from '../../gameMode'
import ButtonIcon from '../common/ButtonIcon.vue'

const PAGE_SIZE = 150

const query = reactive({ ...NO_FILTER, sort: 'name' })

const result = ref<ItemPage | null>(null)
const entries = ref<ItemGroup[]>([])
/** unfolded groups (group key) */
const expanded = ref(new Set<string>())
/** open groups that an arrow opened (group key): an arrow that leaves one closes it; a click opens for good */
const openedByArrow = new Set<string>()
/** last page shown, and last one asked for: ahead of it while “Show more” waits for its answer */
let lastPage = 0
let askedPage = 0
/** the results awaited are those of another search than the one shown */
let newSearch = true
/** new searches shown since the tab opened: behind another tab, a new one takes the list back to its top */
const searches = ref(0)
/** the saves or the buffer have changed since the rows shown were read */
let outdated = false
/** a search or a page asked by the user is awaited; a new read after a scan does not tell it */
const loading = ref(false)
/**
 * the last read has brought rows and nothing is awaited: the next page can load by itself. A failure, or a page without
 * rows, leaves it false until another read brings rows: a load is never repeated in a loop
 */
const settled = ref(false)
/** why the last new search failed: shown in place of the results, with a button that searches again */
const failure = ref('')
const selected = ref<ItemRecord | null>(null)
const listEl = ref<HTMLElement | null>(null)
/** empty element after the last row */
const endEl = ref<HTMLElement | null>(null)
/** label of each filter value met in the results (`quality:unique`): the results may stop offering a chosen one */
const labels = reactive(new Map<string, string>())
/** group whose banner was clicked last (group key): without a chosen item, the arrows go on from it */
let toggled: string | null = null
let requestId = 0
/** the text typed waits to be searched: the rows shown are those of the former text */
let timer: number | undefined

/** the first page of a new search, with the text typed so far */
function search() {
  clearTimeout(timer)
  timer = undefined
  askedPage = 0
  newSearch = true
  loading.value = true
  return readFrom(0)
}

/**
 * the page after the last one shown, added to the list; the pages shown are read again with it if they are outdated.
 * While the text typed waits to be searched, the rows shown are those of the former one: it searches instead
 */
function showMore() {
  if (timer) return search()
  askedPage = lastPage + 1
  loading.value = true
  return readFrom(outdated ? 0 : askedPage)
}

// the next page loads by itself when the end of the list is near
useNearEnd(
  listEl,
  endEl,
  () => settled.value && entries.value.length < result.value!.entryTotal,
  () => void showMore(),
)

/** the same search, after a change of the saves or of the buffer: the results shown stay until the answer */
function readAgain() {
  outdated = true
  return readFrom(0)
}

/** reads the pages from `first` to the last one asked for: from the first one, they replace the list */
async function readFrom(first: number) {
  const id = ++requestId
  settled.value = false
  try {
    const pages = Array.from({ length: askedPage - first + 1 }, (_, i) => first + i)
    const read = await Promise.all(pages.map((page) => api.items({ ...query, page, size: PAGE_SIZE })))
    if (id !== requestId) return
    result.value = read[0]
    rememberLabels(read[0])
    lastPage = askedPage
    const groups = read.flatMap((res) => res.entries)
    if (first) entries.value = [...entries.value, ...groups]
    else replaceEntries(groups)
    settled.value = !timer && groups.length > 0
  } catch (e) {
    if (id !== requestId) return
    // the page asked for is not shown: the next new read leaves it out
    askedPage = newSearch ? 0 : lastPage
    if (newSearch) dropResults((e as Error).message)
    else toastError(e)
  } finally {
    if (id === requestId) loading.value = false
  }
}

/** a new search has failed: nothing of the former one stays under its filters */
function dropResults(message: string) {
  // the row that has the focus leaves with the others
  if (listEl.value!.contains(document.activeElement)) listEl.value!.focus()
  failure.value = message
  result.value = null
  entries.value = []
  selected.value = null
  toggled = null
}

/** the button leaves with the message, so the list takes the focus for the arrows */
function retry() {
  listEl.value!.focus()
  void search()
}

/** replaces the rows: a new search goes back to the top and closes the groups; the chosen item stays if it is found */
function replaceEntries(groups: ItemGroup[]) {
  entries.value = groups
  failure.value = ''
  outdated = false
  if (resumeFrom()) void nextTick(keepFocus)
  if (newSearch) {
    newSearch = false
    // the rows of the former search are not the place where this one starts
    listEl.value!.scrollTop = 0
    searches.value++
    expanded.value = new Set()
    openedByArrow.clear()
  }
  if (!selected.value) return
  selected.value = foundAgain(selected.value)
  if (!selected.value) toggled = null
}

/** the item in the new results, null when they do not hold it; its own identifier follows it to another owner */
function foundAgain(item: ItemRecord): ItemRecord | null {
  const found = rereadItem(item, navigable.value)
  return found ?? navigable.value.find((r) => r.id === item.id && !r.id.includes('#')) ?? null
}

function rememberLabels({ qualities, categories, codes = [], owners }: ItemPage) {
  const offered = { quality: qualities, category: categories, code: codes, owner: owners }
  for (const [filter, facets] of Object.entries(offered))
    for (const { key, label } of facets) labels.set(`${filter}:${key}`, label)
}

watch(
  () => query.q,
  () => {
    settled.value = false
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
watch(() => store.revision, readAgain)
// "In the buffer only": an item that enters or leaves the buffer changes the results
watch(
  () => moveBuffer.entries.map((e) => e.itemId).join('|'),
  () => {
    if (query.buffered) void readAgain()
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

/** filters that have a value, in the order of the search window: the name of the filter, if its value needs it */
const activeFilters = computed(() => {
  const label = (filter: 'quality' | 'category' | 'code' | 'owner') => labels.get(`${filter}:${query[filter]}`)
  const all: { filter: keyof ItemFilterValues; name?: string; value?: string }[] = [
    { filter: 'q', name: t('items.searchLabel'), value: query.q.trim() },
    { filter: 'scope', name: t('items.location'), value: t(`items.${query.scope}`) },
    { filter: 'quality', name: t('items.quality'), value: label('quality') },
    { filter: 'category', name: t('items.type'), value: label('category') },
    { filter: 'code', name: t('items.type'), value: label('code') },
    { filter: 'ethereal', value: t('items.etherealOnly') },
    { filter: 'buffered', value: t('items.bufferedOnly') },
    { filter: 'minSockets', name: t('items.minSockets'), value: String(query.minSockets) },
    { filter: 'owner', name: t('items.owner'), value: label('owner') },
  ]
  return all.filter(({ filter, value }) => query[filter] !== NO_FILTER[filter] && value)
})

/** removes filters; the button clicked may leave with them, so the list takes the focus for the arrows */
function clear(filters: Partial<ItemFilterValues>) {
  change(filters)
  listEl.value!.focus()
}

/**
 * a banner groups the copies of the same unique / set item / runeword; a click opens or closes it. Opening selects
 * nothing; closing removes the selection of a copy that leaves the list with it
 */
function toggleGroup(g: ItemGroup) {
  toggled = g.key
  closed = null
  openedByArrow.delete(g.key)
  const next = new Set(expanded.value)
  if (!next.delete(g.key)) next.add(g.key)
  else if (groupSelected(g)) selected.value = null
  expanded.value = next
}
const isGroup = (g: ItemGroup) => g.items.length > 1
/** lines that differ between the copies of each open group, by the id of the copy */
const differences = computed(
  () => new Map(entries.value.filter((g) => expanded.value.has(g.key)).flatMap((g) => [...copyDifferences(g.items)])),
)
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

/** items that have a row: a closed group shows its first copy through its banner */
const shown = computed(() =>
  entries.value.flatMap((g) => (isGroup(g) && expanded.value.has(g.key) ? g.items : [g.items[0]])),
)

/** item whose card was closed by its cross, and its row, which took the focus */
let closed: { record: ItemRecord; row: HTMLElement } | null = null
/** this item, as long as its row keeps the focus: the arrows go on from it */
const resumeFrom = () => (closed?.row === document.activeElement ? closed!.record : null)

/** the cross leaves with the card: the row of the item takes the focus, or the list when the item has no row */
function closeCard() {
  const record = shown.value.find((r) => r.id === selected.value!.id)
  if (record) {
    closed = { record, row: listEl.value!.querySelector<HTMLElement>('.row.sel')! }
    closed.row.focus()
  } else listEl.value!.focus()
  selected.value = null
  toggled = null
}
useTabEscape(() => {
  if (selected.value) closeCard()
})

/** new results removed the row that had the focus: the list takes it */
function keepFocus() {
  if (!resumeFrom()) listEl.value!.focus()
}

/** items of the rows loaded, the copies of the closed groups included: an arrow opens the group it arrives on */
const navigable = computed(() => entries.value.flatMap((g) => g.items))
const groupOf = ({ id }: ItemRecord) => entries.value.find((g) => g.items.some((r) => r.id === id))

/** a closed group took away the row that had the focus: the list takes it, otherwise the arrows would no longer work */
function keepArrows() {
  if (document.activeElement === document.body) listEl.value!.focus()
}

/** an arrow chooses `next`: it closes the group it leaves and opens the one it arrives on */
function goTo(next: ItemRecord) {
  const from = selected.value ?? resumeFrom()
  const left = from && groupOf(from)
  const group = groupOf(next)!
  const open = new Set(expanded.value)
  if (left && left.key !== group.key && openedByArrow.delete(left.key)) open.delete(left.key)
  if (isGroup(group) && !open.has(group.key)) {
    open.add(group.key)
    openedByArrow.add(group.key)
  }
  expanded.value = open
  selected.value = next
  void nextTick(keepArrows)
}

const positionOf = (record: ItemRecord | null) => navigable.value.findIndex((r) => r.id === record?.id)

/**
 * without a chosen item, the position in `navigable` that an arrow (`step`: 1 down, -1 up) goes on from: around the
 * group whose banner was clicked last, otherwise the item whose card was closed (-1 without it). Down enters an open
 * group by its first copy, and skips a closed one
 */
function startOf(step: 1 | -1) {
  const items = entries.value.find((g) => g.key === toggled)?.items
  if (!items) return positionOf(resumeFrom())
  const first = positionOf(items[0])
  if (step === -1) return first
  return expanded.value.has(toggled!) ? first - 1 : first + items.length - 1
}

/** keyboard arrows on the results; the drop-down lists of the tab keep their own */
const onKey = useListKeys(
  () => navigable.value,
  computed({ get: () => selected.value, set: (r) => goTo(r!) }),
  listEl,
  '.row.sel',
  startOf,
)

// buffer button and mark on each result
followBuffer()
// star of the favourite lists on each result
followFavourites()
</script>

<template>
  <div class="layout" @keydown="onKey">
    <ItemFilters :filters="query" :facets="result" :owner-name="labels.get(`owner:${query.owner}`)" @change="change" />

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
      </div>
      <div class="filter-strip">
        <div class="active">
          <template v-if="activeFilters.length">
            <span>{{ t('items.filters') }}</span>
            {{ ' ' }}
            <ul class="chip-list">
              <li v-for="{ filter, name, value } in activeFilters" :key="filter">
                <span v-if="name" class="muted">{{ name }}{{ ' ' }}</span>
                {{ value }}
                <button
                  class="ghost remove"
                  :title="t('items.removeFilter')"
                  @click="clear({ [filter]: NO_FILTER[filter] })"
                >
                  ✕
                </button>
              </li>
            </ul>
            {{ ' ' }}
            <button class="small" @click="clear(NO_FILTER)">
              <ButtonIcon name="resetFilters" />
              {{ t('items.reset') }}
            </button>
          </template>
          <template v-else>{{ t('items.noFilter') }}</template>
        </div>
        <div class="help">{{ t('items.listHelp') }}</div>
      </div>
      <div class="card-beside">
        <div ref="listEl" class="list scroll" tabindex="-1" :data-shows="searches">
          <div v-if="!loading && failure" class="empty">
            <p class="error-text" role="alert">{{ failure }}</p>
            <button class="small" @click="retry">
              <ButtonIcon name="refresh" />
              {{ t('items.retry') }}
            </button>
          </div>
          <div v-else-if="!loading && entries.length === 0" class="empty">{{ noSaveInMode ?? t('items.none') }}</div>
          <template v-for="g in entries" :key="g.key">
            <!-- the whole line opens the group, its empty column of buttons included; the button serves the keyboard -->
            <div v-if="isGroup(g)" class="result item-line" @click="toggleGroup(g)">
              <button
                class="row group-row"
                :class="{ sel: groupSelected(g) && !expanded.has(g.key), open: expanded.has(g.key) }"
                :aria-expanded="expanded.has(g.key)"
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
              <div class="row-buttons" />
            </div>
            <ItemResultRow
              v-for="r in isGroup(g) ? (expanded.has(g.key) ? g.items : []) : g.items"
              :key="r.id"
              :record="r"
              :selected="selected?.id === r.id"
              :child="isGroup(g)"
              :differences="differences.get(r.id)"
              @select="selected = r"
            />
          </template>
          <div ref="endEl" />
        </div>
        <ItemCardColumn
          v-if="selected"
          :item="selected.item"
          :item-id="selected.id"
          :place="selected"
          @close="closeCard"
        />
      </div>
      <div class="results-foot">
        <template v-if="result">
          <span>
            {{ tCount('items.rowsShown', result.entryTotal, { shown: entries.length, total: result.entryTotal }) }}
          </span>
          {{ ' ' }}
          <button v-if="entries.length < result.entryTotal" class="small" :disabled="loading" @click="showMore">
            {{ tCount('items.more', result.entryTotal - entries.length, { n: result.entryTotal - entries.length }) }}
          </button>
        </template>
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
  padding: 8px 16px 6px;
}
/* active filters, then the help of the list at the right; the help goes under them when the width is too short */
.filter-strip {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 16px;
  padding: 0 16px 7px;
  border-bottom: 1px solid var(--border);
  color: var(--muted);
  font-size: 13px;
}
.filter-strip .active {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  min-width: 0;
}
.filter-strip .chip-list {
  color: var(--text);
}
.filter-strip .remove {
  padding: 0 4px;
  font-size: 12px;
}
.filter-strip .help {
  margin-left: auto;
  font-size: 12.5px;
}
/* the message of a search that failed, above its button */
.empty .error-text {
  margin: 0 0 12px;
}
/* the focus given to the list only serves the arrows: the selected row is the mark */
.list:focus {
  outline: none;
}
.spacer {
  flex: 1;
}
.result:has(> .group-row) {
  cursor: pointer;
}
.result:has(> .group-row.open) {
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
/* foot of the window, under the list that scrolls; its height is the same with and without the button */
.results-foot {
  display: flex;
  flex: none;
  align-items: center;
  gap: 12px;
  box-sizing: border-box;
  min-height: 42px;
  padding: 6px 16px;
  border-top: 1px solid var(--border);
  color: var(--muted);
  font-size: 13px;
}
</style>
