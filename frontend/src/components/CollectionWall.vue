<script setup lang="ts">
import { computed, nextTick, ref, useTemplateRef } from 'vue'
import type { CollectionEntry, CollectionGroup, CollectionView } from '../api'
import { useCollapsedGroups } from '../collapsedGroups'
import { collectionPercentText } from '../collection'
import { filterGroups, findFound, groupCount, type WallFilter } from '../collectionWall'
import { formatNumber, t } from '../i18n'
import CollectionEntryDetail from './CollectionEntryDetail.vue'
import CollectionTile from './CollectionTile.vue'
import ViewSelector from './ViewSelector.vue'

/**
 * Wall of the started collection: the tree of `view.categories` rendered as the backend gives it, at any depth (a title
 * per group, its counts and its percentage, then its tiles), a filter, and the detail of the opened found entry, in a
 * column on the right. The folded groups are remembered in the browser (`d2r.collapsedGroups.collection`, by path of
 * keys).
 */
const props = defineProps<{ view: CollectionView }>()

const filter = ref<WallFilter>('all')
/** the filters, each with the number of entries it shows in the whole collection */
const filters = computed(() => {
  const { found, total, categories } = props.view
  const notOwned = categories.reduce((sum, g) => sum + groupCount(g, 'notOwned').count, 0)
  const counts: [WallFilter, number][] = [
    ['all', total],
    ['missing', total - found],
    ['found', found],
    ['notOwned', notOwned],
  ]
  return counts.map(([value, count]) => ({ value, count, label: t(`collection.wall.filter.${value}`) }))
})

const { isCollapsed, toggle, setCollapsed } = useCollapsedGroups(
  () => 'd2r.collapsedGroups.collection',
  () => [],
  () => false,
)

/** path of keys of a group (`uniques/weapons/elite`), unique in the tree */
const pathOf = (parent: string, group: CollectionGroup) => (parent ? `${parent}/${group.key}` : group.key)

/** paths of keys of all the groups of the tree received, at any depth, whatever the filter */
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
 * count in the title of a group: what the filter shows (found, missing or no longer owned) out of the total of the
 * group; the text shown, without the word, and the `title` of the title, which names it (hover, screen reader)
 */
const count = (g: CollectionGroup) => {
  const { kind, count } = groupCount(g, filter.value)
  const percent = collectionPercentText(count, g.total)
  const params = { count: formatNumber(count), total: formatNumber(g.total), percent }
  return { text: t('collection.wall.count', params), title: t(`collection.wall.countTitle.${kind}`, params) }
}

/** a row of the wall: a group, its depth and its path of keys (`uniques/weapons/elite`), unique in the tree */
interface Row {
  group: CollectionGroup
  depth: number
  path: string
  collapsed: boolean
  /** count of the title, according to the filter */
  count: { text: string; title: string }
}

/** groups kept by the filter, flat in the order of the tree; the descendants of a folded group are not in it */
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

/** found entry whose detail is open, looked up in each view read again; closed if it is no longer found there */
const shownKey = ref<string | null>(null)
const shown = computed(() => (shownKey.value === null ? null : findFound(props.view.categories, shownKey.value)))
/** tile that opened the detail: it takes the focus back on closing */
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
      <ViewSelector
        v-model="filter"
        class="filter"
        :label="t('collection.wall.filterLabel')"
        show-label
        :options="filters"
      />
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
/* the open detail takes a column on the right, stuck at the top while the wall scrolls */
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
  /* height of the scrolled part of the window, under the header and the title strip */
  max-height: calc(var(--screen-height) - 170px);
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
  font-family: var(--display);
  font-weight: 600;
  font-size: 16px;
  color: var(--gold);
}
.depth-2 > .group-head {
  font-size: 13px;
}
/* level (Normal, Exceptional, Elite): subordinate to its type */
.depth-3 > .group-head {
  font-size: 12px;
  color: var(--muted);
}
/* foldable header: without a frame, like a group banner of the Items tab */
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
  font-family: var(--body);
  font-size: 12px;
  font-weight: normal;
  color: var(--muted);
}
.tiles {
  display: flex;
  flex-wrap: wrap;
  /* 10 px between the rows: the "New" badge sticks out 7 px above its tile */
  gap: 10px 6px;
  margin: 6px 0 4px 22px;
}
/* row of the filter, followed by the two icons "unfold all" and "fold all", in line with its buttons */
.bar {
  display: flex;
  flex-wrap: wrap;
  align-items: end;
  gap: 8px 16px;
}
.fold-all {
  display: inline-flex;
  align-items: center;
  height: 31px;
  gap: 2px;
}
/* same stroke as the chevron of the group titles, in the colour of the button (muted, lighter on hover) */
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
