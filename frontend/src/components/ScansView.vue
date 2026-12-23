<script setup lang="ts">
import { watch } from 'vue'
import ScanHistory from './ScanHistory.vue'
import ScanSettings from './ScanSettings.vue'
import ScanState from './ScanState.vue'
import { usePolling } from '../polling'
import { store, toastError } from '../store'
import { readOwners, readScans, refreshScans } from '../scans'
import { t } from '../i18n'

// Scans tab: one page of two windows. The state of the scan and its history on the left, the settings on the right. The
// tab reads the history and the owners it can open (scans.ts).

async function load() {
  try {
    await readScans()
  } catch (e) {
    toastError(e)
  }
}

usePolling(load, refreshScans)

// two whole lists: read on opening and when the saves or the game mode change, not at each refresh
watch(() => store.revision, readOwners, { immediate: true })
</script>

<template>
  <div class="scans-view">
    <div class="settings-page">
      <div class="settings-grid">
        <section class="card window">
          <h2 class="window-title">{{ t('scans.title') }}</h2>
          <ScanState />
          <ScanHistory />
        </section>
        <ScanSettings />
      </div>
    </div>
  </div>
</template>

<style scoped>
.scans-view {
  --side-width: 300px;
  --side-width-narrow: 264px;
  height: 100%;
}
.window-body {
  padding: 14px 16px 18px;
}
</style>
