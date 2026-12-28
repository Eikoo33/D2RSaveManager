<script setup lang="ts">
import { computed } from 'vue'
import type { CharacterInfo } from '../../api'
import { freeCellsText, sizeText } from '../../freeSpace'
import { t, tCount } from '../../i18n'
import type { MuleRoom } from '../../muleRooms'
import FolderBadge from '../common/owner/FolderBadge.vue'
import OverlayRoomGrid from './OverlayRoomGrid.vue'

/** A mule and its free room for a size, in the overlay: how many items it still takes, and where, in its two grids. */
const props = defineProps<{ mule: CharacterInfo; room: MuleRoom; size: string }>()
const fit = computed(() => props.room.space?.fits.find(({ w, h }) => sizeText(w, h) === props.size))
</script>

<template>
  <li class="mule-row" :class="{ full: !fit?.n }">
    <div class="who">
      <div class="owner">
        <span class="name">{{ mule.name }}</span>
        <FolderBadge v-if="mule.archived">{{ mule.folder }}</FolderBadge>
      </div>
      <template v-if="room.space">
        <div class="takes">
          {{ fit!.n ? tCount('overlay.roomTakes', fit!.n, { n: fit!.n, size }) : t('overlay.roomNone') }}
        </div>
        <div class="free">{{ freeCellsText(room.space) }}</div>
      </template>
      <div v-else class="error-text">{{ room.error }}</div>
    </div>
    <template v-if="room.space">
      <OverlayRoomGrid
        v-for="grid in room.space.grids"
        :key="grid.key"
        :grid="grid"
        :spots="fit!.spots.filter(({ location }) => location === grid.key)"
      />
    </template>
  </li>
</template>

<style scoped>
.mule-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 81px 81px;
  align-items: center;
  gap: 16px;
  min-height: 47px;
  padding: 4px 8px;
  border-top: 1px solid var(--border);
}
.who {
  min-width: 0;
  line-height: 1.35;
}
/* without its grids, the reason of a failure takes the whole line */
.who:only-child {
  grid-column: 1 / -1;
}
.owner {
  display: flex;
  align-items: center;
  gap: 6px;
}
/* a long name is shortened before the badge */
.name {
  overflow: hidden;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.owner .badge {
  flex: none;
}
.takes {
  color: var(--ok);
}
.full .takes,
.free {
  color: var(--muted);
}
.free,
.error-text {
  font-size: 13px;
}
.error-text {
  overflow-wrap: anywhere;
}
</style>
