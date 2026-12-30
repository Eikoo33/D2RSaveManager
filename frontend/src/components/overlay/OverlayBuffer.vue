<script setup lang="ts">
import { computed, ref, shallowRef } from 'vue'
import { api, type CharacterInfo, type StashInfo } from '../../api'
import { bufferPlace } from '../../bufferPlace'
import { emptyText, followFoundItems, foundItems, isFound } from '../../foundItems'
import { t } from '../../i18n'
import { closeNotice, moveBuffer, readBuffer, takeOutOfBuffer } from '../../moveBuffer'
import { useOverlayList } from '../../overlayList'
import { listFilter } from '../../overlaySearch'
import { store } from '../../store'
import GrowingRows from '../common/item-list/GrowingRows.vue'
import OverlayListRow from './OverlayListRow.vue'
import OverlayNotice from './OverlayNotice.vue'

/**
 * Move buffer in the overlay: what to do with its items, then the items that the text of the field finds, drawn little
 * by little. The items that have left it by themselves are named above them: the backend tells them once, to the first
 * page that reads the buffer.
 */
const characters = shallowRef<CharacterInfo[]>([])
const stashes = shallowRef<StashInfo[]>([])
/** revision of the saves at the last reading of the owners, null after a failure */
let ownersRevision: number | null = null
const ownersError = ref<string | null>(null)
/** the buffer gives the id of the owners only: their names are read once per change of the saves */
async function readOwners() {
  if (ownersRevision === store.revision) return
  ownersRevision = store.revision
  try {
    ;[characters.value, stashes.value] = await Promise.all([api.characters(), api.stashes()])
    ownersError.value = null
  } catch (e) {
    ownersRevision = null
    ownersError.value = (e as Error).message
  }
}

const { answered, errors, act } = useOverlayList(
  () => Promise.all([readBuffer(), readOwners()]),
  () => [moveBuffer.loadError, ownersError.value, foundItems.error],
)
followFoundItems(listFilter)
const found = computed(() => moveBuffer.entries.filter(({ itemId }) => isFound(itemId)))
const removed = computed(() => moveBuffer.notices.filter(({ kind }) => kind === 'removed'))
/** the messages of the items that cannot be read say enough when the buffer has no other one */
const isEmpty = computed(() => !found.value.length && (moveBuffer.entries.length || !moveBuffer.unverified.length))
</script>

<template>
  <p class="note">{{ t('overlay.bufferNote') }}</p>
  <p v-for="message in errors" :key="message" class="error-text">{{ message }}</p>
  <p v-if="answered && !moveBuffer.loadError && isEmpty" class="empty">
    {{ emptyText(moveBuffer.entries, 'overlay.bufferEmpty') }}
  </p>
  <!-- the rows of another text start from their top -->
  <div :key="foundItems.text" class="rows">
    <OverlayNotice
      v-for="{ key, name, message } in removed"
      :key="key"
      :text="t('buffer.removed', { name, message: message! })"
      :label="t('close')"
      @close="closeNotice(key)"
    />
    <OverlayNotice
      v-for="{ reference, name, file } in moveBuffer.unverified"
      :key="reference"
      :text="t('buffer.unverified', { name, file })"
      :label="t('buffer.remove')"
      @close="act(() => takeOutOfBuffer(reference))"
    />
    <ul class="plain-rows">
      <GrowingRows v-slot="{ shown }" :rows="found">
        <OverlayListRow
          v-for="entry in shown"
          :key="entry.reference"
          :item="entry.item"
          :copies="[{ ...bufferPlace(entry, characters, stashes), item: entry.item }]"
          :remove-label="t('buffer.remove')"
          @remove="act(() => takeOutOfBuffer(entry.reference))"
        />
      </GrowingRows>
    </ul>
  </div>
</template>

<style scoped src="./overlayListPart.css"></style>
