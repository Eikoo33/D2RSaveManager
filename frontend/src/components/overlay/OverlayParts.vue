<script setup lang="ts" generic="Part extends string">
import type { Component } from 'vue'
import { type Key, t } from '../../i18n'

/** View of the panel of the overlay made of several parts: one button per part, then the part chosen. */
defineProps<{ parts: { id: Part; label: Key; component: Component }[]; label: string }>()
const shown = defineModel<Part>({ required: true })
</script>

<template>
  <div>
    <div class="parts" role="group" :aria-label="label">
      <button
        v-for="part in parts"
        :key="part.id"
        type="button"
        class="chip"
        :aria-pressed="part.id === shown"
        @click="shown = part.id"
      >
        {{ t(part.label) }}
      </button>
    </div>
    <component :is="parts.find(({ id }) => id === shown)!.component" />
  </div>
</template>

<style scoped src="./overlayChip.css"></style>
<style scoped>
.parts {
  flex: none;
  display: flex;
  gap: 6px;
  margin-bottom: 8px;
}
</style>
