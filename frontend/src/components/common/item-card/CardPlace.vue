<script setup lang="ts">
import type { DescribedItem } from '../../../api'
import type { ItemPlace } from '../../../bufferPlace'
import { t } from '../../../i18n'
import { qualityClass } from '../../../store'
import FolderBadge from '../owner/FolderBadge.vue'
import OwnerLink from '../owner/OwnerLink.vue'
import OwnerPortrait from '../owner/OwnerPortrait.vue'
import ItemSize from './ItemSize.vue'

/**
 * Top band of the text of a card (`ItemCardColumn`, `ItemPairCard`): the portrait of the owner, unless `portrait` is
 * false, then one line each for the item, its owner, its place, its size and the folder of an archived owner. With
 * `readOnly`, the owner is not a link. `folded` and `short` leave only the slot, which holds the buttons of the card.
 * `--tools`: room of these buttons at the end of the first line.
 */
withDefaults(
  defineProps<{
    place: ItemPlace
    item: DescribedItem
    readOnly?: boolean
    portrait?: boolean
    /** the whole card is reduced to what tells its item */
    folded?: boolean
    /** the card has too little height for the lines of its band */
    short?: boolean
  }>(),
  { portrait: true },
)
</script>

<template>
  <div class="where" :class="{ folded, short }">
    <slot />
    <template v-if="!folded && !short">
      <OwnerPortrait
        v-if="portrait"
        :stash="place.ownerType === 'stash'"
        :class-id="place.ownerClassId"
        :class-name="place.ownerClass"
      />
      <div class="lines">
        <div>
          <span class="muted">{{ t('items.itemLabel') }}</span>{{ ' ' }}<span
            class="item-name"
            :class="qualityClass(item.quality, item.runeword, item.category)"
            >{{ item.name }}</span
          >
        </div>
        <div>
          <span class="muted">{{ t('items.ownerLabel') }}</span>{{ ' ' }}<OwnerLink
            class="owner"
            :owner-type="place.ownerType"
            :owner-id="place.ownerId"
            :name="place.ownerName"
            :item-id="place.id"
            :plain="readOnly"
          />
          <span v-if="place.ownerClass" class="muted">{{ ' ' }}({{ place.ownerClass }})</span>
        </div>
        <div>
          <span class="muted">{{ t('items.locationLabel') }}</span>{{ ' ' }}<span
            class="place"
          >{{ place.locationLabel }}</span>
        </div>
        <ItemSize :item="item" />
        <div v-if="place.archived">
          <FolderBadge class="folder" :folder="place.folder" />
        </div>
      </div>
    </template>
  </div>
</template>

<style scoped>
/* the metal plate and its gold strip, which lies in the bottom padding: textures.css */
.where {
  position: relative;
  display: flex;
  gap: 11px;
  container: item-band / inline-size;
  padding: 9px 14px 11px;
  font-size: 13.5px;
}
.lines {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
  line-height: 1.5;
}
.lines::before {
  content: '';
  float: right;
  width: var(--tools, 0);
  height: 20px;
}
/* the band has no line of text left, and keeps the height of its buttons */
.where:is(.folded, .short) {
  min-height: 35px;
  padding-block: 0;
}
.owner,
.item-name,
.place,
.item-size :deep(.size) {
  font-weight: 600;
}
.folder {
  margin-top: 4px;
}
</style>
