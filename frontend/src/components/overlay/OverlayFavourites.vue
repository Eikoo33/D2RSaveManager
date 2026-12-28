<script setup lang="ts">
import { computed, ref } from 'vue'
import { favourites, readFavourites, removeFromList } from '../../favourites'
import { emptyText, followFoundItems, foundItems, isFound } from '../../foundItems'
import { t } from '../../i18n'
import { useOverlayList } from '../../overlayList'
import { overlayPanelView as view } from '../../overlayPanelView'
import { listFilter } from '../../overlaySearch'
import { notFoundText } from '../../ownerLabel'
import { nameFilter } from '../../searchText'
import GrowingRows from '../common/item-list/GrowingRows.vue'
import OverlayListRow from './OverlayListRow.vue'

/**
 * Favourite lists in the overlay: the choice of a list, then its items that the text of the field finds, drawn little
 * by little. The ✕ of an item gone from the saves asks first, under its row: nothing could put this item back. The card
 * of any other item can.
 */
const { answered, errors, act } = useOverlayList(readFavourites, () => [favourites.loadError, foundItems.error])
followFoundItems(listFilter)

const list = computed(() => favourites.lists.find(({ name }) => name === view.list) ?? favourites.lists[0])

/** the backend finds the copies in the saves: an item gone from them is found by its name or its base */
const found = computed(() => {
  if (!list.value || foundItems.awaited) return []
  const isNamed = nameFilter(foundItems.text)
  return list.value.entries.filter(({ copies, name, baseName }) =>
    copies.length ? copies.some(({ id }) => isFound(id)) : isNamed(`${name} ${baseName}`),
  )
})

/** id of the item gone from the saves whose removal waits for an answer */
const asked = ref<string | null>(null)
function remove(id: string) {
  asked.value = null
  void act(() => removeFromList(list.value.name, id))
}
</script>

<template>
  <div v-if="list" class="list-names" role="group" :aria-label="t('favourites.panelList')">
    <button
      v-for="{ name } in favourites.lists"
      :key="name"
      type="button"
      class="chip"
      :aria-pressed="name === list.name"
      :title="name"
      @click="view.list = name"
    >
      {{ name }}
    </button>
  </div>
  <p v-for="message in errors" :key="message" class="error-text">{{ message }}</p>
  <p v-if="answered && !favourites.loadError && !found.length" class="empty">
    {{ list ? emptyText(list.entries, 'favourites.listEmpty') : t('overlay.noFavouriteList') }}
  </p>
  <!-- each list, and the rows of each text, start from their top -->
  <ul v-if="list" :key="`${list.name} ${foundItems.text}`" class="rows plain-rows">
    <GrowingRows v-slot="{ shown }" :rows="found">
      <OverlayListRow
        v-for="entry in shown"
        :key="entry.id"
        :item="entry"
        :copies="entry.copies"
        :remove-label="t('favourites.remove')"
        @remove="entry.copies.length ? remove(entry.id) : (asked = entry.id)"
      >
        <template v-if="!entry.copies.length" #lost>
          <span class="not-found">{{ notFoundText(entry) }}</span>
        </template>
        <div v-if="!entry.copies.length && asked === entry.id" class="confirm">
          <p>{{ t('favourites.removeLostText') }}</p>
          <button type="button" class="small danger" @click="remove(entry.id)">{{ t('favourites.remove') }}</button>
          <button type="button" class="small cancel" @click="asked = null">{{ t('cancel') }}</button>
        </div>
      </OverlayListRow>
    </GrowingRows>
  </ul>
</template>

<style scoped src="./overlayChip.css"></style>
<style scoped src="./overlayListPart.css"></style>
<style scoped>
/* two lines of names, then they scroll: the items keep their room */
.list-names {
  flex: none;
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  max-height: 66px;
  margin-bottom: 8px;
  overflow-y: auto;
}
.list-names .chip {
  max-width: 200px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.not-found {
  padding-left: 6px;
  font-size: 13px;
  line-height: 1.35;
  color: var(--warn);
}
.confirm {
  grid-column: 1 / -1;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 2px 0 6px;
  font-size: 13px;
}
.confirm p {
  flex: 1;
  margin: 0;
}
</style>
