<script setup lang="ts">
import { computed } from 'vue'
import type { ItemGroup } from '../api'
import { t } from '../i18n'
import { groupBase, groupOwners } from '../itemGroups'
import { recordOwner } from '../ownerLabel'
import { qualityClass } from '../store'
import ItemTypeIcon from './ItemTypeIcon.vue'

/** Row of a result in the panel of the overlay: an item, or the copies of one, with its owners in short. */
const props = defineProps<{ group: ItemGroup; selected: boolean }>()

const first = computed(() => props.group.items[0])
const item = computed(() => first.value.item)
const copies = computed(() => props.group.items.length)
const owners = computed(() => {
  if (copies.value === 1) return recordOwner(first.value)
  const { shown, more } = groupOwners(props.group)
  const names = shown.map((r) => r.ownerName).join(', ')
  return more ? `${names} +${more}` : names
})
</script>

<template>
  <li class="result" role="option" :aria-selected="selected">
    <ItemTypeIcon :item="item" small />
    <span class="cell">
      <span class="item-name line" :class="qualityClass(item.quality, item.runeword, item.category)">
        {{ item.name }}
        <span v-if="item.quantity && item.quantity > 1" class="faint">×{{ item.quantity }}</span>
      </span>
      <span class="base line detail">{{ [groupBase(group), item.qualityLabel].filter(Boolean).join(' · ') }}</span>
    </span>
    <span class="cell">
      <span class="owner line">{{ owners }}</span>
      <span v-if="copies === 1" class="place line detail">{{ first.locationLabel }}</span>
    </span>
    <span v-if="copies > 1" class="copies">{{ t('items.copies', { n: copies }) }}</span>
  </li>
</template>

<style scoped>
.result {
  display: grid;
  grid-template-columns: 30px minmax(0, 1fr) 210px 74px;
  align-items: center;
  gap: 10px;
  min-height: 47px;
  padding: 4px 8px;
  border-bottom: 1px solid var(--border);
  cursor: pointer;
}
.result:hover {
  background: color-mix(in srgb, var(--gold) 12%, transparent);
}
/* the same gold bar as every selection, over a light gold veil: the game shows through */
.result[aria-selected='true'] {
  background: color-mix(in srgb, var(--gold) 28%, transparent);
  box-shadow: inset var(--selection-bar) 0 0 var(--gold);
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
  color: var(--gold-pale);
}
</style>
