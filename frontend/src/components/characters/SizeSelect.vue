<script setup lang="ts">
import { computed, nextTick, ref } from 'vue'
import { useDropdown } from '../../dropdown'
import { ITEM_SIZES, sizeText } from '../../freeSpace'
import { t } from '../../i18n'

/**
 * Choice of an item size ("2x2") to search for room on the mules, '' = none.
 * Home-made drop-down list: a native list cannot draw the shape of each size, cell by cell.
 * Keyboard: arrows, Home / End, Enter or Space to choose, Escape to close.
 */
const props = defineProps<{
  modelValue: string
  /** id of the button, for the `for` of its label */
  id: string
  /** id of its label, written by the parent (never around the list: a click on an option would press the button again) */
  labelId: string
}>()
const emit = defineEmits<{ 'update:modelValue': [value: string] }>()

interface Option {
  value: string
  label: string
  w: number
  h: number
}
const options = computed<Option[]>(() => [
  { value: '', label: t('chars.spaceAny'), w: 0, h: 0 },
  ...ITEM_SIZES.map(([w, h]) => ({ value: `${w}x${h}`, label: sizeText(w, h), w, h })),
])
const current = computed(() => options.value.find((o) => o.value === props.modelValue) ?? options.value[0])

const root = ref<HTMLElement | null>(null)
const { open, show: openList, close } = useDropdown(root)
const active = ref(0)
const list = ref<HTMLElement | null>(null)

async function show() {
  active.value = Math.max(0, options.value.indexOf(current.value))
  openList()
  await nextTick()
  list.value?.focus()
}

function choose(o: Option) {
  emit('update:modelValue', o.value)
  close()
  root.value?.querySelector<HTMLElement>('.trigger')?.focus()
}

function onTriggerKey(e: KeyboardEvent) {
  if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(e.key)) {
    e.preventDefault()
    show()
  }
}
function onListKey(e: KeyboardEvent) {
  const n = options.value.length
  const moves: Record<string, () => number> = {
    ArrowDown: () => Math.min(n - 1, active.value + 1),
    ArrowUp: () => Math.max(0, active.value - 1),
    Home: () => 0,
    End: () => n - 1,
  }
  if (moves[e.key]) {
    e.preventDefault()
    active.value = moves[e.key]()
  } else if (e.key === 'Enter' || e.key === ' ') {
    e.preventDefault()
    choose(options.value[active.value])
  } else if (e.key === 'Escape' || e.key === 'Tab') {
    // the page knows that Escape has been used; Tab goes on to the next element
    if (e.key === 'Escape') e.preventDefault()
    close()
  }
}
</script>

<template>
  <span ref="root" class="size-select">
    <button
      :id="id"
      type="button"
      class="trigger"
      :class="{ on: modelValue }"
      :title="t('chars.spaceHint')"
      :aria-labelledby="`${labelId} ${id}-value`"
      aria-haspopup="listbox"
      :aria-expanded="open"
      @click="open ? close() : show()"
      @keydown="onTriggerKey"
    >
      <span :id="`${id}-value`" class="label">{{ current.label }}</span>
      <span v-if="current.w" class="shape" :style="{ '--w': current.w, '--h': current.h }" aria-hidden="true">
        <span v-for="i in current.w * current.h" :key="i" class="cell" />
      </span>
      <svg class="chevron" viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 4.5 L6 8 L9.5 4.5" /></svg>
    </button>
    <ul
      v-if="open"
      ref="list"
      class="options floats"
      role="listbox"
      tabindex="-1"
      :aria-labelledby="labelId"
      :aria-activedescendant="`size-opt-${active}`"
      @keydown="onListKey"
    >
      <li
        v-for="(o, i) in options"
        :id="`size-opt-${i}`"
        :key="o.value"
        role="option"
        :aria-selected="o.value === modelValue"
        :class="{ active: i === active, selected: o.value === modelValue }"
        @mouseenter="active = i"
        @click="choose(o)"
      >
        <span class="label">{{ o.label }}</span>
        <span v-if="o.w" class="shape" :style="{ '--w': o.w, '--h': o.h }" aria-hidden="true">
          <span v-for="c in o.w * o.h" :key="c" class="cell" />
        </span>
      </li>
    </ul>
  </span>
</template>

<style scoped>
.size-select {
  position: relative;
  display: inline-flex;
}
/* same look as a select field; it fills its field, its arrow on the right */
.trigger {
  display: inline-flex;
  flex: 1;
  align-items: center;
  gap: 10px;
  min-height: 36px;
  padding: 5px 10px;
  background: var(--panel);
  border: 1px solid var(--border);
}
.trigger:hover:not(:disabled) {
  background: var(--panel);
}
.trigger.on {
  border-color: var(--gold);
  color: var(--gold);
}
.chevron {
  flex: none;
  margin-left: auto;
  width: 12px;
  height: 12px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.6;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.options {
  position: absolute;
  top: calc(100% + 4px);
  left: 0;
  z-index: 30;
  min-width: 100%;
  margin: 0;
  padding: 4px;
  list-style: none;
}
.options li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  position: relative;
  padding: 6px 30px 6px 10px;
  border-radius: 6px;
  white-space: nowrap;
  cursor: pointer;
}
.options li.active {
  background: var(--chosen-bg);
  color: var(--gold-pale);
}
.options li.selected {
  color: var(--gold);
}
.options li.selected::after {
  content: '✓';
  position: absolute;
  right: 10px;
}
/* shape of the item, cell by cell (as in the free space strip of a mule) */
.shape {
  display: inline-grid;
  flex: none;
  grid-template-columns: repeat(var(--w), 4px);
  grid-template-rows: repeat(var(--h), 4px);
  gap: 1px;
  padding: 1px;
  border: 1px solid currentColor;
}
.cell {
  background: currentColor;
  opacity: 0.5;
}
</style>
