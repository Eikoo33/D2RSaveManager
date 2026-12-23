<script setup lang="ts">
import { computed } from 'vue'
import type { CollectionView } from '../api'
import { collectionPercent, collectionPercentText } from '../collection'
import { entryTone } from '../collectionWall'
import { formatDate, formatNumber, t } from '../i18n'
import CollectionBar from './CollectionBar.vue'
import CollectionProgressChart from './CollectionProgressChart.vue'

/**
 * Statistics of a started collection, above the wall: the summary (found out of the total, a bar per category), the
 * last finds and the progress over time. Side by side in a wide window, stacked in a narrow one.
 */
const props = defineProps<{ view: CollectionView }>()

const percent = computed(() => collectionPercent(props.view.found, props.view.total))
</script>

<template>
  <div class="collection-stats">
    <section class="summary">
      <p class="found">
        {{
          t('collection.found', {
            found: formatNumber(view.found),
            total: formatNumber(view.total),
            percent: collectionPercentText(view.found, view.total),
          })
        }}
      </p>
      <CollectionBar :label="t('tab.collection')" :percent="percent" />
      <ul class="categories">
        <li
          v-for="c in view.categories"
          :key="c.key"
          :class="{ complete: collectionPercent(c.found, c.total) === 100 }"
        >
          <span class="label">{{ c.label }}</span>
          <CollectionBar :label="c.label" :percent="collectionPercent(c.found, c.total)" />
          <span class="count">{{
            t('collection.stats.count', { found: formatNumber(c.found), total: formatNumber(c.total) })
          }}</span>
          <span class="percent">{{ collectionPercentText(c.found, c.total) }}</span>
        </li>
      </ul>
    </section>
    <section class="recent">
      <h3 class="panel-title">{{ t('collection.stats.lastFinds') }}</h3>
      <ol v-if="view.lastFinds.length > 0" class="last-finds scroll">
        <li v-for="f in view.lastFinds" :key="f.key">
          <span class="name" :class="entryTone(f.key)">{{ f.name }}</span>
          <span class="meta">
            <time class="faint">{{ formatDate(f.foundAt) }}</time>
            <span class="badge origin">{{ view.originLabels[f.origin] }}</span>
            <span v-if="f.source" class="source muted">{{ f.source }}</span>
          </span>
        </li>
      </ol>
      <p v-else class="no-finds muted">{{ t('collection.stats.noFinds') }}</p>
    </section>
    <section class="progress">
      <h3 class="panel-title">{{ t('collection.stats.progress') }}</h3>
      <CollectionProgressChart :progress="view.progress" :total="view.total" :started-at="view.startedAt" />
    </section>
  </div>
</template>

<style scoped>
/* three blocks side by side as long as each one keeps 280 px, stacked below */
.collection-stats {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
  gap: 14px 24px;
  margin-top: 14px;
  align-items: start;
}
.found {
  margin: 0 0 6px;
  font-size: 15px;
  color: var(--gold);
}
.categories {
  list-style: none;
  margin: 10px 0 0;
  padding: 0;
  display: grid;
  grid-template-columns: auto 1fr auto auto;
  align-items: center;
  gap: 6px 8px;
  font-size: 12.5px;
}
/* each line takes the four columns of the grid: label, bar, count and percentage, aligned in columns */
.categories li {
  display: contents;
}
.count,
.percent {
  text-align: right;
  font-variant-numeric: tabular-nums;
}
.count {
  color: var(--muted);
}
.complete .percent {
  color: var(--ok);
}
/* the list scrolls in its block, so that the wall stays close */
.last-finds {
  list-style: none;
  margin: 0;
  padding: 0 4px 0 0;
  max-height: 200px;
}
.last-finds li {
  padding: 4px 0;
  border-bottom: 1px solid var(--border);
}
.last-finds li:last-child {
  border-bottom: none;
}
.name {
  display: block;
  font-size: 13px;
}
.meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 8px;
  font-size: 12px;
}
.badge.origin {
  font-size: 11px;
  padding: 0 6px;
}
.no-finds {
  margin: 0;
  font-size: 13px;
}
</style>
