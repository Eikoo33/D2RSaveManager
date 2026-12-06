<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { api } from '../api'
import { changed, refreshStatus, toast, toastError } from '../store'
import { lang, t } from '../i18n'

const emit = defineEmits<{ close: [] }>()
const savesDir = ref('')
const language = ref<'fr' | 'en'>(lang.value)
const scanInterval = ref(10)
const saving = ref(false)

onMounted(async () => {
  try {
    const s = await api.settings()
    savesDir.value = s.savesDir
    language.value = s.language
    scanInterval.value = s.scanIntervalMinutes
  } catch (e) {
    toastError(e)
  }
})

async function save() {
  saving.value = true
  try {
    await api.saveSettings({
      savesDir: savesDir.value,
      language: language.value,
      scanIntervalMinutes: Number(scanInterval.value) || 0,
    })
    await refreshStatus()
    toast(t('settings.saved'))
    changed()
    emit('close')
  } catch (e) {
    toastError(e)
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <div class="backdrop" @mousedown.self="emit('close')" @keydown.esc="emit('close')">
    <form class="dialog" @submit.prevent="save">
      <h3>{{ t('settings.title') }}</h3>
      <label>
        <span>{{ t('settings.savesDir') }}</span>
        <input v-model="savesDir" type="text" spellcheck="false" />
        <small class="faint">
          Windows: <code>C:\Users\&lt;{{ t('settings.you') }}&gt;\Saved Games\Diablo II Resurrected</code> — WSL:
          <code>/mnt/c/Users/&lt;{{ t('settings.you') }}&gt;/Saved Games/Diablo II Resurrected</code>
        </small>
      </label>
      <label>
        <span>{{ t('settings.language') }}</span>
        <select v-model="language">
          <option value="en">English</option>
          <option value="fr">Français</option>
        </select>
      </label>
      <label>
        <span>{{ t('settings.scanInterval') }}</span>
        <span class="inline">
          {{ t('settings.scanEvery') }}
          <input v-model.number="scanInterval" type="number" min="0" max="1440" step="1" class="minutes" />
          {{ t('settings.minutes') }}
        </span>
        <small class="faint">{{ t('settings.scanHint') }}</small>
      </label>
      <div class="actions">
        <button type="button" class="ghost" @click="emit('close')">{{ t('cancel') }}</button>
        <button type="submit" class="primary" :disabled="saving">{{ t('settings.save') }}</button>
      </div>
    </form>
  </div>
</template>

<style scoped>
.backdrop {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.6);
  display: grid;
  place-items: center;
  z-index: 90;
}
.dialog {
  width: min(620px, calc(100vw - 32px));
  background: var(--panel-2);
  border: 1px solid var(--border-strong);
  border-radius: 10px;
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 16px;
  box-shadow: var(--shadow);
}
label {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
label > span {
  color: var(--muted);
}
code {
  font-size: 11.5px;
}
.inline {
  display: flex;
  align-items: center;
  gap: 8px;
  color: var(--text);
}
.minutes {
  width: 90px;
}
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
</style>
