<script setup lang="ts">
import { t } from '../i18n'

/**
 * Marque d'un objet dont l'identifiant du jeu est en double (`ItemRecord.duplicateId`, `BufferedItem.duplicateId`) :
 * un petit « ⧉ » orange, son explication en infobulle. Le parent ne la place que sur un tel objet.
 */
</script>

<template>
  <span class="duplicate-mark" role="img" :title="t('badge.duplicateId')" :aria-label="t('badge.duplicateId')">⧉</span>
</template>

<style scoped>
.duplicate-mark {
  color: var(--duplicate);
  font-size: 12px;
  line-height: 1;
  vertical-align: middle;
}
</style>
