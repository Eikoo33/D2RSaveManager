<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { ItemRecord } from '../../../api'
import { useDropdown } from '../../../dropdown'
import { addToFavouriteList, favourites, followFavourites } from '../../../favourites'
import { t, tCount } from '../../../i18n'
import { clearPicks, pickCount, pickedItems } from '../../../selection'
import FavouriteListMenu from '../item-list/FavouriteListMenu.vue'
import ItemMoveDialog from './ItemMoveDialog.vue'

/** owner shown: its API id and the name written on the button */
export interface OwnerChoice {
  id: string
  name: string
}

/**
 * Bar of the selection of items to move: number of picked items, "Unselect all", "Move to…" (the buffer is filled from
 * the row of each item, or by dragging an item onto its panel) and "Add to a list…".
 * The move window receives the items picked when it opens; it stays open even if the selection empties during the move
 * (its stop message must stay readable).
 * "Add to a list…" opens the menu of the favourite lists (`FavouriteListMenu`, one button per list, then the field
 * that creates a list): the chosen or created list receives the picked items (`addToFavouriteList`, which sums up in a
 * toast). The menu closes with Escape, with a click elsewhere, after each action, which keeps the selection, and when
 * the selection empties.
 * With `owners`, the owners shown side by side, "Move to {owner}" opens the same window on the one that holds no picked
 * item, when there is exactly one; the place is still chosen in the window.
 * Without a picked item the bar is hidden; with `always` it stays in place, its buttons disabled.
 */
const props = defineProps<{ always?: boolean; owners?: OwnerChoice[] }>()
const nothingPicked = computed(() => pickCount() === 0)
/** open move window: its items, and the owner it opens on ('' for none) */
const moving = ref<{ items: ItemRecord[]; owner: string } | null>(null)
/** the only owner shown that holds no picked item */
const otherOwner = computed(() => {
  const others = (props.owners ?? []).filter((o) => !pickedItems().some((r) => r.ownerId === o.id))
  return !nothingPicked.value && others.length === 1 ? others[0] : undefined
})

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
      @click="moving = { items: pickedItems(), owner: '' }"
    >
      {{ t('move.to') }}
    </button>
    <button
      v-if="otherOwner"
      type="button"
      class="small"
      :title="t('pick.moveToOwnerHint', { owner: otherOwner.name })"
      @click="moving = { items: pickedItems(), owner: otherOwner.id }"
    >
      {{ t('pick.moveToOwner', { owner: otherOwner.name }) }}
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
  <ItemMoveDialog v-if="moving" :items="moving.items" :owner="moving.owner" @close="moving = null" />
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
