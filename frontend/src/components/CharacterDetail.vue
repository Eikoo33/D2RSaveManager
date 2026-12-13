<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import {
  api,
  type CarryConflict,
  type CharacterInfo,
  type CharacterStats,
  type FolderInfo,
  type ItemRecord,
  type MercenaryStats,
  type OccupiedCells,
} from '../api'
import { isMule, qualityClass, toastError } from '../store'
import { formatDate, formatNumber, lang, t } from '../i18n'
import { moveCharacters } from '../dialogs'
import ItemTooltip, { type Wearer } from './ItemTooltip.vue'
import ItemSize from './ItemSize.vue'
import CharacterLayout from './CharacterLayout.vue'
import FreeSpacePanel from './FreeSpacePanel.vue'
import type { Spot } from '../freeSpace'
import ItemTypeIcon from './ItemTypeIcon.vue'
import ItemBadges from './ItemBadges.vue'
import SetPanel from './SetPanel.vue'
import UniquePanel from './UniquePanel.vue'
import MoveMenu from './MoveMenu.vue'
import MoveSelectionBar from './MoveSelectionBar.vue'
import { isPickable, isPicked, prunePicks, togglePick } from '../selection'
import { followBuffer } from '../moveBuffer'
import BufferMark from './BufferMark.vue'
import BufferToggle from './BufferToggle.vue'
import CarryConflicts from './CarryConflicts.vue'
import StatsPanel from './StatsPanel.vue'
import { CLASS_ABBR, CLASS_IMAGE, classColor } from '../classIcons'

const props = defineProps<{
  character: CharacterInfo
  folders: FolderInfo[]
  /** objet à sélectionner (navigation depuis un autre écran) */
  focus?: { itemId: string; seq: number } | null
}>()
const emit = defineEmits<{ close: [] }>()

const items = ref<ItemRecord[]>([])
/** cases prises par des objets non listés (potions) */
const hiddenCells = ref<OccupiedCells[]>([])
/** groupes « un seul par inventaire » que l'inventaire contient plusieurs fois */
const carryConflicts = ref<CarryConflict[]>([])
/**
 * statistiques du personnage et de son mercenaire (aucune avant la première lecture) : montrées dans leurs blocs, et
 * leurs exigences non remplies en rouge sur la fiche d'un objet
 */
const stats = ref<CharacterStats | null>(null)
const mercenaryStats = ref<MercenaryStats | null>(null)
/** jeu d'armes affiché par le layout (0 = I, 1 = II) : ses statistiques avec objets, sa force et sa dextérité */
const weaponSet = ref(0)
const loading = ref(false)
/** personnage dont le nom correspond au motif des mules */
const mule = computed(() => isMule(props.character.name))
const selected = ref<ItemRecord | null>(null)
/** emplacements libres survolés dans le bandeau de place libre, montrés en vert dans le layout */
const highlight = ref<Spot[]>([])
const filter = ref('')

// bouton et marque du tampon sur chaque ligne
followBuffer()

async function load() {
  loading.value = true
  try {
    const res = await api.character(props.character.folder, props.character.name)
    items.value = res.items
    hiddenCells.value = res.hiddenCells
    carryConflicts.value = res.inventoryCarryConflicts
    stats.value = res.stats
    mercenaryStats.value = res.mercenaryStats
    selected.value = null
    prunePicks(props.character.id, res.items)
  } catch (e) {
    toastError(e)
  } finally {
    loading.value = false
  }
}

// le parent remplace l'objet personnage à chaque rechargement (ou ferme le panneau s'il a été déplacé)
watch(() => props.character, load, { immediate: true })

const ORDER = ['equipped', 'mercenary', 'inventory', 'belt', 'cube', 'stash', 'corpse', 'golem', 'cursor', 'other']
const groupLabel = (k: string) => t(`group.${k}` as Parameters<typeof t>[0])

/** colonnes du personnage dans le bloc des statistiques, avant celle du mercenaire */
const STAT_PARTS = ['main', 'resistances', 'others'] as const

// groupes repliés (titre et nombre d'objets seulement), choix mémorisé dans le navigateur, à part pour les mules :
// par défaut la ceinture, et aussi l'équipement et les statistiques pour une mule
const collapsedKey = (isMuleSheet: boolean) => (isMuleSheet ? 'd2r.collapsedGroups.mule' : 'd2r.collapsedGroups')
function loadCollapsed(isMuleSheet: boolean): string[] {
  try {
    const saved = JSON.parse(localStorage.getItem(collapsedKey(isMuleSheet)) ?? 'null')
    if (Array.isArray(saved)) return saved.filter((k): k is string => typeof k === 'string')
  } catch {
    // valeur illisible : défaut
  }
  return isMuleSheet ? ['belt', 'equipped', 'stats'] : ['belt']
}
const collapsed = ref(new Set(loadCollapsed(mule.value)))
watch(mule, (m) => (collapsed.value = new Set(loadCollapsed(m))))
/** groupes dépliés pour montrer l'objet demandé, même s'ils sont repliés par défaut (non mémorisé) */
const forcedOpen = ref(new Set<string>())
watch(
  () => props.character.id,
  () => (forcedOpen.value = new Set()),
)
function toggleGroup(key: string) {
  if (forcedOpen.value.has(key)) {
    const forced = new Set(forcedOpen.value)
    forced.delete(key)
    forcedOpen.value = forced
    // groupe replié par défaut et ouvert de force : le clic le replie
    if (collapsed.value.has(key)) return
  }
  const next = new Set(collapsed.value)
  if (!next.delete(key)) next.add(key)
  collapsed.value = next
  localStorage.setItem(collapsedKey(mule.value), JSON.stringify([...next]))
}
/** pendant une recherche, tous les groupes sont dépliés pour montrer les résultats */
const isCollapsed = (key: string) =>
  !filter.value.trim() && collapsed.value.has(key) && !forcedOpen.value.has(key)

/** sélectionne l'objet demandé, déplie son groupe et l'amène à l'écran */
let appliedFocus = 0
function applyFocus() {
  const f = props.focus
  if (!f || f.seq === appliedFocus || loading.value) return
  const r = items.value.find((x) => x.id === f.itemId)
  if (!r) return
  appliedFocus = f.seq
  filter.value = ''
  forcedOpen.value = new Set([...forcedOpen.value, r.location])
  selected.value = r
  void nextTick(() => document.querySelector('.drawer .item.sel')?.scrollIntoView({ block: 'nearest' }))
}
watch(() => props.focus, applyFocus)
watch(items, applyFocus)

const norm = (s: string) =>
  s
    .normalize('NFD')
    .replace(/\p{M}+/gu, '')
    .toLowerCase()

const groups = computed(() => {
  const f = norm(filter.value.trim())
  const map = new Map<string, ItemRecord[]>()
  for (const r of items.value) {
    if (f) {
      const text = norm([r.item.name, r.item.baseName, ...r.item.properties].join(' '))
      if (!f.split(/\s+/).every((t) => text.includes(t))) continue
    }
    const list = map.get(r.location) ?? []
    list.push(r)
    map.set(r.location, list)
  }
  return ORDER.filter((k) => map.has(k)).map((k) => ({ key: k, label: groupLabel(k), items: map.get(k)! }))
})

/** objets des groupes dépliés, dans l'ordre affiché, pour la navigation au clavier */
const navigable = computed(() => groups.value.flatMap((g) => (isCollapsed(g.key) ? [] : g.items)))
const listEl = ref<HTMLElement | null>(null)

/**
 * flèches haut / bas : sélectionne l'objet précédent ou suivant et fait défiler la liste pour qu'il reste visible
 * (sans animation : la répétition de touche doit suivre). La liste « Déplacer vers… » garde ses flèches.
 */
function onKey(e: KeyboardEvent) {
  const list = navigable.value
  if (!list.length || (e.target as HTMLElement).tagName === 'SELECT') return
  const i = selected.value ? list.findIndex((r) => r.id === selected.value!.id) : -1
  if (e.key === 'ArrowDown') selected.value = list[Math.min(list.length - 1, i + 1)]
  else if (e.key === 'ArrowUp') selected.value = list[Math.max(0, i - 1)]
  else return
  e.preventDefault()
  void nextTick(() => listEl.value!.querySelector('.item.sel')!.scrollIntoView({ block: 'nearest' }))
}

/**
 * porteur de l'objet sélectionné : le mercenaire pour ses objets (sans classe ; aucun sans ses statistiques), sinon le
 * personnage avec le jeu d'armes affiché
 */
const wearer = computed<Wearer | undefined>(() => {
  if (selected.value!.location === 'mercenary') {
    const m = mercenaryStats.value
    if (!m) return undefined
    return { level: m.level, strength: m.equipped.strength, dexterity: m.equipped.dexterity, classId: null }
  }
  const set = stats.value!.equipped[weaponSet.value]
  return {
    level: props.character.level,
    strength: set.strength,
    dexterity: set.dexterity,
    classId: props.character.classId,
  }
})

const refs = computed(() => [{ folder: props.character.folder, name: props.character.name }])

async function restore() {
  if (await moveCharacters(refs.value, '')) emit('close')
}
</script>

<template>
  <section class="detail scroll" @keydown="onKey">
    <header>
      <img
        v-if="CLASS_IMAGE[character.classId]"
        class="portrait"
        :src="CLASS_IMAGE[character.classId]"
        :alt="character.className"
        :title="character.className"
        :style="{ borderColor: classColor(character.classId) }"
        draggable="false"
      />
      <div v-else class="portrait abbr" aria-hidden="true" :style="{ color: classColor(character.classId) }">
        {{ CLASS_ABBR[lang][character.classId] ?? '?' }}
      </div>
      <div class="title">
        <h2 :style="{ color: classColor(character.classId) }">{{ character.name }}</h2>
        <div class="sub muted">
          {{ t('detail.levelLine', { cls: character.className, n: character.level }) }}
          <span v-if="character.gameVersionLabel"> · {{ character.gameVersionLabel }}</span>
        </div>
        <div v-if="mule || character.hardcore || character.ladder || character.archived" class="badges">
          <span v-if="mule" class="badge mule">{{ t('mule.badge') }}</span>
          <span v-if="character.hardcore" class="badge hc">{{ t('hardcore') }}</span>
          <span v-if="character.hardcore && character.dead" class="badge dead">{{ t('dead') }}</span>
          <span v-if="character.ladder" class="badge">{{ t('ladder') }}</span>
          <span v-if="character.archived" class="badge archived">{{ t('detail.archived', { folder: character.folder }) }}</span>
        </div>
        <div class="badges gold">
          <span class="badge">{{ t('detail.goldCharacter', { gold: formatNumber(character.gold) }) }}</span>
          <span class="badge">{{ t('detail.goldStash', { gold: formatNumber(character.stashGold) }) }}</span>
        </div>
      </div>
      <button class="ghost close" :title="t('close')" @click="emit('close')">✕</button>
    </header>

    <div class="actions">
      <button v-if="character.archived" class="primary" @click="restore">{{ t('detail.restore') }}</button>
      <MoveMenu :refs="refs" :folders="folders" :label="character.archived ? t('move.to') : t('move.archiveTo')" @moved="emit('close')" />
      <input v-model="filter" type="search" :placeholder="t('detail.filter')" class="filter" />
    </div>

    <p v-if="character.error" class="partial error-text">{{ t('detail.partial', { error: character.error }) }}</p>
    <CarryConflicts :conflicts="carryConflicts" :items="items" />

    <div class="files faint">
      {{ t('detail.files', { files: character.files.join(', '), date: formatDate(character.lastModified) }) }}
    </div>

    <!-- place libre d'une mule : au-dessus des deux colonnes -->
    <FreeSpacePanel
      v-if="mule && !loading"
      class="free-space"
      :items="items"
      :hidden="hiddenCells"
      @highlight="highlight = $event"
    />

    <!-- deux colonnes de haut en bas : layout puis liste à gauche, fiche de l'objet à droite -->
    <div class="body">
      <!-- statistiques repliables, sur toute la largeur au-dessus du layout : une colonne par partie, puis le mercenaire
           s'il y en a un (sinon les trois autres prennent toute la largeur) -->
      <section v-if="stats" class="stats-block">
        <button
          type="button"
          class="group-title"
          :class="{ folded: isCollapsed('stats') }"
          :aria-expanded="!isCollapsed('stats')"
          @click="toggleGroup('stats')"
        >
          <span class="chevron">▾</span>
          {{ t('stats.title') }}
        </button>
        <div v-if="!isCollapsed('stats')" class="stats-columns">
          <div v-for="part in STAT_PARTS" :key="part" class="stats-column">
            <h4 class="stats-subtitle">{{ t(`stats.${part}`) }}</h4>
            <StatsPanel
              :only="part"
              :base="stats.base"
              :equipped="stats.equipped[weaponSet]"
              :sources="stats.equippedSources[weaponSet]"
              :points="{ stat: stats.unusedStatPoints, skill: stats.unusedSkillPoints }"
            />
          </div>
          <div v-if="mercenaryStats" class="stats-column">
            <h4 class="stats-subtitle">{{ t('stats.mercenary', { n: mercenaryStats.level }) }}</h4>
            <StatsPanel
              :base="mercenaryStats.base"
              :equipped="mercenaryStats.equipped"
              :sources="mercenaryStats.equippedSources"
            />
          </div>
        </div>
      </section>
      <div v-if="!loading" class="layout">
        <button
          type="button"
          class="group-title"
          :class="{ folded: isCollapsed('layout') }"
          :aria-expanded="!isCollapsed('layout')"
          @click="toggleGroup('layout')"
        >
          <span class="chevron">▾</span>
          {{ t('layout.title') }}
        </button>
        <CharacterLayout
          v-if="!isCollapsed('layout')"
          :name="character.name"
          :items="items"
          :hidden="hiddenCells"
          :hide-equipment="mule"
          :has-mercenary="character.hasMercenary"
          v-model:weapon-set="weaponSet"
          :highlight="highlight"
          :selected-id="selected?.id"
          @select="selected = $event"
        />
        <!-- barre de la sélection d'objets à déplacer : sous les grilles, et sous le titre si le layout est replié -->
        <MoveSelectionBar />
      </div>
      <div ref="listEl" class="list scroll">
        <div v-if="loading" class="empty">{{ t('loading') }}</div>
        <div v-if="!loading && groups.length === 0" class="empty">{{ t('detail.noItems') }}</div>
        <div v-for="g in groups" :key="g.key" class="group">
          <button
            type="button"
            class="group-title"
            :class="{ folded: isCollapsed(g.key) }"
            :aria-expanded="!isCollapsed(g.key)"
            @click="toggleGroup(g.key)"
          >
            <span class="chevron">▾</span>
            {{ g.label }} <span class="faint">({{ g.items.length }})</span>
          </button>
          <div v-for="r in isCollapsed(g.key) ? [] : g.items" :key="r.id" class="row" :class="{ picked: isPicked(r.id) }">
            <input
              v-if="isPickable(r)"
              type="checkbox"
              class="pick"
              :checked="isPicked(r.id)"
              :aria-label="t('pick.toggle')"
              :title="t('pick.toggle')"
              @click="togglePick(r)"
            />
            <span v-else class="pick" />
            <button class="item" :class="{ sel: selected?.id === r.id }" @click="selected = r">
              <ItemTypeIcon :item="r.item" small />
              <span class="item-text">
                <span :class="qualityClass(r.item.quality, r.item.runeword)"
                  >{{ r.item.name }}{{ ' ' }}<BufferMark :item-id="r.id"
                /></span>
                <span class="faint small">
                  {{ r.item.baseName !== r.item.name ? r.item.baseName : r.item.categoryLabel }}
                  <template v-if="r.location === 'equipped'"> · {{ r.locationLabel.replace(/^[^—]*— /, '') }}</template>
                </span>
              </span>
              <ItemBadges class="item-badges" :item="r.item" />
            </button>
            <BufferToggle :item="r" />
          </div>
        </div>
      </div>
      <div class="preview-column">
        <div class="preview">
          <ItemTooltip v-if="selected" :item="selected.item" :wearer="wearer" />
          <ItemSize v-if="selected" :item="selected.item" />
          <SetPanel v-if="selected" :item="selected.item" :item-id="selected.id" />
          <UniquePanel v-if="selected" :item="selected.item" :item-id="selected.id" />
          <div v-else class="empty faint">{{ t('detail.pick') }}</div>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
/* la fiche défile en entier quand elle dépasse la hauteur de la fenêtre ; conteneur de requête (cqh) : la fiche de
   l'objet, collée en haut, ne dépasse jamais la partie visible */
.detail {
  display: flex;
  flex-direction: column;
  gap: 10px;
  height: 100%;
  min-height: 0;
  padding: 16px 18px;
  container-type: size;
}
header {
  display: flex;
  align-items: flex-start;
  gap: 14px;
}
.portrait {
  width: 76px;
  height: 76px;
  flex: none;
  border-radius: 10px;
  border: 2px solid var(--border-strong);
  object-fit: cover;
  background: #000;
  box-shadow: 0 4px 14px rgba(0, 0, 0, 0.45);
}
.portrait.abbr {
  display: grid;
  place-items: center;
  font-family: Georgia, serif;
  font-size: 26px;
  font-weight: 700;
  background: radial-gradient(circle at 30% 30%, #3a2d20, #19140f);
}
.title {
  flex: 1;
  min-width: 0;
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
/* sous les pastilles d'état, l'écart entre les deux lignes reste celui du gap */
.badges + .badges.gold {
  margin-top: 6px;
}
.actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  align-items: center;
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
.layout,
.free-space {
  flex: none;
}
.body {
  --preview-width: 360px;
  --column-gap: 32px;
  /* toute la hauteur libre de la fiche, jamais moins que son contenu (la liste comptant pour --list-min-height) :
     dans une fenêtre trop basse, c'est la fiche entière qui défile */
  flex: 1 0 auto;
  display: grid;
  /* à gauche, la largeur du layout (au moins 600 px si la place le permet, et jamais plus que la place) ;
     la fiche de l'objet juste à côté, de largeur bornée comme l'aperçu de l'onglet Objets */
  grid-template-columns:
    minmax(min(600px, 100% - var(--preview-width) - var(--column-gap)), max-content)
    var(--preview-width);
  grid-template-rows: auto auto minmax(var(--list-min-height), 1fr);
  justify-content: start;
  column-gap: var(--column-gap);
}
/* statistiques sur toute la largeur de la fiche, au-dessus du layout et de la fiche de l'objet */
.body > .stats-block {
  grid-column: 1 / -1;
  grid-row: 1;
}
.body > .layout {
  grid-column: 1;
  grid-row: 2;
}
.body > .list {
  grid-column: 1;
  grid-row: 3;
}
/* la fiche de l'objet commence au niveau du layout */
.body > .preview-column {
  grid-column: 2;
  grid-row: 2 / -1;
}
/* largeur idéale du layout : chaque colonne de panneaux à sa largeur maximale (cases de 34 px, plus le cadre du
   panneau : max-width de CharacterLayout). Les colonnes ont une flex-basis fixée (le cadre), donc cette largeur ne
   compte que pour max-content ; sans elle, max-content serait la largeur minimale des colonnes (cases de 18 px) */
.layout :deep(.column) {
  width: 100vw;
}
/* barre de sélection sous les grilles (qui finissent déjà par 10 px de marge) : même écart avant la liste */
.layout :deep(.move-selection) {
  margin-bottom: 10px;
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
.chevron {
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
.stats-block {
  margin-bottom: 12px;
  /* sa largeur ne compte pas dans celle des colonnes de la fiche : il prend celle qu'elles lui laissent */
  contain: inline-size;
}
/* colonnes égales côte à côte : les quatre tiennent sur une ligne jusqu'à un bloc de 968 px (4 × 230 + 3 × 16), puis
   passent à la ligne. 230 px : largeur minimale du tableau des résistances en français (226 px, « -110 (-100) ») */
.stats-columns {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
  gap: 12px 16px;
}
.stats-column {
  min-width: 0;
}
/* sous-titre de colonne : comme le titre d'un groupe, plus petit et plus discret */
.stats-subtitle {
  margin: 0 0 4px;
  font-size: 10.5px;
  font-weight: normal;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--faint);
}
@media (max-width: 1200px) {
  .body {
    --preview-width: 300px;
    --column-gap: 20px;
  }
}
</style>
