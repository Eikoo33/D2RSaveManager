<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { config, saveSettings, settingsChanged } from '../config'
import { t } from '../i18n'
import { refreshStatus, toast, toastError } from '../store'

// Settings window of the Scans tab: the automatic scan and the continuous scan.

const scanInterval = ref(10)
const liveSeconds = ref(2)
const savingScans = ref(false)

/** settings as the form sends them; an empty field is 0 */
const typed = computed(() => ({
  scanIntervalMinutes: Number(scanInterval.value) || 0,
  liveScanSeconds: Number(liveSeconds.value) || 0,
}))
/** the same settings when the form was filled, null until then */
const received = ref<typeof typed.value | null>(null)
/** the form holds changes that are not saved */
const modified = computed(() => !!received.value && JSON.stringify(typed.value) !== JSON.stringify(received.value))

/** form filled from the kept configuration, if there is one */
function fill() {
  if (!config.settings) return
  scanInterval.value = config.settings.scanIntervalMinutes
  liveSeconds.value = config.settings.liveScanSeconds
  received.value = typed.value
}
/**
 * Form filled when the configuration is read, then each time the scan settings change in it: an entry in progress stays
 * when other settings are saved (Settings window, mode switch) or read again.
 */
watch([() => config.settings?.scanIntervalMinutes, () => config.settings?.liveScanSeconds], fill, { immediate: true })

async function saveScans() {
  savingScans.value = true
  try {
    await saveSettings(typed.value)
    // the kept configuration is now the answer: the form takes its values, even if they are those of before
    fill()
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
</script>

<template>
  <section class="settings window">
    <h2 class="window-title">{{ t('backup.tab.settings') }}</h2>
    <div class="window-body">
      <form id="scan-settings-form" class="form" @submit.prevent="saveScans">
        <label class="form-field">
          <span class="field-label">{{ t('scans.interval') }}</span>
          <span class="line">
            <input v-model.number="scanInterval" type="number" min="0" max="1440" step="1" class="num" />
            <span>{{ t('settings.minutesUnit') }}</span>
          </span>
          <small class="field-hint">{{ t('scans.intervalHint') }}</small>
        </label>
        <label class="form-field">
          <span class="field-label">{{ t('scans.live') }}</span>
          <span class="line">
            <input v-model.number="liveSeconds" type="number" min="0" max="3600" step="1" class="num" />
            <span>{{ t('scans.seconds') }}</span>
          </span>
          <small class="field-hint">{{ t('scans.liveHint') }}</small>
        </label>
      </form>
    </div>
    <div class="window-foot">
      <span v-if="modified" class="unsaved">{{ t('backup.unsaved') }}</span>
      <!-- outside the form, which scrolls: the button names it -->
      <button type="submit" form="scan-settings-form" class="primary" :disabled="!modified || savingScans">
        {{ t('settings.save') }}
      </button>
    </div>
  </section>
</template>

<style scoped>
.window-body {
  padding: 0 16px;
}
.form {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 16px 0 18px;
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
