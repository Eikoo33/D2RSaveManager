<script setup lang="ts">
import { itemIcon } from '../itemIcons'
import { computed, nextTick, ref, watch } from 'vue'
import { api, type ItemRecord, type OccupiedCells, type StashInfo } from '../api'
import { qualityClass, toastError } from '../store'
import { formatDate, formatNumber, t, tCount } from '../i18n'
import { normalizeSearchText } from '../searchText'
import ItemFavouriteLists from './ItemFavouriteLists.vue'
import ItemTooltip from './ItemTooltip.vue'
import ItemSize from './ItemSize.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'
import ItemBadges from './ItemBadges.vue'
import SetPanel from './SetPanel.vue'
import UniquePanel from './UniquePanel.vue'
import RunewordPanel from './RunewordPanel.vue'
import ItemGrid from './ItemGrid.vue'
import { unservedCells } from '../hiddenItems'
import { useCollapsedGroups } from '../collapsedGroups'
import { useListKeys } from '../listKeys'
import MoveSelectionBar from './MoveSelectionBar.vue'
import { isPicked, prunePicks, togglePick } from '../selection'
import { followBuffer } from '../moveBuffer'
import BufferMark from './BufferMark.vue'
import BufferToggle from './BufferToggle.vue'
import ItemFavourites from './ItemFavourites.vue'
import { followFavourites } from '../favourites'
import DuplicateMark from './DuplicateMark.vue'
import FavouriteMark from './FavouriteMark.vue'

const props = defineProps<{
  stash: StashInfo
  /** objet à sélectionner (navigation depuis un autre écran) : son onglet est ouvert */
  focus?: { itemId: string; seq: number } | null
}>()
const emit = defineEmits<{ close: [] }>()

const items = ref<ItemRecord[]>([])
/** objets cachés des onglets normaux : dans le layout seulement, jamais dans la liste ni les comptes */
const hiddenItems = ref<ItemRecord[]>([])
/** cases des onglets normaux prises par les objets cachés */
const hiddenCells = ref<OccupiedCells[]>([])
const loading = ref(false)
const selected = ref<ItemRecord | null>(null)
const filter = ref('')
/** '' = tous les onglets, sinon la clé d'emplacement ("stash-tab-1"…) */
const tab = ref('')

// groupes repliés de la liste, retenus à part de ceux de la fiche de personnage ; aucun par défaut
const { isCollapsed, toggle: toggleGroup, forceOpen, clearForced } = useCollapsedGroups(
  () => 'd2r.collapsedGroups.stash',
  () => [],
  () => !!filter.value.trim(),
)

// bouton et marque du tampon sur chaque ligne
followBuffer()
// boutons des favoris (★ et +) sur chaque ligne
followFavourites()

/** change d'onglet (clic de l'utilisateur) : l'objet sélectionné est désélectionné */
function selectTab(key: string) {
  if (tab.value === key) return
  tab.value = key
  selected.value = null
}

async function load() {
  loading.value = true
  try {
    const res = await api.stash(props.stash.id)
    items.value = res.items
    hiddenItems.value = res.hiddenItems
    hiddenCells.value = res.hiddenCells
    const all = [...res.items, ...res.hiddenItems]
    prunePicks(props.stash.id, all)
    if (selected.value && !all.some((r) => r.id === selected.value!.id)) selected.value = null
  } catch (e) {
    toastError(e)
  } finally {
    loading.value = false
  }
}

// le parent remplace l'objet coffre à chaque rechargement
watch(() => props.stash, load, { immediate: true })
watch(
  () => props.stash.id,
  () => {
    tab.value = ''
    selected.value = null
    clearForced()
  },
)

/** ouvre l'onglet de l'objet demandé, le sélectionne et l'amène à l'écran */
let appliedFocus = 0
function applyFocus() {
  const f = props.focus
  if (!f || f.seq === appliedFocus || loading.value) return
  const r = items.value.find((x) => x.id === f.itemId)
  if (!r) return
  appliedFocus = f.seq
  filter.value = ''
  tab.value = r.location
  forceOpen(r.location)
  // les piles des onglets Runes / Gems / Materials ne se sélectionnent pas
  if (!isSpecial(r.location)) selected.value = r
  void nextTick(() => document.querySelector('.drawer .item.sel')?.scrollIntoView({ block: 'nearest' }))
}
watch(() => props.focus, applyFocus)
watch(items, applyFocus)

/** vrai si un objet de ce coffre est choisi : toutes les cases de la liste restent alors visibles */
const checking = computed(() => items.value.some((r) => isPicked(r.id)))

/** Ctrl+clic sur un objet de la liste (tous déplaçables) : le choisit ou le retire sans l'afficher ; sinon l'affiche */
function clickItem(e: MouseEvent, r: ItemRecord) {
  if (e.ctrlKey) togglePick(r)
  else selected.value = r
}

// onglets spéciaux de l'onglet matériaux (Reign of the Warlock), après les onglets classiques
const SPECIAL_TABS = ['stash-runes', 'stash-gems', 'stash-materials']
const SPECIAL_KEYS = ['stash.runes', 'stash.gems', 'stash.materials'] as const
const isSpecial = (location: string) => SPECIAL_TABS.includes(location)
const NORMAL_TAB = /^stash-tab-(\d+)$/
const isNormal = (location: string) => NORMAL_TAB.test(location)
/** ordre des onglets : normaux par numéro, puis Runes / Gems / Materials, puis les emplacements inconnus */
const tabOrder = (location: string) => {
  if (isSpecial(location)) return 1000 + SPECIAL_TABS.indexOf(location)
  const normal = NORMAL_TAB.exec(location)
  return normal ? Number(normal[1]) : 2000
}

const stackIcon = itemIcon

/** onglet Runes / Gems / Materials seul : pas d'aperçu, la liste prend toute la largeur */
const specialOnly = computed(() => isSpecial(tab.value))

/** disposition des onglets normaux (grilles de 10 × 10) : l'onglet choisi, ou tous ; rien pour Runes / Gems / Materials
 *  ni pour un emplacement inconnu */
const STASH_COLS = 10
const STASH_ROWS = 10
const layoutOpen = ref(localStorage.getItem('stashLayout') !== 'closed')
function toggleLayout() {
  layoutOpen.value = !layoutOpen.value
  localStorage.setItem('stashLayout', layoutOpen.value ? 'open' : 'closed')
}
const layoutTabs = computed(() =>
  tabs.value
    .filter((g) => isNormal(g.key) && (!tab.value || g.key === tab.value))
    .map((g) => {
      const inTab = (r: { location: string }) => r.location === g.key
      return {
        ...g,
        items: items.value.filter(inTab),
        hiddenItems: hiddenItems.value.filter(inTab),
        hidden: unservedCells(hiddenCells.value, hiddenItems.value).filter(inTab),
      }
    }),
)

// ordre du jeu : runes r01 (El) → r33 (Zod) ; gemmes par type puis qualité (ébréchée → parfaite)
const GEM_TYPES = ['v', 'y', 'b', 'g', 'r', 'w']
const GEM_GRADES = ['c', 'f', 's', 'l', 'p']
const SKULLS = ['skc', 'skf', 'sku', 'skl', 'skz']
// matériaux, dans l'ordre d'affichage, par sous-catégorie
const MATERIALS: Record<string, string[]> = {
  keys: ['pk1', 'pk2', 'pk3'],
  organs: ['mbr', 'dhn', 'bey'],
  essences: ['tes', 'ceh', 'bet', 'fed', 'toa'],
  shards: ['xa1', 'xa2', 'xa3', 'xa4', 'xa5'],
  statues: ['ua1', 'ua2', 'ua3', 'ua4', 'ua5'],
}
const MATERIAL_ORDER = Object.values(MATERIALS).flat()
const GEM_TYPE_KEYS: Record<string, string> = {
  v: 'amethyst',
  y: 'topaz',
  b: 'sapphire',
  g: 'emerald',
  r: 'ruby',
  w: 'diamond',
}
/** ordre des sous-catégories : gemmes par type, puis familles de matériaux */
const SUBGROUP_ORDER = [...Object.values(GEM_TYPE_KEYS), 'skull', ...Object.keys(MATERIALS), 'other']

function stackOrder(code: string): number {
  if (/^r\d\d$/.test(code)) return Number(code.slice(1))
  if (SKULLS.includes(code)) return 700 + SKULLS.indexOf(code)
  if (code === 'gzv') return 100 + 3 // améthyste sans défaut
  if (/^g[cfslp][vybgrw]$/.test(code)) return 100 * (GEM_TYPES.indexOf(code[2]) + 1) + GEM_GRADES.indexOf(code[1])
  const m = MATERIAL_ORDER.indexOf(code)
  return m >= 0 ? 1000 + m : 10000
}

/** sous-catégorie d'une pile (null pour les runes, affichées sans sous-catégorie) */
function subgroupOf(code: string): string | null {
  if (/^r\d\d$/.test(code)) return null
  if (SKULLS.includes(code)) return 'skull'
  if (code === 'gzv') return 'amethyst'
  const gem = /^g[cfslp]([vybgrw])$/.exec(code)
  if (gem) return GEM_TYPE_KEYS[gem[1]]
  return Object.keys(MATERIALS).find((k) => MATERIALS[k].includes(code)) ?? 'other'
}

type Stack = ItemRecord
interface Subgroup {
  key: string
  label: string
  total: number
  items: Stack[]
}

function subgroups(list: Stack[]): Subgroup[] {
  const map = new Map<string, Stack[]>()
  for (const r of list) {
    const key = subgroupOf(r.item.code) ?? ''
    map.set(key, [...(map.get(key) ?? []), r])
  }
  return [...map.entries()]
    .sort(([a], [b]) => SUBGROUP_ORDER.indexOf(a) - SUBGROUP_ORDER.indexOf(b))
    .map(([key, items]) => ({
      key,
      label: key ? t(`stash.sub.${key}` as Parameters<typeof t>[0]) : '',
      total: items.reduce((sum, r) => sum + r.item.quantity!, 0),
      items,
    }))
}

/** onglets dans l'ordre, avec leur nombre d'objets ; les onglets normaux vides sont gardés pour suivre la numérotation du
 *  jeu ; un objet d'un emplacement non prévu (onglet au-delà de normalTabs, emplacement inconnu) a son propre onglet */
const tabs = computed(() => {
  const map = new Map<string, { key: string; label: string; count: number }>()
  for (let n = 1; n <= props.stash.normalTabs; n++) {
    map.set(`stash-tab-${n}`, { key: `stash-tab-${n}`, label: t('stash.tabN', { n }), count: 0 })
  }
  if (props.stash.materialsTab) {
    SPECIAL_TABS.forEach((key, i) => map.set(key, { key, label: t(SPECIAL_KEYS[i]), count: 0 }))
  }
  for (const r of items.value) {
    const e = map.get(r.location) ?? { key: r.location, label: '', count: 0 }
    map.set(r.location, e)
    e.label = r.locationLabel
    e.count++
  }
  return [...map.values()].sort((a, b) => tabOrder(a.key) - tabOrder(b.key))
})

const groups = computed(() => {
  const terms = normalizeSearchText(filter.value.trim()).split(/\s+/).filter(Boolean)
  return tabs.value
    .filter((g) => !tab.value || g.key === tab.value)
    .map((g) => {
      const list = items.value.filter((r) => {
        if (r.location !== g.key) return false
        if (!terms.length) return true
        const text = normalizeSearchText([r.item.name, r.item.baseName, ...r.item.properties].join(' '))
        return terms.every((term) => text.includes(term))
      })
      const special = isSpecial(g.key)
      if (special) {
        list.sort((a, b) => stackOrder(a.item.code) - stackOrder(b.item.code) || a.item.name.localeCompare(b.item.name))
      }
      const total = list.reduce((sum, r) => sum + (r.item.quantity ?? 1), 0)
      return { ...g, special, total, items: list, subgroups: special ? subgroups(list) : [] }
    })
    .filter((g) => g.items.length > 0)
})

/** résumé d'un onglet de piles (runes, gemmes, matériaux) : nombre de types et quantité totale */
const stackSummary = (types: number, total: number) =>
  tCount('stash.stackSummary', types, { types, total: formatNumber(total) })

/** objets sélectionnables des groupes dépliés, dans l'ordre affiché (les piles des onglets spéciaux ne le sont pas) */
const navigable = () => groups.value.flatMap((g) => (g.special || isCollapsed(g.key) ? [] : g.items))
const listEl = ref<HTMLElement | null>(null)
/** flèches haut / bas, écoutées sur toute la fiche, filtre compris */
const onKey = useListKeys(navigable, selected, listEl, '.item.sel')
</script>

<template>
  <section class="detail scroll" @keydown="onKey">
    <header>
      <div class="title">
        <h2>{{ stash.name }}</h2>
        <div class="sub muted">
          {{ tCount('count.tabs', stash.tabCount, { n: stash.tabCount }) }} ·
          {{ tCount('count.items', stash.itemCount, { n: stash.itemCount }) }}
        </div>
        <div class="badges">
          <span class="badge">{{ stash.file }}</span>
          <span class="badge">{{ t('stash.gold', { gold: formatNumber(stash.gold) }) }}</span>
        </div>
      </div>
      <button class="ghost close" :title="t('close')" @click="emit('close')">✕</button>
    </header>

    <div class="actions">
      <div class="chips">
        <button class="chip" :class="{ on: tab === '' }" @click="selectTab('')">
          {{ t('stash.allTabs') }} <span class="n">{{ items.length }}</span>
        </button>
        <button v-for="g in tabs" :key="g.key" class="chip" :class="{ on: tab === g.key, empty: g.count === 0 }" @click="selectTab(g.key)">
          {{ g.label }} <span class="n">{{ g.count }}</span>
        </button>
      </div>
      <input v-model="filter" type="search" :placeholder="t('detail.filter')" class="filter" />
    </div>

    <MoveSelectionBar />

    <p v-if="stash.error" class="partial error-text">{{ t('detail.partial', { error: stash.error }) }}</p>

    <div class="files faint">{{ t('stash.modified', { date: formatDate(stash.lastModified) }) }}</div>

    <!-- fiche assez large : deux colonnes de haut en bas, à gauche le layout puis la liste, à droite la fiche de
         l'objet ; sinon le layout occupe toute la largeur au-dessus, la liste et la fiche de l'objet côte à côte
         dessous -->
    <div class="body" :class="{ full: specialOnly }">
      <div v-if="layoutTabs.length" class="layout">
        <button type="button" class="layout-title" :class="{ folded: !layoutOpen }" :aria-expanded="layoutOpen" @click="toggleLayout">
          <span class="chevron">▾</span>
          {{ t('layout.title') }}
        </button>
        <div v-if="layoutOpen" class="layout-grids" :class="{ single: layoutTabs.length === 1 }">
          <section v-for="g in layoutTabs" :key="g.key" class="layout-tab">
            <button type="button" class="layout-tab-title" :title="g.label" @click="selectTab(g.key)">
              {{ g.label }} <span class="faint">({{ g.items.length }})</span>
            </button>
            <ItemGrid
              :items="[...g.items, ...g.hiddenItems]"
              :cols="STASH_COLS"
              :rows="STASH_ROWS"
              :hidden="g.hidden"
              :selected-id="selected?.id"
              @select="selected = $event"
            />
          </section>
        </div>
      </div>
      <div ref="listEl" class="list scroll" :class="{ checking }">
        <div v-if="loading && !items.length" class="empty">{{ t('loading') }}</div>
        <div v-else-if="groups.length === 0" class="empty">{{ t('detail.noItems') }}</div>
        <div v-for="g in groups" :key="g.key" class="group">
          <button
            type="button"
            class="group-title"
            :class="{ folded: isCollapsed(g.key) }"
            :aria-expanded="!isCollapsed(g.key)"
            @click="toggleGroup(g.key)"
          >
            <span class="chevron">▾</span>
            {{ g.label }}
            <span class="faint">
              ({{ g.special ? stackSummary(g.items.length, g.total) : g.items.length }})
            </span>
          </button>
          <template v-if="g.special && !isCollapsed(g.key)">
            <div v-for="sg in g.subgroups" :key="sg.key" class="subgroup">
              <div v-if="sg.label" class="subgroup-title">
                {{ sg.label }} <span class="faint">({{ formatNumber(sg.total) }})</span>
              </div>
              <div class="stacks">
                <div v-for="r in sg.items" :key="r.id" class="stack" :title="r.item.name">
                  <img v-if="stackIcon(r.item.code)" class="stack-icon" :src="stackIcon(r.item.code)" alt="" />
                  <span :class="qualityClass(r.item.quality, r.item.runeword, r.item.category)" class="stack-name">{{ r.item.name }}</span>
                  <span class="qty">×{{ formatNumber(r.item.quantity!) }}</span>
                </div>
              </div>
            </div>
          </template>
          <div
            v-for="r in g.special || isCollapsed(g.key) ? [] : g.items"
            :key="r.id"
            class="row hover-check-host"
            :class="{ picked: isPicked(r.id) }"
          >
            <!-- tous les objets des onglets normaux peuvent être déplacés -->
            <input
              type="checkbox"
              class="pick hover-check"
              :checked="isPicked(r.id)"
              :aria-label="t('pick.toggle')"
              :title="t('pick.toggle')"
              @click="togglePick(r)"
            />
            <button class="item" :class="{ sel: selected?.id === r.id }" @click="clickItem($event, r)">
              <ItemTypeIcon :item="r.item" small />
              <span class="item-text">
                <span :class="qualityClass(r.item.quality, r.item.runeword, r.item.category)">
                  {{ r.item.name }}
                  <span v-if="r.item.quantity && r.item.quantity > 1" class="faint">×{{ r.item.quantity }}</span>
                  <BufferMark :item-id="r.id" />
                  <FavouriteMark :item-id="r.id" />
                  <DuplicateMark v-if="r.duplicateId" />
                </span>
                <span class="faint small">
                  {{ r.item.baseName !== r.item.name ? r.item.baseName : r.item.categoryLabel }}
                </span>
              </span>
              <ItemBadges class="item-badges" :item="r.item" />
            </button>
            <BufferToggle :item="r" />
            <ItemFavourites :item="r" />
          </div>
        </div>
      </div>
      <div v-if="!specialOnly" class="preview-column">
        <div class="preview">
          <ItemTooltip v-if="selected" :item="selected.item" />
          <ItemSize v-if="selected" :item="selected.item" />
          <ItemFavouriteLists v-if="selected" :item-id="selected.id" />
          <SetPanel v-if="selected" :item="selected.item" :item-id="selected.id" />
          <UniquePanel v-if="selected" :item="selected.item" :item-id="selected.id" />
          <RunewordPanel v-if="selected" :item="selected.item" :item-id="selected.id" />
          <div v-else class="empty faint">{{ t('detail.pick') }}</div>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
/* la fiche défile en entier quand elle dépasse la hauteur de la fenêtre ; conteneur de requête : la fiche de
   l'objet, collée en haut, ne dépasse jamais la partie visible (cqh), et la largeur de son contenu, celle de .body,
   choisit la disposition du layout (@container stash-sheet) */
.detail {
  display: flex;
  flex-direction: column;
  gap: 10px;
  height: 100%;
  min-height: 0;
  padding: 16px 18px;
  container: stash-sheet / size;
}
header {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}
.title {
  flex: 1;
}
h2 {
  font-size: 22px;
  color: var(--gold);
}
.sub {
  margin-top: 2px;
}
.badges {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 8px;
}
.actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  align-items: center;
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
  color: var(--gold);
}
.chip.empty:not(.on) {
  opacity: 0.55;
}
.chip .n {
  color: var(--faint);
  font-size: 11px;
  margin-left: 2px;
}
.filter {
  flex: 1;
  min-width: 160px;
}
.files {
  font-size: 12px;
}
.partial {
  margin: 0;
}
.layout {
  flex: none;
}
.layout-title {
  display: flex;
  align-items: center;
  gap: 5px;
  background: none;
  border: 0;
  padding: 2px 0;
  margin: 0 0 6px;
  cursor: pointer;
  font-family: inherit;
  font-size: 11.5px;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
}
.layout-title .chevron {
  display: inline-block;
  transition: transform 0.15s;
}
.layout-title.folded .chevron {
  transform: rotate(-90deg);
}
/* onglets côte à côte, cases de même taille ; un seul onglet : largeur limitée */
.layout-grids {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
  gap: 12px;
  margin-bottom: 10px;
}
.layout-grids.single {
  grid-template-columns: minmax(0, 340px);
}
/* fiche étroite : le layout sur toute la largeur au-dessus, la liste et la fiche de l'objet côte à côte dessous */
.body > .layout {
  grid-column: 1 / -1;
  grid-row: 1;
}
.body > .list {
  grid-column: 1;
  grid-row: 2;
}
.body > .preview-column {
  grid-column: 2;
  grid-row: 2;
}
/* fiche assez large pour deux grilles d'onglets à gauche de la fiche de l'objet : 2 × 190 px + 12 px d'écart
   (.layout-grids) + 14 px (column-gap de .body) + 360 px (--preview-width) = 766 px ; le layout puis la liste dans
   la colonne de gauche, la fiche de l'objet à droite, sur toute la hauteur, dès le haut. Même seuil avec un seul
   onglet, pour que la disposition ne change pas en passant d'un onglet à tous ; sous 1200 px de fenêtre (fiche de
   l'objet de 300 px), le tiroir n'atteint jamais cette largeur */
@container stash-sheet (width >= 766px) {
  .body > .layout {
    grid-column: 1;
  }
  .body > .preview-column {
    grid-row: 1 / -1;
  }
}
.layout-tab-title {
  display: block;
  background: none;
  border: 0;
  padding: 0;
  margin-bottom: 4px;
  cursor: pointer;
  font-family: inherit;
  font-size: 11.5px;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
}
.layout-tab-title:hover {
  color: var(--gold);
}
.body {
  --preview-width: 360px;
  /* toute la hauteur libre de la fiche, jamais moins que son contenu (la liste comptant pour --list-min-height) :
     dans une fenêtre trop basse, c'est la fiche entière qui défile */
  flex: 1 0 auto;
  display: grid;
  /* la liste prend la place, la fiche de l'objet a la largeur de celle de la fiche de personnage */
  grid-template-columns: minmax(0, 1fr) var(--preview-width);
  grid-template-rows: auto minmax(var(--list-min-height), 1fr);
  column-gap: 14px;
}
.body.full {
  grid-template-columns: minmax(0, 1fr);
}
/* 12 px à droite : la barre de défilement ne touche pas le bouton du tampon ; sa hauteur est celle de sa rangée,
   jamais celle de son contenu (contain: size), sans quoi la fiche s'allongerait de toute la liste */
.list {
  contain: size;
  min-height: 0;
  padding-right: 12px;
}
.group {
  margin-bottom: 12px;
}
.group-title {
  display: flex;
  align-items: center;
  gap: 5px;
  width: 100%;
  background: none;
  border: 0;
  padding: 2px 0;
  cursor: pointer;
  text-align: left;
  font-family: inherit;
  font-size: 11.5px;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
  margin: 4px 0 4px;
}
.group-title:hover:not(:disabled) {
  background: none;
  border-color: transparent;
  color: var(--text);
}
.group-title .chevron {
  display: inline-block;
  width: 10px;
  font-size: 10px;
  transition: transform 0.15s;
}
.group-title.folded .chevron {
  transform: rotate(-90deg);
}
.item {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  text-align: left;
  padding: 5px 8px;
}
.item-text {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  flex: 1;
  min-width: 0;
}
.item-badges {
  flex: none;
  max-width: 45%;
}
/* la ligne entière (case, objet, bouton du tampon) porte le cadre : survol, sélection, objet coché */
.row {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 0 4px;
  border: 1px solid transparent;
  border-radius: 6px;
}
.row .item,
.row .item:hover:not(:disabled) {
  min-width: 0;
  border: 0;
  background: transparent;
}
/* case de sélection, ou sa place vide pour garder les lignes alignées */
.pick {
  flex: none;
  width: 16px;
  margin: 0;
}
.row:hover {
  background: var(--panel-3);
}
.row:has(> .item.sel) {
  background: #2a2118;
}
.row:has(> .item.sel):not(.picked) {
  border-color: var(--gold-dim);
}
.row.picked {
  border-color: var(--gold);
}
.small {
  font-size: 12px;
}
.subgroup {
  margin-bottom: 10px;
}
.subgroup-title {
  font-family: Georgia, serif;
  font-size: 13.5px;
  color: var(--gold);
  margin: 2px 0 5px;
  padding-bottom: 3px;
  border-bottom: 1px solid var(--border);
}
.stacks {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
  gap: 4px;
}
.stack {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 5px 8px;
  border-radius: 6px;
  background: var(--panel-2);
  border: 1px solid var(--border);
  text-align: left;
}
.stack-icon {
  width: 28px;
  height: 28px;
  flex: none;
  object-fit: contain;
  image-rendering: auto;
}
.stack-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.qty {
  flex: none;
  font-weight: 700;
  color: var(--gold);
  font-variant-numeric: tabular-nums;
}
/* la colonne de la fiche de l'objet prend la hauteur de ses rangées sans les agrandir (contain: size) ; la fiche y
   colle en haut de la partie visible quand la fiche entière défile, et défile en elle-même si elle est plus longue */
.preview-column {
  contain: size;
  min-height: 0;
}
.preview {
  position: sticky;
  top: 0;
  max-height: min(100%, 100cqh);
  overflow: auto;
}
@media (max-width: 1200px) {
  .body {
    --preview-width: 300px;
  }
}
</style>
