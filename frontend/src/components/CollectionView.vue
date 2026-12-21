<script setup lang="ts">
import { ref } from 'vue'
import { collection, followCollection } from '../collection'
import { formatNumber, t } from '../i18n'
import CollectionRestoreDialog from './CollectionRestoreDialog.vue'
import CollectionSelector from './CollectionSelector.vue'
import CollectionStats from './CollectionStats.vue'
import CollectionWall from './CollectionWall.vue'

// Onglet Collection : les uniques, les objets de set, les runes et les mots runiques trouvés et manquants. La
// collection est lue à chaque affichage, puis à chaque changement des sauvegardes ou du mode affiché ; la consulter
// efface ses nouveautés (collection.ts). Le sélecteur (CollectionSelector) montre la collection globale, la collection
// datée ou un trophée, avec le même mur. « Restaurer un backup… » ouvre la fenêtre des backups de la collection
// globale, quel que soit son état (la restauration répare une perte) ; il n'est pas proposé sur une autre collection.
followCollection()

/** la fenêtre des copies de la collection est ouverte */
const restoring = ref(false)
</script>

<template>
  <div class="collection-view scroll">
    <div class="page">
      <section class="card">
        <header class="card-head">
          <div>
            <h2>{{ t('tab.collection') }}</h2>
            <p class="intro muted">{{ t('collection.intro') }}</p>
          </div>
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
        <!-- un échec de lecture passe devant la collection lue avant (peut-être d'un autre mode) -->
        <p v-if="collection.error" class="error-text">{{ collection.error }}</p>
        <p v-else-if="!collection.view" class="loading muted">{{ t('loading') }}</p>
        <p v-else-if="collection.view.state === 'unreadable'" class="error-text">{{ t('collection.unreadable') }}</p>
        <!-- aucun scan n'a encore trouvé de sauvegarde du mode : la collection démarrera au premier qui en trouve -->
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
      </section>
    </div>
    <!-- ouverte par le bouton, qui n'est montré qu'une collection lue -->
    <CollectionRestoreDialog v-if="restoring" :current="collection.view!" @close="restoring = false" />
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
/* en-tête : le titre et sa phrase à gauche, « Restaurer une copie… » à droite */
.card-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 14px;
}
.card-head button {
  flex: none;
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
</style>
