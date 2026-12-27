<script setup lang="ts">
import { computed, ref, useTemplateRef, watch } from 'vue'
import type { SourceLine } from '../../../api'
import { floatingPlace, measureFloating, type Place } from '../../../floatingPlace'
import StatSources from '../statistics/StatSources.vue'

/**
 * Level of a skill, on the corner of its icon. The pointer on it shows its composition by source (`StatSources`), in
 * the language of the items; a level without a source shows nothing. A click chooses the skill, like one on the icon:
 * the detail at the side gives the same composition, with its links. The keyboard goes through the icon.
 * The bubble opens beside the level, inside the part of the sheet in view (`floatingPlace`): no edge cuts it. The cell
 * of the skill, the parent of this component, is the positioned element from which its place counts.
 */
const props = defineProps<{
  level: number
  /** composition of the level */
  lines: SourceLine[]
  /** the items raise the level above the points spent */
  raised: boolean
}>()
const emit = defineEmits<{ choose: [] }>()

/** gap between the level and its bubble, in px */
const GAP = 4
/** distance kept from the edges of the sheet, in px: its scroll bar takes 10 px */
const MARGIN = 12

const hovered = ref(false)
const open = computed(() => hovered.value && props.lines.length > 0)
const square = useTemplateRef('square')
const bubble = useTemplateRef('bubble')
const place = ref<Place>()

// the bubble has another size with the lines of another weapon set
watch(
  [bubble, () => props.lines],
  () => {
    if (!bubble.value) return
    const level = square.value!
    const { anchor, card, room } = measureFloating(bubble.value.$el, level, level.parentElement!)
    const inside = {
      left: room.left + MARGIN,
      top: room.top + MARGIN,
      right: room.right - MARGIN,
      bottom: room.bottom - MARGIN,
    }
    place.value = floatingPlace({ anchor, card, room: inside, gap: GAP })
  },
  { flush: 'post' },
)
</script>

<template>
  <span
    ref="square"
    class="level"
    :class="{ raised }"
    @mouseenter="hovered = true"
    @mouseleave="hovered = false"
    @click="emit('choose')"
    >{{ level }}</span
  >
  <!-- beside the level, not in it: the levels of the next skills would be painted over it -->
  <StatSources v-if="open" ref="bubble" class="bubble" :style="place" :lines="lines" :total="level" item-texts />
</template>

<style scoped>
/* small opaque square on the bottom right corner of the icon, framed in dim gold */
.level {
  position: absolute;
  top: 30px;
  left: calc(50% + 9px);
  z-index: 1;
  display: grid;
  place-items: center;
  min-width: 18px;
  height: 16px;
  padding: 0 2px;
  border: 1px solid var(--gold-dim);
  background: var(--panel-3);
  color: var(--text);
  font-size: 11px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  line-height: 1;
  cursor: pointer;
}
/* in blue when the items raise it, like the statistics */
.raised {
  color: var(--blue);
}
/* its place is computed, instead of the one under a value */
.sources.bubble {
  right: auto;
  margin: 0;
}
</style>
