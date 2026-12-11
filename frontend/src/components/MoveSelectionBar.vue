<script setup lang="ts">
import { t } from '../i18n'
import { clearPicks, pickCount } from '../selection'

/** Barre de la sélection d'objets à déplacer : nombre d'objets choisis et « Tout décocher ». */
</script>

<template>
  <div v-if="pickCount() > 0" class="move-selection">
    <span class="count">{{ pickCount() === 1 ? t('pick.countOne') : t('pick.count', { n: pickCount() }) }}</span>
    <button type="button" class="small" @click="clearPicks">{{ t('chars.unselectAll') }}</button>
  </div>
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
