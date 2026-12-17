<script setup lang="ts">
import { computed, nextTick, onMounted, reactive, ref, watch } from 'vue'
import { api, type ItemGroup, type ItemPage, type ItemRecord } from '../api'
import { qualityClass, store, toastError } from '../store'
import { itemLang, LANGUAGES, t } from '../i18n'
import ItemFavouriteLists from './ItemFavouriteLists.vue'
import ItemTooltip from './ItemTooltip.vue'
import SetPanel from './SetPanel.vue'
import UniquePanel from './UniquePanel.vue'
import OwnerLink from './OwnerLink.vue'
import ItemBadges from './ItemBadges.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'
import ExportMenu from './ExportMenu.vue'
import BufferMark from './BufferMark.vue'
import BufferToggle from './BufferToggle.vue'
import ItemFavourites from './ItemFavourites.vue'
import { followFavourites } from '../favourites'
import DuplicateMark from './DuplicateMark.vue'
import FavouriteMark from './FavouriteMark.vue'
import FolderBadge from './FolderBadge.vue'
import { followBuffer, moveBuffer } from '../moveBuffer'

const PAGE_SIZE = 150

/** filtres sans valeur : l'état de départ, que « Réinitialiser les filtres » rétablit (le tri reste) */
const NO_FILTER = {
  q: '',
  category: '',
  /** code de base dans la catégorie (cm1, cm2, cm3 pour les charmes) */
  code: '',
  quality: '',
  scope: 'all' as 'all' | 'active' | 'archived',
  owner: '',
  ethereal: false,
  /** seulement les objets du tampon de déplacement */
  buffered: false,
  minSockets: '' as '' | number,
}

const query = reactive({ ...NO_FILTER, sort: 'name' })

const result = ref<ItemPage | null>(null)
const entries = ref<ItemGroup[]>([])
/** groupes dépliés (clé de groupe) */
const expanded = ref(new Set<string>())
const page = ref(0)
const loading = ref(false)
const selected = ref<ItemRecord | null>(null)
const searchInput = ref<HTMLInputElement | null>(null)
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
// « Dans le tampon uniquement » : un objet qui entre dans le tampon ou en sort change les résultats
watch(
  () => moveBuffer.entries.map((e) => e.itemId).join('|'),
  () => {
    if (query.buffered) search()
  },
)

onMounted(() => {
  search()
  searchInput.value?.focus()
})

function toggleFacet(kind: 'category' | 'quality' | 'code', key: string) {
  query[kind] = query[kind] === key ? '' : key
}

/** catégories qui proposent un filtre par type de base (taille des charmes) */
const SUB_TYPE_CATEGORIES = new Set(['char'])
// changer de catégorie efface le type de base, en une seule recherche
watch(
  () => query.category,
  () => {
    if (query.code) query.code = ''
    else search()
  },
)

function reset() {
  Object.assign(query, NO_FILTER)
}

/** un bandeau regroupe les exemplaires d'un même unique / objet de set ; un clic l'ouvre ou le ferme */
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
/** type de base du bandeau, seulement s'il est commun à tous les exemplaires (un mot runique peut changer de base) */
function bannerBase(g: ItemGroup): string {
  const first = g.items[0].item
  if (first.baseName === first.name) return ''
  return g.items.every((r) => r.item.baseName === first.baseName) ? first.baseName : ''
}
const groupSelected = (g: ItemGroup) => !!selected.value && g.items.some((r) => r.id === selected.value!.id)
/** propriétaires d'un groupe, sans doublons, pour le résumé du bandeau (les 3 premiers, puis « +N ») */
function ownersSummary(g: ItemGroup) {
  const seen = new Map<string, ItemRecord>()
  for (const r of g.items) if (!seen.has(r.ownerId)) seen.set(r.ownerId, r)
  const owners = [...seen.values()]
  return { shown: owners.slice(0, 3), more: Math.max(0, owners.length - 3) }
}
/** lignes sélectionnables visibles, pour la navigation au clavier */
const navigable = computed(() =>
  entries.value.flatMap((g) => (isGroup(g) && expanded.value.has(g.key) ? g.items : [g.items[0]])),
)

/**
 * sélectionne une ligne au clavier et fait défiler la liste pour qu'elle reste visible
 * (sans animation : la répétition de touche doit suivre)
 */
function selectByKey(r: ItemRecord, e: KeyboardEvent) {
  selected.value = r
  e.preventDefault()
  void nextTick(() => listEl.value!.querySelector('.row.sel')!.scrollIntoView({ block: 'nearest' }))
}

/** flèches du clavier sur les résultats ; les listes déroulantes de l'onglet gardent les leurs */
function onKey(e: KeyboardEvent) {
  const list = navigable.value
  if (!list.length || (e.target as HTMLElement).tagName === 'SELECT') return
  const i = selected.value ? list.findIndex((r) => r.id === selected.value!.id) : -1
  if (e.key === 'ArrowDown') selectByKey(list[Math.min(list.length - 1, i + 1)], e)
  else if (e.key === 'ArrowUp') selectByKey(list[Math.max(0, i - 1)], e)
}

// bouton et marque du tampon sur chaque résultat
followBuffer()
// boutons des favoris (★ et +) sur chaque résultat
followFavourites()

const EXAMPLES = computed(() => LANGUAGES[itemLang.value].searchExamples)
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
          <button v-for="ex in EXAMPLES" :key="ex" class="small" @click="query.q = ex">{{ ex }}</button>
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
        <div v-if="SUB_TYPE_CATEGORIES.has(query.category) && result.codes?.length" class="chips sub-types">
          <button
            v-for="f in result.codes"
            :key="f.key"
            class="chip"
            :class="{ on: query.code === f.key }"
            @click="toggleFacet('code', f.key)"
          >
            <ItemTypeIcon
              :code="f.key.split(',')[0]"
              :category="query.category"
              :category-label="f.label"
              quality="normal"
              small
            />
            {{ f.label }} <span class="n">{{ f.count }}</span>
          </button>
        </div>
      </div>

      <div class="block">
        <div class="block-title">{{ t('items.options') }}</div>
        <label class="opt"><input v-model="query.ethereal" type="checkbox" /> {{ t('items.etherealOnly') }}</label>
        <label class="opt"><input v-model="query.buffered" type="checkbox" /> {{ t('items.bufferedOnly') }}</label>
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
      <button @click="reset">{{ t('items.reset') }}</button>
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
        <ExportMenu />
      </div>
      <div ref="listEl" class="list scroll">
        <div v-if="!loading && entries.length === 0" class="empty">{{ t('items.none') }}</div>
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
              <div :class="qualityClass(g.items[0].item.quality, g.items[0].item.runeword)" class="item-name">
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
          <div v-for="r in isGroup(g) ? (expanded.has(g.key) ? g.items : []) : g.items" :key="r.id" class="result">
            <button class="row" :class="{ sel: selected?.id === r.id, child: isGroup(g) }" @click="selected = r">
              <div class="col-icon"><ItemTypeIcon :item="r.item" /></div>
              <div class="col-name">
                <div :class="qualityClass(r.item.quality, r.item.runeword)" class="item-name">
                  {{ r.item.name }}
                  <span v-if="r.item.quantity && r.item.quantity > 1" class="faint">×{{ r.item.quantity }}</span>
                  <BufferMark :item-id="r.id" />
                  <FavouriteMark :item-id="r.id" />
                  <DuplicateMark v-if="r.duplicateId" />
                </div>
                <div class="faint small">
                  {{ r.item.baseName !== r.item.name ? r.item.baseName + ' · ' : '' }}{{ r.item.qualityLabel }}
                </div>
              </div>
              <div class="col-props"><ItemBadges :item="r.item" /></div>
              <div class="col-owner">
                <div>
                  <OwnerLink :owner-type="r.ownerType" :owner-id="r.ownerId" :name="r.ownerName" :item-id="r.id" />
                  <template v-if="r.archived">{{ ' ' }}<FolderBadge>{{ r.folder }}</FolderBadge></template>
                </div>
                <div class="faint small">{{ r.locationLabel }}</div>
              </div>
            </button>
            <BufferToggle :item="r" />
            <ItemFavourites :item="r" />
          </div>
        </template>
        <div v-if="result && entries.length < result.entryTotal" class="more">
          <button :disabled="loading" @click="search(false)">
            {{ t('items.more', { n: result.entryTotal - entries.length }) }}
          </button>
        </div>
      </div>
    </main>

    <aside class="preview scroll">
      <template v-if="selected">
        <ItemTooltip :item="selected.item" />
        <div class="where">
          <div>
            <span class="muted">{{ t('items.ownerLabel') }}</span>{{ ' ' }}
            <OwnerLink
              :owner-type="selected.ownerType"
              :owner-id="selected.ownerId"
              :name="selected.ownerName"
              :item-id="selected.id"
            />
            <span v-if="selected.ownerClass" class="faint">{{ ' ' }}({{ selected.ownerClass }})</span>
          </div>
          <div><span class="muted">{{ t('items.locationLabel') }}</span> {{ selected.locationLabel }}</div>
          <div v-if="selected.item.invWidth && selected.item.invHeight">
            <span class="muted">{{ t('items.sizeLabel') }}</span>
            {{ t('items.sizeValue', { w: selected.item.invWidth, h: selected.item.invHeight }) }}
          </div>
          <div v-if="selected.archived">
            <FolderBadge>{{ t('items.archivedIn', { folder: selected.folder }) }}</FolderBadge>
          </div>
        </div>
        <ItemFavouriteLists :item-id="selected.id" />
        <SetPanel :item="selected.item" :item-id="selected.id" />
        <UniquePanel :item="selected.item" :item-id="selected.id" />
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
  gap: 4px;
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
.sub-types {
  margin-top: 6px;
  padding-left: 8px;
  border-left: 2px solid var(--border);
}
.sub-types .chip {
  display: inline-flex;
  align-items: center;
  gap: 4px;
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
  grid-template-columns: 34px minmax(180px, 1.2fr) minmax(0, 1.6fr) minmax(150px, 1fr);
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
/* résultat : la ligne, puis le bouton du tampon à droite, à 16 px du bord pour que la barre de défilement
   ne le recouvre pas ; le fond (survol, copie, sélection) est celui du résultat entier, bouton compris */
.result {
  display: flex;
  align-items: center;
  gap: 4px;
  padding-right: 16px;
  border-bottom: 1px solid rgba(58, 47, 35, 0.6);
}
.result > .row,
.result > .row:hover:not(:disabled) {
  flex: 1;
  min-width: 0;
  border-bottom: 0;
  background: transparent;
}
.group-row:hover,
.result:hover {
  background: var(--panel-2);
}
.group-row.open {
  background: var(--panel-2);
}
.row.child {
  padding-left: 34px;
}
.result:has(> .row.child) {
  background: rgba(8, 7, 6, 0.35);
}
.group-row.sel,
.result:has(> .row.sel) {
  background: #2a2118;
  box-shadow: inset 3px 0 0 var(--gold);
}
/* chevron du bandeau, dessiné : le caractère « ▾ », absent de Georgia, tombait petit sur la ligne de base et se lisait
   comme une virgule une fois tourné */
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
.item-name {
  font-family: Georgia, serif;
  font-weight: 600;
}
.small {
  font-size: 12px;
}
.col-icon {
  display: flex;
}
.col-props {
  min-width: 0;
  overflow: hidden;
}
.col-owner {
  min-width: 0;
}
.more {
  padding: 16px;
  text-align: center;
}
/* Le panneau prend la hauteur de son contenu, sans dépasser la fenêtre (il défile alors) */
.preview {
  align-self: start;
  margin: 12px;
  max-height: calc(100% - 24px);
  border: 1px solid var(--border);
  border-radius: var(--radius);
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
    grid-template-columns: 34px minmax(0, 1.4fr) minmax(0, 1fr);
  }
}
</style>
