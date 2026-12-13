<script setup lang="ts">
import { ref } from 'vue'
import type { ItemRecord } from '../api'
import { t } from '../i18n'
import { clearPicks, pickCount, pickedItems } from '../selection'
import ItemMoveDialog from './ItemMoveDialog.vue'

/**
 * Barre de la sélection d'objets à déplacer : nombre d'objets choisis, « Tout décocher » et « Déplacer vers… » (le
 * tampon se remplit depuis la ligne de chaque objet, ou en glissant un objet sur son panneau).
 * La fenêtre de déplacement reçoit les objets choisis à son ouverture ; elle reste ouverte même si la sélection se
 * vide pendant le déplacement (son message d'arrêt doit rester lisible).
 */
const moving = ref<ItemRecord[] | null>(null)
</script>

<template>
  <div v-if="pickCount() > 0" class="move-selection">
    <span class="count">{{ pickCount() === 1 ? t('pick.countOne') : t('pick.count', { n: pickCount() }) }}</span>
    <button type="button" class="small" :title="t('pick.clearHint')" @click="clearPicks">
      {{ t('chars.unselectAll') }}
    </button>
    <button type="button" class="small" :title="t('pick.moveHint')" @click="moving = pickedItems()">
      {{ t('move.to') }}
    </button>
  </div>
  <ItemMoveDialog v-if="moving" :items="moving" @close="moving = null" />
</template>

<style scoped>
.move-selection {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 6px 12px;
  border: 1px solid var(--gold-dim);
  border-radius: 8px;
}
</style>
