<script setup lang="ts">
import type { ItemRecord } from '../../../api'
import type { Against } from '../../../cardPair'
import { tCount } from '../../../i18n'
import { recordOwner } from '../../../ownerLabel'
import { qualityClass } from '../../../store'
import BufferToggle from '../../common/item-list/BufferToggle.vue'
import ItemTypeIcon from '../../common/item-list/ItemTypeIcon.vue'
import SpareValues from '../../common/item-list/SpareValues.vue'
import OwnerLink from '../../common/owner/OwnerLink.vue'

/**
 * Row of the Spare copies sub-tab: a stored copy, where it is, how it compares with another copy (`SpareValues`), the
 * cells it takes when it is spare, and the button of the buffer. Its hovering is signalled, for the cards of both
 * copies, whose colours it has. `rowId` names the row: two rows can show the same copy, each beside another one.
 */
defineProps<{
  rowId: string
  copy: ItemRecord
  other: ItemRecord
  against: Against
  cells?: number
  /** its cards were the last ones shown */
  shown: boolean
}>()
const emit = defineEmits<{ hover: [] }>()
</script>

<template>
  <li
    class="entry"
    :class="{ shown }"
    :aria-current="shown || undefined"
    :data-item-id="rowId"
    @mouseenter="emit('hover')"
  >
    <ItemTypeIcon :item="copy.item" />
    <div class="text">
      <div class="name item-name" :class="qualityClass(copy.item.quality, copy.item.runeword, copy.item.category)">
        {{ copy.item.name }}
      </div>
      <div class="place">
        <OwnerLink
          :owner-type="copy.ownerType"
          :owner-id="copy.ownerId"
          :name="recordOwner(copy)"
          :item-id="copy.id"
          :detail="copy.locationLabel"
        />
      </div>
      <SpareValues :copy="copy" :other="other" :against="against" toned />
    </div>
    <span v-if="cells" class="cells muted">{{ tCount('spare.cells', cells, { n: cells }) }}</span>
    <BufferToggle :item="copy" />
  </li>
</template>

<style scoped>
/* the look of a row of the open list of the Favourites sub-tab: the measures and the backgrounds of a tile */
.entry {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: var(--tile-height);
  padding: 5px 8px;
  border: 1px solid var(--border);
  border-radius: var(--radius-float);
  background: var(--panel-2);
}
.entry:hover {
  background: var(--panel-3);
}
.entry.shown {
  border-color: var(--gold);
}
.text {
  flex: 1;
  min-width: 0;
}
.place {
  font-size: 13px;
  line-height: 1.35;
}
.cells {
  flex: none;
  font-size: 13px;
}
</style>
