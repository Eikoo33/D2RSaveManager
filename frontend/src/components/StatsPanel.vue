<script setup lang="ts">
import { computed } from 'vue'
import type { DamageKind, DamageLine, DetailedValue, SourceLine, StatBreakdown, StatValues } from '../api'
import { formatNumber, formatRange, t } from '../i18n'
import SourcedValue from './SourcedValue.vue'

/**
 * Statistics of a wearer (character or mercenary), in the order of the screen of the game: base (save, without items)
 * and with its items. A value raised by the items is blue, a lowered one red, as in the game; a resistance at its
 * maximum is gold. The resistances, in their own table, show the three difficulties side by side: "with items (base)",
 * words written over their labels.
 * `only` chooses the part shown, one column of the statistics block of the sheet (character or mercenary).
 */
const props = withDefaults(
  defineProps<{
    base: StatValues
    equipped: StatValues
    /** unspent points, character only */
    points?: { stat: number; skill: number }
    /** part shown: main statistics or resistances */
    only: 'main' | 'resistances'
    /** detail by source of the values with items, shown by each value (`SourcedValue`) */
    sources?: StatBreakdown
    /** defence and attack rating, in a table under the main statistics */
    defense?: DetailedValue
    attackRating?: DetailedValue
    /** damage, under them; null: not computed (a weapon in each hand) */
    damage?: DamageLine[] | null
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
type Row = Values & { key: string; label: string; remaining?: boolean; sources: SourceLine[] }
type CombatRow = Row & { key: 'defense' | 'attackRating' }
/** resistance: its maximum, shown under the label, and its values by difficulty (normal, nightmare, hell) */
type Resistance = { key: string; label: string; max: number; cells: Cell[] }
type Simple = 'strength' | 'dexterity' | 'vitality' | 'energy' | 'stamina' | 'life' | 'mana'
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
/** row of the defence or of the attack rating, like a main statistic; none without its value */
const combatRow = (key: CombatRow['key'], v?: DetailedValue): CombatRow[] =>
  v ? [{ key, label: t(`stats.${key}`), base: v.base, equipped: v.withItems, sources: v.sources }] : []
const combat = computed(() => [
  ...combatRow('defense', props.defense),
  ...combatRow('attackRating', props.attackRating),
])
const resistances = computed(() => (['fire', 'cold', 'lightning', 'poison'] as const).map(resistance))
/** damage by type; none when it is not computed */
const damageLines = computed(() => props.damage ?? [])
/** damage of every type added up, the poison for its total over its duration */
const damageTotal = computed(() =>
  damageLines.value.reduce((sum, d) => ({ min: sum.min + d.min, max: sum.max + d.max }), { min: 0, max: 0 }),
)
const damageRange = computed(() => formatRange(damageTotal.value.min, damageTotal.value.max))
/** elemental types, in the order that settles a tie (neither the physical damage nor the magic) */
const ELEMENTS: DamageKind[] = ['fire', 'cold', 'lightning', 'poison']
/** colour of the damage row, as in the game: the one of the elemental share with the highest average (the poison for
 *  its total), none without an elemental share */
const damageColor = computed(() => {
  const parts = damageLines.value.filter((d) => ELEMENTS.includes(d.kind))
  parts.sort((a, b) => b.min + b.max - (a.min + a.max) || ELEMENTS.indexOf(a.kind) - ELEMENTS.indexOf(b.kind))
  return parts.length ? ['damage', parts[0].kind] : []
})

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
        <td v-if="!r.remaining" class="base">{{ formatNumber(r.base) }}</td>
        <SourcedValue
          class="equipped"
          :class="[change(r), { remaining: r.remaining && r.equipped }]"
          :lines="r.sources"
          :total="r.equipped"
          @pick="emit('pick', $event)"
          >{{ formatNumber(r.equipped) }}</SourcedValue
        >
      </tr>
    </tbody>
  </table>
  <!-- defence, attack rating and damage: same columns as the main statistics, without a header -->
  <table v-if="combat.length" class="stats combat">
    <tbody>
      <tr v-for="r in combat" :key="r.key">
        <th>{{ r.label }}</th>
        <td class="base">{{ formatNumber(r.base) }}</td>
        <SourcedValue
          class="equipped"
          :class="change(r)"
          :lines="r.sources"
          :total="r.equipped"
          :enhanced="r.key"
          @pick="emit('pick', $event)"
          >{{ formatNumber(r.equipped) }}</SourcedValue
        >
      </tr>
      <!-- damage: a single row without a base, the value (sum of every type) takes the two columns; its detail shows
           each type in its colour, as in the game; a dash when it is not computed -->
      <tr v-if="damageLines.length">
        <th>{{ t('stats.damage.total') }}</th>
        <SourcedValue colspan="2" :class="damageColor" :damage="damageLines" :total="damageTotal" enhanced="damage">{{
          damageRange
        }}</SourcedValue>
      </tr>
      <tr v-else-if="damage === null">
        <th>{{ t('stats.damage.total') }}</th>
        <td colspan="2" class="faint" :title="t('stats.damage.twoWeapons')">—</td>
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
