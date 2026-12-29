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
 * box under this shape: it is active with it only. The browser remembers the choice (`timedSkillChoice.ts`), which
 * shows at once. A skill whose level comes from an item that casts it, or that holds charges of it, names this item. A
 * ticked skill without its shape does not count: it says so. In the tab of the mercenary, only the skills that change
 * its values too, in the same choice. Nothing drawn without a skill.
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
/** item that gives the level: its name, then what triggers the skill */
const source = ({ item }: TimedSkillOption) =>
  item && t(`timedSkills.item.${item.trigger}`, { item: item.name, chance: item.chance })
/** line of a skill; `missing`: the shape without which it does not count */
const row = (o: TimedSkillOption, checked: boolean, under: boolean, missing?: TimedSkillOption) => ({
  key: o.skillId,
  checked,
  under,
  name: o.name,
  level: level(o),
  source: source(o),
  reason: checked && missing ? t('timedSkills.needs', { skill: missing.name }) : null,
})
/** lines of a group: each skill, then those that ask for it */
const lines = (group: SkillBranch[]) =>
  group.flatMap(({ option: o, dependents }) => [
    row(o, o === picked(group), false),
    ...dependents.map((d) => row(d, isChosen(d), true, o === picked(group) ? undefined : o)),
  ])
const boxes = computed(() => groups.value.filter((group) => group.length === 1).flatMap(lines))
/** number of the group of the hexes in the game */
const HEXES = 6
/** heading of a group by its number in the game: its name, then the rule. A whole sentence each, for its grammar */
const HEADINGS: Record<number, Parameters<typeof t>[0]> = {
  1: 'timedSkills.coldArmors',
  2: 'timedSkills.shadowDisciplines',
  3: 'timedSkills.shapes',
  [HEXES]: 'timedSkills.hexes',
}
const heading = (group: number | null) => t((group !== null && HEADINGS[group]) || 'timedSkills.oneAtATime')
const exclusive = computed(() =>
  groups.value
    .filter((group) => group.length > 1)
    .map((group) => {
      const { skillId: key, group: number } = group[0]!.option
      const none = t(number === HEXES ? 'timedSkills.noHex' : 'timedSkills.none')
      return { key, title: heading(number), none, rows: lines(group) }
    }),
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
        >{{ row.name }}<span class="muted"
          > · {{ row.level }}<template v-if="row.source"> · {{ row.source }}</template></span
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
