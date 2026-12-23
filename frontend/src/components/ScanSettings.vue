<script setup lang="ts">
import { ref, watch } from 'vue'
import { config, saveSettings, settingsChanged } from '../config'
import { t } from '../i18n'
import { scanNow as scanSaves } from '../scans'
import { refreshStatus, toast, toastError } from '../store'

// Form of the Scans tab: settings of the automatic scan and of the continuous scan, and the immediate scan.

const scanInterval = ref(10)
const liveSeconds = ref(2)
const savingScans = ref(false)
const scanning = ref(false)

/** form filled from the kept configuration, if there is one */
function fill() {
  if (!config.settings) return
  scanInterval.value = config.settings.scanIntervalMinutes
  liveSeconds.value = config.settings.liveScanSeconds
}
/**
 * Form filled when the configuration is read, then each time the scan settings change in it: an entry in progress stays
 * when other settings are saved (Settings window, mode switch) or read again.
 */
watch([() => config.settings?.scanIntervalMinutes, () => config.settings?.liveScanSeconds], fill, { immediate: true })

async function saveScans() {
  savingScans.value = true
  try {
    const s = await saveSettings({
      scanIntervalMinutes: Number(scanInterval.value) || 0,
      liveScanSeconds: Number(liveSeconds.value) || 0,
    })
    scanInterval.value = s.scanIntervalMinutes
    liveSeconds.value = s.liveScanSeconds
    await refreshStatus()
    toast(t('scans.saved'))
  } catch (e) {
    // settings modified elsewhere: the form takes the settings read again, even if those of the scan did not change
    if (settingsChanged(e)) fill()
    toastError(e)
  } finally {
    savingScans.value = false
  }
}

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
  <form class="form" @submit.prevent="saveScans">
    <div class="line">
      <span>{{ t('scans.interval') }}</span>
      <input v-model.number="scanInterval" type="number" min="0" max="1440" step="1" class="num" />
      <span>{{ t('settings.minutesUnit') }}</span>
      <small class="faint">{{ t('scans.intervalHint') }}</small>
    </div>
    <div class="line">
      <span>{{ t('scans.live') }}</span>
      <input v-model.number="liveSeconds" type="number" min="0" max="3600" step="1" class="num" />
      <span>{{ t('scans.seconds') }}</span>
      <small class="faint">{{ t('scans.liveHint') }}</small>
    </div>
    <div class="actions">
      <button type="button" :disabled="scanning" @click="scanNow">
        {{ t('scans.runNow') }}
      </button>
      <button type="submit" class="primary" :disabled="savingScans">
        {{ t('settings.save') }}
      </button>
    </div>
  </form>
</template>

<style scoped>
.form {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 16px 0 18px;
  border-bottom: 1px solid var(--border);
}
.line {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}
.line small {
  margin-left: 6px;
}
.num {
  width: 80px;
}
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
</style>
