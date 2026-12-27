<script setup lang="ts">
import { computed, ref, useTemplateRef, watch, type Ref } from 'vue'
import type { DescribedItem } from '../../../api'
import type { ItemPlace } from '../../../bufferPlace'
import { type CardTab, lastCardTab, useCardTabs } from '../../../cardTabs'
import { useDraggableCard, type Offset } from '../../../draggableCard'
import { t, tCount } from '../../../i18n'
import CardTabs from './CardTabs.vue'
import CardTools from './CardTools.vue'
import CopiesPanel from './CopiesPanel.vue'
import FolderBadge from '../owner/FolderBadge.vue'
import ItemFavouriteLists from './ItemFavouriteLists.vue'
import ItemSize from './ItemSize.vue'
import ItemTypeIcon from '../item-list/ItemTypeIcon.vue'
import ItemTooltip, { type Wearer } from './ItemTooltip.vue'
import OwnerLink from '../owner/OwnerLink.vue'
import RollsPanel from './RollsPanel.vue'
import RunewordPanel from './RunewordPanel.vue'
import SetPanel from './SetPanel.vue'
import UniquePanel from './UniquePanel.vue'

/**
 * Card of an item, wherever the application shows one: a column of blocks, each in its frame.
 * 1. the description, the last block to scroll; above it a band with the owner, the place and the size of the item
 *    (`place`), or no band. On a read-only sheet, the owner is not a link;
 * 2. the favourite lists that hold the item: no block when no list does, nor on a read-only sheet;
 * 3. one part at a time, chosen by tabs when there are several: its copies (unique, runeword, piece of a set that has
 *    more than one), its rolls, the pieces of its set. Without `copies`, only the rolls.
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

const setPanel = useTemplateRef<InstanceType<typeof SetPanel>>('setPanel')
/** copies of a piece of a set: the owners of this piece in its set, once read */
const setCopies = computed(
  () => setPanel.value?.info?.members.filter((m) => m.id === props.item.setItemId).flatMap((m) => m.owners) ?? [],
)
/** parts that have something to show. The band already tells where the single copy of a piece of a set is */
const tabs = computed(() => {
  const { uniqueId, runeword, rolls, setKey } = props.item
  const shown: CardTab[] = []
  if (props.copies && (uniqueId != null || runeword || setCopies.value.length > 1)) shown.push('copies')
  if (rolls) shown.push('rolls')
  if (props.copies && setKey) shown.push('set')
  return shown
})
const { open, role } = useCardTabs(() => tabs.value, lastCardTab)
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
      <ItemTooltip :item="item" :wearer="wearer" :compact="folded" />
    </div>
    <ItemFavouriteLists v-if="!folded && !readOnly" :item-id="itemId" :name="item.name" />
    <template v-if="!folded">
      <div v-if="tabs.length > 1" class="card-block card-tabs"><CardTabs v-model="open" :tabs="tabs" /></div>
      <!-- the panels that read their data stay there while another tab is open: they do not read it again -->
      <template v-if="copies">
        <UniquePanel :item="item" :item-id="itemId" :read-only="readOnly" :role="role" :hidden="open !== 'copies'" />
        <RunewordPanel :item="item" :item-id="itemId" :read-only="readOnly" :role="role" :hidden="open !== 'copies'" />
        <CopiesPanel
          v-if="setCopies.length > 1"
          :loading="false"
          :info="{ name: item.name, owners: setCopies }"
          :count="tCount('unique.copies', setCopies.length, { n: setCopies.length })"
          tone="set"
          :item-id="itemId"
          :read-only="readOnly"
          :role="role"
          :hidden="open !== 'copies'"
        >
          <ItemTypeIcon small :item="item" />
        </CopiesPanel>
      </template>
      <RollsPanel :item="item" :role="role" :hidden="open !== 'rolls'" />
      <SetPanel
        v-if="copies"
        ref="setPanel"
        :item="item"
        :item-id="itemId"
        :read-only="readOnly"
        :role="role"
        :hidden="open !== 'set'"
      />
    </template>
  </div>
</template>

<style scoped>
/* the frame of the blocks, docked or floating: .card-block of style.css */
.card-column {
  display: flex;
  flex-direction: column;
  --card-gap: 8px;
  gap: var(--card-gap);
  min-width: 0;
}
.card-column.floating {
  --card-gap: 6px;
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
