<script setup lang="ts">
import { computed, ref } from 'vue'
import type { ChanceRoll, DamageLine, SourceLine } from '../../../api'
import { useSheetPart } from '../../../escape'
import StatSources from './StatSources.vue'

/**
 * Value of a wearer with its detail by source (`StatSources`): a cell of a table of statistics, or another element with
 * `tag`. The value is underlined when it has sources. The pointer on the cell shows the detail. The focus pins it, by a
 * click or the keyboard: it stays until the focus leaves the cell. So a single detail is pinned at a time on a page.
 * The cell itself takes the focus of a click beside the value, or on the text of its pinned detail. Escape closes the
 * pinned detail with all that is open in the sheet (`useSheetPart`).
 * The names of the items are links in the pinned detail only: a detail shown by the pointer does not catch it. The
 * detail of a damage has no link.
 * Slots: the value, underlined, and `after`, what follows it in the cell.
 */
const props = withDefaults(
  defineProps<{
    /** element of the cell */
    tag?: 'td' | 'span'
    lines?: SourceLine[]
    /** damage of the character or of the mercenary, by type: replaces `lines` */
    damage?: DamageLine[]
    /** rolls of a chance, in percent: replaces `lines` */
    rolls?: ChanceRoll[]
    /** value, or minimum and maximum of damage; null for a text without a number, whose sources are only named */
    total: number | { min: number; max: number } | null
    /** names the `percent` line of this value: enhanced defense or damage, bonus of the attack rating */
    enhanced?: 'defense' | 'attackRating' | 'damage'
    /** name of the weapon whose hits have this value, when each of two weapons has its own */
    weapon?: string
  }>(),
  { tag: 'td', lines: () => [] },
)

/** item of a source to show (its `ItemRecord.id`), clicked in the pinned detail */
const emit = defineEmits<{ pick: [itemId: string] }>()

const detailed = computed(() => !!props.damage || !!props.rolls || props.lines.length > 0)
const hovered = ref(false)
const value = ref<HTMLButtonElement | null>(null)
/** the focus is in the cell, and Escape has not closed the detail since */
const pinned = ref(false)
const open = computed(() => detailed.value && (hovered.value || pinned.value))

function onFocusout(e: FocusEvent) {
  pinned.value = (e.currentTarget as Element).contains(e.relatedTarget as Node | null)
}

function unpin() {
  // before the detail goes away with the link that may have the focus
  value.value!.focus({ preventScroll: true })
  pinned.value = false
  hovered.value = false
}
useSheetPart({ isOpen: () => open.value && pinned.value, close: unpin })
</script>

<template>
  <component
    :is="tag"
    :class="{ detailed, pinned }"
    :tabindex="detailed ? -1 : undefined"
    @mouseenter="hovered = true"
    @mouseleave="hovered = false"
    @focusin="pinned = true"
    @focusout="onFocusout"
    @click="pinned = true"
  >
    <button v-if="detailed" ref="value" type="button" class="link value" :aria-expanded="open"><slot /></button>
    <slot v-else />
    <slot name="after" />
    <StatSources
      v-if="open"
      :lines="lines"
      :damage="damage"
      :rolls="rolls"
      :total="total"
      :enhanced="enhanced"
      :weapon="weapon"
      :pickable="pinned && !damage"
      @pick="emit('pick', $event)"
    />
  </component>
</template>

<style scoped>
/* the detail opens under the cell */
.detailed {
  position: relative;
}
/* underlined like a word explained; its colour tells whether the items raise it, so it stays under the pointer too */
.value {
  text-decoration: underline dotted var(--muted);
  text-underline-offset: 3px;
  color: inherit;
  cursor: help;
}
.value:hover:not(:disabled),
.value:focus-visible {
  color: inherit;
  text-decoration-color: var(--gold);
}
/* the pinned detail catches the mouse, for its links; a detail shown by the pointer opens above it */
.pinned :deep(.sources) {
  pointer-events: auto;
}
.detailed:not(.pinned) :deep(.sources) {
  z-index: 21;
}
</style>
