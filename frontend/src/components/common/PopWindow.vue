<script setup lang="ts">
import { onMounted, onUnmounted, ref, useId } from 'vue'
import { trapFocus } from '../../focusTrap'
import { t } from '../../i18n'

/**
 * Window that opens over a page: a veil, then a square framed window with its title strip, its content, which scrolls
 * inside the frame, and its foot, which stays visible. Escape and a press on the veil emit `close`. When it opens, it
 * focuses the element of its content marked `autofocus` (and selects the text of a field), or itself without one. It
 * keeps the focus while it is on top, and gives it back to the element that had it when it closes (focusTrap.ts).
 * Slots: `head` (what stays above the content, for instance a tab bar), the content, `message` (above the buttons) and
 * `foot` (the buttons). The attributes and the other listeners go to the window, not to the veil.
 */
defineOptions({ inheritAttrs: false })

const props = withDefaults(
  defineProps<{
    /** width of the window in px, less in a page that is too narrow */
    width: number
    /**
     * height of the window in px, less in a page that is too low, for a content that is a whole sheet: it fills the
     * window without padding, scrolls by itself, and has no foot. None: the window has the height of its content
     */
    height?: number
    /** title of the strip, which names the window; none: no strip, the caller gives an `aria-label` */
    title?: string
    /** a ✕ at the right end of the strip, which emits `close` too */
    closable?: boolean
    /** `form`: the window is a form, submitted by a button of its foot */
    tag?: 'div' | 'form'
    role?: 'dialog' | 'alertdialog'
    /** inside another window: Escape closes this one only */
    nested?: boolean
    /** above the other windows */
    above?: boolean
    /** it fills the height of the page, whatever its content: it does not move when its content changes */
    tall?: boolean
  }>(),
  { tag: 'div', role: 'dialog' },
)
// the default action of the press on the veil is prevented: the browser would take the focus from the element that has
// just got it back
const emit = defineEmits<{ close: [] }>()

const titleId = useId()
const box = ref<HTMLElement | null>(null)
let release: () => void

onMounted(() => {
  const first = box.value!.querySelector<HTMLElement>('[autofocus]')
  release = trapFocus(box.value!, first ?? box.value!, props.above)
  if (first instanceof HTMLInputElement) first.select()
})
// after the closing, not before: a window that closes with the one it is in must not give the focus back inside it
onUnmounted(() => release())

function onEscape(e: KeyboardEvent) {
  if (props.nested) e.stopPropagation()
  // the page under the window knows that the key has been used: the window may be gone when it hears it
  e.preventDefault()
  emit('close')
}
</script>

<template>
  <div
    class="backdrop"
    :class="{ above }"
    @mousedown.self.prevent="emit('close')"
    @keydown.esc="onEscape"
  >
    <component
      :is="tag"
      ref="box"
      class="dialog"
      :class="{ sized: height, tall }"
      tabindex="-1"
      :role="role"
      aria-modal="true"
      :aria-labelledby="title && titleId"
      :style="{ '--pop-w': `${width}px`, '--pop-h': height && `${height}px` }"
      v-bind="$attrs"
    >
      <h3 v-if="title" :id="titleId" class="dialog-title">{{ title }}</h3>
      <button
        v-if="closable"
        type="button"
        class="ghost close"
        :title="t('close')"
        :aria-label="t('close')"
        @click="emit('close')"
      >
        ✕
      </button>
      <slot name="head" />
      <div class="dialog-body"><slot /></div>
      <div v-if="!height" class="dialog-foot">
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
.dialog.sized {
  height: min(var(--pop-h), calc(var(--screen-height) - 32px));
}
/* 36 px of the page stay in view above and below */
.dialog.tall {
  height: calc(var(--screen-height) - 72px);
}
/* over the title strip, which keeps its height and its centred title */
.close {
  position: absolute;
  top: 6px;
  right: 12px;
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
/* the foot stays at the bottom, even under a short content */
.tall > .dialog-body {
  flex: 1;
}
/* a sheet has its own padding and its own scroll */
.sized > .dialog-body {
  flex: 1;
  padding: 0;
  overflow: hidden;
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
