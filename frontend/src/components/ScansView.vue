<script setup lang="ts">
import ScanHistory from './ScanHistory.vue'
import ScanSettings from './ScanSettings.vue'
import ScanState from './ScanState.vue'
import { usePolling } from '../polling'
import { toastError } from '../store'
import { refreshScans, scans } from '../scans'
import { t } from '../i18n'

// Scans tab: one window with the state of the scan, its settings and its history. The tab reads the history for all of
// them (scans.ts).

async function load() {
  try {
    await scans.runs.load()
  } catch (e) {
    toastError(e)
  }
}

usePolling(load, refreshScans)
</script>

<template>
  <div class="scans-view">
    <div class="window-page">
      <!-- ============================================================ scans -->
      <section class="card window">
        <h2 class="window-title">{{ t('scans.title') }}</h2>
        <div class="window-body">
          <ScanState />
          <ScanSettings />
          <ScanHistory />
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.scans-view {
  height: 100%;
}
.window-body {
  padding: 14px 16px 18px;
}
</style>
