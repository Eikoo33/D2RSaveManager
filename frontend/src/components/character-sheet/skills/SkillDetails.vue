<script setup lang="ts">
import { computed } from 'vue'
import type { ItemSkillLine, MercenaryAura, SkillCell, SkillTree } from '../../../api'
import { t, tItem } from '../../../i18n'
import { skillIcon } from '../../../skillIcons'
import BackButton from '../../common/BackButton.vue'
import StatSources from '../statistics/StatSources.vue'

/**
 * right column of the Skills tab: the detail of the chosen skill, its tree (or "given by the items", null `tree`, or
 * "aura given by an item" for an aura of an item), then its type (the element of its damage, in its game colour, if it
 * has one), for a tree skill, its required level, its prerequisites and its points spent, finally its level with each
 * weapon set, the one shown highlighted, and the composition of this level (`StatSources`, which the trees show under
 * the pointer, without its links). Its labels ("Summary", "Type", "Required level"…, the title of the composition)
 * follow the language of the interface (`t`, user request, 2026-12-15); what comes from the game follows the one of the
 * items: names of the skill, of its tree and of its prerequisites (from the server), value of the element (`tItem`) and
 * lines of the composition (`item-texts`). The name of an item of the composition is clickable: `pick` asks to show
 * the item in the sheet.
 *
 * Also serves the right column of the Mercenary tab for an aura of its items (`MercenaryAura`, without a tree or a
 * weapon set: the mercenary has only one): "aura given by an item", its type, its only level and its composition.
 */
const props = withDefaults(
  defineProps<{ skill: SkillCell | ItemSkillLine | MercenaryAura; tree?: SkillTree | null; weaponSet?: number }>(),
  { tree: null, weaponSet: 0 },
)
/** back to the summary of the skills; item to show (its `ItemRecord.id`) */
const emit = defineEmits<{ back: []; pick: [itemId: string] }>()

const SETS = ['I', 'II']

/** identifier of the icon: `skill` for an aura of the mercenary, `icon` otherwise */
const icon = computed(() => ('skill' in props.skill ? props.skill.skill : props.skill.icon))

/** origin under the name: the tree of a tree skill, otherwise skill or aura of the items */
const origin = computed(() => {
  const s = props.skill
  if ('base' in s) return props.tree!.name
  return t('skill' in s || s.aura ? 'skills.detail.aura' : 'skills.detail.fromItems')
})

/**
 * lines of the level: one per weapon set, the one shown highlighted; a single one, without a weapon set, for an aura of
 * the mercenary
 */
const levels = computed(() => {
  const s = props.skill
  if ('skill' in s) return [{ label: t('skills.detail.levelNoSet'), value: s.level, shown: false }]
  return s.levels.map((n, i) => ({
    label: t('skills.detail.level', { set: SETS[i] }),
    value: n,
    shown: i === props.weaponSet,
  }))
})

/** composition of the level shown (the one of the weapon set shown): shown only if it is not zero */
const composition = computed(() => {
  const s = props.skill
  if ('skill' in s) return { title: t('skills.detail.compositionNoSet'), lines: s.sources, total: s.level }
  return {
    title: t('skills.detail.composition', { set: SETS[props.weaponSet] }),
    lines: s.sources[props.weaponSet],
    total: s.levels[props.weaponSet],
  }
})

/** skill of a tree: its own lines (prerequisites only if there are some); none for the one of the items */
const treeRows = computed(() => {
  const s = props.skill
  if (!('base' in s)) return []
  const names = s.requires.map((id) => props.tree!.skills.find((c) => c.id === id)!.name)
  return [
    { label: t('skills.detail.requiredLevel'), value: String(s.requiredLevel) },
    ...(names.length ? [{ label: t('skills.detail.requires'), value: names.join(', ') }] : []),
    { label: t('skills.detail.base'), value: String(s.base) },
  ]
})
</script>

<template>
  <section class="skill-detail panel">
    <!-- an aura of the mercenary has no summary to go back to: its detail closes -->
    <button v-if="'skill' in skill" type="button" class="small back" @click="emit('back')">
      {{ t('skills.detail.close') }}
    </button>
    <BackButton v-else @click="emit('back')">{{ t('quests.summary.back') }}</BackButton>
    <div class="skill-title">
      <img v-if="skillIcon(icon)" class="skill-icon" :src="skillIcon(icon)" :alt="skill.name" draggable="false" />
      <span v-else class="skill-icon no-image">{{ skill.name }}</span>
      <div>
        <h4 class="detail-name">{{ skill.name }}</h4>
        <div class="origin muted">{{ origin }}</div>
      </div>
    </div>
    <table class="facts">
      <tr v-if="skill.element">
        <th>{{ t('skills.detail.element') }}</th>
        <td class="damage" :class="skill.element">{{ tItem(`skills.element.${skill.element}`) }}</td>
      </tr>
      <tr v-for="r in treeRows" :key="r.label">
        <th>{{ r.label }}</th>
        <td>{{ r.value }}</td>
      </tr>
      <tr v-for="r in levels" :key="r.label" class="level" :class="{ shown: r.shown }">
        <th>{{ r.label }}</th>
        <td>{{ r.value }}</td>
      </tr>
    </table>
    <div v-if="composition.total" class="composition">
      <h5 class="sub-title">{{ composition.title }}</h5>
      <StatSources
        :lines="composition.lines"
        :total="composition.total"
        item-texts
        pickable
        @pick="emit('pick', $event)"
      />
    </div>
  </section>
</template>

<style scoped>
/* like the detail of a quest: "Summary", the enlarged icon next to the name and the tree, then a table of lines under
   a thin line; the weapon set shown highlighted like a chosen quest (background, gold line on the left) */
.back {
  margin-bottom: 10px;
}
.skill-title {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 10px;
}
.skill-icon {
  width: 64px;
  height: 64px;
  flex: none;
  border: 1px solid var(--border);
  background: var(--panel-2);
}
.no-image {
  display: grid;
  place-items: center;
  overflow: hidden;
  font-size: 11px;
  line-height: 1.1;
  text-align: center;
  color: var(--muted);
}
.skill-title h4 {
  margin: 0;
  font-size: 16px;
  color: var(--gold);
}
table.facts {
  width: 100%;
  border-collapse: collapse;
  font-size: 12.5px;
}
.facts th,
.facts td {
  padding: 3px 4px;
  text-align: left;
  vertical-align: top;
  border-top: 1px solid var(--border);
}
.facts th {
  width: 55%;
  font-weight: normal;
  color: var(--muted);
}
.facts td {
  font-variant-numeric: tabular-nums;
}
.facts tr.shown {
  background: var(--panel-3);
}
.facts tr.shown > :first-child {
  box-shadow: inset var(--selection-bar) 0 0 var(--gold);
}
/* composition: under a small gold title, the block of the tooltip placed in the column (neither floating nor shadowed),
   at the width of its text, aligned on the left (user feedback, 2026-12-15: it took the whole column); it catches the
   mouse, for its clickable item names */
.sub-title {
  margin: 12px 0 4px;
  font-size: 12.5px;
  color: var(--gold);
}
.composition :deep(.sources) {
  position: static;
  width: fit-content;
  margin: 0;
  border-radius: var(--radius);
  box-shadow: none;
  pointer-events: auto;
}
/* a long source wraps: the column can be 250 px wide */
.composition :deep(table) {
  white-space: normal;
}
</style>
