<script setup lang="ts" generic="Row">
import { computed, onWatcherCleanup, ref, watch } from 'vue'

/**
 * Rows of a long list, in its `ul`: the first ones, then more each time the player comes near the last one drawn. A
 * thousand elements drawn at once would freeze the page. The slot draws the rows of `shown`. What counts the rows or
 * acts on them reads the whole list, not `shown`.
 *
 * The number of rows drawn stays when the list is read again. A list that starts again from its top is another element
 * (`:key` on the `ul`): it draws its first rows again.
 */
const props = defineProps<{ rows: Row[] }>()

/** rows added each time, more than a high window shows */
const STEP = 20
const drawn = ref(STEP)
const shown = computed(() => props.rows.slice(0, drawn.value))

const end = ref<HTMLElement | null>(null)
// an observer tells a change only: after each growth, another one tells whether the end is still near
watch(
  [end, drawn],
  ([element]) => {
    if (!element) return
    const observer = new IntersectionObserver((entries) => {
      if (entries.some(({ isIntersecting }) => isIntersecting)) drawn.value += STEP
    })
    observer.observe(element)
    onWatcherCleanup(() => observer.disconnect())
  },
  { flush: 'post' },
)
</script>

<template>
  <slot :shown="shown" />
  <li v-if="shown.length < rows.length" class="end" aria-hidden="true"><div ref="end" class="near" /></li>
</template>

<style scoped>
/* nothing is drawn, not even the frame of a tile in a grid of tiles, and the clicks go through it */
.end {
  position: relative;
  height: 1px;
  visibility: hidden;
}
/* it reaches up and to the left over the last rows, so it comes into view before the end does, in a list that scrolls
   down as in one that scrolls sideways */
.near {
  position: absolute;
  right: 0;
  bottom: 0;
  width: 1000px;
  height: 1000px;
}
</style>
