<script setup lang="ts">
import { ref, watch } from 'vue'
import FavouritesView from './FavouritesView.vue'
import MoveView from './MoveView.vue'
import { t } from '../i18n'
import { store } from '../store'

// Onglet Transfert : deux sous-onglets, Déplacer (par défaut) et Favoris ; le dernier choisi est mémorisé. Une demande
// d'ouverture des favoris venue d'une autre vue (`openFavourites`), même antérieure à l'ouverture de l'onglet, passe
// à Favoris.

type SubTab = 'move' | 'favourites'
const SUB_TABS: SubTab[] = ['move', 'favourites']
const TAB_KEY = 'transferTab'
const saved = localStorage.getItem(TAB_KEY) as SubTab | null
const tab = ref<SubTab>(saved && SUB_TABS.includes(saved) ? saved : 'move')

function choose(k: SubTab) {
  tab.value = k
  localStorage.setItem(TAB_KEY, k)
}

watch(
  () => store.openFavourites,
  (request) => {
    if (request) choose('favourites')
  },
  { immediate: true },
)
</script>

<template>
  <div class="transfer-view">
    <!-- barre des sous-onglets : celle de l'onglet Sauvegardes, de la largeur du sous-onglet affiché (toute la largeur
         pour Déplacer, centrée sur la largeur des pages pour Favoris) -->
    <div class="tabs" :class="{ 'centred-page': tab === 'favourites' }" role="tablist">
      <button
        v-for="k in SUB_TABS"
        :key="k"
        type="button"
        role="tab"
        :class="{ on: tab === k }"
        :aria-selected="tab === k"
        @click="choose(k)"
      >
        {{ t(`transfer.tab.${k}`) }}
      </button>
    </div>
    <div class="tab-panel" role="tabpanel">
      <!-- KeepAlive : les propriétaires choisis et la fiche survolée survivent au passage par Favoris -->
      <KeepAlive>
        <MoveView v-if="tab === 'move'" />
        <FavouritesView v-else />
      </KeepAlive>
    </div>
  </div>
</template>

<style scoped>
.transfer-view {
  height: 100%;
  display: flex;
  flex-direction: column;
}
/* barre alignée sur le contenu du sous-onglet affiché : les marges de côté de Déplacer, ou celles de .centred-page
   (style.css) pour Favoris */
.tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  padding-top: 14px;
}
.tabs:not(.centred-page) {
  padding-left: 18px;
  padding-right: 18px;
}
.tabs button {
  background: transparent;
  border: 1px solid transparent;
  padding: 6px 14px;
  color: var(--muted);
}
.tabs button.on {
  color: var(--gold);
  border-color: var(--border-strong);
  background: var(--panel-3);
}
.tab-panel {
  flex: 1;
  min-height: 0;
}
</style>
