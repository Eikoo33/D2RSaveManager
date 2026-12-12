<script setup lang="ts">
import type { CarryConflict, ItemRecord } from '../api'
import { t } from '../i18n'

/**
 * avertissement, une ligne par groupe « un seul par inventaire » du jeu que l'inventaire d'un personnage contient
 * plusieurs fois (état que l'application ne produit pas), avec le nom de ses objets ; rien sans conflit
 */
const props = defineProps<{ conflicts: CarryConflict[]; items: ItemRecord[] }>()

/** noms des objets du groupe, dans la langue des objets comme les listes */
const names = (c: CarryConflict) => c.itemIds.map((id) => props.items.find((r) => r.id === id)!.item.name).join(', ')
</script>

<template>
  <p v-for="(c, i) in conflicts" :key="i" class="carry-conflict">
    {{ t('itemMove.carryConflict', { names: names(c) }) }}
  </p>
</template>

<style scoped>
/* un avertissement, pas une erreur : le jaune des avertissements, barre à gauche comme l'avertissement de
   déplacement partiel */
.carry-conflict {
  margin: 0;
  padding-left: 10px;
  border-left: 3px solid #ffcc66;
  color: #ffcc66;
}
</style>
