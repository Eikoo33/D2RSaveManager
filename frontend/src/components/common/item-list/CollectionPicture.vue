<script setup lang="ts">
import { computed } from 'vue'
import type { CatalogueMatch, CollectionEntry } from '../../../api'
import { itemTypeIcon } from '../../../itemTypeIcons'

/**
 * Picture of an entry of the collection, on its tile, in its card and in the panel of the overlay: its image, or the
 * pictogram of its category; a runeword: its runes side by side, in order. Its box is 44 px high and an image 64 px
 * wide at most, unless the parent sets --pic-height and --pic-width. It says nothing to a screen reader: the name is
 * next to it.
 */
const props = defineProps<{ entry: CollectionEntry | CatalogueMatch }>()

const runeword = computed(() => props.entry.runes.length > 0)
const pictures = computed(() =>
  runeword.value
    ? props.entry.runes.map((code) => itemTypeIcon(code, 'rune'))
    : [itemTypeIcon(props.entry.code!, props.entry.category!, props.entry)],
)
</script>

<template>
  <span class="pic" :class="{ runes: runeword }" aria-hidden="true">
    <template v-for="(p, i) in pictures" :key="i">
      <img v-if="p.kind === 'image'" :src="p.src" alt="" />
      <svg v-else class="pic-svg" viewBox="0 0 24 24">
        <path v-for="(d, j) in p.paths" :key="j" :d="d" />
      </svg>
    </template>
  </span>
</template>

<style scoped>
.pic {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 1px;
  height: var(--pic-height, 44px);
}
img {
  max-width: var(--pic-width, 64px);
  max-height: var(--pic-height, 44px);
  object-fit: contain;
}
.runes img {
  width: 24px;
  height: 24px;
}
.pic-svg {
  width: 28px;
  height: 28px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
