<script setup lang="ts">
import { t } from '../i18n'
import { sendToShell } from '../overlayShell'
import OverlayButton from './OverlayButton.vue'
import OverlaySurface from './OverlaySurface.vue'

/** Settings of the overlay, in the place of the search. */
</script>

<template>
  <OverlaySurface kind="panel" :title="t('settings')">
    <template #tools>
      <OverlayButton icon="search" :label="t('items.searchLabel')" @click="sendToShell({ type: 'openSearch' })" />
      <OverlayButton icon="fold" :label="t('overlay.fold')" @click="sendToShell({ type: 'fold' })" />
    </template>
  </OverlaySurface>
</template>
