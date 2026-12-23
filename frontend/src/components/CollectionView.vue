<script setup lang="ts">
import { computed, ref, useTemplateRef } from 'vue'
import { collection, followCollection, shownCollectionLabel } from '../collection'
import { formatNumber, t } from '../i18n'
import CollectionRestoreDialog from './CollectionRestoreDialog.vue'
import CollectionSelector from './CollectionSelector.vue'
import CollectionStats from './CollectionStats.vue'
import CollectionSummary from './CollectionSummary.vue'
import CollectionWall from './CollectionWall.vue'

/**
 * Collection tab: the uniques, the set items, the runes and the runewords found and missing, in three windows as high
 * as the tab, each scrolling inside its frame.
 * - On the left, the collections (CollectionSelector: the global one, the dated one, the trophies) and the summary of
 *   the one shown. "Restore a backup…" opens the window of the backups of the global collection, whatever its state
 *   (the restore repairs a loss).
 * - In the middle, the wall of the collection shown, named by the title, or the message that takes its place.
 * - On the right, its statistics, empty as long as there is no collection to show.
 * The collection is read at each display, then at each change of the saves or of the mode shown; looking at it clears
 * its novelties (collection.ts).
 */
followCollection()

/** the window of the copies of the collection is open */
const restoring = ref(false)

/** the wall: the side windows lead to its entries and to its categories */
const wall = useTemplateRef<InstanceType<typeof CollectionWall>>('wall')

/** the collection to show; none after a failed reading: the one read earlier may be of another mode */
const started = computed(() => (!collection.error && collection.view?.state === 'started' ? collection.view : null))
</script>

<template>
  <div class="collection-view">
    <div class="layout">
      <aside class="collections window side">
        <h2 class="window-title">{{ t('collection.window.collections') }}</h2>
        <div class="window-body">
          <header class="card-head" />
          <CollectionSelector @restore="restoring = true" />
          <CollectionSummary
            v-if="started"
            class="summary"
            :view="started"
            @category="wall!.showCategory($event.key)"
          />
        </div>
      </aside>
      <main class="wall-window window">
        <h2 class="window-title">{{ shownCollectionLabel() }}</h2>
        <CollectionWall v-if="started" ref="wall" :view="started" />
        <div v-else class="window-body">
          <p v-if="collection.error" class="error-text">{{ collection.error }}</p>
          <p v-else-if="!collection.view" class="loading muted">{{ t('loading') }}</p>
          <p v-else-if="collection.view.state === 'unreadable'" class="error-text">{{ t('collection.unreadable') }}</p>
          <!-- no scan has found a save of the mode yet: the collection will start at the first one that does -->
          <template v-else>
            <p class="state">{{ t('collection.notStarted') }}</p>
            <ul class="to-find">
              <li v-for="c in collection.view.categories" :key="c.key">
                {{ t('collection.toFind', { label: c.label, n: formatNumber(c.total) }) }}
              </li>
            </ul>
          </template>
        </div>
      </main>
      <aside class="statistics window side">
        <h2 class="window-title">{{ t('collection.window.statistics') }}</h2>
        <div class="window-body">
          <CollectionStats v-if="started" :view="started" @find="wall!.showEntry($event.key)" />
        </div>
      </aside>
    </div>
    <!-- opened by a button of the selector, which only works once the collection is read -->
    <CollectionRestoreDialog v-if="restoring" :current="collection.view!" @close="restoring = false" />
  </div>
</template>

<style scoped>
.collection-view {
  height: 100%;
}
/* the collections, the wall, the statistics: the wall takes the width left */
.layout {
  --statistics-width: 264px;
  display: grid;
  grid-template-columns: 232px minmax(0, 1fr) var(--statistics-width);
  grid-template-rows: minmax(0, 1fr);
  gap: var(--window-gap);
  height: 100%;
  padding: var(--window-gap);
}
.window-body {
  padding: 12px 14px 14px;
}
.collections > .window-body {
  padding-inline: 10px;
}
.intro {
  margin: 0;
  max-width: 720px;
  font-size: 13px;
}
/* a line between the actions and the summary */
.summary {
  margin-top: 14px;
  padding-top: 12px;
  border-top: 1px solid var(--border);
}
.wall-window p {
  margin: 0;
}
.to-find {
  margin: 14px 0 0;
  padding-left: 20px;
}
@media (max-width: 1300px) {
  .layout {
    --statistics-width: 244px;
  }
}
</style>
