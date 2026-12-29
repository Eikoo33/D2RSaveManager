<script setup lang="ts" generic="R extends ChoiceRow">
/** line of the list: its box, then what the slot writes */
export interface ChoiceRow {
  key: string | number
  checked: boolean
  /** greyed, and its box cannot be clicked */
  disabled?: boolean
  title?: string
}

/**
 * List of boxes under the statistics of a wearer, under its title: what counts in the values with the skills. Nothing
 * drawn without a line. Pure component: the parent keeps the choice (`AuraChoice`, `TimedSkillChoice`).
 */
defineProps<{
  title: string
  /** tooltip of the title */
  hint?: string
  rows: R[]
}>()
const emit = defineEmits<{ switch: [key: R['key'], on: boolean] }>()
defineSlots<{ default(props: { row: R }): unknown }>()
</script>

<template>
  <fieldset v-if="rows.length">
    <legend :title="hint">{{ title }}</legend>
    <label v-for="row in rows" :key="row.key" :class="{ away: row.disabled }" :title="row.title">
      <input
        type="checkbox"
        :checked="row.checked"
        :disabled="row.disabled"
        @change="emit('switch', row.key, ($event.target as HTMLInputElement).checked)"
      />
      <span><slot :row="row" /></span>
    </label>
  </fieldset>
</template>

<style scoped>
fieldset {
  min-width: 0;
  margin: 10px 0 0;
  padding: 0;
  border: 0;
  font-size: 12.5px;
}
/* title, like the header of a table of statistics */
legend {
  padding: 0 4px 2px;
  font-size: 11px;
  color: var(--muted);
}
/* a long line goes on under its name, not under its box */
label {
  display: flex;
  align-items: flex-start;
  gap: 6px;
  padding: 2px 4px;
  cursor: pointer;
}
/* greyed like a button that cannot be clicked */
.away {
  opacity: 0.45;
  cursor: default;
}
input {
  flex: none;
  width: 14px;
  height: 14px;
  margin: 2px 0 0;
  accent-color: var(--gold);
}
</style>
