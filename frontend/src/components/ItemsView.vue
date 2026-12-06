<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { api, type ItemPage, type ItemRecord } from '../api'
import { qualityClass, store, toastError } from '../store'
import { lang, SEARCH_EXAMPLES, t } from '../i18n'
import ItemTooltip from './ItemTooltip.vue'

const PAGE_SIZE = 150

const query = reactive({
  q: '',
  category: '',
  quality: '',
  scope: 'all' as 'all' | 'active' | 'archived',
  owner: '',
  ethereal: false,
  minSockets: '' as '' | number,
  sort: 'name',
})

const result = ref<ItemPage | null>(null)
const items = ref<ItemRecord[]>([])
const page = ref(0)
const loading = ref(false)
const selected = ref<ItemRecord | null>(null)
const searchInput = ref<HTMLInputElement | null>(null)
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
    items.value = reset ? res.items : [...items.value, ...res.items]
    if (reset && selected.value && !res.items.some((r) => r.id === selected.value!.id)) selected.value = null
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
  () => [query.category, query.quality, query.scope, query.owner, query.ethereal, query.minSockets, query.sort],
  () => search(),
)
watch(() => store.revision, () => search())

onMounted(() => {
  search()
  searchInput.value?.focus()
})

function toggleFacet(kind: 'category' | 'quality', key: string) {
  query[kind] = query[kind] === key ? '' : key
}

function reset() {
  Object.assign(query, { q: '', category: '', quality: '', scope: 'all', owner: '', ethereal: false, minSockets: '' })
}

function onKey(e: KeyboardEvent) {
  if (!items.value.length) return
  const i = selected.value ? items.value.findIndex((r) => r.id === selected.value!.id) : -1
  if (e.key === 'ArrowDown') {
    selected.value = items.value[Math.min(items.value.length - 1, i + 1)]
    e.preventDefault()
  } else if (e.key === 'ArrowUp') {
    selected.value = items.value[Math.max(0, i - 1)]
    e.preventDefault()
  }
}

const EXAMPLES = computed(() => SEARCH_EXAMPLES[lang.value])
</script>

<template>
  <div class="layout" @keydown="onKey">
    <aside class="filters scroll">
      <div class="search">
        <input
          ref="searchInput"
          v-model="query.q"
          type="search"
          :placeholder="t('items.search')"
          :aria-label="t('items.searchLabel')"
        />
        <div class="help faint" v-html="t('items.help')" />
        <div class="examples">
          <button v-for="ex in EXAMPLES" :key="ex" class="ghost small" @click="query.q = ex">{{ ex }}</button>
        </div>
      </div>

      <div class="block">
        <div class="block-title">{{ t('items.location') }}</div>
        <div class="seg">
          <button :class="{ on: query.scope === 'all' }" @click="query.scope = 'all'">{{ t('items.all') }}</button>
          <button :class="{ on: query.scope === 'active' }" @click="query.scope = 'active'">{{ t('items.active') }}</button>
          <button :class="{ on: query.scope === 'archived' }" @click="query.scope = 'archived'">{{ t('items.archived') }}</button>
        </div>
      </div>

      <div v-if="result" class="block">
        <div class="block-title">{{ t('items.quality') }}</div>
        <div class="chips">
          <button
            v-for="f in result.qualities"
            :key="f.key"
            class="chip"
            :class="[{ on: query.quality === f.key }, f.key === 'runeword' ? 'q-runeword' : 'q-' + f.key]"
            @click="toggleFacet('quality', f.key)"
          >
            {{ f.label }} <span class="n">{{ f.count }}</span>
          </button>
        </div>
      </div>

      <div v-if="result" class="block">
        <div class="block-title">{{ t('items.type') }}</div>
        <div class="chips">
          <button
            v-for="f in result.categories"
            :key="f.key"
            class="chip"
            :class="{ on: query.category === f.key }"
            @click="toggleFacet('category', f.key)"
          >
            {{ f.label }} <span class="n">{{ f.count }}</span>
          </button>
        </div>
      </div>

      <div class="block">
        <div class="block-title">{{ t('items.options') }}</div>
        <label class="opt"><input v-model="query.ethereal" type="checkbox" /> {{ t('items.etherealOnly') }}</label>
        <label class="opt">
          {{ t('items.minSockets') }}
          <select v-model="query.minSockets">
            <option value="">—</option>
            <option v-for="n in 6" :key="n" :value="n">{{ n }}</option>
          </select>
        </label>
        <label class="opt">
          {{ t('items.owner') }}
          <select v-model="query.owner" class="owner">
            <option value="">{{ t('items.all') }}</option>
            <option v-for="o in result?.owners ?? []" :key="o.key" :value="o.key">{{ o.label }} ({{ o.count }})</option>
          </select>
        </label>
      </div>
      <button class="ghost" @click="reset">{{ t('items.reset') }}</button>
    </aside>

    <main class="results">
      <div class="toolbar">
        <div>
          <b>{{ result?.total ?? '…' }}</b> {{ t('items.count') }}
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
      <div class="list scroll">
        <div v-if="!loading && items.length === 0" class="empty">{{ t('items.none') }}</div>
        <button
          v-for="r in items"
          :key="r.id"
          class="row"
          :class="{ sel: selected?.id === r.id }"
          @click="selected = r"
        >
          <div class="col-name">
            <div :class="qualityClass(r.item.quality, r.item.runeword)" class="item-name">
              {{ r.item.name }}
              <span v-if="r.item.quantity && r.item.quantity > 1" class="faint">×{{ r.item.quantity }}</span>
            </div>
            <div class="faint small">
              {{ r.item.baseName !== r.item.name ? r.item.baseName + ' · ' : '' }}{{ r.item.qualityLabel }}
              <span v-if="r.item.ethereal"> · {{ t('ethereal') }}</span>
              <span v-if="r.item.sockets"> · {{ t('items.sockets', { used: r.item.socketed.length, total: r.item.sockets }) }}</span>
            </div>
          </div>
          <div class="col-props small muted">{{ r.item.properties.slice(0, 3).join(' · ') }}</div>
          <div class="col-owner">
            <div>
              {{ r.ownerName }}
              <span v-if="r.archived" class="badge archived">{{ r.folder }}</span>
            </div>
            <div class="faint small">{{ r.locationLabel }}</div>
          </div>
        </button>
        <div v-if="result && items.length < result.total" class="more">
          <button :disabled="loading" @click="search(false)">
            {{ t('items.more', { n: result.total - items.length }) }}
          </button>
        </div>
      </div>
    </main>

    <aside class="preview scroll">
      <template v-if="selected">
        <ItemTooltip :item="selected.item" />
        <div class="where">
          <div>
            <span class="muted">{{ t('items.ownerLabel') }}</span> {{ selected.ownerName }}
            <span v-if="selected.ownerClass" class="faint">({{ selected.ownerClass }})</span>
          </div>
          <div><span class="muted">{{ t('items.locationLabel') }}</span> {{ selected.locationLabel }}</div>
          <div v-if="selected.archived">
            <span class="badge archived">{{ t('items.archivedIn', { folder: selected.folder }) }}</span>
          </div>
        </div>
      </template>
      <div v-else class="empty faint" v-html="t('items.pick')" />
    </aside>
  </div>
</template>

<style scoped>
.layout {
  display: grid;
  grid-template-columns: 290px minmax(0, 1fr) 360px;
  height: 100%;
  min-height: 0;
}
.filters {
  border-right: 1px solid var(--border);
  padding: 14px;
  display: flex;
  flex-direction: column;
  gap: 16px;
  background: rgba(22, 19, 15, 0.7);
}
.search input {
  width: 100%;
  padding: 9px 12px;
  font-size: 15px;
}
.help {
  font-size: 11.5px;
  margin-top: 6px;
}
.examples {
  display: flex;
  flex-wrap: wrap;
  gap: 2px;
  margin-top: 6px;
}
.block-title {
  font-size: 11px;
  text-transform: uppercase;
  letter-spacing: 0.1em;
  color: var(--faint);
  margin-bottom: 6px;
}
.seg {
  display: flex;
}
.seg button {
  flex: 1;
  border-radius: 0;
  padding: 5px 6px;
}
.seg button:first-child {
  border-radius: 6px 0 0 6px;
}
.seg button:last-child {
  border-radius: 0 6px 6px 0;
}
.seg button.on {
  background: #4a3622;
  border-color: var(--gold-dim);
  color: var(--gold);
}
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}
.chip {
  padding: 3px 9px;
  font-size: 12.5px;
  border-radius: 999px;
  background: var(--panel-2);
  border-color: var(--border);
}
.chip.on {
  border-color: var(--gold);
  background: #3a2b1c;
}
.chip .n {
  color: var(--faint);
  font-size: 11px;
  margin-left: 2px;
}
.opt {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
  color: var(--muted);
}
.opt select {
  flex: 1;
}
.owner {
  max-width: 180px;
}
.results {
  display: flex;
  flex-direction: column;
  min-height: 0;
  min-width: 0;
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
.list {
  flex: 1;
  min-height: 0;
}
.row {
  display: grid;
  grid-template-columns: minmax(180px, 1.2fr) minmax(0, 1.6fr) minmax(150px, 1fr);
  gap: 14px;
  align-items: center;
  width: 100%;
  text-align: left;
  border: 0;
  border-bottom: 1px solid rgba(58, 47, 35, 0.6);
  border-radius: 0;
  background: transparent;
  padding: 8px 16px;
}
.row:hover {
  background: var(--panel-2);
}
.row.sel {
  background: #2a2118;
  box-shadow: inset 3px 0 0 var(--gold);
}
.item-name {
  font-family: Georgia, serif;
  font-weight: 600;
}
.small {
  font-size: 12px;
}
.col-props {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.col-owner {
  min-width: 0;
}
.more {
  padding: 16px;
  text-align: center;
}
.preview {
  border-left: 1px solid var(--border);
  padding: 16px;
}
.where {
  margin-top: 12px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 13px;
}
@media (max-width: 1200px) {
  .layout {
    grid-template-columns: 250px minmax(0, 1fr) 300px;
  }
  .col-props {
    display: none;
  }
  .row {
    grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr);
  }
}
</style>
