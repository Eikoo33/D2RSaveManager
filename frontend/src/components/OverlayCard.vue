<script setup lang="ts">
import { t } from '../i18n'
import { sendToShell } from '../overlayShell'
import CardTools from './CardTools.vue'
import OverlaySurface from './OverlaySurface.vue'

/** Card of an item, in its own window beside the panel. */
defineProps<{ itemId: string }>()
</script>

<template>
  <OverlaySurface kind="card" :title="t('itemCard.label')" :data-item="itemId">
    <template #tools>
      <CardTools closable @close="sendToShell({ type: 'closeCard' })" />
    </template>
  </OverlaySurface>
</template>
