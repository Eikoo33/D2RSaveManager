<script setup lang="ts">
import { computed } from 'vue'
import type { GameMode, TimedSkillOption } from '../../../api'
import { levelText, t } from '../../../i18n'
import { switchTimedSkill, timedSkillChoice, timedSkillGroups, type SkillBranch } from '../../../timedSkillChoice'
import { levelInSet } from '../../../weaponSets'
import ChoiceList from './ChoiceList.vue'

/**
 * Choice of the active skills of a character, such as Battle Orders: a box per skill with a duration that it can have
 * with the weapon set shown, and radio buttons for those that exclude each other. A skill that asks for a shape is a
 * box under this shape: it is active with it only. The browser remembers the choice (`timedSkillChoice.ts`), which shows
 * at once. A ticked skill that does not count says why: the backend decides it. In the tab of the mercenary, only the
 * skills that change its values too, in the same choice. Nothing drawn without a skill.
 */
const props = defineProps<{
  /** skills offered with the weapon set shown */
  options: TimedSkillOption[]
  mode: GameMode
  characterId: string
  /** weapon set shown by the sheet (0 = I, 1 = II) */
  weaponSet: number
  /** block of the tab of the mercenary */
  mercenary?: boolean
}>()
/** the choice remembered changed */
const emit = defineEmits<{ change: [] }>()

/** choice remembered, read again after each change of it and when the character, the mode or the options change */
const choice = computed(() => {
  void props.options
  return timedSkillChoice(props.mode, props.characterId)
})

const option = (skillId: number) => props.options.find((o) => o.skillId === skillId)!

const groups = computed(() => timedSkillGroups(props.options.filter((o) => !props.mercenary || o.reachesMercenary)))

const isChosen = (o: TimedSkillOption) => choice.value.includes(o.skillId)
/** skill of a group that shows as active: the first one, as for the backend, when an older choice holds several */
const picked = (group: SkillBranch[]) => group.find(({ option: o }) => isChosen(o))?.option

const turn = (o: TimedSkillOption, on: boolean) => switchTimedSkill(props.mode, props.characterId, o, on)
/** no skill of a group is active any more, nor those that ask for one of them */
function leave(group: SkillBranch[]) {
  for (const { option: o, dependents } of group) [o, ...dependents].forEach((left) => turn(left, false))
}

function switchTo(skillId: number, on: boolean) {
  const group = groups.value.find((g) => g.some(({ option: o }) => o.skillId === skillId))
  if (group && !on) leave(group)
  else {
    const { asksFor } = option(skillId)
    // a skill comes with its shape
    if (on && asksFor !== null) turn(option(asksFor), true)
    turn(option(skillId), on)
  }
  emit('change')
}
function pickNone(first: number) {
  leave(groups.value.find(([{ option: o }]) => o.skillId === first)!)
  emit('change')
}

/** level, with the weapon set that gives it when the sheet shows the other one */
const level = (o: TimedSkillOption) =>
  o.weaponSet - 1 === props.weaponSet ? levelText(o.level) : levelInSet(o.level, o.weaponSet - 1)
/** why a chosen skill does not count: its shape is not active, or another chosen skill counts in its place */
const reason = (o: TimedSkillOption) => {
  const shape = o.asksFor === null ? null : option(o.asksFor)
  return shape && !shape.active
    ? t('timedSkills.needs', { skill: shape.name })
    : t('timedSkills.excluded', { skill: o.excludes.map(option).find((other) => other.chosen)!.name })
}

const row = (o: TimedSkillOption, checked: boolean, under: boolean) => ({
  key: o.skillId,
  checked,
  under,
  name: o.name,
  level: level(o),
  reason: checked && o.chosen && !o.active ? reason(o) : null,
})
/** lines of a group: each skill, then those that ask for it */
const lines = (group: SkillBranch[]) =>
  group.flatMap(({ option: o, dependents }) => [
    row(o, o === picked(group), false),
    ...dependents.map((d) => row(d, isChosen(d), true)),
  ])
const boxes = computed(() => groups.value.filter((group) => group.length === 1).flatMap(lines))
const exclusive = computed(() =>
  groups.value
    .filter((group) => group.length > 1)
    .map((group) => ({ key: group[0]!.option.skillId, rows: lines(group) })),
)
</script>

<template>
  <ChoiceList
    class="timed-skill-choice"
    :title="t(mercenary ? 'timedSkills.titleMercenary' : 'timedSkills.title')"
    :hint="t('timedSkills.hint')"
    :rows="boxes"
    :groups="exclusive"
    @switch="switchTo"
    @none="pickNone"
  >
    <template #default="{ row }">
      <span :class="{ inactive: row.reason }"
        >{{ row.name }}<span class="muted"> · {{ row.level }}</span
        ><template v-if="row.reason">{{ ' ' }}<span class="reason">{{ row.reason }}</span></template></span
      >
    </template>
  </ChoiceList>
</template>

<style scoped>
/* a ticked skill that does not count: dimmed by its colour, which stays readable, and its reason under it */
.inactive {
  color: var(--muted);
}
.reason {
  display: block;
  font-style: italic;
}
</style>
