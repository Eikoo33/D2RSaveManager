<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { ItemRecord } from '../api'
import { useDropdown } from '../dropdown'
import { addToFavouriteList, favourites, followFavourites } from '../favourites'
import { t, tCount } from '../i18n'
import { clearPicks, pickCount, pickedItems } from '../selection'
import FavouriteListMenu from './FavouriteListMenu.vue'
import ItemMoveDialog from './ItemMoveDialog.vue'

/**
 * Bar of the selection of items to move: number of picked items, "Unselect all", "Move to…" (the buffer is filled from
 * the row of each item, or by dragging an item onto its panel) and "Add to a list…".
 * The move window receives the items picked when it opens; it stays open even if the selection empties during the move
 * (its stop message must stay readable).
 * "Add to a list…" opens the menu of the favourite lists (`FavouriteListMenu`, one button per list, then the field
 * that creates a list): the chosen or created list receives the picked items (`addToFavouriteList`, which sums up in a
 * toast). The menu closes with Escape, with a click elsewhere, after each action, which keeps the selection, and when
 * the selection empties.
 * Without a picked item the bar is hidden; with `always` it stays in place, its buttons disabled.
 */
defineProps<{ always?: boolean }>()
const nothingPicked = computed(() => pickCount() === 0)
const moving = ref<ItemRecord[] | null>(null)

followFavourites()
const root = ref<HTMLElement | null>(null)
const dropdown = useDropdown(root)
watch(nothingPicked, (nothing) => {
  if (nothing) dropdown.close()
})

function addTo(list: string, create = false) {
  dropdown.close()
  void addToFavouriteList(list, pickedItems(), create)
}
</script>

<template>
  <div v-if="always || !nothingPicked" class="move-selection">
    <span class="count">{{ tCount('pick.count', pickCount(), { n: pickCount() }) }}</span>
    <button type="button" class="small" :disabled="nothingPicked" :title="t('pick.clearHint')" @click="clearPicks">
      {{ t('chars.unselectAll') }}
    </button>
    <button
      type="button"
      class="small"
      :disabled="nothingPicked"
      :title="t('pick.moveHint')"
      @click="moving = pickedItems()"
    >
      {{ t('move.to') }}
    </button>
    <span ref="root" class="add-to-list-menu">
      <button
        type="button"
        class="small add-to-list"
        :disabled="nothingPicked"
        :title="t('favourite.addSelectionHint')"
        aria-haspopup="menu"
        :aria-expanded="dropdown.open.value"
        @click="dropdown.open.value ? dropdown.close() : dropdown.show()"
      >
        {{ t('favourite.addSelection') }}
      </button>
      <FavouriteListMenu
        v-if="dropdown.open.value"
        :lists="favourites.lists"
        @add="addTo"
        @create="(name) => addTo(name, true)"
        @escape="dropdown.close"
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
