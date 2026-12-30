<script setup lang="ts">
import { computed } from 'vue'
import type { GameMode, TimedSkillOption } from '../../../api'
import { levelText, t } from '../../../i18n'
import type { TimedSkillsOf } from '../../../storedChoice'
import { switchTimedSkill, timedSkillChoice, timedSkillGroups, type SkillBranch } from '../../../timedSkillChoice'
import { levelInSet } from '../../../weaponSets'
import ChoiceList from './ChoiceList.vue'

/**
 * Choice of the active skills of a character, such as Battle Orders: a box per skill with a duration that it can have
 * with the weapon set shown, and radio buttons for those that exclude each other. A skill that asks for a shape is a
 * box under this shape: it is active with it only. The browser remembers the choice (`timedSkillChoice.ts`), which
 * shows at once. A skill that an item casts, or holds charges of, names this item; the character can have it too, on
 * another line that excludes this one. A ticked skill without its shape does not count: it says so. In the tab of the
 * mercenary, only the skills that change its values too, in the same choice; another block (`what`) has those that the
 * items of the mercenary cast, in their own choice. Nothing drawn without a skill.
 */
const props = withDefaults(
  defineProps<{
    /** skills offered with the weapon set shown */
    options: TimedSkillOption[]
    mode: GameMode
    characterId: string
    /** weapon set shown by the sheet (0 = I, 1 = II) */
    weaponSet: number
    /** block of the tab of the mercenary */
    mercenary?: boolean
    /** whose skills they are; by default those of the character */
    what?: TimedSkillsOf
  }>(),
  { what: 'timedSkills' },
)
/** the choice remembered changed */
const emit = defineEmits<{ change: [] }>()

/** choice remembered, read again after each change of it and when the character, the mode or the options change */
const choice = computed(() => {
  void props.options
  return timedSkillChoice(props.mode, props.characterId, props.what)
})

const option = (id: string) => props.options.find((o) => o.id === id)!

const groups = computed(() => timedSkillGroups(props.options.filter((o) => !props.mercenary || o.reachesMercenary)))

const isChosen = (o: TimedSkillOption) => choice.value.includes(o.id)
/** skill of a group that shows as active: the first one of the list, as for the backend, when a choice holds several */
const picked = (group: SkillBranch[]) => props.options.find((o) => isChosen(o) && group.some((g) => g.option === o))

const turn = (o: TimedSkillOption, on: boolean) => switchTimedSkill(props.mode, props.characterId, o, on, props.what)
/** no skill of a group is active any more, nor those that ask for one of them */
function leave(group: SkillBranch[]) {
  for (const { option: o, dependents } of group) [o, ...dependents].forEach((left) => turn(left, false))
}

function switchTo(id: string, on: boolean) {
  const group = groups.value.find((g) => g.some(({ option: o }) => o.id === id))
  if (group && !on) leave(group)
  else {
    const { asksFor } = option(id)
    // a skill comes with its shape
    if (on && asksFor !== null) turn(option(asksFor), true)
    turn(option(id), on)
  }
  emit('change')
}
function pickNone(first: string) {
  leave(groups.value.find(([{ option: o }]) => o.id === first)!)
  emit('change')
}

/** the items of the mercenary cast the skills, not those of the character */
const castByMercenary = computed(() => props.what === 'mercenaryTimedSkills')
/** level, with the weapon set that gives it when the sheet shows the other one; the mercenary has a single set */
const level = (o: TimedSkillOption) =>
  castByMercenary.value || o.weaponSet - 1 === props.weaponSet ? levelText(o.level) : levelInSet(o.level, o.weaponSet - 1)
/** item that gives the skill: its name, then what triggers the skill */
const source = ({ item }: TimedSkillOption) => {
  if (!item) return null
  const { name, trigger, chance } = item
  const struck = trigger === 'struck' && castByMercenary.value
  return t(struck ? 'timedSkills.item.mercenaryStruck' : `timedSkills.item.${trigger}`, { item: name, chance })
}
/** line of a skill; `missing`: the shape without which it does not count */
const row = (o: TimedSkillOption, checked: boolean, under: boolean, missing?: TimedSkillOption) => ({
  key: o.id,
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
/** without a name in the game, the lines of a single skill, of the character and of an item, take the one of the skill */
const heading = ([{ option: first }, ...others]: SkillBranch[]) => {
  const known = first.group !== null && HEADINGS[first.group]
  if (known) return t(known)
  const single = others.every(({ option: o }) => o.skillId === first.skillId)
  return single ? t('timedSkills.oneSource', { skill: first.name }) : t('timedSkills.oneAtATime')
}
const exclusive = computed(() =>
  groups.value
    .filter((group) => group.length > 1)
    .map((group) => {
      const { id: key, group: number } = group[0]!.option
      const none = t(number === HEXES ? 'timedSkills.noHex' : 'timedSkills.none')
      return { key, title: heading(group), none, rows: lines(group) }
    }),
)
const title = computed(() => {
  if (castByMercenary.value) return t('timedSkills.titleCastByMercenary')
  return t(props.mercenary ? 'timedSkills.titleMercenary' : 'timedSkills.title')
})
</script>

<template>
  <ChoiceList
    class="timed-skill-choice"
    :title="title"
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
