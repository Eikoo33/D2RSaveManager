<script setup lang="ts">
import { computed, ref } from 'vue'
import type { GameMode, TimedSkillOption } from '../../../api'
import { levelText, t } from '../../../i18n'
import { switchTimedSkill, timedSkillChoice } from '../../../timedSkillChoice'
import { levelInSet } from '../../../weaponSets'
import ChoiceList from './ChoiceList.vue'

/**
 * Choice of the active skills of a character, such as Battle Orders: a box per skill with a duration that it can have
 * with the weapon set shown. The browser remembers the choice (`timedSkillChoice.ts`). A tick shows at once, and takes
 * away the ones that the skill excludes. A ticked skill that does not count says why: the backend decides it. In the
 * tab of the mercenary, only the skills that change its values too, in the same choice. Nothing drawn without a skill.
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

/** one more after each choice made here */
const writes = ref(0)
/** choice remembered, read again after each choice and when the character, the mode or the options change */
const choice = computed(() => {
  void [writes.value, props.options]
  return timedSkillChoice(props.mode, props.characterId)
})

const option = (skillId: number) => props.options.find((o) => o.skillId === skillId)!

function switchTo(skillId: number, on: boolean) {
  switchTimedSkill(props.mode, props.characterId, option(skillId), on)
  writes.value++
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

const rows = computed(() =>
  props.options
    .filter((o) => !props.mercenary || o.reachesMercenary)
    .map((o) => {
      const checked = choice.value.includes(o.skillId)
      return {
        key: o.skillId,
        checked,
        name: o.name,
        level: level(o),
        reason: checked && o.chosen && !o.active ? reason(o) : null,
      }
    }),
)
</script>

<template>
  <ChoiceList
    class="timed-skill-choice"
    :title="t(mercenary ? 'timedSkills.titleMercenary' : 'timedSkills.title')"
    :hint="t('timedSkills.hint')"
    :rows="rows"
    @switch="switchTo"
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
