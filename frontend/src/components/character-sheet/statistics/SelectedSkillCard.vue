<script setup lang="ts">
import { computed, ref } from 'vue'
import type { DamageKind, DamageLine, Shape, SkillButton, SkillHit, UsableSkill } from '../../../api'
import { damageColor, damageName, damageValue } from '../../../damageText'
import { useDropdown } from '../../../dropdown'
import { formatNumber, t, tCount, tItem } from '../../../i18n'
import ViewSelector from '../../common/ViewSelector.vue'
import SkillMenu from './SkillMenu.vue'
import SkillPicture from './SkillPicture.vue'
import SourcedValue from './SourcedValue.vue'

/**
 * Card of a selected skill. Its head (picture, side, name, level, points invested) opens the menu of the skills
 * (`SkillMenu`). Under it, the values of the skill by its kind, each with its detail by source (`SourcedValue`): the
 * attack rating and the damage of each hit, named by its weapon when there are two; the damage of a spell by type; the
 * damage per second. A sentence replaces them when there is none. Then the choices that act on the values: the shape of
 * a Druid and Holy Shield. The rows are named in the language of the items, the sentences in the one of the interface.
 * Pure component: the values come from the props, the choices go to the parent.
 */
const props = defineProps<{
  /** place of the skill: "Left", "Right"… */
  side: string
  skill: UsableSkill
  button: SkillButton
  /** skills of the menu, this one included */
  options: UsableSkill[]
  /** names of the trees of the class, in their order */
  trees: string[]
  /** sentence under the values; it also replaces the one of a skill without a value */
  note?: string
}>()
const emit = defineEmits<{
  choose: [skillId: number]
  shape: [shape: Shape]
  holyShield: [on: boolean]
  /** item clicked, by its `ItemRecord.id`: a weapon or the source of a value */
  pick: [itemId: string]
}>()

const root = ref<HTMLElement | null>(null)
const { open, show, close } = useDropdown(root)
function choose(skillId: number) {
  emit('choose', skillId)
  close()
}

/** row of a value: what `SourcedValue` takes, a value without a detail having a null total */
type Row = {
  label: string
  text: string
  tone: unknown
  detail: Pick<InstanceType<typeof SourcedValue>['$props'], 'lines' | 'damage' | 'total' | 'enhanced'>
}
/** rows of a weapon under its name, or rows alone */
type Group = { weapon?: { name: string; itemId: string }; rows: Row[] }

const damageRow = (label: string, lines: DamageLine[]): Row => ({ label, ...damageValue(lines) })
const attackRatingRow = ({ value, sources }: NonNullable<SkillHit['attackRating']>): Row => {
  const base = sources.reduce((sum, l) => (l.kind === 'base' ? sum + l.value : sum), 0)
  return {
    label: tItem('stats.attackRating'),
    text: formatNumber(value),
    tone: { raised: value > base },
    detail: { lines: sources, total: value, enhanced: 'attackRating' },
  }
}
const hitRows = (hit: SkillHit): Row[] => [
  ...(hit.attackRating ? [attackRatingRow(hit.attackRating)] : []),
  ...(hit.damage?.length ? [damageRow(tItem('stats.damage.total'), hit.damage)] : []),
]
/** name of a type of damage, without the duration of the poison */
const typeName = (kind: DamageKind) => tItem(`stats.damage.${kind}`)

const groups = computed<Group[]>(() => {
  const { hits, converted, ownDamage, perSecond, damage } = props.button.values
  const twoWeapons = hits.length > 1
  const rows: Row[] = [
    ...(converted
      ? [
          {
            label: `${typeName('physical')} → ${typeName(converted.kind)}`,
            text: tItem('stats.percent', { n: formatNumber(converted.percent) }),
            tone: damageColor([converted]),
            detail: { total: null },
          },
        ]
      : []),
    ...(ownDamage ? [damageRow(tItem('stats.damage.own'), [ownDamage])] : []),
    ...(perSecond
      ? [damageRow(tItem('stats.damage.perSecond', { damage: typeName(perSecond.kind) }), [perSecond])]
      : []),
    ...damage.map((d) =>
      damageRow(perSecond ? tItem('stats.damage.atOnce', { damage: typeName(d.kind) }) : damageName(d), [d]),
    ),
  ]
  return [
    ...hits.map((hit) => ({
      weapon: twoWeapons ? { name: hit.name!, itemId: hit.itemId! } : undefined,
      rows: hitRows(hit),
    })),
    { rows },
  ].filter((group) => group.rows.length)
})
const sentence = computed(() => {
  if (props.note) return props.note
  if (props.button.values.kind === 'otherWeapon') return t('selectedSkills.otherWeapon')
  return groups.value.length ? null : t('selectedSkills.noDamage')
})
const shapes = computed(() =>
  props.button.shapes.map((shape) => ({ value: shape, label: tItem(`selectedSkills.shape.${shape}`) })),
)
</script>

<template>
  <div class="skill-card panel">
    <div ref="root" class="head">
      <button
        type="button"
        class="trigger"
        aria-haspopup="menu"
        :aria-expanded="open"
        :title="t('selectedSkills.change')"
        @click="open ? close() : show()"
      >
        <SkillPicture :icon="skill.icon" :name="skill.name" />
        <span class="words">
          <span class="side muted">{{ side }}</span>
          <span class="name">{{ skill.name }}</span>
          <span v-if="skill.level !== null" class="levels muted"
            ><span class="level" :class="{ raised: skill.level > skill.base }">{{
              t('chars.level', { n: formatNumber(skill.level) })
            }}</span
            >{{ ' '
            }}<span class="points" :title="tCount('selectedSkills.points', skill.base, { n: skill.base })"
              >({{ formatNumber(skill.base) }})</span
            ></span
          >
        </span>
        <span class="chevron muted" aria-hidden="true">▾</span>
      </button>
      <SkillMenu
        v-if="open"
        :label="side"
        :options="options"
        :trees="trees"
        :selected-id="skill.id"
        @choose="choose"
        @escape="close"
      />
    </div>
    <ViewSelector
      v-if="shapes.length > 1"
      class="shape"
      :label="t('selectedSkills.shape')"
      wide
      compact
      :options="shapes"
      :model-value="button.shape!"
      @update:model-value="emit('shape', $event)"
    />
    <label v-if="button.holyShield !== null" class="holy-shield" :title="t('selectedSkills.holyShieldHint')">
      <input
        type="checkbox"
        :checked="button.holyShield"
        @change="emit('holyShield', ($event.target as HTMLInputElement).checked)"
      />
      {{ tItem('selectedSkills.holyShield') }}
    </label>
    <table v-if="groups.length" class="values">
      <!-- by its index: two weapons can have the same name -->
      <tbody v-for="(group, i) in groups" :key="i">
        <tr v-if="group.weapon" class="weapon">
          <th colspan="2">
            <button type="button" class="link" @click="emit('pick', group.weapon.itemId)">
              {{ group.weapon.name }}
            </button>
          </th>
        </tr>
        <tr v-for="r in group.rows" :key="r.label" :class="{ under: group.weapon }">
          <th>{{ r.label }}</th>
          <SourcedValue :class="r.tone" v-bind="r.detail" @pick="emit('pick', $event)">{{ r.text }}</SourcedValue>
        </tr>
      </tbody>
    </table>
    <p v-if="sentence" class="note muted">{{ sentence }}</p>
  </div>
</template>

<style scoped>
/* a block inside the panel of the skills: less padding, for the width of the values */
.skill-card {
  padding: 7px 8px;
}
/* the menu opens under it */
.head {
  position: relative;
}
/* the head is flat: the frame is the one of the card */
.trigger {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  padding: 0;
  border: 0;
  background: none;
  text-align: left;
}
.trigger:hover:not(:disabled) {
  background: none;
}
.trigger .picture {
  width: 44px;
  height: 44px;
}
.trigger:hover .picture,
.trigger[aria-expanded='true'] .picture {
  border-color: var(--gold);
}
.words {
  display: grid;
  min-width: 0;
  line-height: 1.3;
}
.side {
  font-size: 11px;
}
.name {
  font-weight: 600;
  overflow-wrap: anywhere;
}
.levels {
  font-size: 12px;
}
.chevron {
  margin-left: auto;
}
.raised {
  color: var(--blue);
}
.shape,
.holy-shield,
.values,
.note {
  margin: 7px 0 0;
  font-size: 12.5px;
}
.holy-shield {
  display: flex;
  align-items: center;
  gap: 6px;
  cursor: pointer;
}
.holy-shield input {
  flex: none;
  width: 14px;
  height: 14px;
  margin: 0;
  accent-color: var(--gold);
}
.values {
  width: 100%;
  border-collapse: collapse;
  font-variant-numeric: tabular-nums;
}
th,
td {
  padding: 2px 0;
  font-weight: normal;
}
th {
  text-align: left;
}
td {
  padding-left: 8px;
  text-align: right;
  white-space: nowrap;
}
/* name of a weapon and its values set back under it, as in the statistics */
.weapon .link {
  text-decoration-color: var(--gold-deep);
}
.under > th {
  padding-left: 14px;
}
/* the detail opens under the row, from its left edge: the card is at the left of the sheet, which would cut it */
.values tr {
  position: relative;
}
.values td.detailed {
  position: static;
}
.values :deep(.sources) {
  right: auto;
  left: 0;
}
</style>
