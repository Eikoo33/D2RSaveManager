<script setup lang="ts">
import { computed } from 'vue'
import type { ChanceRoll, DamageKind, DamageLine, DamageSourceLine, SourceLine } from '../../../api'
import { damageName } from '../../../damageText'
import { formatNumber, t, tCount, tItem } from '../../../i18n'
import { useSourceTone } from '../../../charmTones'

/**
 * Tooltip of the detail of a value with items: one line per source, in the order received (label, then signed share;
 * the base without a sign), then the total, equal to the value. The line of a skill gives its name and its level, the
 * one of an active aura also where it comes from, the one of an aura that is not active and the one of a synergy their
 * points. The names of items, sets and skills come in the language of the items. For damage, two columns of shares, the
 * minimum and the maximum, under their header; with `damage`, one section per type: its title (name, with the duration
 * of the poison, then minimum and maximum in their columns, in the colour of the type), its sources (class `sub`:
 * indented label, muted), then the total of all. With `rolls`, the sources of the first roll of a chance, then each
 * next roll: what it adds to the chance, and its sources under it (class `sub part`: indented, muted, their percent
 * without a sign, because they do not add up with the other lines). All its numbers are percents. Its labels are in the
 * language of the interface, or in the one of the items with `itemTexts` (Skills tab); the strength, the dexterity and
 * the types of damage are always named in the language of the items. With `pickable` (right column of the Skills tab,
 * pinned detail of a value), the name of an item is a link button that emits `pick` with its identifier; a line without
 * an item (base, complete set) stays text. The whole line of a charm takes its colour (`useSourceTone`: charm, Hellfire
 * Torch, Annihilus), from the items provided by the sheet.
 */
const props = withDefaults(
  defineProps<{
    lines?: (SourceLine | DamageSourceLine)[]
    /** damage of the character or of the mercenary, by type: replaces `lines` */
    damage?: DamageLine[]
    /** rolls of a chance: replaces `lines` */
    rolls?: ChanceRoll[]
    /** value, or minimum and maximum of damage; null for a text without a number: neither share nor total is shown */
    total: number | { min: number; max: number } | null
    /** the `percent` line is the enhanced defense or damage, or the bonus of the attack rating, not a percentage of the
     *  maximum; under an element, it is always the percent of this element */
    enhanced?: 'defense' | 'attackRating' | 'damage'
    /** name of the weapon whose hits have the value, above the lines */
    weapon?: string
    /** labels in the language of the items (`tItem`) instead of the one of the interface */
    itemTexts?: boolean
    /** clickable item names: `pick` asks to show the item */
    pickable?: boolean
  }>(),
  { lines: () => [] },
)
/** item of a line to show (its `ItemRecord.id`) */
const emit = defineEmits<{ pick: [itemId: string] }>()

/** text of a label, in the language chosen by `itemTexts` */
const tr: typeof t = (key, params) => (props.itemTexts ? tItem : t)(key, params)

/** section of a damage type: its title, then its sources */
const section = (d: DamageLine) => ({ head: d, next: null, lines: d.sources })
/** section of a roll of a chance: the sources of the first one have no title, `next` is the title of the others */
const rollSection = (r: ChanceRoll, i: number) => ({ head: null, next: i > 0 ? r : null, lines: r.sources })
/** sections of the detail: one per damage type or per roll; otherwise a single one, without a title */
const sections = computed(
  () =>
    props.damage?.map(section) ?? props.rolls?.map(rollSection) ?? [{ head: null, next: null, lines: props.lines }],
)
/** two columns of shares (minimum, maximum) for damage */
const ranged = computed(() => totals.value.length > 1)
/** what the `percent` line raises: the element of its section, otherwise what the caller says */
const raised = (type?: DamageKind) => (type && type !== 'physical' ? type : props.enhanced)
/** text of a source; `type`: damage type of its section, if any */
const label = (l: SourceLine | DamageSourceLine, type?: DamageKind) => {
  const percentOf = raised(type)
  if (l.kind === 'percent' && percentOf) return tr(`stats.source.enhanced.${percentOf}`)
  if ('passiveAuraPoints' in l) {
    const points = l.passiveAuraPoints!
    return tCount('stats.source.passiveAura', points, { name: l.name, points })
  }
  if (l.kind === 'synergy') {
    const points = l.points!
    return tCount('stats.source.synergy', points, { name: l.name, points })
  }
  // named like the row of the same statistic (`StatsPanel`)
  if (l.kind === 'strength' || l.kind === 'dexterity') return tItem(`stats.source.${l.kind}`)
  return tr(`stats.source.${l.origin ? (`aura.${l.origin}` as const) : l.kind}`, {
    name: l.name,
    pieces: l.pieces,
    level: l.level ?? null,
  })
}
/** title of a roll after the first one: the skills that give it, otherwise the Deadly Strike of the items */
const nextLabel = (r: ChanceRoll) => {
  const skills = r.sources.filter((l) => l.kind === 'skill').map((l) => label(l))
  const name = skills.join(', ') || tItem('stats.source.deadlyStrike')
  return tr('stats.source.ofTheRest', { name, chance: number(r.chance) })
}
/** shares of a line: its value, or its minimum and its maximum */
const parts = (l: SourceLine | DamageSourceLine) => {
  if (props.total === null) return []
  return 'value' in l ? [l.value] : [l.min, l.max]
}
const totals = computed(() => {
  if (props.total === null) return []
  return typeof props.total === 'number' ? [props.total] : [props.total.min, props.total.max]
})
/** number of the detail, a percent for a chance */
const number = (n: number) => (props.rolls ? tr('stats.percent', { n: formatNumber(n) }) : formatNumber(n))
const signed = (n: number) => (n > 0 ? '+' : '') + number(n)
/** signed share; the base, the starting point, without a sign, like a `part` of a roll after the first one */
const share = (l: SourceLine | DamageSourceLine, n: number, part: boolean) =>
  l.kind === 'base' || part ? number(n) : signed(n)
/** item of a clickable line; null without `pickable` or without an item */
const pickId = (l: SourceLine | DamageSourceLine) => (props.pickable ? l.itemId : null)
/** set bonus: an item's own bonus in the green of the sets, the one of a complete set in the gold of the game (ÿc4) */
const set = (l: SourceLine | DamageSourceLine) => ({
  'q-set': l.kind === 'ownSetBonus',
  'q-set-bonus': l.kind === 'setBonus',
})
/** colour of a charm source */
const sourceTone = useSourceTone()
const tone = (l: SourceLine | DamageSourceLine) => sourceTone(l.itemId)
</script>

<template>
  <div class="sources" role="tooltip">
    <table>
      <caption v-if="weapon">
        {{ weapon }}
      </caption>
      <thead v-if="ranged">
        <tr>
          <th />
          <th>{{ tr('stats.source.min') }}</th>
          <th>{{ tr('stats.source.max') }}</th>
        </tr>
      </thead>
      <tbody>
        <template v-for="(s, k) in sections" :key="k">
          <tr v-if="s.head" class="section">
            <th>{{ damageName(s.head) }}</th>
            <td v-for="(n, j) in [s.head.min, s.head.max]" :key="j" class="damage" :class="s.head.kind">
              {{ formatNumber(n) }}
            </td>
          </tr>
          <tr v-if="s.next">
            <th>{{ nextLabel(s.next) }}</th>
            <td>{{ signed(s.next.value) }}</td>
          </tr>
          <tr v-for="(l, i) in s.lines" :key="i" :class="[set(l), tone(l), { sub: s.head || s.next, part: s.next }]">
            <th>
              <button v-if="pickId(l)" type="button" class="link" @click="emit('pick', pickId(l)!)">
                {{ label(l, s.head?.kind) }}
              </button>
              <template v-else>{{ label(l, s.head?.kind) }}</template>
            </th>
            <td v-for="(n, j) in parts(l)" :key="j">{{ share(l, n, !!s.next) }}</td>
          </tr>
        </template>
        <tr v-if="total !== null" class="total">
          <th>{{ tr('stats.source.total') }}</th>
          <td v-for="(n, j) in totals" :key="j">{{ number(n) }}</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<style scoped>
/* block that floats under the value, aligned with its right edge; it does not catch the mouse, so as not to hide the
   values next to it (once pinned, it does: SourcedValue), and does not take the colour of the value (blue, red) */
.sources {
  position: absolute;
  top: 100%;
  right: 0;
  z-index: 20;
  margin-top: 2px;
  padding: 6px 10px;
  background: color-mix(in srgb, var(--bg) 96%, transparent);
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-float);
  box-shadow: var(--shadow);
  pointer-events: none;
  color: var(--text);
}
table {
  border-collapse: collapse;
  font-size: 12.5px;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
th,
td {
  padding: 1px 0;
  font-weight: normal;
}
th {
  padding-right: 16px;
  text-align: left;
}
td {
  text-align: right;
}
/* weapon of the value, above its sources */
caption {
  padding-bottom: 3px;
  font-weight: 600;
  text-align: left;
}
/* clickable item name: underlined at rest, like an owner name (OwnerLink) */
.link {
  text-decoration-color: var(--gold-deep);
}
/* damage: header of the minimum and maximum columns, set apart from each other */
thead th {
  padding-right: 0;
  font-size: 11px;
  color: var(--muted);
  text-align: right;
}
td + td,
thead th + th + th {
  padding-left: 12px;
}
/* damage: title of each type in semi-bold; its sources indented under it, muted label (a set bonus
   keeps its colour, green or gold) */
.section > th {
  font-weight: 600;
}
.sub > th {
  padding-left: 14px;
}
.sub:not(.q-set, .q-set-bonus) > th {
  color: var(--muted);
}
/* source of a roll after the first one: its percent does not add up with the other lines, so it is set back too */
.part > td {
  color: var(--muted);
}
/* total: under a thin line, in bold */
.total > * {
  padding-top: 3px;
  border-top: 1px solid var(--border);
  font-weight: 600;
}
</style>
