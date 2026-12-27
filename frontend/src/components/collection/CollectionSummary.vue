<script setup lang="ts">
import { computed } from 'vue'
import type { CollectionGroup, CollectionView } from '../../api'
import { collectionPercent, collectionPercentText } from '../../collection'
import { formatNumber, t } from '../../i18n'
import CollectionBar from './CollectionBar.vue'

/**
 * Summary of a started collection, under the list of the collections: what is found out of the total, then a line and
 * a bar per category. The name of a category is a link that emits `category`, to go to its section of the wall.
 */
const props = defineProps<{ view: CollectionView }>()
const emit = defineEmits<{ category: [category: CollectionGroup] }>()

const percent = computed(() => collectionPercent(props.view.found, props.view.total))
</script>

<template>
  <section class="collection-summary">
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
      <li v-for="c in view.categories" :key="c.key" :class="{ complete: collectionPercent(c.found, c.total) === 100 }">
        <button type="button" class="label link" @click="emit('category', c)">{{ c.label }}</button>
        <span class="count">{{
          t('collection.stats.count', { found: formatNumber(c.found), total: formatNumber(c.total) })
        }}</span>
        <span class="percent">{{ collectionPercentText(c.found, c.total) }}</span>
        <CollectionBar class="bar" :label="c.label" :percent="collectionPercent(c.found, c.total)" />
      </li>
    </ul>
    <p class="help field-hint">{{ t('collection.stats.categoriesHelp') }}</p>
  </section>
</template>

<style scoped>
.found {
  margin: 0 2px 6px;
  font-size: 15.5px;
  font-weight: 600;
  color: var(--gold-pale);
}
.categories {
  list-style: none;
  margin: 10px 0 6px;
  padding: 0;
}
/* the name, the count and the percentage on a line, aligned from one category to the next; the bar under them */
.categories li {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto 44px;
  align-items: baseline;
  gap: 3px 8px;
  padding: 6px 8px 8px;
  border-bottom: 1px solid var(--border);
  font-size: 13.5px;
}
/* underlined at rest, so that the name reads as a link */
.label {
  justify-self: start;
  color: var(--gold-pale);
  text-decoration-color: var(--gold-deep);
  text-underline-offset: 3px;
}
.count {
  font-size: 13px;
  color: var(--muted);
}
.percent {
  text-align: right;
  font-weight: 600;
}
.complete .percent {
  color: var(--ok);
}
.bar {
  grid-column: 1 / -1;
}
.help {
  margin: 0 2px;
}
</style>
