<script setup lang="ts">
import { computed } from 'vue'
import type { CharacterInfo } from '../../api'
import { ITEM_SIZES, sizeText } from '../../freeSpace'
import { noSaveInMode } from '../../gameMode'
import { locale, t } from '../../i18n'
import { followMuleRooms, type MuleRoom, muleRooms, mules, roomOf, roomsAwaited } from '../../muleRooms'
import { overlayPanelView as view } from '../../overlayPanelView'
import { listFilter } from '../../overlaySearch'
import { nameFilter } from '../../searchText'
import { store } from '../../store'
import OverlayRoomRow from './OverlayRoomRow.vue'

/**
 * Free room of the mules, in the overlay: the choice of a size, then the mules of every folder. The ones that take an
 * item of this size come first, the most room first. A mule shows as soon as its sheet is read. The text of the field
 * keeps the mules whose name holds it.
 */
followMuleRooms()

/** spots of the chosen size on a mule. A mule that could not be read comes after the ones without room */
const count = ({ space }: MuleRoom) => space?.fits.find(({ w, h }) => sizeText(w, h) === view.size)!.n ?? -1
const byName = (a: CharacterInfo, b: CharacterInfo) =>
  a.name.localeCompare(b.name, locale.value) || a.folder.localeCompare(b.folder, locale.value)
const rows = computed(() =>
  mules.value
    .flatMap((mule) => {
      const room = roomOf(mule)
      return room ? [{ mule, room, n: count(room) }] : []
    })
    .sort((a, b) => b.n - a.n || byName(a.mule, b.mule)),
)
const shown = computed(() => {
  const isNamed = nameFilter(listFilter())
  return rows.value.filter(({ mule }) => isNamed(mule.name))
})

const errors = computed(
  () => new Set([muleRooms.error, store.offline ? t('offline') : null].filter((message) => message !== null)),
)
/** what stands above the rows, beside the names of the two grids */
const help = computed(() => {
  if (roomsAwaited.value) return t('loading')
  // a mule that could not be read may have the room, and so may one that the text leaves out
  return rows.value.every(({ n }) => n === 0) ? t('chars.spaceNone', { size: view.size }) : t('overlay.roomHelp')
})
</script>

<template>
  <h2 class="section-title">{{ t('overlay.roomTitle') }}</h2>
  <div class="sizes" role="group" :aria-label="t('overlay.roomTitle')">
    <button
      v-for="[w, h] in ITEM_SIZES"
      :key="sizeText(w, h)"
      type="button"
      class="chip"
      :aria-pressed="sizeText(w, h) === view.size"
      @click="view.size = sizeText(w, h)"
    >
      <!-- shape of the item, cell by cell -->
      <span class="shape" :style="{ '--w': w }" aria-hidden="true">
        <span v-for="cell in w * h" :key="cell" class="cell" />
      </span>
      {{ sizeText(w, h) }}
    </button>
  </div>
  <p v-for="error in errors" :key="error" class="error-text">{{ error }}</p>
  <div v-if="roomsAwaited || shown.length" class="heads">
    <span>{{ help }}</span>
    <span>{{ t('layout.inventory') }}</span>
    <span>{{ t('layout.stash') }}</span>
  </div>
  <p v-else-if="rows.length" class="empty">{{ t('chars.noMatch') }}</p>
  <p v-else-if="muleRooms.characters" class="empty">{{ noSaveInMode ?? t('overlay.noMule') }}</p>
  <!-- each size, and each text, starts from its top -->
  <ul :key="`${view.size} ${listFilter()}`" class="rows">
    <OverlayRoomRow v-for="{ mule, room } in shown" :key="mule.id" :mule="mule" :room="room" :size="view.size" />
  </ul>
</template>

<style scoped src="./overlayChip.css"></style>
<style scoped src="./overlayListPart.css"></style>
<style scoped>
.section-title {
  flex: none;
  margin: 0 0 8px;
}
.sizes {
  flex: none;
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 6px;
  margin-bottom: 8px;
}
.sizes .chip {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: flex-end;
  gap: 3px;
  height: 58px;
  padding: 0 0 3px;
}
.shape {
  display: grid;
  grid-template-columns: repeat(var(--w), 6px);
  grid-auto-rows: 6px;
  gap: 1px;
}
.cell {
  background: currentColor;
}
/* the bar keeps its room even when nothing scrolls: the titles stay above their columns */
.rows {
  scrollbar-gutter: stable;
}
/* the columns of the rows (OverlayRoomRow), with the room that their thin bar takes */
.heads {
  flex: none;
  display: grid;
  grid-template-columns: minmax(0, 1fr) 81px 81px;
  gap: 16px;
  padding: 0 11px 3px 2px;
  font-size: 13px;
  color: var(--muted);
}
.heads span {
  white-space: nowrap;
}
</style>
