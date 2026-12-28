<script setup lang="ts">
import { computed } from 'vue'
import type { DescribedItem, FavouriteItem, ItemRecord } from '../../api'
import type { ItemPlace } from '../../bufferPlace'
import { groupKey } from '../../itemGroups'
import { closeOpenedCard, isOpened, openCard } from '../../overlayCards'
import { qualityClass } from '../../store'
import ItemTypeIcon from '../common/item-list/ItemTypeIcon.vue'
import OverlayPlace from './OverlayPlace.vue'

/**
 * Item of a list of the overlay: its picture, its name and its base, then the owner and the place of each copy, the
 * slot `end`, and the ✕ that removes it, only with `removeLabel`. A click on a copy opens its card, like a row of the
 * search. A click elsewhere on the row is a click on the first copy. An item without a copy is dimmed, and the slot
 * `lost` stands in place of its copies. The default slot is under the row.
 */
const props = defineProps<{
  /** the item to show when it has no copy */
  item: DescribedItem | FavouriteItem
  /** where the item is: a favourite that was duplicated has several copies */
  copies: (ItemPlace & Pick<ItemRecord, 'item'>)[]
  /** what the copy is compared with (`withOther`): a click opens the two cards. Only for a row of a single copy */
  comparedWith?: string
  /** what the ✕ does */
  removeLabel?: string
}>()
const emit = defineEmits<{ remove: [] }>()

/** the copy in the saves is up to date: the snapshot of a favourite keeps the language of the day it was added */
const shown = computed(() => props.copies[0]?.item ?? props.item)
/** only a snapshot does not say whether it is a runeword */
const tone = computed(() =>
  qualityClass(shown.value.quality, 'runeword' in shown.value && shown.value.runeword, shown.value.category),
)

const cardOf = (copy: (typeof props.copies)[number]) => ({
  itemId: groupKey(copy),
  copy: copy.id,
  ...(props.comparedWith && { with: props.comparedWith }),
})
/** a second click on a copy closes its card, unless it is pinned */
function toggleCard(copy: (typeof props.copies)[number]) {
  if (isOpened(cardOf(copy))) closeOpenedCard()
  else openCard(cardOf(copy))
}
</script>

<template>
  <li class="list-row" :class="{ missing: !copies.length }">
    <ItemTypeIcon :item="shown" small />
    <div class="cell">
      <span class="item-name line" :class="tone">{{ shown.name }}</span>
      <span v-if="shown.baseName !== shown.name" class="base line">{{ shown.baseName }}</span>
    </div>
    <div class="copies">
      <button
        v-for="copy in copies"
        :key="copy.id"
        type="button"
        class="ghost copy"
        :aria-label="[shown.name, copy.ownerName, copy.locationLabel].join(', ')"
        :aria-current="isOpened(cardOf(copy)) || undefined"
        @click="toggleCard(copy)"
      >
        <OverlayPlace :copy="copy" />
      </button>
      <slot name="lost" />
    </div>
    <div class="end">
      <slot name="end" />
      <button
        v-if="removeLabel"
        type="button"
        class="ghost remove"
        :title="removeLabel"
        :aria-label="removeLabel"
        @click="emit('remove')"
      >
        ✕
      </button>
    </div>
    <slot />
  </li>
</template>

<style scoped>
.list-row {
  position: relative;
  display: grid;
  grid-template-columns: 30px minmax(0, 1fr) 230px auto;
  align-items: center;
  column-gap: 10px;
  min-height: 47px;
  padding: 4px 4px 4px 8px;
  border-bottom: 1px solid var(--border);
}
/* only its picture is dimmed: what to do about it stays readable */
.missing > :first-child {
  opacity: 0.35;
}
.cell {
  display: grid;
  min-width: 0;
}
.line {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.base {
  font-size: 13px;
  color: var(--muted);
}
.copies {
  display: grid;
  gap: 2px;
}
.copy {
  position: relative;
  padding: 1px 6px;
  border: 0;
  text-align: left;
}
.copy,
.copy:hover:not(:disabled) {
  background: none;
  color: inherit;
}
/* the first copy takes the clicks of the whole row; the other ones and the ✕ are above it */
.copy:first-child {
  position: static;
}
.copy:first-child::after {
  content: '';
  position: absolute;
  inset: 0;
}
.end {
  display: flex;
  align-items: center;
  gap: 8px;
}
.remove {
  position: relative;
  width: 32px;
  height: 32px;
  padding: 0;
}
.list-row:has(.copy:first-child:hover),
.copy:hover:not(:first-child) {
  background: color-mix(in srgb, var(--gold) 12%, transparent);
}
/* the look of the chosen row of the search: the row of a single copy, or the copy among several ones */
.list-row:has(.copy[aria-current]:only-child),
.copy[aria-current]:not(:only-child) {
  background: color-mix(in srgb, var(--gold) 28%, transparent);
  box-shadow: inset var(--selection-bar) 0 0 var(--gold);
}
.copy:focus-visible {
  outline-offset: -2px;
}
</style>
