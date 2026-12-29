<script setup lang="ts" generic="R extends ChoiceRow">
import { useId } from 'vue'
import ChoiceLine from './ChoiceLine.vue'

/** line of the list: its box, then what the slot writes */
export interface ChoiceRow {
  key: string | number
  checked: boolean
  /** box that goes with the line above, drawn under it */
  under?: boolean
}
/** lines of which a single one can be chosen: radio buttons, and the boxes under them */
export interface ChoiceGroup<R extends ChoiceRow> {
  key: R['key']
  /** heading of its frame */
  title: string
  /** its first choice, which leaves them all */
  none: string
  rows: R[]
}

/**
 * List of boxes under the statistics of a wearer, under its title: what counts in the values with the skills. The lines
 * that exclude each other come after them, each group in its frame, with "None" first. Nothing drawn without a line.
 * Pure component: the parent keeps the choice (`AuraChoice`, `TimedSkillChoice`).
 */
defineProps<{
  title: string
  /** tooltip of the title */
  hint?: string
  rows: R[]
  groups?: ChoiceGroup<R>[]
}>()
const emit = defineEmits<{
  switch: [key: R['key'], on: boolean]
  /** "None" picked in a group */
  none: [group: ChoiceGroup<R>['key']]
}>()
defineSlots<{ default(props: { row: R }): unknown }>()

/** start of the names of the radio buttons: two lists of the page never share a group */
const id = useId()
</script>

<template>
  <fieldset v-if="rows.length || groups?.length" class="list">
    <legend :title="hint">{{ title }}</legend>
    <ChoiceLine
      v-for="row in rows"
      :key="row.key"
      :checked="row.checked"
      :under="row.under"
      @switch="emit('switch', row.key, $event)"
    >
      <slot :row="row" />
    </ChoiceLine>
    <fieldset v-for="group in groups" :key="group.key" class="group">
      <legend>{{ group.title }}</legend>
      <ChoiceLine
        class="none"
        :radio="`${id}-${group.key}`"
        :checked="!group.rows.some((row) => row.checked && !row.under)"
        @switch="emit('none', group.key)"
      >
        {{ group.none }}
      </ChoiceLine>
      <ChoiceLine
        v-for="row in group.rows"
        :key="row.key"
        :class="{ chosen: row.checked && !row.under }"
        :radio="row.under ? undefined : `${id}-${group.key}`"
        :checked="row.checked"
        :under="row.under"
        @switch="emit('switch', row.key, $event)"
      >
        <slot :row="row" />
      </ChoiceLine>
    </fieldset>
  </fieldset>
</template>

<style scoped>
fieldset {
  min-width: 0;
}
.list {
  margin: 10px 0 0;
  padding: 0;
  border: 0;
  font-size: 12.5px;
}
/* title of the block, bold; the heading of a group has its gold, not its weight */
legend {
  padding: 0 4px 2px;
  font-size: 11px;
  font-weight: 700;
  color: var(--gold);
}
/* lines that exclude each other: a thin frame around them, whose heading in its top line says it. It starts under the
   boxes of the list */
.group {
  margin: 8px 4px 0;
  padding: 0 4px 4px;
  border: 1px solid var(--gold-deep);
}
.group legend {
  padding: 0 4px;
  font-weight: normal;
}
.none {
  color: var(--muted);
}
.chosen {
  background: var(--chosen-bg);
}
</style>
