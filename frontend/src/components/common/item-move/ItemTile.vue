<script setup lang="ts">
import type { DescribedItem, FavouriteItem } from '../../../api'
import { qualityClass } from '../../../store'
import DuplicateMark from '../item-list/DuplicateMark.vue'
import ItemTypeIcon from '../item-list/ItemTypeIcon.vue'

/**
 * Content of an item tile (buffer and favourites panel of the Transfer tab, items of "Move to…"): reduced image, then
 * the name in the colour of its quality, the owner and the container, each on one line. The item is a described item or
 * the snapshot of a favourite. The frame and the actions of the tile belong to its container (`.tile-grid` of style.css
 * for a grid of tiles, `.item-frame` for a tile alone). A duplicated game identifier (`duplicateId`) is marked in the
 * top left corner of the image; a number of copies (`times`) follows the name (×N).
 */
defineProps<{
  item: DescribedItem | FavouriteItem
  owner: string
  place: string
  duplicateId?: boolean
  times?: number
}>()
</script>

<template>
  <span class="item-tile">
    <span class="icon-box">
      <ItemTypeIcon :item="item" />
      <DuplicateMark v-if="duplicateId" class="corner" />
    </span>
    <span class="text">
      <span class="title">
        <span class="name" :class="qualityClass(item.quality, 'runeword' in item && item.runeword, item.category)">{{
          item.name
        }}</span>
        <span v-if="times" class="times">×{{ times }}</span>
      </span>
      <span class="owner muted">{{ owner }}</span>
      <span class="place muted">{{ place }}</span>
    </span>
  </span>
</template>

<style scoped>
.item-tile {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 1;
  min-width: 0;
}
/* the image, and the mark of a duplicated identifier in its top left corner */
.icon-box {
  position: relative;
  display: flex;
  flex: none;
}
.corner {
  position: absolute;
  top: -2px;
  left: -2px;
  padding: 1px;
  background: var(--mark-bg);
}
.text {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
}
.title,
.owner,
.place {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.name {
  font-weight: 600;
}
/* number of copies of a favourite, after its name */
.times {
  margin-left: 6px;
  color: var(--duplicate);
}
/* the owner, then the place below, smaller: three lines fit in the height of a tile */
.owner,
.place {
  font-size: 12px;
  line-height: 1.3;
}
</style>
