<script setup lang="ts">
import type { DescribedItem } from '../api'
import { qualityClass } from '../store'
import ItemTypeIcon from './ItemTypeIcon.vue'

/**
 * Contenu d'une tuile d'objet (tampon de l'onglet Transfert, objets de « Déplacer vers… ») : image réduite, puis le
 * nom dans la couleur de sa qualité, le propriétaire et le contenant, chacun sur une ligne. Le cadre et les actions
 * de la tuile restent à son conteneur.
 */
defineProps<{ item: DescribedItem; owner: string; place: string }>()
</script>

<template>
  <span class="item-tile">
    <ItemTypeIcon :item="item" />
    <span class="text">
      <span class="name" :class="qualityClass(item.quality, item.runeword)">{{ item.name }}</span>
      <span class="owner muted">{{ owner }}</span>
      <span class="place muted">{{ place }}</span>
    </span>
  </span>
</template>

<style scoped>
.item-tile {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 1;
  min-width: 0;
}
.text {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
}
.name,
.owner,
.place {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
/* le propriétaire, puis la place dessous, plus petits : trois lignes tiennent dans une tuile de 64 px */
.owner,
.place {
  font-size: 12px;
  line-height: 1.3;
}
</style>
