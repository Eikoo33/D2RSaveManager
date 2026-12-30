<script setup lang="ts">
import { computed } from 'vue'
import type { CatalogueMatch, ItemGroup } from '../../api'
import { t } from '../../i18n'
import { groupBase, groupOwners } from '../../itemGroups'
import { recordOwner } from '../../ownerLabel'
import { qualityClass } from '../../store'
import ItemTypeIcon from '../common/item-list/ItemTypeIcon.vue'
import OverlayCopies from './OverlayCopies.vue'
import OverlayCopyCount from './OverlayCopyCount.vue'

/**
 * Row of a result in the panel of the overlay: an item, or the copies of one, with its owners in short. When the row
 * holds every row of an `entry` of the catalogue, it also says what the line of this entry would. A click anywhere on a
 * row with several copies opens their list (OverlayPanel).
 */
const props = defineProps<{ group: ItemGroup; entry?: CatalogueMatch; selected: boolean }>()

const first = computed(() => props.group.items[0])
const item = computed(() => first.value.item)
const copies = computed(() => props.group.items.length)
/** key of the row whose copies have a list */
const listOf = computed(() => (copies.value > 1 ? props.group.key : undefined))
const owners = computed(() => {
  if (copies.value === 1) return recordOwner(first.value)
  const { shown, more } = groupOwners(props.group)
  const names = shown.map((r) => r.ownerName).join(', ')
  return more ? `${names} +${more}` : names
})
</script>

<template>
  <li class="result" :class="{ merged: entry }" role="option" :aria-selected="selected">
    <ItemTypeIcon :item="item" small />
    <span class="cell">
      <span class="item-name line" :class="qualityClass(item.quality, item.runeword, item.category)">
        {{ item.name }}
        <span v-if="!entry && item.quantity && item.quantity > 1" class="faint">×{{ item.quantity }}</span>
      </span>
      <span class="base line detail">{{ [groupBase(group), item.qualityLabel].filter(Boolean).join(' · ') }}</span>
    </span>
    <span class="cell">
      <span class="owner line">{{ owners }}</span>
      <span v-if="copies === 1" class="place line detail">{{ first.locationLabel }}</span>
    </span>
    <OverlayCopies v-if="entry" :entry="entry" :list-of="listOf" :found="copies" />
    <OverlayCopyCount v-else-if="listOf" class="copies" :text="t('items.copies', { n: copies })" :list-of="listOf" />
  </li>
</template>

<style scoped>
/* the end holds "×12 exemplaires"; a longer text widens it, and the name gives the room */
.result {
  display: grid;
  grid-template-columns: 30px minmax(0, 1fr) 210px minmax(90px, max-content);
  align-items: center;
  gap: 10px;
  min-height: 47px;
  padding: 4px 8px;
}
/* the end holds two texts: the owners give it room, and go on under their first line */
.merged {
  grid-template-columns: 30px minmax(0, 1fr) 170px minmax(0, 168px);
}
.merged .owner:only-child {
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  line-height: 1.3;
  white-space: normal;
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
.detail {
  font-size: 13px;
  color: var(--muted);
}
.copies {
  text-align: right;
  font-size: 13px;
  font-weight: 600;
  white-space: nowrap;
  color: var(--gold-pale);
}
</style>
