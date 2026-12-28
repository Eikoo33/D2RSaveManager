<script setup lang="ts">
import type { DescribedItem } from '../../../api'
import type { ItemPlace } from '../../../bufferPlace'
import { t } from '../../../i18n'
import FolderBadge from '../owner/FolderBadge.vue'
import OwnerLink from '../owner/OwnerLink.vue'
import ItemSize from './ItemSize.vue'

/**
 * Top band of the text of a card (`ItemCardColumn`, `ItemPairCard`): the owner, the place, the size of the item and its
 * archive folder, one line each. With `readOnly`, the owner is not a link. `folded` leaves only the slot, which holds
 * the buttons of the card.
 */
defineProps<{ place: ItemPlace; item: DescribedItem; readOnly?: boolean; folded?: boolean }>()
</script>

<template>
  <div class="where" :class="{ folded }">
    <slot />
    <template v-if="!folded">
      <div>
        <span class="muted">{{ t('items.ownerLabel') }}</span>{{ ' ' }}<OwnerLink
          class="owner"
          :owner-type="place.ownerType"
          :owner-id="place.ownerId"
          :name="place.ownerName"
          :item-id="place.id"
          :plain="readOnly"
        />
        <span v-if="place.ownerClass" class="faint">{{ ' ' }}({{ place.ownerClass }})</span>
      </div>
      <div><span class="muted">{{ t('items.locationLabel') }}</span> {{ place.locationLabel }}</div>
      <ItemSize :item="item" />
      <div v-if="place.archived">
        <FolderBadge>{{ t('items.archivedIn', { folder: place.folder }) }}</FolderBadge>
      </div>
    </template>
  </div>
</template>

<style scoped>
.where {
  display: grid;
  gap: 1px;
  padding: 9px 14px 8px;
  border-bottom: 1px solid var(--border);
  background: var(--panel);
  font-size: 13.5px;
}
/* folded: the band has no line of text left, and keeps the height of its buttons */
.where.folded {
  min-height: 35px;
  padding-block: 0;
}
.owner {
  font-weight: 600;
}
</style>
