<script setup lang="ts">
import { emptyText, foundItems } from '../../foundItems'
import { t, tCount } from '../../i18n'
import { changeBuffer, moveBuffer, readBuffer } from '../../moveBuffer'
import { useOverlayList } from '../../overlayList'
import { withOther } from '../../overlayViews'
import { shownSpare, spareSending, spareTitle, spareToBuffer, toBufferText } from '../../spareCopies'
import BufferToggle from '../common/item-list/BufferToggle.vue'
import GrowingRows from '../common/item-list/GrowingRows.vue'
import SpareOutcome from '../common/item-list/SpareOutcome.vue'
import SpareValues from '../common/item-list/SpareValues.vue'
import OverlayListRow from './OverlayListRow.vue'
import OverlaySpareList from './OverlaySpareList.vue'

/**
 * Part "Not as good or the same" of the view Mules: the copies that the player does not need, under their title and the
 * button that puts the ones shown in the buffer. The page has no toast: a refusal is above the rows.
 */
// a card or the application can change the buffer, which the buttons of the rows show
const { errors, act } = useOverlayList(readBuffer, () => [moveBuffer.loadError])
</script>

<template>
  <OverlaySpareList v-slot="{ lists }" :help="t('spare.help')" :errors="errors">
    <SpareOutcome class="outcome" />
    <template v-if="shownSpare.length">
      <div class="head">
        <h2 class="section-title">{{ spareTitle() }}</h2>
        <button type="button" class="put-all" :disabled="spareSending.running" @click="spareToBuffer">
          {{ toBufferText() }}
        </button>
      </div>
      <!-- the rows of another text start from their top -->
      <ul :key="foundItems.text" class="rows spare-rows">
        <GrowingRows v-slot="{ shown }" :rows="shownSpare">
          <OverlayListRow
            v-for="{ copy, kept, cells } in shown"
            :key="copy.id"
            :item="copy.item"
            :copies="[copy]"
            :compared-with="withOther('kept', kept.id)"
          >
            <template #end>
              <span class="cells">{{ cells ? tCount('spare.cells', cells, { n: cells }) : '' }}</span>
              <BufferToggle class="buffer" :item="copy" :toggle="(item) => act(() => changeBuffer(item))" />
            </template>
            <SpareValues class="why" :copy="copy" :other="kept" against="kept" plain />
          </OverlayListRow>
        </GrowingRows>
      </ul>
    </template>
    <p v-else class="empty">{{ emptyText(lists.spare, 'spare.none') }}</p>
  </OverlaySpareList>
</template>

<style scoped src="./overlayListPart.css"></style>
<style scoped>
.outcome {
  margin-bottom: 8px;
}
.head {
  flex: none;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding-bottom: 4px;
}
.section-title {
  flex: 1;
  margin: 0;
}
.put-all {
  flex: none;
  white-space: nowrap;
}
/* hundreds of rows on the way down: the browser lays out and paints only those near the part in view. The others keep
   the height they had, or the usual one */
.spare-rows :deep(.list-row) {
  content-visibility: auto;
  contain-intrinsic-height: auto 84px;
}
/* one width for "1 cell", "12 cells" and the empty place of a copy worn by a mule: the owners and the buttons stay
   aligned from row to row */
.cells {
  min-width: 56px;
  text-align: right;
  color: var(--muted);
  font-size: 13px;
  white-space: nowrap;
}
/* above the copy that takes the clicks of the whole row */
.buffer {
  position: relative;
}
</style>
