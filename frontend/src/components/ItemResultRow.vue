<script setup lang="ts">
import type { ItemRecord } from '../api'
import { qualityClass } from '../store'
import BufferMark from './BufferMark.vue'
import BufferToggle from './BufferToggle.vue'
import DuplicateMark from './DuplicateMark.vue'
import FavouriteMark from './FavouriteMark.vue'
import FolderBadge from './FolderBadge.vue'
import ItemBadges from './ItemBadges.vue'
import ItemFavourites from './ItemFavourites.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'
import OwnerLink from './OwnerLink.vue'

/**
 * A result of the Items tab: its row, a button that asks to show the item, then the buttons of the buffer and of the
 * favourites, beside the row since a button cannot hold another one.
 */
defineProps<{
  record: ItemRecord
  /** its item is the one shown */
  selected?: boolean
  /** a copy, under the banner of its open group */
  child?: boolean
}>()
const emit = defineEmits<{ select: [] }>()
</script>

<template>
  <div class="result">
    <button class="row" :class="{ sel: selected, child }" @click="emit('select')">
      <div class="col-icon"><ItemTypeIcon :item="record.item" /></div>
      <div class="col-name">
        <div :class="qualityClass(record.item.quality, record.item.runeword, record.item.category)" class="item-name">
          {{ record.item.name }}
          <span v-if="record.item.quantity && record.item.quantity > 1" class="faint">×{{ record.item.quantity }}</span>
          <BufferMark :item-id="record.id" />
          <FavouriteMark :item-id="record.id" />
          <DuplicateMark v-if="record.duplicateId" />
        </div>
        <div class="faint small">
          {{ record.item.baseName !== record.item.name ? record.item.baseName + ' · ' : ''
          }}{{ record.item.qualityLabel }}
        </div>
      </div>
      <div class="col-props"><ItemBadges :item="record.item" /></div>
      <div class="col-owner">
        <div>
          <OwnerLink
            :owner-type="record.ownerType"
            :owner-id="record.ownerId"
            :name="record.ownerName"
            :item-id="record.id"
          />
          <template v-if="record.archived">{{ ' ' }}<FolderBadge>{{ record.folder }}</FolderBadge></template>
        </div>
        <div class="faint small">{{ record.locationLabel }}</div>
      </div>
    </button>
    <BufferToggle :item="record" />
    <ItemFavourites :item="record" />
  </div>
</template>

<style scoped src="./itemRow.css"></style>
<style scoped>
/* result: the row, then the buffer button on the right, 16 px from the edge so that the scrollbar does not cover it;
   the background (hover, copy, selection) is the one of the whole result, button included */
.result {
  display: flex;
  align-items: center;
  gap: 4px;
  padding-right: 16px;
  border-bottom: 1px solid var(--border);
}
.result > .row,
.result > .row:hover:not(:disabled) {
  flex: 1;
  min-width: 0;
  border-bottom: 0;
  background: transparent;
}
.result:hover {
  background: var(--panel-2);
}
.row.child {
  padding-left: 34px;
}
.result:has(> .row.child) {
  background: rgba(8, 7, 6, 0.35);
}
</style>
