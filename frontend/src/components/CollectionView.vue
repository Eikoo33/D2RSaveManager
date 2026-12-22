<script setup lang="ts">
import { ref } from 'vue'
import { collection, followCollection } from '../collection'
import { formatNumber, t } from '../i18n'
import CollectionRestoreDialog from './CollectionRestoreDialog.vue'
import CollectionSelector from './CollectionSelector.vue'
import CollectionStats from './CollectionStats.vue'
import CollectionWall from './CollectionWall.vue'

// Collection tab: the uniques, the set items, the runes and the runewords found and missing. The collection is read at
// each display, then at each change of the saves or of the mode shown; looking at it clears its novelties
// (collection.ts). The selector (CollectionSelector) shows the global collection, the dated collection or a trophy,
// with the same wall. "Restore a backup…" opens the window of the backups of the global collection, whatever its state
// (the restore repairs a loss); it is not offered on another collection.
followCollection()

/** the window of the copies of the collection is open */
const restoring = ref(false)
</script>

<template>
  <div class="collection-view">
    <div class="window-page">
      <section class="card window">
        <h2 class="window-title">{{ t('tab.collection') }}</h2>
        <div class="window-body">
          <header class="card-head">
            <p class="intro muted">{{ t('collection.intro') }}</p>
            <button
              v-if="collection.choice.which === 'global' && collection.view && !collection.error"
              type="button"
              class="restore-copy small"
              @click="restoring = true"
            >
              {{ t('collection.restore.open') }}
            </button>
          </header>
          <CollectionSelector />
          <!-- a reading failure goes before the collection read earlier (maybe of another mode) -->
          <p v-if="collection.error" class="error-text">{{ collection.error }}</p>
          <p v-else-if="!collection.view" class="loading muted">{{ t('loading') }}</p>
          <p v-else-if="collection.view.state === 'unreadable'" class="error-text">{{ t('collection.unreadable') }}</p>
          <!-- no scan has found a save of the mode yet: the collection will start at the first one that does -->
          <template v-else-if="collection.view.state === 'notStarted'">
            <p class="state">{{ t('collection.notStarted') }}</p>
            <ul class="to-find">
              <li v-for="c in collection.view.categories" :key="c.key">
                {{ t('collection.toFind', { label: c.label, n: formatNumber(c.total) }) }}
              </li>
            </ul>
          </template>
          <template v-else>
            <CollectionStats :view="collection.view" />
            <CollectionWall :view="collection.view" />
          </template>
        </div>
      </section>
    </div>
    <!-- opened by the button, which is only shown once the collection is read -->
    <CollectionRestoreDialog v-if="restoring" :current="collection.view!" @close="restoring = false" />
  </div>
</template>

<style scoped>
.collection-view {
  height: 100%;
}
.window-body {
  padding: 14px 16px 18px;
}
/* header: the sentence of the tab on the left, "Restore a backup…" on the right */
.card-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 14px;
}
.card-head button {
  flex: none;
}
.intro {
  margin: 0;
  max-width: 720px;
  font-size: 13px;
}
.window-body > p,
.to-find {
  margin: 14px 0 0;
}
.to-find {
  padding-left: 20px;
}
</style>
