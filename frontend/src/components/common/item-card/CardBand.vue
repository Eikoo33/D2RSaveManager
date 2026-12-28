<script setup lang="ts">
import type { Tone } from '../../../cardPair'

/**
 * Band above one of two cards side by side (`ComparedCards`): the word of the copy in its row, a note, and the colour
 * of the card. It is the grip that moves the cards: the page listens to `pointerdown`.
 */
defineProps<{ tone: Tone; title: string; note?: string }>()
</script>

<template>
  <div class="grip band" :class="tone">
    <span class="band-title">{{ title }}</span>
    <span v-if="note" class="note">{{ note }}</span>
  </div>
</template>

<style scoped>
.band {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 0 12px 0 20px;
  border: 1px solid;
  border-top-left-radius: var(--radius-float);
  border-top-right-radius: var(--radius-float);
  white-space: nowrap;
}
.worse {
  border-color: var(--worse-border);
  color: var(--worse);
  background: var(--worse-bg);
}
.better {
  border-color: var(--better-border);
  color: var(--ok);
  background: var(--better-bg);
}
.band-title {
  font-size: 14px;
  letter-spacing: 0.06em;
  text-transform: uppercase;
}
.note {
  font-size: 13px;
}
</style>
