<script setup lang="ts">
import type { SetOwner } from '../../../api'
import { t } from '../../../i18n'
import { isMule } from '../../../store'
import FolderBadge from '../owner/FolderBadge.vue'
import OwnerLink from '../owner/OwnerLink.vue'

/**
 * Copies of an item (unique, runeword, piece of a set), one line each: the owner then the place, a link to its sheet,
 * the badge of a mule and the folder of an archived owner. The copy `itemId` is marked. With `readOnly`, plain text
 * without a link.
 */
defineProps<{ owners: SetOwner[]; itemId?: string; readOnly?: boolean }>()
</script>

<template>
  <ul class="owners">
    <li v-for="o in owners" :key="o.itemId" :class="{ self: o.itemId === itemId }">
      <OwnerLink
        class="owner"
        :owner-type="o.ownerType"
        :owner-id="o.ownerId"
        :name="o.ownerName"
        :item-id="o.itemId"
        :detail="o.locationLabel"
        :plain="readOnly"
      />
      <span v-if="o.ownerType === 'character' && isMule(o.ownerName)" class="badge mule">{{ t('mule.badge') }}</span>
      <FolderBadge v-if="o.archived" :folder="o.folder" />
    </li>
  </ul>
</template>

<style scoped>
.owners {
  list-style: none;
  margin: 8px 12px 9px;
  padding: 0 0 0 9px;
  border-left: 2px solid var(--gold-deep);
  font-size: 13px;
}
/* never more than one line: a long place is shortened, before the badges; a long folder takes half of the line */
.owners li {
  display: flex;
  align-items: baseline;
  gap: 6px;
  padding: 1px 0;
}
.owner {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.owner :deep(.detail) {
  color: var(--muted);
}
/* a badge does not make its line higher: the lists that give their height keep two whole lines */
.owners .badge {
  flex: none;
  max-width: 50%;
  margin-block: -3px;
}
/* the copy whose card is shown */
.self .owner,
.self .owner :deep(.detail) {
  color: var(--gold-pale);
  font-weight: 700;
}
</style>
