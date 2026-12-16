<script setup lang="ts">
import { computed } from 'vue'
import type { ItemRecord } from '../api'
import { t } from '../i18n'
import { BUFFER_ICON, bufferEntryOf, toggleBuffer } from '../moveBuffer'
import { isPickable } from '../selection'

/**
 * Bouton du tampon sur la ligne d'un objet : le met dans le tampon, ou l'en retire s'il y est (cyan). Seulement pour
 * un objet que le tampon accepte : les mêmes emplacements que la case de sélection, et jamais un objet compact (rune,
 * gemme, potion…), qui ne quitte pas son fichier. Le clic ne sélectionne pas la ligne.
 * Bouton icône encadré (`small`), exception à la règle des boutons icônes `ghost`.
 */
const props = defineProps<{ item: ItemRecord }>()

/** l'objet est dans le tampon */
const inBuffer = computed(() => !!bufferEntryOf(props.item.id))
const label = computed(() => (inBuffer.value ? t('buffer.remove') : t('buffer.put')))
</script>

<template>
  <button
    v-if="isPickable(item) && !item.compact"
    type="button"
    class="small buffer-toggle"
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
/* encadré comme un bouton (fond et bordure de style.css) : 18 px d'icône + 4 px de marge + bordure = 28 px */
.buffer-toggle {
  flex: none;
  display: grid;
  place-items: center;
  padding: 4px 6px;
  color: var(--muted);
}
.buffer-toggle:hover:not(:disabled) {
  color: var(--text);
}
.buffer-toggle.on,
.buffer-toggle.on:hover:not(:disabled) {
  color: var(--buffer);
  border-color: var(--buffer);
}
svg {
  width: 18px;
  height: 18px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
