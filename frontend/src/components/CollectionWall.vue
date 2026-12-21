<script setup lang="ts">
import { computed, nextTick, ref, useTemplateRef } from 'vue'
import type { CollectionEntry, CollectionGroup, CollectionView } from '../api'
import { useCollapsedGroups } from '../collapsedGroups'
import { collectionPercentText } from '../collection'
import { filterGroups, findFound, groupCount, type WallFilter } from '../collectionWall'
import { formatNumber, t } from '../i18n'
import CollectionEntryDetail from './CollectionEntryDetail.vue'
import CollectionTile from './CollectionTile.vue'

/**
 * Mur de la collection commencée : l'arbre de `view.categories` rendu tel que le backend le donne, à toute profondeur
 * (un titre par groupe, ses nombres et son pourcentage, puis ses tuiles), un filtre, et le détail de l'entrée trouvée
 * ouverte, dans une colonne à droite. Les groupes repliés sont mémorisés dans le navigateur
 * (`d2r.collapsedGroups.collection`, par chemin de clés).
 */
const props = defineProps<{ view: CollectionView }>()

const FILTERS: WallFilter[] = ['all', 'missing', 'found', 'notOwned']
const filter = ref<WallFilter>('all')

const { isCollapsed, toggle, setCollapsed } = useCollapsedGroups(
  () => 'd2r.collapsedGroups.collection',
  () => [],
  () => false,
)

/** chemin de clés d'un groupe (`uniques/weapons/elite`), unique dans l'arbre */
const pathOf = (parent: string, group: CollectionGroup) => (parent ? `${parent}/${group.key}` : group.key)

/** chemins de clés de tous les groupes de l'arbre reçu, à toute profondeur, quel que soit le filtre */
const allPaths = computed(() => {
  const out: string[] = []
  const walk = (groups: CollectionGroup[], parent: string) => {
    for (const group of groups) {
      const path = pathOf(parent, group)
      out.push(path)
      walk(group.groups, path)
    }
  }
  walk(props.view.categories, '')
  return out
})

/**
 * nombre du titre d'un groupe : ce que montre le filtre (trouvés, manquants ou plus possédés) sur le total du groupe ;
 * le texte affiché, sans le mot, et le `title` du titre, qui le nomme (survol, lecteur d'écran)
 */
const count = (g: CollectionGroup) => {
  const { kind, count } = groupCount(g, filter.value)
  const percent = collectionPercentText(count, g.total)
  const params = { count: formatNumber(count), total: formatNumber(g.total), percent }
  return { text: t('collection.wall.count', params), title: t(`collection.wall.countTitle.${kind}`, params) }
}

/** une ligne du mur : un groupe, sa profondeur et son chemin de clés (`uniques/weapons/elite`), unique dans l'arbre */
interface Row {
  group: CollectionGroup
  depth: number
  path: string
  collapsed: boolean
  /** nombre du titre, selon le filtre */
  count: { text: string; title: string }
}

/** groupes gardés par le filtre, à plat dans l'ordre de l'arbre ; les descendants d'un groupe replié n'y sont pas */
const rows = computed(() => {
  const out: Row[] = []
  const walk = (groups: CollectionGroup[], depth: number, parent: string) => {
    for (const group of groups) {
      const path = pathOf(parent, group)
      const collapsed = isCollapsed(path)
      out.push({ group, depth, path, collapsed, count: count(group) })
      if (!collapsed) walk(group.groups, depth + 1, path)
    }
  }
  walk(filterGroups(props.view.categories, filter.value), 0, '')
  return out
})

/** entrée trouvée dont le détail est ouvert, retrouvée dans chaque vue relue ; fermé si elle n'y est plus trouvée */
const shownKey = ref<string | null>(null)
const shown = computed(() => (shownKey.value === null ? null : findFound(props.view.categories, shownKey.value)))
/** tuile qui a ouvert le détail : elle reprend le focus à la fermeture */
let opener: HTMLElement | null = null
const detail = useTemplateRef<InstanceType<typeof CollectionEntryDetail>>('detail')

async function open(entry: CollectionEntry, tile: HTMLElement) {
  shownKey.value = entry.key
  opener = tile
  await nextTick()
  const panel: HTMLElement = detail.value!.$el
  panel.focus()
}

async function close() {
  if (!shown.value) return
  shownKey.value = null
  await nextTick()
  opener!.focus()
}
</script>

<template>
  <div class="wall" @keydown.esc="close">
    <div class="bar">
      <div class="filter seg" role="group" :aria-label="t('collection.wall.filterLabel')">
        <button
          v-for="f in FILTERS"
          :key="f"
          type="button"
          class="small"
          :class="{ on: filter === f }"
          :aria-pressed="filter === f"
          @click="filter = f"
        >
          {{ t(`collection.wall.filter.${f}`) }}
        </button>
      </div>
      <div class="fold-all">
        <button
          type="button"
          class="ghost small"
          :title="t('collection.wall.expandAll')"
          :aria-label="t('collection.wall.expandAll')"
          :disabled="!allPaths.some(isCollapsed)"
          @click="setCollapsed([])"
        >
          <svg class="fold-icon" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M7 6 l5 5 5 -5 M7 13 l5 5 5 -5" />
          </svg>
        </button>
        <button
          type="button"
          class="ghost small"
          :title="t('collection.wall.collapseAll')"
          :aria-label="t('collection.wall.collapseAll')"
          :disabled="allPaths.every(isCollapsed)"
          @click="setCollapsed(allPaths)"
        >
          <svg class="fold-icon" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M7 18 l5 -5 5 5 M7 11 l5 -5 5 5" />
          </svg>
        </button>
      </div>
    </div>
    <div class="body" :class="{ open: shown }">
      <div class="groups">
        <p v-if="rows.length === 0" class="empty muted">{{ t('collection.wall.empty') }}</p>
        <section v-for="r in rows" :key="r.path" class="group" :class="`depth-${Math.min(r.depth, 3)}`">
          <component :is="`h${Math.min(r.depth + 3, 6)}`" class="group-head">
            <button
              type="button"
              class="fold"
              :title="r.count.title"
              :aria-expanded="!r.collapsed"
              @click="toggle(r.path)"
            >
              <svg class="chevron" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9 l6 6 6 -6" /></svg>
              <span class="label">{{ r.group.label }}</span>
              {{ ' ' }}<span class="count">{{ r.count.text }}</span>
            </button>
          </component>
          <div v-if="!r.collapsed && r.group.entries.length > 0" class="tiles">
            <CollectionTile
              v-for="e in r.group.entries"
              :key="e.key"
              :entry="e"
              :shown="e.key === shown?.key"
              @open="open(e, $event)"
            />
          </div>
        </section>
      </div>
      <aside v-if="shown" class="side">
        <CollectionEntryDetail ref="detail" :entry="shown" :origin-labels="view.originLabels" @close="close" />
      </aside>
    </div>
  </div>
</template>

<style scoped>
.wall {
  margin-top: 16px;
}
/* filtre : contrôle segmenté, comme celui de l'emplacement de l'onglet Objets */
.seg {
  display: inline-flex;
}
.seg button {
  border-radius: 0;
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
/* le détail ouvert prend une colonne à droite, collée en haut pendant que le mur défile */
.body {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 16px;
  align-items: start;
  margin-top: 12px;
}
.body.open {
  grid-template-columns: minmax(0, 1fr) 300px;
}
.side {
  position: sticky;
  top: 12px;
  max-height: calc(100vh - 140px);
  overflow-y: auto;
}
.empty {
  margin: 8px 0;
}
.group {
  margin-top: 10px;
}
.group.depth-1 {
  margin-left: 12px;
}
.group.depth-2 {
  margin-left: 24px;
}
.group.depth-3 {
  margin-left: 36px;
}
.group-head {
  margin: 0;
  font-size: 14px;
  font-weight: 600;
}
.depth-0 > .group-head {
  font-family: Georgia, serif;
  font-size: 16px;
  color: var(--gold);
}
.depth-2 > .group-head {
  font-size: 13px;
}
/* niveau (Normal, Exceptionnel, Élite) : subordonné à son type */
.depth-3 > .group-head {
  font-size: 12px;
  color: var(--muted);
}
/* en-tête repliable : sans cadre, comme une bannière de groupe de l'onglet Objets */
.fold {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 2px 4px;
  border: none;
  background: none;
  color: inherit;
  font: inherit;
}
.fold:hover:not(:disabled) {
  background: none;
}
.fold:hover .label {
  color: var(--gold);
}
.chevron {
  width: 14px;
  height: 14px;
  fill: none;
  stroke: var(--faint);
  stroke-width: 2.5;
  stroke-linecap: round;
  stroke-linejoin: round;
  transition: transform 0.15s;
}
.fold[aria-expanded='false'] .chevron {
  transform: rotate(-90deg);
}
.count {
  font-family: system-ui, sans-serif;
  font-size: 12px;
  font-weight: normal;
  color: var(--muted);
}
.tiles {
  display: flex;
  flex-wrap: wrap;
  /* 10 px entre les rangées : la pastille « Nouveau » dépasse de 7 px en haut de sa tuile */
  gap: 10px 6px;
  margin: 6px 0 4px 22px;
}
/* ligne du filtre, suivi des deux icônes « tout déplier » et « tout replier » */
.bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 16px;
}
.fold-all {
  display: inline-flex;
  align-items: center;
  gap: 2px;
}
/* même trait que le chevron des titres de groupe, dans la couleur du bouton (atténuée, plus claire au survol) */
.fold-all button {
  display: inline-flex;
  padding: 3px 5px;
}
.fold-icon {
  width: 16px;
  height: 16px;
  fill: none;
  stroke: currentColor;
  stroke-width: 2.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
