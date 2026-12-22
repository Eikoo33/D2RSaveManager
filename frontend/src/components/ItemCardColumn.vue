<script setup lang="ts">
import { ref, watch, type Ref } from 'vue'
import type { DescribedItem } from '../api'
import type { ItemPlace } from '../bufferPlace'
import { useDraggableCard, type Offset } from '../draggableCard'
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
 * 1. the description, the last block to scroll; above it a band with the owner, the place and the size of the item
 *    (`place`), or its size alone (`size`), or no band. On a read-only sheet, the owner is not a link;
 * 2. the favourite lists that hold the item: no block when no list does, nor on a read-only sheet;
 * 3. the pieces of its set, or the copies of the unique or of the runeword, unless `copies` is false.
 * Docked in its page by default, with the square frame of the panels; `floating` gives it the rounded look of what
 * floats, and its band becomes the grip that moves the card. A floating card is a dialog. The band has a ✕ when the
 * page listens to `close`, docked or floating, and a floating card has a pin when the page listens to `pin` (several
 * cards at once: `floatingCards.ts`). The page places the column and gives its width, or puts it beside a list with
 * `.card-beside` (style.css).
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
    /** move of the card, kept by a page that shows it again later */
    offset?: Ref<Offset>
  }>(),
  { copies: true },
)
const emit = defineEmits<{ close: []; pin: [] }>()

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
        :class="{ grip: floating, closable: onClose, pinnable: floating && onPin }"
        @pointerdown="startDrag"
      >
        <span v-if="onClose || (floating && onPin)" class="tools">
          <button
            v-if="floating && onPin"
            type="button"
            class="ghost pin"
            :title="t(pinned ? 'itemCard.unpin' : 'itemCard.pin')"
            :aria-label="t(pinned ? 'itemCard.unpin' : 'itemCard.pin')"
            :aria-pressed="pinned"
            @click="emit('pin')"
          >
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path d="M5 2h6M6 2v4L4 9.5h8L10 6V2M8 9.5V14.5" />
            </svg>
          </button>
          <button
            v-if="onClose"
            type="button"
            class="ghost close"
            :title="t('close')"
            :aria-label="t('close')"
            @click="emit('close')"
          >
            ✕
          </button>
        </span>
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
/* room for the close button, in the corner of the band, then for the pin on its left */
.where.closable {
  position: relative;
  padding-right: 40px;
}
.where.pinnable {
  padding-right: 68px;
}
.tools {
  position: absolute;
  top: 2px;
  right: 2px;
  display: flex;
}
.pin {
  display: grid;
  place-items: center;
  padding: 6px;
}
.pin svg {
  width: 14px;
  height: 14px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
/* pinned: the pin is gold and filled */
.pin[aria-pressed='true'],
.pin[aria-pressed='true']:hover:not(:disabled) {
  color: var(--gold);
}
.pin[aria-pressed='true'] svg {
  fill: currentColor;
}
.owner {
  font-weight: 600;
}
</style>
