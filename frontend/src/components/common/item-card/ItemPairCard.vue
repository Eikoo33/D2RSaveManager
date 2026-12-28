<script setup lang="ts">
import { ref, watch, type Ref } from 'vue'
import type { CardPair } from '../../../cardPair'
import { useDraggableCard, type Offset } from '../../../draggableCard'
import { t } from '../../../i18n'
import CardPlace from './CardPlace.vue'
import CardTools from './CardTools.vue'
import ComparedCards from './ComparedCards.vue'
import ItemFavouriteLists from './ItemFavouriteLists.vue'

/**
 * Floating card of two copies of an item (`ComparedCards`), one card for the user: a single dialog, moved by either
 * band, with one set of tools. The page draws it like a floating `ItemCardColumn` (`floatingCards.ts`), and gives its
 * width and its highest height (`--pair-height`).
 */
const props = defineProps<{
  pair: CardPair
  pinned?: boolean
  folded?: boolean
  /** move of the card, kept by a page that shows it again later */
  offset?: Ref<Offset>
}>()
const emit = defineEmits<{ close: []; pin: []; fold: [] }>()

const root = ref<HTMLElement | null>(null)
const { dragging, style, startDrag, keepInside } = useDraggableCard(root, () => true, props.offset)
// a moved card keeps its place for the next reading, which may make it higher
watch(() => props.pair, keepInside, { flush: 'post' })
</script>

<template>
  <div ref="root" class="item-pair" :class="{ dragging }" :style="style" role="dialog" :aria-label="t('itemCard.pair')">
    <ComparedCards :pair="pair" :folded="folded" @press="startDrag">
      <template #tools>
        <CardTools
          foldable
          :folded="folded"
          pinnable
          :pinned="pinned"
          closable
          @fold="emit('fold')"
          @pin="emit('pin')"
          @close="emit('close')"
        />
      </template>
      <template #place="{ copy }"><CardPlace :place="copy" :item="copy.item" /></template>
      <template #lists="{ copy }"><ItemFavouriteLists :item-id="copy.id" :name="copy.item.name" /></template>
    </ComparedCards>
  </div>
</template>
