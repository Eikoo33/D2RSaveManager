<script setup lang="ts">
import { ref, watch, type Ref } from 'vue'
import type { DescribedItem } from '../../../api'
import type { ItemPlace } from '../../../bufferPlace'
import { useDraggableCard, type Offset } from '../../../draggableCard'
import { t } from '../../../i18n'
import { qualityClass } from '../../../store'
import CardTools from './CardTools.vue'
import FolderBadge from '../owner/FolderBadge.vue'
import ItemFavouriteLists from './ItemFavouriteLists.vue'
import ItemSize from './ItemSize.vue'
import ItemTooltip, { type Wearer } from './ItemTooltip.vue'
import OwnerLink from '../owner/OwnerLink.vue'
import OwnerPortrait from '../owner/OwnerPortrait.vue'
import RunewordPanel from './RunewordPanel.vue'
import SetPanel from './SetPanel.vue'
import UniquePanel from './UniquePanel.vue'

/**
 * Card of an item, wherever the application shows one: a column of three blocks, each in its frame.
 * 1. the description, the last block to scroll; above it a band (`place`), or no band. The band has the portrait of the
 *    owner, unless `portrait` is false, then the item, its owner, its place, its size and the folder of an archived
 *    owner. On a read-only sheet, the owner is not a link;
 * 2. the favourite lists that hold the item: no block when no list does, nor on a read-only sheet;
 * 3. the pieces of its set, or the copies of the unique or of the runeword, unless `copies` is false.
 * Docked in its page by default, with the square frame of the panels; `floating` gives it the rounded look of what
 * floats, and its band becomes the grip that moves the card. A floating card is a dialog. The band has a ✕ when the
 * page listens to `close`, docked or floating, and a floating card has a pin when the page listens to `pin` (several
 * cards at once: `floatingCards.ts`). In the same way, a floating card has a fold button when the page listens to
 * `fold`. `folded` leaves the band with its buttons, then what `compact` leaves of the description.
 * The page places the column and gives its width, or puts it beside a list with `.card-beside` (style.css).
 */
const props = withDefaults(
  defineProps<{
    item: DescribedItem
    itemId: string
    wearer?: Wearer
    readOnly?: boolean
    place?: ItemPlace
    copies?: boolean
    /** portrait of the owner in the band; false on the Items tab of a character sheet, which already shows it */
    portrait?: boolean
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
  { copies: true, portrait: true },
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
        v-if="place"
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
        <OwnerPortrait
          v-if="portrait && !folded"
          :stash="place.ownerType === 'stash'"
          :class-id="place.ownerClassId"
          :class-name="place.ownerClass"
        />
        <div v-if="!folded" class="lines">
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
            <FolderBadge class="folder" :title="t('items.archivedIn', { folder: place.folder })">
              <span class="folder-name" aria-hidden="true">{{ place.folder }}</span>
              <span class="sr-only">{{ t('items.archivedIn', { folder: place.folder }) }}</span>
            </FolderBadge>
          </div>
        </div>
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
/* the metal plate and its gold strip, which lies in the bottom padding: textures.css */
.where {
  position: relative;
  display: flex;
  gap: 11px;
  container: item-band / inline-size;
  padding: 9px 14px 11px;
  font-size: 13.5px;
}
/* room for the close button, in the corner of the band, then for the pin on its left, then for the fold button: beside
   the first line only, whose end wraps under them */
.where.closable {
  --tools: 26px;
}
.where.pinnable {
  --tools: 54px;
}
.where.foldable {
  --tools: 82px;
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
/* folded: the band has no line of text left, and keeps the height of its buttons */
.where.folded {
  min-height: 35px;
  padding-block: 0;
}
.owner,
.item-name,
.place,
.item-size :deep(.size) {
  font-weight: 600;
}
/* the folder keeps one line: its whole name is in its tooltip */
.folder {
  box-sizing: border-box;
  max-width: 100%;
  margin-top: 4px;
}
.folder-name {
  overflow: hidden;
  text-overflow: ellipsis;
}
</style>
