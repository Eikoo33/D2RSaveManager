<script setup lang="ts">
import { computed } from 'vue'
import { t } from '../i18n'
import { BUFFER_ICON, bufferEntryOf } from '../moveBuffer'

/**
 * Marque d'un objet du tampon : un petit pictogramme cyan, « Dans le tampon » en infobulle. Pour des exemplaires
 * regroupés (une liste d'ids), elle compte ceux qui sont dans le tampon (×N) ; rien si aucun n'y est.
 */
const props = defineProps<{ itemId: string | string[] }>()

const count = computed(() => [props.itemId].flat().filter((id) => bufferEntryOf(id)).length)
</script>

<template>
  <span v-if="count" class="buffer-mark" role="img" :title="t('buffer.in')" :aria-label="t('buffer.in')">
    <svg viewBox="0 0 24 24" aria-hidden="true"><path v-for="d in BUFFER_ICON" :key="d" :d="d" /></svg>
    <template v-if="Array.isArray(itemId)">×{{ count }}</template>
  </span>
</template>

<style scoped>
.buffer-mark {
  display: inline-flex;
  align-items: center;
  gap: 1px;
  color: var(--buffer);
  font-size: 11px;
  vertical-align: middle;
}
svg {
  width: 13px;
  height: 13px;
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
