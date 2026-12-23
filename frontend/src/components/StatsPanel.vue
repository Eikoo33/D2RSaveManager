<script setup lang="ts">
import { computed } from 'vue'
import type { DamageKind, DamageLine, MercenaryStats, SourceLine, StatBreakdown, StatValues } from '../api'
import { formatNumber, formatRange, t } from '../i18n'
import SourcedValue from './SourcedValue.vue'

/**
 * Statistics of a wearer (character or mercenary), in the order of the screen of the game: base (save, without items)
 * and with its items. A value raised by the items is blue, a lowered one red, as in the game; a resistance at its
 * maximum is gold. The resistances, in their own table, show the three difficulties side by side: "with items (base)",
 * words written over their labels.
 * `only` chooses the part shown, one column of the statistics block of the sheet (character or mercenary). The other
 * statistics have no base column, it is always 0.
 */
const props = withDefaults(
  defineProps<{
    base: StatValues
    equipped: StatValues
    /** unspent points, character only */
    points?: { stat: number; skill: number }
    /** part shown: main statistics, resistances or others (speeds, finds, reductions) */
    only: 'main' | 'resistances' | 'others'
    /** detail by source of the values with items, shown by each value (`SourcedValue`) */
    sources?: StatBreakdown
    /** defence of the mercenary, in a table under the main statistics */
    defense?: MercenaryStats['defense']
    /** damage of the mercenary, under its defence; none for a character */
    damage?: DamageLine[]
  }>(),
  { damage: () => [] },
)

/** item of a source to show (its `ItemRecord.id`), clicked in the pinned detail of a value */
const emit = defineEmits<{ pick: [itemId: string] }>()

/** columns of the resistances, in the order of their values: normal, nightmare, hell */
const DIFFICULTIES = ['normal', 'nightmare', 'hell'] as const

/** value without and with items */
type Values = { base: number; equipped: number }
/** value of a resistance cell, with its detail */
type Cell = Values & { sources: SourceLine[] }
type Row = Values & { key: string; label: string; percent?: boolean; remaining?: boolean; sources: SourceLine[] }
/** resistance: its maximum, shown under the label, and its values by difficulty (normal, nightmare, hell) */
type Resistance = { key: string; label: string; max: number; cells: Cell[] }
type Simple = 'strength' | 'dexterity' | 'vitality' | 'energy' | 'stamina' | 'life' | 'mana'
type Bonus =
  | 'attackSpeed'
  | 'castRate'
  | 'hitRecovery'
  | 'runWalk'
  | 'blockRate'
  | 'magicFind'
  | 'goldFind'
  | 'damageReduced'
  | 'damageReducedPercent'
  | 'magicDamageReduced'
type Element = 'fire' | 'cold' | 'lightning' | 'poison'

/** row of a statistic, left out when it has no value (mercenary: no vitality, no energy…) */
const simple = (key: Simple): Row[] => {
  const base = props.base[key]
  const equipped = props.equipped[key]
  return base === null || equipped === null
    ? []
    : [{ key, label: t(`stats.${key}`), base, equipped, sources: props.sources?.[key] ?? [] }]
}
/** unspent points: the items do not change them, a single value is written */
const points = (key: 'statPoints' | 'skillPoints', n: number): Row => ({
  key,
  label: t(`stats.${key}`),
  base: n,
  equipped: n,
  remaining: true,
  sources: [],
})
const resistance = (key: Element): Resistance => ({
  key,
  label: t(`stats.${key}`),
  max: props.equipped.maxResistances[key],
  cells: DIFFICULTIES.map((_, i) => ({
    base: props.base.resistances[key][i],
    equipped: props.equipped.resistances[key][i],
    sources: props.sources?.resistances[key][i] ?? [],
  })),
})
/** speeds, finds and reductions: a row that is 0 with and without items is hidden */
const bonus = (key: Bonus, percent: boolean): Row[] =>
  props.base[key] || props.equipped[key]
    ? [
        {
          key,
          label: t(`stats.${key}`),
          base: props.base[key],
          equipped: props.equipped[key],
          percent,
          sources: props.sources?.[key] ?? [],
        },
      ]
    : []

const head = computed(() => [
  ...simple('strength'),
  ...simple('dexterity'),
  ...simple('vitality'),
  ...simple('energy'),
  ...(props.points ? [points('statPoints', props.points.stat), points('skillPoints', props.points.skill)] : []),
  ...simple('stamina'),
  ...simple('life'),
  ...simple('mana'),
])
/** defence of the mercenary, like a main statistic */
const defense = computed((): Row[] =>
  props.defense
    ? [
        {
          key: 'defense',
          label: t('stats.defense'),
          base: props.defense.base,
          equipped: props.defense.withItems,
          sources: props.defense.sources,
        },
      ]
    : [],
)
const resistances = computed(() => (['fire', 'cold', 'lightning', 'poison'] as const).map(resistance))
const bonuses = computed(() => [
  ...bonus('attackSpeed', true),
  ...bonus('castRate', true),
  ...bonus('hitRecovery', true),
  ...bonus('runWalk', true),
  ...bonus('blockRate', true),
  ...bonus('magicFind', true),
  ...bonus('goldFind', true),
  ...bonus('damageReduced', false),
  ...bonus('damageReducedPercent', true),
  ...bonus('magicDamageReduced', false),
])

/** damage of every type added up, the poison for its total over its duration */
const damageTotal = computed(() =>
  props.damage.reduce((sum, d) => ({ min: sum.min + d.min, max: sum.max + d.max }), { min: 0, max: 0 }),
)
const damageRange = computed(() => formatRange(damageTotal.value.min, damageTotal.value.max))
/** elemental types, in the order that settles a tie (neither the physical damage nor the magic) */
const ELEMENTS: DamageKind[] = ['fire', 'cold', 'lightning', 'poison']
/** colour of the damage row, as in the game: the one of the elemental share with the highest average (the poison for
 *  its total), none without an elemental share */
const damageColor = computed(() => {
  const parts = props.damage.filter((d) => ELEMENTS.includes(d.kind))
  parts.sort((a, b) => b.min + b.max - (a.min + a.max) || ELEMENTS.indexOf(a.kind) - ELEMENTS.indexOf(b.kind))
  return parts.length ? ['damage', parts[0].kind] : []
})

const show = (r: Row, n: number) => (r.percent ? t('stats.percent', { n: formatNumber(n) }) : formatNumber(n))
const change = (r: Values) => ({ raised: r.equipped > r.base, lowered: r.equipped < r.base })
/** resistance at its maximum (the values received are already capped) */
const capped = (r: Resistance, n: number) => ({ capped: n >= r.max })
const maxLabel = (r: Resistance) => t('stats.max', { n: t('stats.percent', { n: formatNumber(r.max) }) })
</script>

<template>
  <table v-if="only === 'main'" class="stats">
    <thead>
      <tr>
        <th />
        <th>{{ t('stats.base') }}</th>
        <th>{{ t('stats.equipped') }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="r in head" :key="r.key">
        <th :colspan="r.remaining ? 2 : undefined">{{ r.label }}</th>
        <td v-if="!r.remaining" class="base">{{ show(r, r.base) }}</td>
        <SourcedValue
          class="equipped"
          :class="[change(r), { remaining: r.remaining && r.equipped }]"
          :lines="r.sources"
          :total="r.equipped"
          :percent="r.percent"
          @pick="emit('pick', $event)"
          >{{ show(r, r.equipped) }}</SourcedValue
        >
      </tr>
    </tbody>
  </table>
  <!-- defence and damage of the mercenary: same columns as the main statistics, without a header -->
  <table v-if="defense.length" class="stats combat">
    <tbody>
      <tr v-for="r in defense" :key="r.key">
        <th>{{ r.label }}</th>
        <td class="base">{{ show(r, r.base) }}</td>
        <SourcedValue
          class="equipped"
          :class="change(r)"
          :lines="r.sources"
          :total="r.equipped"
          enhanced="defense"
          @pick="emit('pick', $event)"
          >{{ show(r, r.equipped) }}</SourcedValue
        >
      </tr>
      <!-- damage: a single row without a base, the value (sum of every type) takes the two columns; its detail shows
           each type in its colour, as in the game -->
      <tr v-if="damage.length">
        <th>{{ t('stats.damage.total') }}</th>
        <SourcedValue colspan="2" :class="damageColor" :damage="damage" :total="damageTotal" enhanced="damage">{{
          damageRange
        }}</SourcedValue>
      </tr>
    </tbody>
  </table>
  <!-- resistances: one column per difficulty, each cell "with items (base)" -->
  <table v-if="only === 'resistances'" class="resistances">
    <thead>
      <tr>
        <th>{{ t('stats.withItemsBase') }}</th>
        <th v-for="d in DIFFICULTIES" :key="d">{{ t(`stats.${d}`) }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="r in resistances" :key="r.key">
        <th>
          <span class="label">{{ r.label }}</span>
          <span class="max faint">{{ maxLabel(r) }}</span>
        </th>
        <SourcedValue
          v-for="(c, i) in r.cells"
          :key="i"
          :lines="c.sources"
          :total="c.equipped"
          @pick="emit('pick', $event)"
        >
          <span class="equipped" :class="[change(c), capped(r, c.equipped)]">{{ formatNumber(c.equipped) }}</span>
          <template #after
            >{{ ' ' }}<span class="base">({{ formatNumber(c.base) }})</span></template
          >
        </SourcedValue>
      </tr>
    </tbody>
  </table>
  <!-- other statistics: their base, always 0, is not shown and they have their own column title, or a dash when none
       has a value -->
  <table v-if="only === 'others' && bonuses.length" class="stats">
    <thead>
      <tr>
        <th />
        <th>{{ t('stats.equipped') }}</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="r in bonuses" :key="r.key">
        <th>{{ r.label }}</th>
        <SourcedValue
          class="equipped"
          :class="change(r)"
          :lines="r.sources"
          :total="r.equipped"
          :percent="r.percent"
          @pick="emit('pick', $event)"
          >{{ show(r, r.equipped) }}</SourcedValue
        >
      </tr>
    </tbody>
  </table>
  <p v-else-if="only === 'others'" class="none faint">—</p>
</template>

<style scoped>
table {
  width: 100%;
  border-collapse: collapse;
  font-size: 12.5px;
  font-variant-numeric: tabular-nums;
}
/* fixed widths: the columns "Base" and "With items" line up from one table of statistics to the other */
.stats {
  table-layout: fixed;
}
.stats tr > :not(:first-child) {
  width: 27%;
}
.resistances {
  margin: 6px 0;
}
th,
td {
  padding: 2px 4px;
  font-weight: normal;
}
tbody th {
  text-align: left;
}
thead th {
  font-size: 11px;
  color: var(--muted);
  text-align: right;
}
thead th:first-child {
  text-align: left;
}
td {
  text-align: right;
  white-space: nowrap;
}
/* narrow column (about 227 px in French): maximum under the label, smaller base in brackets, padding of 2 px */
.resistances tbody th {
  line-height: 1.2;
}
.resistances .max {
  display: block;
  font-size: 11px;
}
.resistances th,
.resistances td {
  padding: 2px;
}
.resistances td .base {
  font-size: 11px;
}
.none {
  margin: 2px 4px;
}
.base {
  color: var(--muted);
}
/* value raised by the items: blue, like the raised statistics on the screen of the game; lowered: red */
.raised {
  color: var(--blue);
}
.lowered {
  color: var(--red);
}
/* resistance at its maximum: gold, over the blue; points to spend: gold too */
.capped,
.remaining {
  color: var(--gold);
  font-weight: 600;
}
</style>
