<script setup lang="ts">
import { ref } from 'vue'
import type { ItemRecord } from '../api'
import { useDropdown } from '../dropdown'
import { addToFavouriteList, followFavourites, listNames } from '../favourites'
import { t } from '../i18n'
import { clearPicks, pickCount, pickedItems } from '../selection'
import FavouriteListMenu from './FavouriteListMenu.vue'
import ItemMoveDialog from './ItemMoveDialog.vue'

/**
 * Barre de la sélection d'objets à déplacer : nombre d'objets choisis, « Tout décocher », « Déplacer vers… » (le
 * tampon se remplit depuis la ligne de chaque objet, ou en glissant un objet sur son panneau) et « Ajouter à une
 * liste… ».
 * La fenêtre de déplacement reçoit les objets choisis à son ouverture ; elle reste ouverte même si la sélection se
 * vide pendant le déplacement (son message d'arrêt doit rester lisible).
 * « Ajouter à une liste… » ouvre le menu des listes de favoris (`FavouriteListMenu`, un bouton par liste, puis
 * « Nouvelle liste… ») : la liste choisie, ou créée, reçoit les objets choisis (`addToFavouriteList`, qui résume dans
 * un toast). Le menu se ferme par Échap, par un clic ailleurs et après chaque action ; la sélection reste.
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
    <span class="count">{{ pickCount() === 1 ? t('pick.countOne') : t('pick.count', { n: pickCount() }) }}</span>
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
  border-radius: 8px;
}
/* le menu des listes s'ouvre sous son bouton */
.add-to-list-menu {
  position: relative;
}
</style>
