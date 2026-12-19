<script setup lang="ts">
import { t } from '../i18n'

// Onglet Collection : les uniques, les objets de set, les runes et les mots runiques trouvés et manquants
</script>

<template>
  <div class="collection-view scroll">
    <div class="page">
      <section class="card">
        <header class="card-head">
          <h2>{{ t('tab.collection') }}</h2>
          <p class="intro muted">{{ t('collection.intro') }}</p>
        </header>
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
</style>
