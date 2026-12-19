<script setup lang="ts">
import type { DescribedItem, FavouriteItem } from '../api'
import { qualityClass } from '../store'
import DuplicateMark from './DuplicateMark.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'

/**
 * Contenu d'une tuile d'objet (tampon et panneau des favoris de l'onglet Transfert, objets de « Déplacer vers… ») :
 * image réduite, puis le nom dans la couleur de sa qualité, le propriétaire et le contenant, chacun sur une ligne.
 * L'objet est un objet décrit ou l'instantané d'un favori. Le cadre et les actions de la tuile restent à son
 * conteneur (`.tile-grid` de style.css pour une grille de tuiles). Un identifiant du jeu en double (`duplicateId`) est
 * marqué dans le coin haut gauche de l'image ; un nombre d'exemplaires (`times`) suit le nom (×N).
 */
defineProps<{
  item: DescribedItem | FavouriteItem
  owner: string
  place: string
  duplicateId?: boolean
  times?: number
}>()
</script>

<template>
  <span class="item-tile">
    <span class="icon-box">
      <ItemTypeIcon :item="item" />
      <DuplicateMark v-if="duplicateId" class="corner" />
    </span>
    <span class="text">
      <span class="title">
        <span class="name" :class="qualityClass(item.quality, 'runeword' in item && item.runeword, item.category)">{{
          item.name
        }}</span>
        <span v-if="times" class="times">×{{ times }}</span>
      </span>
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
.title,
.owner,
.place {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
/* nombre d'exemplaires d'un favori, après son nom */
.times {
  margin-left: 6px;
  color: var(--duplicate);
}
/* le propriétaire, puis la place dessous, plus petits : trois lignes tiennent dans une tuile de 64 px */
.owner,
.place {
  font-size: 12px;
  line-height: 1.3;
}
</style>
