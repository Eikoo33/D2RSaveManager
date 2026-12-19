<script setup lang="ts">
import { computed } from 'vue'
import type { CollectionView } from '../api'
import { collectionPercent } from '../collection'
import { formatDate, formatNumber, t } from '../i18n'
import CollectionBar from './CollectionBar.vue'
import CollectionProgressChart from './CollectionProgressChart.vue'

/**
 * Statistiques d'une collection commencée, au-dessus du mur : le résumé (trouvé sur le total, une barre par
 * catégorie), les dernières trouvailles et la progression dans le temps. Côte à côte sur une fenêtre large,
 * empilés sur une étroite.
 */
const props = defineProps<{ view: CollectionView }>()

const percent = computed(() => collectionPercent(props.view.found, props.view.total))

/** pourcentage écrit dans le format de la langue : 99%, 99 % */
const percentText = (n: number) => t('stats.percent', { n: formatNumber(n) })

/** couleur du nom d'une trouvaille, d'après la sorte de sa clé (`unique:`, `set:`, `rune:`, `runeword:`) */
const NAME_CLASS: Record<string, string> = {
  unique: 'q-unique',
  set: 'q-set',
  rune: 'q-normal',
  runeword: 'q-runeword',
}
const nameClass = (key: string) => NAME_CLASS[key.slice(0, key.indexOf(':'))]
</script>

<template>
  <div class="collection-stats">
    <section class="summary panel">
      <p class="found">
        {{
          t('collection.found', {
            found: formatNumber(view.found),
            total: formatNumber(view.total),
            percent,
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
          <span class="percent">{{ percentText(collectionPercent(c.found, c.total)) }}</span>
        </li>
      </ul>
    </section>
    <section class="recent panel">
      <h3 class="panel-title">{{ t('collection.stats.lastFinds') }}</h3>
      <ol v-if="view.lastFinds.length > 0" class="last-finds scroll">
        <li v-for="f in view.lastFinds" :key="f.key">
          <span class="name" :class="nameClass(f.key)">{{ f.name }}</span>
          <span class="meta">
            <time class="faint">{{ formatDate(f.foundAt) }}</time>
            <span class="badge origin">{{ view.originLabels[f.origin] }}</span>
            <span v-if="f.source" class="source muted">{{ f.source }}</span>
          </span>
        </li>
      </ol>
      <p v-else class="no-finds muted">{{ t('collection.stats.noFinds') }}</p>
    </section>
    <section class="progress panel">
      <h3 class="panel-title">{{ t('collection.stats.progress') }}</h3>
      <CollectionProgressChart :progress="view.progress" :total="view.total" />
    </section>
  </div>
</template>

<style scoped>
/* trois panneaux côte à côte tant que chacun garde 280 px, empilés en dessous */
.collection-stats {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
  gap: 12px;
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
/* chaque ligne prend les quatre colonnes de la grille : libellé, barre, compte, pourcentage alignés en colonnes */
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
  color: #9fd49a;
}
/* la liste défile dans son panneau, pour que le mur reste proche */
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
