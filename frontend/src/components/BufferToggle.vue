<script setup lang="ts">
import { computed } from 'vue'
import type { ItemRecord } from '../api'
import { t } from '../i18n'
import { BUFFER_ICON, bufferEntryOf, toggleBuffer } from '../moveBuffer'
import { isPickable } from '../selection'

/**
 * Bouton du tampon sur la ligne d'un objet : le met dans le tampon, ou l'en retire s'il y est (cyan). Seulement pour
 * un objet que le tampon accepte (les mêmes emplacements que la case de sélection). Le clic ne sélectionne pas la ligne.
 */
const props = defineProps<{ item: ItemRecord }>()

/** l'objet est dans le tampon */
const inBuffer = computed(() => !!bufferEntryOf(props.item.id))
const label = computed(() => (inBuffer.value ? t('buffer.remove') : t('buffer.put')))
</script>

<template>
  <button
    v-if="isPickable(item)"
    type="button"
    class="ghost buffer-toggle"
    :class="{ on: inBuffer }"
    :title="label"
    :aria-label="label"
    :aria-pressed="inBuffer"
    @click.stop="toggleBuffer(item)"
  >
    <svg viewBox="0 0 24 24" aria-hidden="true"><path v-for="d in BUFFER_ICON" :key="d" :d="d" /></svg>
  </button>
</template>

<style scoped>
.buffer-toggle {
  flex: none;
  display: grid;
  place-items: center;
  padding: 3px;
  color: var(--faint);
}
.buffer-toggle:hover {
  color: var(--text);
}
.buffer-toggle.on {
  color: var(--buffer);
}
svg {
  width: 16px;
  height: 16px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
