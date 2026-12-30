<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useTemplateRef, watch } from 'vue'
import type { CollectionEntry, CollectionGroup, CollectionView } from '../../api'
import { useCollapsedGroups } from '../../collapsedGroups'
import { collectionPercentText } from '../../collection'
import {
  filterByName,
  filterGroups,
  findFound,
  findMissing,
  groupCount,
  parentPaths,
  type WallFilter,
} from '../../collectionWall'
import { useFloatingCards } from '../../floatingCards'
import { formatNumber, t } from '../../i18n'
import CollectionEntryDetail from './CollectionEntryDetail.vue'
import CollectionReferenceCard from './CollectionReferenceCard.vue'
import CollectionTile from './CollectionTile.vue'
import ButtonIcon from '../common/ButtonIcon.vue'
import LegendRow from '../common/LegendRow.vue'
import NotOwnedMark from './NotOwnedMark.vue'
import ViewSelector from '../common/ViewSelector.vue'

/**
 * Wall of the started collection: the tree of `view.categories` rendered as the backend gives it, at any depth (a title
 * per group, its counts and its percentage, then its tiles), a filter, a search by name, a legend of the tiles. A click
 * on a found entry, or on a missing unique or set item, opens its card, which floats beside its tile and scrolls with
 * it, several at once when they are pinned (`useFloatingCards`). The folded groups are remembered in the browser
 * (`d2r.collapsedGroups.collection`, by path of keys).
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

/** looks of a tile explained by the legend, in its order */
const LEGEND = ['owned', 'notOwned', 'missing', 'novelty'] as const

/** text searched in the names of the entries; every group is unfolded meanwhile */
const search = ref('')
const searching = () => search.value.trim() !== ''

const { isCollapsed, toggle, setCollapsed, forceOpen } = useCollapsedGroups(
  () => 'd2r.collapsedGroups.collection',
  () => [],
  searching,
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
 * group; the text shown, which names what it counts under a filter, the `title` of the title, which always names it
 * (hover, screen reader), and whether every entry of the group is found
 */
const count = (g: CollectionGroup) => {
  const { kind, count } = groupCount(g, filter.value)
  const percent = collectionPercentText(count, g.total)
  const params = { count: formatNumber(count), total: formatNumber(g.total), percent }
  const title = t(`collection.wall.countTitle.${kind}`, params)
  return {
    text: filter.value === 'all' ? t('collection.wall.count', params) : title,
    title,
    complete: kind === 'found' && count === g.total,
  }
}

/** a row of the wall: a group, its depth and its path of keys (`uniques/weapons/elite`), unique in the tree */
interface Row {
  group: CollectionGroup
  depth: number
  path: string
  collapsed: boolean
  /** count of the title, according to the filter */
  count: { text: string; title: string; complete: boolean }
}

/** the tree reduced to what the filter and the search keep */
const kept = computed(() => filterByName(filterGroups(props.view.categories, filter.value), search.value))

/**
 * groups kept by the filter and the search, flat in the order of the tree; the descendants of a folded group are not in
 * it
 */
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
  walk(kept.value, 0, '')
  return out
})

/** part of the wall that scrolls: its tiles, and the cards over them */
const body = useTemplateRef<HTMLElement>('body')
/** tile of an entry that opens a card, by its key; none when its group is folded or the filter hides it */
const tileOf = (key: string) =>
  [...body.value!.querySelectorAll<HTMLElement>('button.tile')].find((tile) => tile.dataset.key === key)

/** what a card shows: a found entry, or a missing one with its reference, told apart by its key */
interface Shown {
  id: string
  entry: CollectionEntry
}
const { cards, front, open, refresh, follow, bind } = useFloatingCards<Shown>({
  origin: () => body.value!,
  opener: tileOf,
  // a card is always opened by its tile
  anchor: (tile) => tile!,
  // a last find opens a card too, from its own window (`showEntry`)
  keep: 'button.tile, .last-finds .name',
})
const openCard = (entry: CollectionEntry) => open({ id: entry.key, entry })
// each card shows its entry as the view read again gives it, or closes when it is no longer found there, or no longer
// missing for the card of a missing one
watch(
  () => props.view,
  ({ categories }) =>
    refresh(({ id, entry }) => {
      const again = (entry.state === 'missing' ? findMissing : findFound)(categories, id)
      return again ? { id, entry: again } : undefined
    }),
)

// the tiles move when the wall changes its width, or shows other rows
const resizes = new ResizeObserver(follow)
onMounted(() => resizes.observe(body.value!))
onBeforeUnmount(() => resizes.disconnect())
watch(rows, follow, { flush: 'post' })

/** every entry again: no filter nor search */
function showAll() {
  filter.value = 'all'
  search.value = ''
}

/**
 * Shows a found entry: unfolds its groups (not remembered), brings its tile into view and opens its card. The filter
 * and the search go away when they hide it.
 */
async function showEntry(key: string) {
  if (!findFound(kept.value, key)) showAll()
  for (const path of parentPaths(props.view.categories, key)) forceOpen(path)
  await nextTick()
  const tile = tileOf(key)!
  tile.scrollIntoView({ block: 'center' })
  // the card takes the focus from its tile
  tile.focus({ preventScroll: true })
  openCard(findFound(props.view.categories, key)!)
}

/**
 * Shows a category: brings its title to the top of the wall and gives it the focus, without unfolding it. The filter
 * and the search go away when they hide it.
 */
async function showCategory(key: string) {
  if (!kept.value.some((g) => g.key === key)) showAll()
  await nextTick()
  const section = [...body.value!.querySelectorAll<HTMLElement>('.group')].find((el) => el.dataset.path === key)!
  section.scrollIntoView({ block: 'start' })
  section.querySelector<HTMLElement>('.fold')!.focus({ preventScroll: true })
}

defineExpose({ showEntry, showCategory })
</script>

<template>
  <div class="wall">
    <div class="bar">
      <ViewSelector
        v-model="filter"
        class="filter"
        :label="t('collection.wall.filterLabel')"
        show-label
        :options="filters"
      />
      <label class="form-field search">
        <span class="field-label">{{ t('collection.wall.search') }}</span>
        <input v-model="search" type="search" :placeholder="t('collection.wall.searchPlaceholder')" />
      </label>
      <div class="fold-all">
        <button
          type="button"
          class="small"
          :disabled="!allPaths.some(isCollapsed)"
          @click="setCollapsed([])"
        >
          <ButtonIcon name="unfold" />
          {{ t('collection.wall.expandAll') }}
        </button>
        <button
          type="button"
          class="small"
          :disabled="searching() || allPaths.every(isCollapsed)"
          @click="setCollapsed(allPaths)"
        >
          <ButtonIcon name="fold" />
          {{ t('collection.wall.collapseAll') }}
        </button>
      </div>
    </div>
    <LegendRow class="legend">
      <span v-for="look in LEGEND" :key="look">
        <span class="sample" :class="look" aria-hidden="true"><NotOwnedMark v-if="look === 'notOwned'" /></span>
        {{ t(`collection.wall.legend.${look}`) }}
      </span>
    </LegendRow>
    <div ref="body" class="body">
      <p v-if="rows.length === 0" class="empty muted">{{ t('collection.wall.empty') }}</p>
      <section
        v-for="r in rows"
        :key="r.path"
        class="group"
        :class="`depth-${Math.min(r.depth, 3)}`"
        :data-path="r.path"
      >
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
            {{ ' ' }}<span class="count" :class="{ complete: r.count.complete }">{{ r.count.text }}</span>
          </button>
        </component>
        <div v-if="!r.collapsed && r.group.entries.length > 0" class="tiles">
          <CollectionTile
            v-for="e in r.group.entries"
            :key="e.key"
            :entry="e"
            :data-key="e.key"
            :shown="e.key === front?.item.id"
            @open="openCard(e)"
          />
        </div>
      </section>
      <template v-for="card in cards" :key="card.item.id">
        <CollectionReferenceCard
          v-if="card.item.entry.state === 'missing'"
          class="card"
          :entry="card.item.entry"
          v-bind="bind(card)"
        />
        <CollectionEntryDetail
          v-else
          class="card"
          :entry="card.item.entry"
          :origin-labels="view.originLabels"
          v-bind="bind(card)"
        />
      </template>
    </div>
  </div>
</template>

<style scoped>
/* the bar and the legend stay, the tiles scroll under them */
.wall {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
  padding: 12px 12px 0;
}
/* it places the cards of the entries, which scroll with the tiles */
.body {
  position: relative;
  flex: 1;
  min-height: 0;
  overflow: auto;
  padding: 2px 0 14px;
}
/* over the tiles, beside its own; its place and its order are computed (floatingCards.ts) */
.card {
  position: absolute;
  width: 292px;
}
@media (max-width: 1300px) {
  .card {
    width: 272px;
  }
}
.empty {
  margin: 8px 0;
}
/* one vertical rule per level above the group, under the chevron of the title of that level. The groups touch each
   other, so that a rule goes on from one to the next */
.group {
  --level: 0;
  --step: 16px;
  padding: 10px 0 0 calc(var(--level) * var(--step));
  background: repeating-linear-gradient(90deg, var(--border) 0 1px, transparent 1px var(--step)) 11px 0 /
    calc(var(--level) * var(--step)) 100% no-repeat;
}
.group.depth-1 {
  --level: 1;
}
.group.depth-2 {
  --level: 2;
}
.group.depth-3 {
  --level: 3;
}
.group-head {
  margin: 0;
  font-size: 14px;
  font-weight: 600;
}
.depth-0 > .group-head {
  font-size: 16px;
  letter-spacing: 0.02em;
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
.count.complete {
  color: var(--ok);
}
.tiles {
  display: flex;
  flex-wrap: wrap;
  /* 10 px between the rows: the "New" badge sticks out 7 px above its tile */
  gap: 10px 6px;
  /* under the chevron of the title, which has 4 px of padding */
  margin: 0;
  padding: 6px 0 4px 4px;
}
/* one line: the filter, the search, then the buttons "unfold all" and "fold all" at the right edge */
.bar {
  display: flex;
  flex-wrap: wrap;
  align-items: end;
  gap: 8px 14px;
}
.search input {
  width: 170px;
  height: 31px;
}
.fold-all {
  display: inline-flex;
  gap: 6px;
  margin-left: auto;
}
.fold-all button {
  height: 31px;
  white-space: nowrap;
}
.legend {
  margin-top: 10px;
}
/* small square with the look of a tile of this state */
.sample {
  display: grid;
  place-items: center;
  width: 16px;
  height: 16px;
  border: 1px solid var(--border-strong);
  background: var(--well);
}
.sample.owned {
  border-color: var(--gold-dim);
  background: var(--gold-deep);
}
.sample.notOwned {
  border-style: dashed;
}
.sample.missing {
  border-color: var(--border);
  background: var(--panel-2);
}
.sample.novelty {
  border-color: var(--gold);
}
</style>
