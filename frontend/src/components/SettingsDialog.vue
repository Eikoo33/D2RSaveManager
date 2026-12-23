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
/** tab shown: General when the window opens */
type Tab = 'general' | 'log' | 'data'
const TABS: Tab[] = ['general', 'log', 'data']
const tab = ref<Tab>('general')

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
  <!-- same size on every tab: the window does not change from one tab to another -->
  <PopWindow :title="t('settings.title')" :width="1000" tall @close="emit('close')">
    <template #head>
      <!-- tab bar: shared style of style.css (.subtabs) -->
      <div class="subtabs" role="tablist">
        <button
          v-for="k in TABS"
          :key="k"
          type="button"
          role="tab"
          :aria-selected="tab === k"
          @click="tab = k"
        >
          {{ t(`settings.tab.${k}`) }}
        </button>
      </div>
    </template>
    <div role="tabpanel">
      <form v-if="tab === 'general'" id="settings-form" class="columns" @submit.prevent="save">
        <div>
          <section class="group">
            <h4 class="group-title">{{ t('settings.group.saves') }}</h4>
            <label class="form-field">
              <span class="field-label">{{ t('settings.savesDir') }}</span>
              <input v-model="savesDir" type="text" spellcheck="false" />
              <span class="field-hint">
                Windows: <code>C:\Users\&lt;{{ t('settings.you') }}&gt;\Saved Games\Diablo II Resurrected</code>
              </span>
            </label>
          </section>
          <section class="group">
            <h4 class="group-title">{{ t('settings.group.languages') }}</h4>
            <div class="pair">
              <label class="form-field">
                <span class="field-label">{{ t('settings.language') }}</span>
                <select v-model="language">
                  <option v-for="(l, code) in LANGUAGES" :key="code" :value="code">{{ l.name }}</option>
                </select>
              </label>
              <label class="form-field">
                <span class="field-label">{{ t('settings.itemLanguage') }}</span>
                <select v-model="itemLanguage">
                  <option v-for="(l, code) in LANGUAGES" :key="code" :value="code">{{ l.name }}</option>
                </select>
              </label>
            </div>
            <span class="field-hint">{{ t('settings.itemLanguageHint') }}</span>
          </section>
          <section class="group">
            <h4 class="group-title">{{ t('settings.group.characters') }}</h4>
            <label class="form-field">
              <span class="field-label">{{ t('settings.muleRegex') }}</span>
              <input
                v-model="muleRegex"
                type="text"
                spellcheck="false"
                placeholder="^(Mule|Toto)"
                :class="{ invalid: muleError }"
              />
              <span v-if="muleError" class="error-text">{{ t('settings.muleInvalid', { error: muleError }) }}</span>
              <span v-else class="field-hint">{{ t('settings.muleHint') }}</span>
            </label>
            <div class="form-field">
              <label class="check">
                <input v-model="showMiscItems" type="checkbox" />
                <span>{{ t('settings.showMiscItems') }}</span>
              </label>
              <span class="field-hint">{{ t('settings.showMiscItemsHint') }}</span>
            </div>
          </section>
        </div>
        <div>
          <section class="group">
            <h4 class="group-title">{{ t('settings.group.gameMode') }}</h4>
            <div class="form-field">
              <label class="check">
                <input v-model="gameModeLocked" class="lock" type="checkbox" />
                <span>{{ t('settings.gameModeLocked') }}</span>
              </label>
              <span class="field-hint">{{ t('settings.gameModeLockedHint') }}</span>
            </div>
          </section>
          <section class="group">
            <h4 class="group-title">{{ t('settings.group.collection') }}</h4>
            <div class="form-field">
              <label class="check">
                <input v-model="datedCollections" class="dated" type="checkbox" />
                <span>{{ t('settings.datedCollections') }}</span>
              </label>
              <span class="field-hint">{{ t('settings.datedCollectionsHint') }}</span>
            </div>
          </section>
          <section class="group">
            <h4 class="group-title">{{ t('settings.group.log') }}</h4>
            <label class="form-field">
              <span class="field-label">{{ t('settings.logLevel') }}</span>
              <select v-model="logLevel" class="level">
                <option v-for="l in LOG_LEVELS" :key="l" :value="l">{{ t(`log.level.${l}`) }}</option>
              </select>
              <span class="field-hint">{{ t('settings.logLevelHint') }}</span>
            </label>
          </section>
          <p class="scan-note">{{ t('settings.scanMoved') }}</p>
        </div>
      </form>
      <LogPanel v-else-if="tab === 'log'" />
      <DataPanel v-else />
    </div>
    <template #foot>
      <template v-if="tab === 'general'">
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
.subtabs {
  margin: 8px 18px 0;
}
/* general settings: titled groups on two columns, all of them in view in a page of 1440 x 900 */
.columns {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0 32px;
}
.group {
  display: grid;
  gap: 14px;
  margin-bottom: 18px;
}
.group-title {
  margin: 0;
  padding-bottom: 4px;
  border-bottom: 1px solid var(--border);
  font-size: 13px;
  letter-spacing: 0.1em;
  color: var(--gold);
}
/* two short lists side by side */
.pair {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0 16px;
}
/* a list of short choices does not stretch over the whole column */
.level {
  justify-self: start;
  min-width: 220px;
}
.check {
  display: flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
}
.check input {
  accent-color: var(--gold);
  width: 15px;
  height: 15px;
}
.scan-note {
  margin: 0;
  padding: 8px 10px;
  border: 1px solid var(--border);
  font-size: 13px;
  color: var(--muted);
}
code {
  font-size: 12px;
  color: var(--text);
}
.invalid {
  border-color: var(--red);
}
</style>
