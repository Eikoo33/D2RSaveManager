<script setup lang="ts">
import type { ItemRecord } from '../../api'
import { qualityClass } from '../../store'
import BufferMark from '../common/item-list/BufferMark.vue'
import BufferToggle from '../common/item-list/BufferToggle.vue'
import DuplicateMark from '../common/item-list/DuplicateMark.vue'
import FavouriteMark from '../common/item-list/FavouriteMark.vue'
import FolderBadge from '../common/owner/FolderBadge.vue'
import ItemBadges from '../common/item-list/ItemBadges.vue'
import ItemFavourites from '../common/item-list/ItemFavourites.vue'
import ItemTypeIcon from '../common/item-list/ItemTypeIcon.vue'
import OwnerLink from '../common/owner/OwnerLink.vue'

/**
 * A result of the Items tab: its row, a button that asks to show the item, then the column of the buttons of the buffer
 * and of the favourites, beside the row since a button cannot hold another one.
 */
defineProps<{
  record: ItemRecord
  /** its item is the one shown */
  selected?: boolean
  /** a copy, under the banner of its open group */
  child?: boolean
  /** lines of a copy that are not the same on every copy of its group (copyDifferences.ts) */
  differences?: string[]
}>()
const emit = defineEmits<{ select: [] }>()
</script>

<template>
  <div class="result item-line">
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
      <div class="col-props">
        <ItemBadges :item="record.item" />
        <div v-if="differences?.length" class="differences">
          <template v-for="(line, i) in differences" :key="i">
            <span v-if="i" class="separator">{{ ' · ' }}</span>{{ line }}
          </template>
        </div>
      </div>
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
    <div class="row-buttons">
      <BufferToggle :item="record" />
      <ItemFavourites :item="record" />
    </div>
  </div>
</template>

<style scoped src="./itemRow.css"></style>
<style scoped>
.row.child {
  padding-left: 30px;
}
.differences {
  flex-basis: 100%;
  color: var(--q-magic);
  font-size: 12.5px;
  line-height: 1.35;
}
.separator {
  color: var(--faint);
}
.result:has(> .row.child) {
  background: rgba(8, 7, 6, 0.35);
}
</style>
