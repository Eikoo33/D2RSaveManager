<script setup lang="ts">
/** Line of a `ChoiceList`: its box or its radio button, then its text. The whole line is its label. */
defineProps<{
  checked: boolean
  /** name of the radio buttons of its group; a box without it */
  radio?: string
  /** it goes with the line above, whose text it starts under */
  under?: boolean
}>()
const emit = defineEmits<{ switch: [on: boolean] }>()
</script>

<template>
  <label :class="{ under }">
    <input
      :type="radio ? 'radio' : 'checkbox'"
      :name="radio"
      :checked="checked"
      @change="emit('switch', ($event.target as HTMLInputElement).checked)"
    />
    <span><slot /></span>
  </label>
</template>

<style scoped>
/* a long line goes on under its name, not under its box */
label {
  display: flex;
  align-items: flex-start;
  gap: 6px;
  padding: 2px 4px;
  cursor: pointer;
}
input {
  flex: none;
  width: 14px;
  height: 14px;
  margin: 2px 0 0;
  accent-color: var(--gold);
}
.under {
  padding-left: 24px;
}
</style>
