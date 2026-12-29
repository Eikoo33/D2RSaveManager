<script setup lang="ts">
import { computed, ref } from 'vue'
import type { DamageLine } from '../../../api'
import { useDropdown } from '../../../dropdown'
import { formatNumber, levelText, t } from '../../../i18n'
import type { CardSkill, SkillCard, SkillGroup } from '../../../skillCards'
import { cardSections } from '../../../skillRows'
import SkillMenu from './SkillMenu.vue'
import SkillPicture from './SkillPicture.vue'
import SourcedValue from './SourcedValue.vue'

/**
 * Card of a selected skill. Its head (picture, side, name, level, level without the items) opens the menu of the
 * skills (`SkillMenu`), unless the skill cannot be changed. Under it, what the values count of the active skills that
 * act on them. Then the values of the skill by its kind, each with its detail by source (`SourcedValue`):
 * the attack rating and the damage of each hit, named by its weapon when there are two; the damage of a spell by type;
 * the damage per second. A sentence replaces them when there is none. The rows are named in the language of the items,
 * the sentences in the one of the interface. Pure component: the values come from the props, the choices go to the
 * parent.
 */
const props = withDefaults(
  defineProps<{
    /** place of the skill: "Left", "Right", "Attack"… */
    side: string
    skill: CardSkill
    button: SkillCard<string>['button']
    /** sentence above the values: what they count of the active skills */
    counted?: string
    /** what the number in parentheses after the level is; no number without it */
    baseHint?: string
    /** skills of the menu, this one included; no menu without them */
    groups?: SkillGroup[]
    /** sentence under the values; it also replaces the one of a skill without a value */
    note?: string
    /** Enchant is active (`isEnchanted`): it gives its colour to the damage of the hits with the weapon */
    enchanted?: boolean
    /** damage of the normal attack (`attackDamage`): it gives its colour to the skills of `COLORED_BY_ATTACK` */
    attack?: DamageLine[]
  }>(),
  { attack: () => [] },
)
const emit = defineEmits<{
  choose: [skillId: number]
  /** item clicked, by its `ItemRecord.id`: a weapon or the source of a value */
  pick: [itemId: string]
}>()

const root = ref<HTMLElement | null>(null)
const { open, show, close } = useDropdown(root)
/** the head is a button only when there is a menu to open */
const opener = computed(() =>
  props.groups
    ? {
        type: 'button',
        class: 'trigger',
        'aria-haspopup': 'menu',
        'aria-expanded': open.value,
        title: t('selectedSkills.change'),
        onClick: () => (open.value ? close() : show()),
      }
    : {},
)
function choose(skillId: number) {
  emit('choose', skillId)
  close()
}

const sections = computed(() =>
  cardSections(props.button.values, { skillId: props.skill.id, enchanted: props.enchanted, attack: props.attack }),
)
const sentence = computed(() => {
  if (props.note) return props.note
  if (props.button.values.kind === 'otherWeapon') return t('selectedSkills.otherWeapon')
  return sections.value.length ? null : t('selectedSkills.noDamage')
})
</script>

<template>
  <div class="skill-card panel">
    <div ref="root" class="head">
      <component :is="groups ? 'button' : 'div'" class="summary" v-bind="opener">
        <SkillPicture :icon="skill.icon" :name="skill.name" />
        <span class="words">
          <span class="side muted">{{ side }}</span>
          <span class="name">{{ skill.name }}</span>
          <span v-if="button.level !== null" class="levels muted"
            ><span class="level" :class="{ raised: button.level > skill.base }">{{ levelText(button.level) }}</span
            ><template v-if="baseHint"
              >{{ ' ' }}<span class="points" :title="baseHint">({{ formatNumber(skill.base) }})</span></template
            ></span
          >
        </span>
        <span v-if="groups" class="chevron muted" aria-hidden="true">▾</span>
      </component>
      <SkillMenu
        v-if="groups && open"
        :label="side"
        :groups="groups"
        :selected-id="skill.id"
        @choose="choose"
        @escape="close"
      />
    </div>
    <p v-if="counted" class="note muted">{{ counted }}</p>
    <table v-if="sections.length" class="values">
      <!-- by its index: two weapons can have the same name -->
      <tbody v-for="(section, i) in sections" :key="i">
        <tr v-if="section.weapon" class="weapon">
          <th colspan="2">
            <button type="button" class="link" @click="emit('pick', section.weapon.itemId)">
              {{ section.weapon.name }}
            </button>
          </th>
        </tr>
        <tr v-for="r in section.rows" :key="r.label" :class="{ under: section.weapon }">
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
.summary {
  display: flex;
  align-items: center;
  gap: 10px;
}
/* the head is flat: the frame is the one of the card */
.trigger {
  width: 100%;
  padding: 0;
  border: 0;
  background: none;
  text-align: left;
}
.trigger:hover:not(:disabled) {
  background: none;
}
.summary .picture {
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
.values,
.note {
  margin: 7px 0 0;
  font-size: 12.5px;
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
