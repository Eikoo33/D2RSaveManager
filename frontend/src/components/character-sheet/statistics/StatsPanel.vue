<script setup lang="ts">
import { computed } from 'vue'
import type {
  DamageKind,
  DamageLine,
  DetailedValue,
  SourceLine,
  StatBreakdown,
  StatsWithSkills,
  StatValues,
  ValueWithSkills,
  WeaponStats,
} from '../../../api'
import { formatNumber, formatRange, t, tItem } from '../../../i18n'
import SourcedValue from './SourcedValue.vue'

/**
 * Statistics of a wearer (character or mercenary), in the order of the screen of the game: base (save, without items)
 * and with its items, then with its passive skills and the auras when they change one of the values shown. A raised
 * value is blue, a lowered one red, as in the game: the value with the items against the base, the value with the
 * skills against the value with the items. A resistance at its maximum is gold. The resistances, in their own table,
 * show the three difficulties side by side: "with items (base)", words written over their labels.
 * The names of the rows and the maximums of the resistances are in the language of the items, the headings in the one
 * of the interface.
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
    /** damage, under them; no row without damage */
    damage?: DamageLine[]
    /** values that the passive skills and the auras change; null when they change none */
    withSkills?: StatsWithSkills | null
    /** each of the two weapons in hand, whose values replace `attackRating` and `damage`; null or absent without
     *  two weapons */
    weapons?: WeaponStats[] | null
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
/** cell of a value with its detail: its text, its classes and what `SourcedValue` takes */
type Value = {
  text: string
  tone: unknown
  detail: Pick<InstanceType<typeof SourcedValue>['$props'], 'lines' | 'damage' | 'total' | 'enhanced'>
}
/** row of the main statistics or of the combat table; `skilled`: null when no skill changes the value */
type Row = {
  key: string
  label: string
  /** null: no base, and another column of the row takes its place */
  base: number | null
  /** unspent points: their label takes the place of the base */
  remaining?: boolean
  equipped: Value
  skilled: Value | null
}
/** row of the name of a weapon, above its attack rating and its damage */
type WeaponRow = { key: string; label: string; itemId: string }
/** resistance: its maximum, shown under the label (with the auras that raise it) and the one with the items alone, its
 *  values by difficulty (normal, nightmare, hell), then those with the skills, null when no skill raises it */
type Resistance = {
  key: string
  label: string
  max: number
  maxWithItems: number
  cells: Cell[]
  skilled: ValueWithSkills[] | null
}
type Simple = 'strength' | 'dexterity' | 'vitality' | 'energy' | 'stamina' | 'life' | 'mana'
type Element = 'fire' | 'cold' | 'lightning' | 'poison'

/** colour of a value, against the one that it starts from */
const change = (value: number, from: number) => ({ raised: value > from, lowered: value < from })
/** row of a value that has a base; the value with the skills starts from the one with the items */
const valueRow = (
  key: Simple | 'defense' | 'attackRating',
  v: DetailedValue,
  skills?: ValueWithSkills | null,
  enhanced?: 'defense' | 'attackRating',
): Row => {
  const value = (total: number, from: number, lines: SourceLine[]): Value => ({
    text: formatNumber(total),
    tone: change(total, from),
    detail: { lines, total, enhanced },
  })
  return {
    key,
    label: tItem(`stats.${key}`),
    base: v.base,
    equipped: value(v.withItems, v.base, v.sources),
    skilled: skills ? value(skills.value, v.withItems, skills.sources) : null,
  }
}
/** row of a statistic, left out when it has no value (mercenary: no vitality, no energy…) */
const simple = (key: Simple, skills?: ValueWithSkills | null): Row[] => {
  const base = props.base[key]
  const withItems = props.equipped[key]
  return base === null || withItems === null
    ? []
    : [valueRow(key, { base, withItems, sources: props.sources?.[key] ?? [] }, skills)]
}
/** unspent points: the items do not change them, a single value is written */
const points = (key: 'statPoints' | 'skillPoints', n: number): Row => ({
  key,
  label: tItem(`stats.${key}`),
  base: null,
  remaining: true,
  equipped: { text: formatNumber(n), tone: { remaining: n }, detail: { total: n } },
  skilled: null,
})
const head = computed(() => [
  ...simple('strength'),
  ...simple('dexterity'),
  ...simple('vitality'),
  ...simple('energy'),
  ...(props.points ? [points('statPoints', props.points.stat), points('skillPoints', props.points.skill)] : []),
  ...simple('stamina', props.withSkills?.stamina),
  ...simple('life'),
  ...simple('mana'),
])

/** elements of a damage, the one that gives its colour first: the order of the game, whatever their values */
const ELEMENTS: DamageKind[] = ['poison', 'cold', 'lightning', 'fire']
/** colour of a damage, as in the game: the one of its first element, none for a physical damage alone */
const damageColor = (lines: DamageLine[]) => {
  const element = ELEMENTS.find((kind) => lines.some((d) => d.kind === kind))
  return element ? ['damage', element] : []
}
/** damage of every type added up, the poison for its total over its duration */
const damageValue = (lines: DamageLine[]): Value => {
  const total = lines.reduce((sum, d) => ({ min: sum.min + d.min, max: sum.max + d.max }), { min: 0, max: 0 })
  return {
    text: formatRange(total.min, total.max),
    tone: damageColor(lines),
    detail: { damage: lines, total, enhanced: 'damage' },
  }
}
/** row of the damage; none without damage */
const damageRow = (lines: DamageLine[], skills?: DamageLine[] | null): Row[] =>
  lines.length
    ? [
        {
          key: 'damage',
          label: tItem('stats.damage.total'),
          base: null,
          equipped: damageValue(lines),
          skilled: skills ? damageValue(skills) : null,
        },
      ]
    : []
/** attack rating and damage, none without their value */
const attackRows = (
  attackRating: DetailedValue | undefined,
  damage: DamageLine[],
  skills?: WeaponStats['withSkills'],
): Row[] => [
  ...(attackRating ? [valueRow('attackRating', attackRating, skills?.attackRating, 'attackRating')] : []),
  ...damageRow(damage, skills?.damage),
]
/** attack rating and damage of a weapon, under its name */
const weaponRows = (w: WeaponStats, hand: number): (Row | WeaponRow)[] =>
  [
    { key: 'weapon', label: w.name, itemId: w.itemId },
    ...attackRows(w.attackRating, w.damage, w.withSkills),
  ].map((r) => ({ ...r, key: `${r.key}:${hand}` }))
/** defence, then the attack rating and the damage, or those of each of two weapons */
const combat = computed(() => [
  ...(props.defense ? [valueRow('defense', props.defense, props.withSkills?.defense, 'defense')] : []),
  ...(props.weapons?.flatMap(weaponRows) ?? attackRows(props.attackRating, props.damage, props.withSkills)),
])
/** tables of the main statistics: a single one has a header */
const tables = computed(() => [
  ...(props.only === 'main' ? [{ headed: true, rows: head.value }] : []),
  ...(combat.value.length ? [{ headed: false, rows: combat.value }] : []),
])
/** a skill changes a value of these tables: both then have the column of the skills */
const skilled = computed(() => tables.value.some((table) => table.rows.some((r) => 'skilled' in r && r.skilled)))

const resistance = (key: Element): Resistance => ({
  key,
  label: tItem(`stats.${key}`),
  max: props.withSkills?.maxResistances[key]?.value ?? props.equipped.maxResistances[key],
  maxWithItems: props.equipped.maxResistances[key],
  cells: DIFFICULTIES.map((_, i) => ({
    base: props.base.resistances[key][i],
    equipped: props.equipped.resistances[key][i],
    sources: props.sources?.resistances[key][i] ?? [],
  })),
  skilled: props.withSkills?.resistances[key] ?? null,
})
const resistances = computed(() => (['fire', 'cold', 'lightning', 'poison'] as const).map(resistance))
/** resistance at its maximum, `max` (the values received are already capped) */
const capped = (value: number, max: number) => ({ capped: value >= max })
const maxLabel = (r: Resistance) => tItem('stats.max', { n: tItem('stats.percent', { n: formatNumber(r.max) }) })
</script>

<template>
  <!-- main statistics, then defence, attack rating and damage: same columns, without a header for the second table. A
       damage has no base: its value (sum of every type) takes the two columns, and its detail shows each type in its
       colour, as in the game -->
  <table
    v-for="table in tables"
    :key="String(table.headed)"
    class="stats"
    :class="{ combat: !table.headed, 'with-skills': skilled }"
  >
    <thead v-if="table.headed">
      <tr>
        <th />
        <th>{{ t('stats.base') }}</th>
        <th>{{ t('stats.equipped') }}</th>
        <th v-if="skilled">{{ t('stats.withSkills') }}</th>
      </tr>
    </thead>
    <tbody>
      <template v-for="r in table.rows" :key="r.key">
        <tr v-if="'itemId' in r" class="weapon">
          <th :colspan="skilled ? 4 : 3">
            <button type="button" class="link" @click="emit('pick', r.itemId)">{{ r.label }}</button>
          </th>
        </tr>
        <tr v-else>
          <th :colspan="r.remaining ? 2 : undefined">{{ r.label }}</th>
          <td v-if="r.base !== null" class="base">{{ formatNumber(r.base) }}</td>
          <SourcedValue
            :class="[{ equipped: !r.equipped.detail.damage }, r.equipped.tone]"
            :colspan="r.equipped.detail.damage ? 2 : undefined"
            v-bind="r.equipped.detail"
            @pick="emit('pick', $event)"
            >{{ r.equipped.text }}</SourcedValue
          >
          <SourcedValue
            v-if="r.skilled"
            class="skilled"
            :class="r.skilled.tone"
            v-bind="r.skilled.detail"
            @pick="emit('pick', $event)"
            >{{ r.skilled.text }}</SourcedValue
          >
          <td v-else-if="skilled" />
        </tr>
      </template>
    </tbody>
  </table>
  <!-- resistances: one column per difficulty, each cell "with items (base)", then a row with the skills under each
       resistance that one changes -->
  <table v-if="only === 'resistances'" class="resistances">
    <thead>
      <tr>
        <th>{{ t('stats.withItemsBase') }}</th>
        <th v-for="d in DIFFICULTIES" :key="d">{{ t(`stats.${d}`) }}</th>
      </tr>
    </thead>
    <tbody>
      <template v-for="r in resistances" :key="r.key">
        <tr>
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
            <span class="equipped" :class="[change(c.equipped, c.base), capped(c.equipped, r.maxWithItems)]">{{
              formatNumber(c.equipped)
            }}</span>
            <template #after
              >{{ ' ' }}<span class="base">({{ formatNumber(c.base) }})</span></template
            >
          </SourcedValue>
        </tr>
        <tr v-if="r.skilled" class="skilled">
          <th class="label">{{ t('stats.withSkills') }}</th>
          <SourcedValue
            v-for="(v, i) in r.skilled"
            :key="i"
            :class="[change(v.value, r.cells[i].equipped), capped(v.value, r.max)]"
            :lines="v.sources"
            :total="v.value"
            @pick="emit('pick', $event)"
            >{{ formatNumber(v.value) }}</SourcedValue
          >
        </tr>
      </template>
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
/* with the column of the skills, the widest: it holds the ranges of the damage */
.with-skills tr > :nth-child(2) {
  width: 19%;
}
.with-skills tr > :nth-child(3) {
  width: 22%;
}
.with-skills tr > :nth-child(4) {
  width: 26%;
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
/* name of a weapon: a link underlined at rest, like the item names of a detail; its values are set back under it */
.weapon > th {
  padding-top: 6px;
}
.weapon .link {
  text-decoration-color: var(--gold-deep);
}
.weapon ~ tr:not(.weapon) > th {
  padding-left: 14px;
}
/* values with the skills of a resistance, set back under it */
.resistances .skilled > th {
  padding-left: 14px;
  color: var(--muted);
}
/* value raised by the items or by the skills: blue, like the raised statistics on the screen of the game; lowered:
   red */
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
