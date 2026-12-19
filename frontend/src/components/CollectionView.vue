<script setup lang="ts">
import { collection, collectionPercent, followCollection } from '../collection'
import { formatNumber, t } from '../i18n'
import CollectionWall from './CollectionWall.vue'

// Onglet Collection : les uniques, les objets de set, les runes et les mots runiques trouvés et manquants. La
// collection est lue à chaque affichage, puis à chaque changement des sauvegardes ou du mode affiché ; la consulter
// efface ses nouveautés (collection.ts).
followCollection()
</script>

<template>
  <div class="collection-view scroll">
    <div class="page">
      <section class="card">
        <header class="card-head">
          <h2>{{ t('tab.collection') }}</h2>
          <p class="intro muted">{{ t('collection.intro') }}</p>
        </header>
        <!-- un échec de lecture passe devant la collection lue avant (peut-être d'un autre mode) -->
        <p v-if="collection.error" class="error-text">{{ collection.error }}</p>
        <p v-else-if="!collection.view" class="loading muted">{{ t('loading') }}</p>
        <p v-else-if="collection.view.state === 'unreadable'" class="error-text">{{ t('collection.unreadable') }}</p>
        <template v-else-if="collection.view.state === 'notStarted'">
          <p class="state">{{ t('collection.notStarted') }}</p>
          <ul class="to-find">
            <li v-for="c in collection.view.categories" :key="c.key">
              {{ t('collection.toFind', { label: c.label, n: formatNumber(c.total) }) }}
            </li>
          </ul>
        </template>
        <template v-else>
        <p class="found">
          {{
            t('collection.found', {
              found: formatNumber(collection.view.found),
              total: formatNumber(collection.view.total),
              percent: collectionPercent(collection.view.found, collection.view.total),
            })
          }}
        </p>
        <CollectionWall :view="collection.view" />
        </template>
      </section>
    </div>
  </div>
</template>

<style scoped>
.collection-view {
  height: 100%;
}
.page {
  max-width: 1180px;
  margin: 0 auto;
  padding: 20px 22px 40px;
}
.card {
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 10px;
  padding: 18px 20px;
}
.card-head h2 {
  font-size: 18px;
  color: var(--gold);
}
.intro {
  margin: 6px 0 0;
  max-width: 720px;
  font-size: 13px;
}
.card > p,
.to-find {
  margin: 14px 0 0;
}
.to-find {
  padding-left: 20px;
}
.found {
  font-size: 15px;
  color: var(--gold);
}
</style>
