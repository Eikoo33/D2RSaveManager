<script setup lang="ts">
import type { ItemPlace } from '../../bufferPlace'
import { isMule } from '../../store'
import { t } from '../../i18n'
import FolderBadge from '../common/owner/FolderBadge.vue'

/**
 * Where a copy of an item is, on two lines: its owner, with the badge of a mule and the folder of an archived
 * character, then its place. Plain text: the overlay opens the sheet of no owner.
 */
defineProps<{ copy: Omit<ItemPlace, 'ownerId' | 'ownerClass' | 'id'> }>()
</script>

<template>
  <div class="where">
    <div class="who">
      <span class="owner">{{ copy.ownerName }}</span>
      <span v-if="copy.ownerType === 'character' && isMule(copy.ownerName)" class="badge mule">{{ t('mule.badge') }}</span>
      <FolderBadge v-if="copy.archived">{{ copy.folder }}</FolderBadge>
    </div>
    <div class="place">{{ copy.locationLabel }}</div>
  </div>
</template>

<style scoped>
.where {
  min-width: 0;
  font-size: 13px;
  line-height: 1.35;
}
.who {
  display: flex;
  align-items: center;
  gap: 6px;
}
/* one line each: a long name is shortened before the badges */
.owner,
.place {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.owner {
  font-weight: 600;
}
.place {
  color: var(--muted);
}
.badge {
  flex: none;
}
</style>
