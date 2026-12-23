<script setup lang="ts">
import { computed, ref } from 'vue'
import { instantMs } from '../api'
import { formatDate, t, tCount } from '../i18n'
import { contentRead, scanNow as scanSaves, scans, triggerLabel } from '../scans'
import { store, toast, toastError } from '../store'

// Head of the main window of the Scans tab: the last scan with its result, the next one, the immediate scan, and what a
// scan does.

/** date and trigger of the last scan: from the history, like its result, or from the status until it is read */
const last = computed(() => {
  const run = scans.last
  if (run) return { at: instantMs(run.startedAt), trigger: run.triggerType }
  const s = store.status
  return s && { at: s.scannedAt, trigger: s.lastScanTrigger }
})

const next = computed(() => {
  const s = store.status
  if (!s) return ''
  if (s.liveScan) return t('scan.live')
  return s.nextScanAt ? t('scan.next', { date: formatDate(s.nextScanAt) }) : t('scan.off')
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
    <div class="scan" :class="{ error: scans.last?.errorCount }">
      <div class="state">
        <p v-if="last" class="last">
          {{ t('scan.last', { date: formatDate(last.at) }) }}
          <span v-if="last.trigger" class="badge trigger-badge" :class="last.trigger.toLowerCase()">{{
            triggerLabel(last.trigger)
          }}</span>
        </p>
        <p v-if="scans.last" class="outcome">
          <template v-if="scans.last.errorCount"
            ><span class="error-text">{{
              tCount('scans.errors', scans.last.errorCount, { n: scans.last.errorCount })
            }}</span>
            · </template
          >{{ contentRead(scans.last) }}
        </p>
        <p v-if="next" class="next">{{ next }}</p>
      </div>
      <div class="action">
        <button type="button" class="scan-now primary" :disabled="scanning" @click="scanNow">
          {{ t('scans.runNow') }}
        </button>
        <p class="field-hint">{{ t('scans.runNowHint') }}</p>
      </div>
    </div>
    <p class="intro muted">{{ t('scans.intro') }}</p>
  </header>
</template>

<style scoped>
/* above the list of the scans, which scrolls: it stays visible */
.card-head {
  flex: none;
  padding: 14px 16px 0;
}
.scan {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 24px;
  padding: 12px 16px;
  background: var(--panel-2);
  border: 1px solid var(--border);
}
/* the last scan left files unread: the red bar of a history row, and a red frame */
.scan.error {
  border-color: var(--game-red);
  box-shadow: inset 2px 0 0 var(--game-red);
}
.state {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}
.state > p {
  margin: 0;
}
.last {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 12px;
  font-size: 18px;
  font-weight: 600;
  color: var(--gold-pale);
}
.last .badge {
  font-weight: normal;
}
.outcome {
  font-size: 14.5px;
}
.next {
  font-size: 13px;
  color: var(--muted);
}
.action {
  flex: none;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
}
.intro {
  margin: 10px 2px 0;
  font-size: 13px;
}
/* narrow page: less room for the block, more for the list */
@container settings-page (width <= 1300px) {
  .scan {
    gap: 16px;
    padding: 10px 14px;
  }
  .last {
    font-size: 16px;
  }
  .outcome {
    font-size: 14px;
  }
}
</style>
