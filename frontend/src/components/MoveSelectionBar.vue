<script setup lang="ts">
import { ref } from 'vue'
import type { ItemRecord } from '../api'
import { useDropdown } from '../dropdown'
import { addToFavouriteList, followFavourites, listNames } from '../favourites'
import { t, tCount } from '../i18n'
import { clearPicks, pickCount, pickedItems } from '../selection'
import FavouriteListMenu from './FavouriteListMenu.vue'
import ItemMoveDialog from './ItemMoveDialog.vue'

/**
 * Bar of the selection of items to move: number of picked items, "Unselect all", "Move to…" (the buffer is filled from
 * the row of each item, or by dragging an item onto its panel) and "Add to a list…".
 * The move window receives the items picked when it opens; it stays open even if the selection empties during the move
 * (its stop message must stay readable).
 * "Add to a list…" opens the menu of the favourite lists (`FavouriteListMenu`, one button per list, then "New list…"):
 * the chosen or created list receives the picked items (`addToFavouriteList`, which sums up in a toast). The menu
 * closes with Escape, with a click elsewhere and after each action; the selection stays.
 */
const moving = ref<ItemRecord[] | null>(null)

followFavourites()
const root = ref<HTMLElement | null>(null)
const addButton = ref<HTMLButtonElement | null>(null)
const dropdown = useDropdown(root)

function escape() {
  dropdown.close()
  addButton.value!.focus()
}
function addTo(list: string, create = false) {
  dropdown.close()
  void addToFavouriteList(list, pickedItems(), create)
}
</script>

<template>
  <div v-if="pickCount() > 0" class="move-selection">
    <span class="count">{{ tCount('pick.count', pickCount(), { n: pickCount() }) }}</span>
    <button type="button" class="small" :title="t('pick.clearHint')" @click="clearPicks">
      {{ t('chars.unselectAll') }}
    </button>
    <button type="button" class="small" :title="t('pick.moveHint')" @click="moving = pickedItems()">
      {{ t('move.to') }}
    </button>
    <span ref="root" class="add-to-list-menu">
      <button
        ref="addButton"
        type="button"
        class="small add-to-list"
        :title="t('favourite.addSelectionHint')"
        aria-haspopup="menu"
        :aria-expanded="dropdown.open.value"
        @click="dropdown.open.value ? dropdown.close() : dropdown.show()"
      >
        {{ t('favourite.addSelection') }}
      </button>
      <FavouriteListMenu
        v-if="dropdown.open.value"
        :lists="listNames()"
        @add="addTo"
        @create="(name) => addTo(name, true)"
        @escape="escape"
      />
    </span>
  </div>
  <ItemMoveDialog v-if="moving" :items="moving" @close="moving = null" />
</template>

<style scoped>
.move-selection {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 6px 12px;
  border: 1px solid var(--gold-dim);
}
/* the menu of the lists opens under its button */
.add-to-list-menu {
  position: relative;
}
</style>
