<script setup lang="ts">
import type { DescribedItem } from '../api'
import { t } from '../i18n'

/** Taille de l'objet dans l'inventaire, affichée sous sa fiche. */
defineProps<{ item: DescribedItem }>()
</script>

<template>
  <div v-if="item.invWidth && item.invHeight" class="item-size">
    <span class="muted">{{ t('items.sizeLabel') }}</span>
    {{ t('items.sizeValue', { w: item.invWidth, h: item.invHeight }) }}
  </div>
</template>

<style scoped>
.item-size {
  margin-top: 8px;
  font-size: 13px;
}
</style>
