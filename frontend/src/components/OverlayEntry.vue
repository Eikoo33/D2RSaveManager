<script setup lang="ts">
import type { CatalogueMatch } from '../api'
import { entryTone } from '../collectionWall'
import CollectionPicture from './CollectionPicture.vue'

/**
 * Row of an entry of the catalogue in the panel of the overlay: its picture (the runes of a runeword), its name and its
 * base. The slot says whether the player has it. With `missing`, dimmed: there is nothing to open.
 */
defineProps<{ entry: CatalogueMatch; missing?: boolean }>()
</script>

<template>
  <li class="entry" :class="{ missing }">
    <CollectionPicture :entry="entry" />
    <span class="cell">
      <span class="item-name line" :class="entryTone(entry.key)">{{ entry.name }}</span>
      <span v-if="entry.baseName && entry.baseName !== entry.name" class="base line">{{ entry.baseName }}</span>
    </span>
    <span class="cell end"><slot /></span>
  </li>
</template>

<style scoped>
.entry {
  --pic-height: 26px;
  --pic-width: 30px;
  display: grid;
  grid-template-columns: minmax(30px, auto) minmax(0, 1fr) auto;
  align-items: center;
  gap: 10px;
  min-height: 41px;
  padding: 2px 8px;
  line-height: 1.3;
}
.cell {
  display: grid;
  min-width: 0;
}
.end {
  text-align: right;
  font-size: 13px;
}
.line {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.base {
  font-size: 13px;
  color: var(--muted);
}
/* like a missing entry of the Collection: grey and faded picture, name in the secondary colour */
.missing {
  color: var(--muted);
}
.missing .pic {
  filter: grayscale(1);
  opacity: 0.4;
}
.missing .item-name {
  color: var(--muted);
}
</style>
