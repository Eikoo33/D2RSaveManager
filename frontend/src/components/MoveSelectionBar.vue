<script setup lang="ts">
import { ref } from 'vue'
import type { ItemRecord } from '../api'
import { t } from '../i18n'
import { putInBuffer } from '../moveBuffer'
import { clearPicks, pickCount, pickedItems } from '../selection'
import { toast } from '../store'
import ItemMoveDialog from './ItemMoveDialog.vue'

/**
 * Barre de la sélection d'objets à déplacer : nombre d'objets choisis, « Tout décocher », « Déplacer vers… » et
 * « Mettre dans le tampon » (un toast le confirme, le panneau du tampon n'étant pas forcément visible).
 * La fenêtre de déplacement reçoit les objets choisis à son ouverture ; elle reste ouverte même si la sélection se
 * vide pendant le déplacement (son message d'arrêt doit rester lisible).
 */
const moving = ref<ItemRecord[] | null>(null)

/** met les objets choisis dans le tampon, un par un ; un toast pour les objets ajoutés, un par refus */
async function toBuffer() {
  const { added, refused } = await putInBuffer(pickedItems().map((r) => ({ id: r.id, name: r.item.name })))
  if (added.length === 1) toast(t('buffer.putOne', { name: added[0] }))
  else if (added.length > 1) toast(t('buffer.putMany', { n: added.length }))
  for (const text of refused) toast(text, 'error', 7000)
}
</script>

<template>
  <div v-if="pickCount() > 0" class="move-selection">
    <span class="count">{{ pickCount() === 1 ? t('pick.countOne') : t('pick.count', { n: pickCount() }) }}</span>
    <button type="button" class="small" @click="clearPicks">{{ t('chars.unselectAll') }}</button>
    <button type="button" class="small" @click="moving = pickedItems()">{{ t('move.to') }}</button>
    <button type="button" class="small" @click="toBuffer">{{ t('buffer.put') }}</button>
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
