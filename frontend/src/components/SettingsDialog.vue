<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { LOG_LEVELS, type LogLevel, type Settings } from '../api'
import DataPanel from './DataPanel.vue'
import LogPanel from './LogPanel.vue'
import PopWindow from './PopWindow.vue'
import { changed, refreshStatus, toast, toastError } from '../store'
import { config, saveSettings } from '../config'
import { confirmDialog } from '../dialogs'
import { itemLang, LANGUAGES, lang, t, type Lang } from '../i18n'

const emit = defineEmits<{ close: [] }>()
const savesDir = ref('')
const language = ref<Lang>(lang.value)
const itemLanguage = ref<Lang>(itemLang.value)
const muleRegex = ref('^(Mule|Toto)')
const showMiscItems = ref(false)
const datedCollections = ref(true)
const logLevel = ref<LogLevel>('info')
const gameModeLocked = ref(false)
/** syntax error of the pattern, also checked in the browser, where it is applied */
const muleError = computed(() => {
  try {
    new RegExp(muleRegex.value.trim(), 'i')
    return ''
  } catch (e) {
    // an invalid pattern always throws a SyntaxError
    return (e as SyntaxError).message
  }
})
const saving = ref(false)
/** tab shown: Settings when the window opens */
type Tab = 'settings' | 'log' | 'data'
const TABS: Tab[] = ['settings', 'log', 'data']
const tab = ref<Tab>('settings')

/** form filled from the kept configuration; until it is read, the form starts from the default values */
function fill(s: Settings | null) {
  if (!s) return
  savesDir.value = s.savesDir
  language.value = s.language
  itemLanguage.value = s.itemLanguage
  muleRegex.value = s.muleRegex
  showMiscItems.value = s.showMiscItems
  datedCollections.value = s.datedCollections
  logLevel.value = s.logLevel
  gameModeLocked.value = s.gameModeLocked
}
watch(() => config.settings, fill, { immediate: true })

async function save() {
  if (muleError.value) {
    toastError(new Error(t('settings.muleInvalid', { error: muleError.value })))
    return
  }
  // turning them off pauses the dated collection in progress: what is found meanwhile will never count
  if (config.settings?.datedCollections && !datedCollections.value) {
    const ok = await confirmDialog(
      t('settings.datedCollectionsOffTitle'),
      t('settings.datedCollectionsOffText'),
      t('settings.datedCollectionsOff'),
    )
    if (!ok) return
  }
  saving.value = true
  try {
    await saveSettings({
      savesDir: savesDir.value,
      language: language.value,
      itemLanguage: itemLanguage.value,
      muleRegex: muleRegex.value.trim(),
      showMiscItems: showMiscItems.value,
      datedCollections: datedCollections.value,
      logLevel: logLevel.value,
      // the mode itself (gameKind, hardcore) is chosen in the header: never sent from here
      gameModeLocked: gameModeLocked.value,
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
  <!-- same width on every tab: the table of the Log needs it, the window does not change from one tab to another -->
  <PopWindow :title="t('settings.title')" :width="1000" :role="null" top @close="emit('close')">
    <template #head>
      <!-- tab bar: shared style of style.css (.subtabs) -->
      <div class="subtabs" role="tablist">
        <button
          v-for="k in TABS"
          :key="k"
          type="button"
          role="tab"
          :class="{ on: tab === k }"
          :aria-selected="tab === k"
          @click="tab = k"
        >
          {{ t(`settings.tab.${k}`) }}
        </button>
      </div>
    </template>
    <div role="tabpanel">
      <form v-if="tab === 'settings'" id="settings-form" class="pane" @submit.prevent="save">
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
            <option v-for="(l, code) in LANGUAGES" :key="code" :value="code">{{ l.name }}</option>
          </select>
        </label>
        <label>
          <span>{{ t('settings.itemLanguage') }}</span>
          <select v-model="itemLanguage">
            <option v-for="(l, code) in LANGUAGES" :key="code" :value="code">{{ l.name }}</option>
          </select>
          <small class="faint">{{ t('settings.itemLanguageHint') }}</small>
        </label>
        <small class="faint">{{ t('settings.scanMoved') }}</small>
        <label>
          <span>{{ t('settings.muleRegex') }}</span>
          <input
            v-model="muleRegex"
            type="text"
            spellcheck="false"
            placeholder="^(Mule|Toto)"
            :class="{ invalid: muleError }"
          />
          <small v-if="muleError" class="error-text">{{ t('settings.muleInvalid', { error: muleError }) }}</small>
          <small v-else class="faint">{{ t('settings.muleHint') }}</small>
        </label>
        <div class="field">
          <label class="check">
            <input v-model="showMiscItems" type="checkbox" />
            <span>{{ t('settings.showMiscItems') }}</span>
          </label>
          <small class="faint">{{ t('settings.showMiscItemsHint') }}</small>
        </div>
        <div class="field">
          <label class="check">
            <input v-model="gameModeLocked" class="lock" type="checkbox" />
            <span>{{ t('settings.gameModeLocked') }}</span>
          </label>
          <small class="faint">{{ t('settings.gameModeLockedHint') }}</small>
        </div>
        <div class="field">
          <label class="check">
            <input v-model="datedCollections" class="dated" type="checkbox" />
            <span>{{ t('settings.datedCollections') }}</span>
          </label>
          <small class="faint">{{ t('settings.datedCollectionsHint') }}</small>
        </div>
        <label>
          <span>{{ t('settings.logLevel') }}</span>
          <select v-model="logLevel">
            <option v-for="l in LOG_LEVELS" :key="l" :value="l">{{ t(`log.level.${l}`) }}</option>
          </select>
          <small class="faint">{{ t('settings.logLevelHint') }}</small>
        </label>
      </form>
      <div v-else class="pane">
        <LogPanel v-if="tab === 'log'" />
        <DataPanel v-else />
      </div>
    </div>
    <template #foot>
      <template v-if="tab === 'settings'">
        <button type="button" @click="emit('close')">{{ t('cancel') }}</button>
        <!-- outside the form, which scrolls: the button names it -->
        <button type="submit" form="settings-form" class="primary" :disabled="saving">
          {{ t('settings.save') }}
        </button>
      </template>
      <button v-else type="button" @click="emit('close')">{{ t('close') }}</button>
    </template>
  </PopWindow>
</template>

<style scoped>
.pane {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.subtabs {
  margin: 8px 18px 0;
}
label {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
label > span {
  color: var(--muted);
}
/* a list of short choices does not stretch over the full width; the text fields (paths, expression) keep it */
label > select {
  align-self: flex-start;
  min-width: 220px;
}
.field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.check {
  flex-direction: row;
  align-items: center;
  gap: 8px;
  cursor: pointer;
}
.check input {
  accent-color: var(--gold);
  width: 15px;
  height: 15px;
}
code {
  font-size: 11.5px;
}
.invalid {
  border-color: var(--red);
}
</style>
