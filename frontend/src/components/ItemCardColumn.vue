<script setup lang="ts">
import { ref, watch, type Ref } from 'vue'
import type { DescribedItem } from '../api'
import type { ItemPlace } from '../bufferPlace'
import { useDraggableCard, type Offset } from '../draggableCard'
import { t } from '../i18n'
import CardTools from './CardTools.vue'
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
 * 1. the description, the last block to scroll; above it a band with the owner, the place and the size of the item
 *    (`place`), or its size alone (`size`), or no band. On a read-only sheet, the owner is not a link;
 * 2. the favourite lists that hold the item: no block when no list does, nor on a read-only sheet;
 * 3. the pieces of its set, or the copies of the unique or of the runeword, unless `copies` is false.
 * Docked in its page by default, with the square frame of the panels; `floating` gives it the rounded look of what
 * floats, and its band becomes the grip that moves the card. A floating card is a dialog. The band has a ✕ when the
 * page listens to `close`, docked or floating, and a floating card has a pin when the page listens to `pin` (several
 * cards at once: `floatingCards.ts`). In the same way, a floating card has a fold button when the page listens to
 * `fold`. `folded` leaves the picture, the name, the base and the quality of the item, under the band and its buttons.
 * The page places the column and gives its width, or puts it beside a list with `.card-beside` (style.css).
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
    /** listener of `close`, declared as a prop to know whether the page can close the card */
    onClose?: () => void
    /** pinned card, which stays when another item is chosen */
    pinned?: boolean
    /** listener of `pin`, declared as a prop to know whether the page can pin the card */
    onPin?: () => void
    /** card reduced to what tells its item */
    folded?: boolean
    /** listener of `fold`, declared as a prop to know whether the page can fold the card */
    onFold?: () => void
    /** move of the card, kept by a page that shows it again later */
    offset?: Ref<Offset>
  }>(),
  { copies: true },
)
const emit = defineEmits<{ close: []; pin: []; fold: [] }>()

const column = ref<HTMLElement | null>(null)
const { dragging, style, startDrag, keepInside } = useDraggableCard(column, () => props.floating, props.offset)
// a moved card keeps its place for the next item, which may make it higher
watch(() => props.item, keepInside, { flush: 'post' })
</script>

<template>
  <div
    ref="column"
    class="card-column"
    :class="{ floating, dragging }"
    :style="style"
    :role="floating ? 'dialog' : undefined"
    :aria-label="floating ? t('itemCard.label') : undefined"
  >
    <div class="card-block description">
      <div
        v-if="place || (size && item.invWidth && item.invHeight)"
        class="where"
        :class="{
          grip: floating,
          closable: onClose,
          pinnable: floating && onPin,
          foldable: floating && onFold,
          folded,
        }"
        @pointerdown="startDrag"
      >
        <CardTools
          :foldable="floating && !!onFold"
          :folded="folded"
          :pinnable="floating && !!onPin"
          :pinned="pinned"
          :closable="!!onClose"
          @fold="emit('fold')"
          @pin="emit('pin')"
          @close="emit('close')"
        />
        <template v-if="!folded">
          <template v-if="place">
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
          </template>
          <ItemSize :item="item" />
          <div v-if="place?.archived">
            <FolderBadge>{{ t('items.archivedIn', { folder: place.folder }) }}</FolderBadge>
          </div>
        </template>
      </div>
      <ItemTooltip :item="item" :wearer="wearer" :compact="folded" />
    </div>
    <ItemFavouriteLists v-if="!folded && !readOnly" :item-id="itemId" :name="item.name" />
    <template v-if="!folded && copies">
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
  /* room for the mark of the grip */
  padding-left: 20px;
}
/* whatever the height of the column, the description keeps its own, except beside a list (.card-beside of style.css) */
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
/* room for the close button, in the corner of the band, then for the pin on its left, then for the fold button */
.where.closable {
  position: relative;
  padding-right: 40px;
}
.where.pinnable {
  padding-right: 68px;
}
.where.foldable {
  padding-right: 96px;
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
