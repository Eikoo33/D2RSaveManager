<script setup lang="ts">
import { computed, ref, useTemplateRef, watch, type Ref } from 'vue'
import type { DescribedItem } from '../../../api'
import type { ItemPlace } from '../../../bufferPlace'
import { type CardTab, lastCardTab, useCardTabs } from '../../../cardTabs'
import { useDraggableCard, type Offset } from '../../../draggableCard'
import { t, tCount } from '../../../i18n'
import CardPlace from './CardPlace.vue'
import CardTabs from './CardTabs.vue'
import CardTools from './CardTools.vue'
import CopiesPanel from './CopiesPanel.vue'
import ItemFavouriteLists from './ItemFavouriteLists.vue'
import ItemTooltip, { type Wearer } from './ItemTooltip.vue'
import RollsPanel from './RollsPanel.vue'
import RunewordPanel from './RunewordPanel.vue'
import SetPanel from './SetPanel.vue'
import UniquePanel from './UniquePanel.vue'

/**
 * Card of an item, wherever the application shows one: a column of blocks, each in its frame.
 * 1. the description, the last block to scroll; above it a band (`place`), or no band. The band (`CardPlace`) has the
 *    portrait of the owner, unless `portrait` is false, then the item, its owner, its place, its size and the folder of
 *    an archived owner. On a read-only sheet, the owner is not a link;
 * 2. the favourite lists that hold the item: no block when no list does, nor on a read-only sheet;
 * 3. one part at a time, chosen by tabs when there are several: its copies (unique, runeword, piece of a set that has
 *    more than one), its rolls, the pieces of its set. Without `copies`, only the rolls.
 * Docked in its page by default, with the square frame of the panels; `floating` gives it the rounded look of what
 * floats, and its band becomes the grip that moves the card. A floating card is a dialog. The band has a ✕ when the
 * page listens to `close`, docked or floating, and a floating card has a pin when the page listens to `pin` (several
 * cards at once: `floatingCards.ts`). In the same way, a floating card has a fold button when the page listens to
 * `fold`. `folded` leaves the band with its buttons, then what `compact` leaves of the description. `short` leaves the
 * band with its buttons, and the rest whole.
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
    /** its band has no portrait nor lines: the card has little height (`floatingCards.ts`) */
    short?: boolean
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
      <CardPlace
        v-if="place"
        :place="place"
        :item="item"
        :read-only="readOnly"
        :portrait="portrait"
        :folded="folded"
        :short="short"
        :class="{
          grip: floating,
          closable: onClose,
          pinnable: floating && onPin,
          foldable: floating && onFold,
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
      </CardPlace>
      <ItemTooltip :item="item" :wearer="wearer" :compact="folded" />
    </div>
    <ItemFavouriteLists v-if="!folded && !readOnly" :item-id="itemId" :item="item" />
    <template v-if="!folded">
      <div v-if="tabs.length > 1" class="card-block card-tabs"><CardTabs v-model="open" :tabs="tabs" /></div>
      <!-- the panels that read their data stay there while another tab is open: they do not read it again -->
      <template v-if="copies">
        <UniquePanel :item="item" :item-id="itemId" :read-only="readOnly" :role="role" :hidden="open !== 'copies'" />
        <RunewordPanel :item="item" :item-id="itemId" :read-only="readOnly" :role="role" :hidden="open !== 'copies'" />
        <CopiesPanel
          v-if="setCopies.length > 1"
          :loading="false"
          :info="{ owners: setCopies }"
          :count="tCount('unique.copies', setCopies.length, { n: setCopies.length })"
          :item-id="itemId"
          :read-only="readOnly"
          :role="role"
          :hidden="open !== 'copies'"
        />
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
/* room for the close button, in the corner of the band, then for the pin on its left, then for the fold button: beside
   the first line only, whose end wraps under them (CardPlace) */
.where.closable {
  --tools: 26px;
}
.where.pinnable {
  --tools: 54px;
}
.where.foldable {
  --tools: 82px;
}
</style>
