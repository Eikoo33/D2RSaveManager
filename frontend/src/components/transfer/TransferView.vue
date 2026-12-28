<script setup lang="ts">
import { ref, watch } from 'vue'
import FavouritesView from './favourites/FavouritesView.vue'
import MoveSelectionBar, { type OwnerChoice } from '../common/item-move/MoveSelectionBar.vue'
import MoveView from './move/MoveView.vue'
import SpareView from './spare/SpareView.vue'
import { t } from '../../i18n'
import { store } from '../../store'

/**
 * Transfer tab: three sub-tabs, Move (by default), Favourites and Spare copies; the last one chosen is
 * remembered. A request to open the favourites from another view (`openFavourites`), even made before the tab was opened,
 * switches to Favourites. A strip under the header holds the sub-tabs, the help of the one shown, then, for Move, the bar of the
 * selection, always in place, and for Favourites, the item whose lists alone are shown, with "Show every list".
 */

type SubTab = 'move' | 'favourites' | 'spare'
const SUB_TABS: SubTab[] = ['move', 'favourites', 'spare']
const TAB_KEY = 'transferTab'
const saved = localStorage.getItem(TAB_KEY) as SubTab | null
const tab = ref<SubTab>(saved && SUB_TABS.includes(saved) ? saved : 'move')

/** owners shown by Move, for the bar of the selection */
const owners = ref<OwnerChoice[]>([])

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
    <div class="strip">
      <!-- sub-tab bar: shared style of style.css (.subtabs) -->
      <div class="subtabs" role="tablist">
        <button
          v-for="k in SUB_TABS"
          :key="k"
          type="button"
          role="tab"
          :aria-selected="tab === k"
          @click="choose(k)"
        >
          {{ t(`transfer.tab.${k}`) }}
        </button>
      </div>
      <template v-if="tab === 'move'">
        <p class="help muted">{{ t('moveView.help') }}</p>
        <MoveSelectionBar always :owners="owners" />
      </template>
      <p v-else-if="tab === 'spare'" class="help muted">{{ t('spare.help') }}</p>
      <template v-else>
        <p class="help muted">{{ t('favourites.help') }}</p>
        <div v-if="store.openFavourites?.item" class="item-filter">
          <span>{{ t('favourites.itemFilter', { item: store.openFavourites.item.name }) }}</span>
          <button type="button" class="small" @click="store.openFavourites = null">
            {{ t('favourites.itemFilterClear') }}
          </button>
        </div>
      </template>
    </div>
    <div class="tab-panel" role="tabpanel">
      <!-- KeepAlive: the owners chosen and the open cards survive a visit to another sub-tab -->
      <KeepAlive>
        <MoveView v-if="tab === 'move'" @owners="owners = $event" />
        <SpareView v-else-if="tab === 'spare'" />
        <FavouritesView v-else @open-move="choose('move')" />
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
/* one line under the header, on several lines in a narrow window; its sides line up with the windows under it */
.strip {
  flex: none;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 18px;
  min-height: 44px;
  padding: 8px 12px 0;
}
.help {
  flex: 1 1 320px;
  margin: 0;
  font-size: 13px;
}
/* same frame as the bar of the selection of Move */
.item-filter {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 6px 12px;
  border: 1px solid var(--gold-dim);
  color: var(--gold-pale);
}
.item-filter button {
  white-space: nowrap;
}
.tab-panel {
  flex: 1;
  min-height: 0;
}
</style>
