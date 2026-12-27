<script setup lang="ts">
import { useTemplateRef } from 'vue'
import type { CollectionView, RecentFind } from '../../api'
import { entryTone } from '../../collectionWall'
import { formatDate, t } from '../../i18n'
import { useWholeRows } from '../../wholeRows'
import CollectionProgressChart from './CollectionProgressChart.vue'

/**
 * Statistics of a started collection: its progress over time, then its last finds, over the height left: as many whole
 * rows as it holds, without a scroll. The name of a find is a link that emits `find`, to show its entry on the wall.
 */
const props = defineProps<{ view: CollectionView }>()
const emit = defineEmits<{ find: [find: RecentFind] }>()

const whole = useWholeRows(useTemplateRef<HTMLElement>('finds'), () => props.view.lastFinds)
</script>

<template>
  <div class="collection-stats">
    <section class="progress">
      <h3 class="panel-title">{{ t('collection.stats.progress') }}</h3>
      <CollectionProgressChart :progress="view.progress" :total="view.total" :started-at="view.startedAt" />
    </section>
    <section class="recent">
      <h3 class="panel-title">{{ t('collection.stats.lastFinds') }}</h3>
      <template v-if="view.lastFinds.length > 0">
        <ol ref="finds" class="last-finds">
          <li v-for="(f, i) in view.lastFinds" :key="f.key" :class="{ cut: i >= whole }">
            <button type="button" class="name link" :class="entryTone(f.key)" @click="emit('find', f)">
              {{ f.name }}
            </button>
            <span class="meta">
              <time class="muted">{{ formatDate(f.foundAt) }}</time>
              <span class="badge origin">{{ view.originLabels[f.origin] }}</span>
              <span v-if="f.source" class="source">{{ f.source }}</span>
            </span>
          </li>
        </ol>
        <p class="help field-hint">{{ t('collection.stats.findsHelp') }}</p>
      </template>
      <p v-else class="no-finds muted">{{ t('collection.stats.noFinds') }}</p>
    </section>
  </div>
</template>

<style scoped>
/* the progress keeps its height, the last finds take the rest */
.collection-stats {
  display: flex;
  flex-direction: column;
  gap: 16px;
  height: 100%;
}
.progress {
  flex: none;
}
.recent {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
}
.recent > :not(.last-finds) {
  flex: none;
}
/* no higher than its rows, lower when the room lacks: the rows that no longer fit are hidden (useWholeRows) */
.last-finds {
  position: relative;
  min-height: 0;
  overflow: hidden;
  list-style: none;
  margin: 0;
  padding: 0;
}
.last-finds li {
  padding: 6px 0 7px;
  border-bottom: 1px solid var(--border);
}
.last-finds li.cut {
  visibility: hidden;
}
/* underlined at rest, in its own colour, so that the name reads as a link */
.name {
  display: block;
  font-size: 14px;
  font-weight: 600;
  text-decoration-color: color-mix(in srgb, currentColor 45%, transparent);
  text-underline-offset: 3px;
}
.meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 2px 8px;
  font-size: 12.5px;
}
.badge.origin {
  font-size: 12px;
  padding: 0 6px;
}
.help {
  margin-top: 8px;
}
.no-finds {
  margin: 0;
  font-size: 13px;
}
</style>
