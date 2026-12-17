<script setup lang="ts">
import { t } from '../i18n'

// Sous-onglet Favoris de l'onglet Transfert : listes de favoris (à venir : listes, objets, recherche).
</script>

<template>
  <div class="favourites-view">
    <h2>{{ t('favourites.title') }}</h2>
    <div class="empty">{{ t('favourites.empty') }}</div>
  </div>
</template>

<style scoped>
.favourites-view {
  height: 100%;
  overflow: auto;
  padding: 14px 18px;
}
h2 {
  margin: 0 0 12px;
}
</style>
