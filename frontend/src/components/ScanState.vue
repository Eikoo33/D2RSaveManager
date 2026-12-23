<script setup lang="ts">
import { computed } from 'vue'
import { formatDate, t } from '../i18n'
import { store } from '../store'

// State block of the Scans tab: what a scan does, the last and the next scans.

const scanStatus = computed(() => {
  const s = store.status
  if (!s) return []
  return [
    t('scan.last', { date: formatDate(s.scannedAt) }),
    s.liveScan ? t('scan.live') : s.nextScanAt ? t('scan.next', { date: formatDate(s.nextScanAt) }) : t('scan.off'),
  ]
})
</script>

<template>
  <header class="card-head">
    <p class="intro muted">{{ t('scans.intro') }}</p>
    <div class="state">
      <span v-for="line in scanStatus" :key="line" class="state-line">{{ line }}</span>
    </div>
  </header>
</template>

<style scoped>
.card-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 24px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--border);
}
.intro {
  margin: 0;
  max-width: 720px;
  font-size: 13px;
}
.state {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 2px;
  font-size: 12.5px;
  color: var(--muted);
  text-align: right;
  flex-shrink: 0;
  max-width: 380px;
}
</style>
