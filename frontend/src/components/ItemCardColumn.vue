<script setup lang="ts">
import { ref, watch } from 'vue'
import type { DescribedItem } from '../api'
import type { ItemPlace } from '../bufferPlace'
import { useDraggableCard } from '../draggableCard'
import { t } from '../i18n'
import FolderBadge from './FolderBadge.vue'
import ItemFavouriteLists from './ItemFavouriteLists.vue'
import ItemSize from './ItemSize.vue'
import ItemTooltip, { type Wearer } from './ItemTooltip.vue'
import OwnerLink from './OwnerLink.vue'
import RunewordPanel from './RunewordPanel.vue'
import SetPanel from './SetPanel.vue'
import UniquePanel from './UniquePanel.vue'

/**
 * Card of an item, wherever the application shows one: a column of three blocks, each in its frame.
 * 1. the description, never cut; above it a band with the owner, the place and the size of the item (`place`), or its
 *    size alone (`size`), or no band; a floating card always has its band, with the size when nothing else is given;
 * 2. the favourite lists that hold the item, except on a read-only sheet;
 * 3. the pieces of its set, or the copies of the unique or of the runeword, unless `copies` is false.
 * Docked in its page by default, with the square frame of the panels; `floating` gives it the rounded look of what
 * floats, and its band becomes the grip that moves the card. The page places the column and gives its width.
 */
const props = withDefaults(
  defineProps<{
    item: DescribedItem
    itemId: string
    wearer?: Wearer
    readOnly?: boolean
    place?: ItemPlace
    size?: boolean
    copies?: boolean
    floating?: boolean
  }>(),
  { copies: true },
)

const column = ref<HTMLElement | null>(null)
const { dragging, style, startDrag, keepInside } = useDraggableCard(column, () => props.floating)
// a moved card keeps its place for the next item, which may make it higher
watch(() => props.item, keepInside, { flush: 'post' })
</script>

<template>
  <div ref="column" class="card-column" :class="{ floating, dragging }" :style="style">
    <div class="card-block description">
      <div
        v-if="floating || place || (size && item.invWidth && item.invHeight)"
        class="where"
        :class="{ grip: floating }"
        @pointerdown="startDrag"
      >
        <template v-if="place">
          <div>
            <span class="muted">{{ t('items.ownerLabel') }}</span>{{ ' ' }}<OwnerLink
              class="owner"
              :owner-type="place.ownerType"
              :owner-id="place.ownerId"
              :name="place.ownerName"
              :item-id="place.id"
            />
            <span v-if="place.ownerClass" class="faint">{{ ' ' }}({{ place.ownerClass }})</span>
          </div>
          <div><span class="muted">{{ t('items.locationLabel') }}</span> {{ place.locationLabel }}</div>
        </template>
        <ItemSize :item="item" />
        <div v-if="place?.archived">
          <FolderBadge>{{ t('items.archivedIn', { folder: place.folder }) }}</FolderBadge>
        </div>
      </div>
      <ItemTooltip :item="item" :wearer="wearer" />
    </div>
    <ItemFavouriteLists v-if="!readOnly" :item-id="itemId" />
    <template v-if="copies">
      <SetPanel :item="item" :item-id="itemId" :read-only="readOnly" />
      <UniquePanel :item="item" :item-id="itemId" :read-only="readOnly" />
      <RunewordPanel :item="item" :item-id="itemId" :read-only="readOnly" />
    </template>
  </div>
</template>

<style scoped>
/* the frame of the blocks, docked or floating: .card-block of style.css */
.card-column {
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-width: 0;
}
.card-column.floating {
  gap: 6px;
}
.where.grip {
  /* room for the mark of the grip, even in a band without a text */
  min-height: 29px;
  padding-left: 20px;
}
/* whatever the height of the column, the description keeps its own */
.description {
  flex: none;
}
.where {
  display: grid;
  gap: 1px;
  padding: 9px 14px 8px;
  border-bottom: 1px solid var(--border);
  background: var(--panel);
  font-size: 13.5px;
}
.owner {
  font-weight: 600;
}
</style>
