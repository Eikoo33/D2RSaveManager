<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref } from 'vue'
import { ITEM_SIZES } from '../freeSpace'
import { t } from '../i18n'

/**
 * Choix d'une taille d'objet (« 2x2 ») pour la recherche de place sur les mules, '' = aucune.
 * Liste déroulante faite maison : une liste native ne peut pas dessiner la forme de chaque taille, case par case.
 * Clavier : flèches, Début / Fin, Entrée ou Espace pour choisir, Échap pour fermer.
 */
const props = defineProps<{ modelValue: string }>()
const emit = defineEmits<{ 'update:modelValue': [value: string] }>()

interface Option {
  value: string
  label: string
  w: number
  h: number
}
const options = computed<Option[]>(() => [
  { value: '', label: t('chars.spaceAny'), w: 0, h: 0 },
  ...ITEM_SIZES.map(([w, h]) => ({ value: `${w}x${h}`, label: t('chars.spaceFor', { size: `${w}×${h}` }), w, h })),
])
const current = computed(() => options.value.find((o) => o.value === props.modelValue) ?? options.value[0])

const open = ref(false)
const active = ref(0)
const root = ref<HTMLElement | null>(null)
const list = ref<HTMLElement | null>(null)

function onOutside(e: MouseEvent) {
  if (root.value && !root.value.contains(e.target as Node)) close()
}
async function show() {
  open.value = true
  active.value = Math.max(0, options.value.indexOf(current.value))
  document.addEventListener('mousedown', onOutside)
  await nextTick()
  list.value?.focus()
}
function close() {
  open.value = false
  document.removeEventListener('mousedown', onOutside)
}
onBeforeUnmount(close)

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
    close()
  }
}
</script>

<template>
  <span ref="root" class="size-select">
    <button
      type="button"
      class="trigger"
      :class="{ on: modelValue }"
      :title="t('chars.spaceHint')"
      aria-haspopup="listbox"
      :aria-expanded="open"
      @click="open ? close() : show()"
      @keydown="onTriggerKey"
    >
      <span class="label">{{ current.label }}</span>
      <span v-if="current.w" class="shape" :style="{ '--w': current.w, '--h': current.h }" aria-hidden="true">
        <span v-for="i in current.w * current.h" :key="i" class="cell" />
      </span>
      <svg class="chevron" viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 4.5 L6 8 L9.5 4.5" /></svg>
    </button>
    <ul
      v-if="open"
      ref="list"
      class="options"
      role="listbox"
      tabindex="-1"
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
/* même allure qu'un champ select */
.trigger {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  min-height: 34px;
  padding: 6px 10px;
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 6px;
}
.trigger:hover:not(:disabled) {
  background: var(--panel);
}
.trigger.on {
  border-color: var(--gold);
  color: var(--gold);
}
.chevron {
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
  background: var(--panel);
  border: 1px solid var(--border-strong);
  border-radius: 6px;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.5);
  outline: none;
}
.options li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 5px 8px;
  border-radius: 4px;
  white-space: nowrap;
  cursor: pointer;
}
.options li.active {
  background: var(--panel-3);
}
.options li.selected {
  color: var(--gold);
}
/* forme de l'objet, case par case (comme dans le bandeau de place libre d'une mule) */
.shape {
  display: inline-grid;
  flex: none;
  grid-template-columns: repeat(var(--w), 4px);
  grid-template-rows: repeat(var(--h), 4px);
  gap: 1px;
  padding: 1px;
  border: 1px solid currentColor;
  border-radius: 2px;
}
.cell {
  border-radius: 1px;
  background: currentColor;
  opacity: 0.5;
}
</style>
