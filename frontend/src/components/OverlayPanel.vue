<script setup lang="ts">
import { t } from '../i18n'
import { sendToShell } from '../overlayShell'
import OverlayButton from './OverlayButton.vue'
import OverlaySurface from './OverlaySurface.vue'

/** Open overlay: the search of an item. */
</script>

<template>
  <OverlaySurface kind="panel" :title="t('items.searchLabel')">
    <template #tools>
      <OverlayButton icon="settings" :label="t('settings')" @click="sendToShell({ type: 'openSettings' })" />
      <OverlayButton icon="fold" :label="t('overlay.fold')" @click="sendToShell({ type: 'fold' })" />
    </template>
  </OverlaySurface>
</template>
