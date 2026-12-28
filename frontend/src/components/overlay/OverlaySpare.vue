<script setup lang="ts">
import { noSaveInMode } from '../../gameMode'
import { t, tCount } from '../../i18n'
import { changeBuffer, moveBuffer, readBuffer } from '../../moveBuffer'
import { useOverlayList } from '../../overlayList'
import { followSpareCopies, spareCopies, spareSending, spareToBuffer } from '../../spareCopies'
import BufferToggle from '../common/item-list/BufferToggle.vue'
import SpareOutcome from '../common/item-list/SpareOutcome.vue'
import SpareValues from '../common/item-list/SpareValues.vue'
import OverlayListRow from './OverlayListRow.vue'

/**
 * Spare copies in the overlay: what they are, the stored copies better than a worn one, then the copies that can be
 * given away, with the button that puts them all in the buffer. The page has no toast: a refusal is above the rows.
 */
followSpareCopies()
// a card or the application can change the buffer, which the buttons of the rows show
const { errors, act } = useOverlayList(readBuffer, () => [moveBuffer.loadError, spareCopies.error])
</script>

<template>
  <p class="note">{{ t('spare.help') }}</p>
  <p v-for="message in errors" :key="message" class="error-text">{{ message }}</p>
  <SpareOutcome class="outcome" />
  <p v-if="!spareCopies.lists && !spareCopies.error" class="empty">{{ t('loading') }}</p>
  <p v-else-if="spareCopies.lists && noSaveInMode" class="empty">{{ noSaveInMode }}</p>
  <div v-else-if="spareCopies.lists" class="rows">
    <h2 class="section-title">{{ t('spare.better') }}</h2>
    <ul v-if="spareCopies.lists.better.length" class="better-rows">
      <OverlayListRow
        v-for="{ worn, stored } in spareCopies.lists.better"
        :key="`${worn.id} ${stored.id}`"
        :item="stored.item"
        :copies="[stored]"
      >
        <SpareValues class="why" :copy="stored" :other="worn" against="worn" plain />
      </OverlayListRow>
    </ul>
    <p v-else class="empty">{{ t('spare.noBetter') }}</p>
    <template v-if="spareCopies.lists.spare.length">
      <div class="head">
        <h2 class="section-title">
          {{ tCount('spare.title', spareCopies.lists.cells, { n: spareCopies.lists.cells }) }}
        </h2>
        <button type="button" class="put-all" :disabled="spareSending.running" @click="spareToBuffer">
          {{ t(spareSending.running ? 'spare.sending' : 'spare.toBuffer') }}
        </button>
      </div>
      <ul class="spare-rows">
        <OverlayListRow
          v-for="{ copy, kept, cells } in spareCopies.lists.spare"
          :key="copy.id"
          :item="copy.item"
          :copies="[copy]"
        >
          <template #end>
            <span class="cells">{{ tCount('spare.cells', cells, { n: cells }) }}</span>
            <BufferToggle class="buffer" :item="copy" :toggle="(item) => act(() => changeBuffer(item))" />
          </template>
          <SpareValues class="why" :copy="copy" :other="kept" against="kept" plain />
        </OverlayListRow>
      </ul>
    </template>
    <template v-else>
      <h2 class="section-title">{{ t('transfer.tab.spare') }}</h2>
      <p class="empty">{{ t('spare.none') }}</p>
    </template>
  </div>
</template>

<style scoped src="./overlayListPart.css"></style>
<style scoped>
.outcome {
  margin-bottom: 8px;
}
.section-title,
.rows > .empty {
  margin: 0;
  padding: 0 6px;
}
.rows > .empty {
  padding-block: 6px 14px;
}
.head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 12px 6px 4px 0;
}
.head .section-title {
  flex: 1;
}
.put-all {
  flex: none;
  white-space: nowrap;
}
/* under the name and the place, up to the end of the row */
.why {
  grid-column: 2 / -1;
}
/* one width for "1 cell" and "12 cells": the places stay aligned from row to row */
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
