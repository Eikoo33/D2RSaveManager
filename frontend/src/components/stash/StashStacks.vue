<script setup lang="ts">
import { computed } from 'vue'
import type { ItemRecord } from '../../api'
import { formatNumber, t, tCount } from '../../i18n'
import { itemIcon } from '../../itemIcons'
import { itemFilter } from '../../itemMatch'
import { qualityClass } from '../../store'

/**
 * Runes, Gems or Materials tab of the sheet of a shared stash: the filter, shared with the other tabs, then the stacks
 * in the order of the game, by sub-category, each with its quantity. A stack cannot be selected nor moved.
 */
const props = defineProps<{
  /** stacks of the tab */
  items: ItemRecord[]
  /** the stash is being read for the first time */
  loading: boolean
}>()
const filter = defineModel<string>('filter', { required: true })

// order of the game: runes r01 (El) → r33 (Zod); gems by type then quality (chipped → perfect)
const GEM_TYPES = ['v', 'y', 'b', 'g', 'r', 'w']
const GEM_GRADES = ['c', 'f', 's', 'l', 'p']
const SKULLS = ['skc', 'skf', 'sku', 'skl', 'skz']
// materials, in display order, by sub-category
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
/** order of the sub-categories: gems by type, then families of materials */
const SUBGROUP_ORDER = [...Object.values(GEM_TYPE_KEYS), 'skull', ...Object.keys(MATERIALS), 'other']

function stackOrder(code: string): number {
  if (/^r\d\d$/.test(code)) return Number(code.slice(1))
  if (SKULLS.includes(code)) return 700 + SKULLS.indexOf(code)
  if (code === 'gzv') return 100 + 3 // flawless amethyst
  if (/^g[cfslp][vybgrw]$/.test(code)) return 100 * (GEM_TYPES.indexOf(code[2]) + 1) + GEM_GRADES.indexOf(code[1])
  const m = MATERIAL_ORDER.indexOf(code)
  return m >= 0 ? 1000 + m : 10000
}

/** sub-category of a stack (null for the runes, shown without a sub-category) */
function subgroupOf(code: string): string | null {
  if (/^r\d\d$/.test(code)) return null
  if (SKULLS.includes(code)) return 'skull'
  if (code === 'gzv') return 'amethyst'
  const gem = /^g[cfslp]([vybgrw])$/.exec(code)
  if (gem) return GEM_TYPE_KEYS[gem[1]]
  return Object.keys(MATERIALS).find((k) => MATERIALS[k].includes(code)) ?? 'other'
}

interface Subgroup {
  key: string
  label: string
  total: number
  items: ItemRecord[]
}

function subgroups(list: ItemRecord[]): Subgroup[] {
  const map = new Map<string, ItemRecord[]>()
  for (const r of list) {
    const key = subgroupOf(r.item.code) ?? ''
    map.set(key, [...(map.get(key) ?? []), r])
  }
  return [...map.entries()]
    .sort(([a], [b]) => SUBGROUP_ORDER.indexOf(a) - SUBGROUP_ORDER.indexOf(b))
    .map(([key, items]) => ({
      key,
      label: key ? t(`stash.sub.${key}` as Parameters<typeof t>[0]) : '',
      total: total(items),
      items,
    }))
}

const total = (list: ItemRecord[]) => list.reduce((sum, r) => sum + r.item.quantity!, 0)
/** stacks that match the filter, in the order of the game */
const found = computed(() =>
  props.items
    .filter(itemFilter(filter.value))
    .sort((a, b) => stackOrder(a.item.code) - stackOrder(b.item.code) || a.item.name.localeCompare(b.item.name)),
)
</script>

<template>
  <div class="filtered-list" role="tabpanel">
    <div class="actions">
      <input v-model="filter" type="search" :placeholder="t('detail.filter')" class="filter" />
      <p v-if="found.length" class="help-line total">
        {{ tCount('stash.stackSummary', found.length, { types: found.length, total: formatNumber(total(found)) }) }}
      </p>
    </div>
    <div class="list scroll">
      <div v-if="!found.length" class="empty">{{ loading ? t('loading') : t('detail.noItems') }}</div>
      <div v-for="sg in subgroups(found)" :key="sg.key" class="subgroup">
        <div v-if="sg.label" class="subgroup-title">
          {{ sg.label }} <span class="faint">({{ formatNumber(sg.total) }})</span>
        </div>
        <div class="stacks">
          <div v-for="r in sg.items" :key="r.id" class="stack" :title="r.item.name">
            <img v-if="itemIcon(r.item.code)" class="stack-icon" :src="itemIcon(r.item.code)" alt="" />
            <span :class="qualityClass(r.item.quality, r.item.runeword, r.item.category)" class="stack-name">
              {{ r.item.name }}
            </span>
            <span class="qty">×{{ formatNumber(r.item.quantity!) }}</span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.filtered-list {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 10px;
  min-height: 0;
}
.actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  align-items: center;
}
.filter {
  flex: 0 1 220px;
  min-width: 160px;
}
/* it takes the height left under the filter and scrolls alone (.body.own-scroll of StashDetail). 12 px on the right:
   the scroll bar does not touch the stacks */
.list {
  flex: 1 1 0;
  min-height: 0;
  padding-right: 12px;
}
.subgroup {
  margin-bottom: 10px;
}
.subgroup-title {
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
</style>
