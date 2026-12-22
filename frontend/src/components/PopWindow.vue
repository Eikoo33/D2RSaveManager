<script setup lang="ts">
import { onMounted, ref } from 'vue'

/**
 * Window that opens over a page: a veil, then a square framed window with its title strip, its content, which scrolls
 * inside the frame, and its foot, which stays visible. Escape and a press on the veil emit `close`. When it opens, it
 * focuses the element of its content marked `autofocus` (and selects the text of a field).
 * Slots: `head` (what stays above the content, for instance a tab bar), the content, `message` (above the buttons) and
 * `foot` (the buttons). The attributes and the other listeners go to the window, not to the veil.
 */
defineOptions({ inheritAttrs: false })

const props = withDefaults(
  defineProps<{
    /** width of the window in px, less in a page that is too narrow */
    width: number
    /** title of the strip; none: no strip */
    title?: string
    /** `form`: the window is a form, submitted by a button of its foot */
    tag?: 'div' | 'form'
    /** null: the window announces no role */
    role?: 'dialog' | 'alertdialog' | null
    /** inside another window: Escape closes this one only */
    nested?: boolean
    /** above the other windows */
    above?: boolean
    /** at the top, not in the middle: the window does not move when the height of its content changes */
    top?: boolean
  }>(),
  { tag: 'div', role: 'dialog' },
)
const emit = defineEmits<{ close: [] }>()

const box = ref<HTMLElement | null>(null)

onMounted(() => {
  const first = box.value!.querySelector<HTMLElement>('[autofocus]')
  first?.focus({ preventScroll: true })
  if (first instanceof HTMLInputElement) first.select()
})

function onEscape(e: KeyboardEvent) {
  if (props.nested) e.stopPropagation()
  emit('close')
}
</script>

<template>
  <div class="backdrop" :class="{ 'at-top': top, above }" @mousedown.self="emit('close')" @keydown.esc="onEscape">
    <component
      :is="tag"
      ref="box"
      class="dialog"
      :role="role"
      :aria-modal="role && 'true'"
      :style="{ '--pop-w': `${width}px` }"
      v-bind="$attrs"
    >
      <h3 v-if="title" class="dialog-title">{{ title }}</h3>
      <slot name="head" />
      <div class="dialog-body"><slot /></div>
      <div class="dialog-foot">
        <slot name="message" />
        <div class="actions"><slot name="foot" /></div>
      </div>
    </component>
  </div>
</template>

<style scoped>
.backdrop {
  position: fixed;
  inset: 0;
  background: var(--veil);
  display: grid;
  place-items: center;
  z-index: 90;
}
.backdrop.above {
  z-index: 100;
}
.dialog {
  width: min(var(--pop-w), calc(var(--screen-width) - 32px));
  max-height: calc(var(--screen-height) - 32px);
}
/* not `top`: the scoped style of App (its header) reaches the root of this component */
.backdrop.at-top {
  align-items: start;
}
/* same gap at the top and, at most, at the bottom */
.at-top > .dialog {
  --edge: 112px;
  margin-top: var(--edge);
  max-height: calc(var(--screen-height) - 2 * var(--edge));
}
/* the content scrolls alone, inside the frame; its blocks keep their height */
.dialog-body {
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-height: 0;
  overflow: auto;
  padding: 16px 18px;
}
.dialog-body > :slotted(*) {
  flex-shrink: 0;
}
.dialog-foot {
  flex: none;
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 10px 18px 12px;
  border-top: 1px solid var(--border);
}
/* the main button is taller than the others: each one keeps its height */
.actions {
  display: flex;
  justify-content: flex-end;
  align-items: center;
  gap: 10px;
}
</style>
