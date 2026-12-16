<script setup lang="ts">
import type { DescribedItem } from '../api'
import { qualityClass } from '../store'
import DuplicateMark from './DuplicateMark.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'

/**
 * Contenu d'une tuile d'objet (tampon de l'onglet Transfert, objets de « Déplacer vers… ») : image réduite, puis le
 * nom dans la couleur de sa qualité, le propriétaire et le contenant, chacun sur une ligne. Le cadre et les actions
 * de la tuile restent à son conteneur. Un identifiant du jeu en double (`duplicateId`) est marqué dans le coin haut
 * gauche de l'image.
 */
defineProps<{ item: DescribedItem; owner: string; place: string; duplicateId?: boolean }>()
</script>

<template>
  <span class="item-tile">
    <span class="icon-box">
      <ItemTypeIcon :item="item" />
      <DuplicateMark v-if="duplicateId" class="corner" />
    </span>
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
/* l'image, et la marque d'identifiant en double posée dans son coin haut gauche */
.icon-box {
  position: relative;
  display: flex;
  flex: none;
}
.corner {
  position: absolute;
  top: -2px;
  left: -2px;
  padding: 1px;
  border-radius: 3px;
  background: rgba(8, 7, 6, 0.8);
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
