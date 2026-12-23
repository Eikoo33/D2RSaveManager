<script setup lang="ts">
import { computed, ref } from 'vue'
import { formatDate, t } from '../i18n'
import { scanNow as scanSaves } from '../scans'
import { store, toast, toastError } from '../store'

// Head of the main window of the Scans tab: the last and the next scans, the immediate scan, and what a scan does.

const scanStatus = computed(() => {
  const s = store.status
  if (!s) return []
  return [
    t('scan.last', { date: formatDate(s.scannedAt) }),
    s.liveScan ? t('scan.live') : s.nextScanAt ? t('scan.next', { date: formatDate(s.nextScanAt) }) : t('scan.off'),
  ]
})

/** immediate scan asked here, whose answer is awaited */
const scanning = ref(false)

async function scanNow() {
  scanning.value = true
  try {
    await scanSaves()
    toast(t('rescan.done'), 'info', 2000)
  } catch (e) {
    toastError(e)
  } finally {
    scanning.value = false
  }
}
</script>

<template>
  <header class="card-head">
    <div class="scan">
      <div class="state">
        <span v-for="line in scanStatus" :key="line" class="state-line">{{ line }}</span>
      </div>
      <button type="button" class="scan-now" :disabled="scanning" @click="scanNow">{{ t('scans.runNow') }}</button>
    </div>
    <p class="intro muted">{{ t('scans.intro') }}</p>
  </header>
</template>

<style scoped>
/* above the list of the scans, which scrolls: it stays visible */
.card-head {
  flex: none;
  padding: 12px 16px 0;
}
.scan {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 24px;
}
.scan-now {
  flex: none;
}
.intro {
  margin: 10px 0 0;
  font-size: 13px;
}
.state {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  font-size: 12.5px;
  color: var(--muted);
}
</style>
