<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { ItemRecord } from '../../../api'
import { useDropdown } from '../../../dropdown'
import { addToFavouriteList, favourites, followFavourites } from '../../../favourites'
import { t, tCount } from '../../../i18n'
import { clearPicks, pickCount, pickedItems } from '../../../selection'
import FavouriteListMenu from '../item-list/FavouriteListMenu.vue'
import ButtonIcon from '../ButtonIcon.vue'
import SelectAllButton from '../SelectAllButton.vue'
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
    <SelectAllButton :disabled="nothingPicked" :title="t('pick.clearHint')" @click="clearPicks" />
    <button
      type="button"
      class="small"
      :disabled="nothingPicked"
      :title="t('pick.moveHint')"
      @click="moving = { items: pickedItems(), owner: '' }"
    >
      <ButtonIcon name="move" />
      {{ t('move.to') }}
    </button>
    <button
      v-if="otherOwner"
      type="button"
      class="small"
      :title="t('pick.moveToOwnerHint', { owner: otherOwner.name })"
      @click="moving = { items: pickedItems(), owner: otherOwner.id }"
    >
      <ButtonIcon name="move" />
      {{ t('pick.moveToOwner', { owner: otherOwner.name }) }}
    </button>
    <div class="add-to-list-place">
      <span ref="root">
        <button
          type="button"
          class="small add-to-list"
          :disabled="nothingPicked"
          :title="t('favourite.addSelectionHint')"
          aria-haspopup="menu"
          :aria-expanded="dropdown.open.value"
          @click="dropdown.open.value ? dropdown.close() : dropdown.show()"
        >
          <ButtonIcon name="addToList" />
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
  </div>
  <ItemMoveDialog v-if="moving" :items="moving.items" :owner="moving.owner" @close="moving = null" />
</template>

<style scoped>
.move-selection {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px 12px;
  padding: 6px 12px;
  border: 1px solid var(--gold-dim);
}
/* every button at the height of "Unselect all" */
.move-selection button.small {
  padding: 7px 10px;
}
/* the menu of the lists (264 px) opens under its button, from its left. The place of the button takes the rest of the
   line: when less than the menu is left, the menu ends with the line instead, so that it never goes out of the bar */
.add-to-list-place {
  position: relative;
  flex: 1 1 auto;
}
.add-to-list-place :deep(.menu) {
  right: auto;
  left: min(0px, 100% - 264px);
}
</style>
