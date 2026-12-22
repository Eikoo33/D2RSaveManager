<script setup lang="ts">
import { ref, watch } from 'vue'
import FavouritesView from './FavouritesView.vue'
import MoveView from './MoveView.vue'
import { t } from '../i18n'
import { store } from '../store'

// Transfer tab: two sub-tabs, Move (by default) and Favourites; the last one chosen is remembered. A request to open the
// favourites from another view (`openFavourites`), even made before the tab was opened, switches to Favourites.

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
    <!-- sub-tab bar: shared style of style.css (.subtabs), centred on the width of the pages -->
    <div class="subtabs centred-page" role="tablist">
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
      <!-- KeepAlive: the owners chosen and the hovered card survive a visit to Favourites -->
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
/* bar centred on the width of the pages (.centred-page of style.css), aligned with the content of Favourites */
.subtabs {
  padding-top: 14px;
}
.tab-panel {
  flex: 1;
  min-height: 0;
}
</style>
