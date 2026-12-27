<script setup lang="ts">
import { computed, nextTick, ref, useId, watch } from 'vue'
import { LOG_LEVELS, type Settings } from '../../api'
import DataPanel from './DataPanel.vue'
import LogPanel from './LogPanel.vue'
import PopWindow from '../common/PopWindow.vue'
import SlottedText from '../common/SlottedText.vue'
import { changed, refreshStatus, toast, toastError } from '../../store'
import { config, saveSettings } from '../../config'
import { confirmDialog } from '../../dialogs'
import { itemLang, LANGUAGES, lang, t, tCount } from '../../i18n'

/** `openTab`: a tab of the application to open under the window, which closes */
const emit = defineEmits<{ close: []; openTab: [tab: 'scans' | 'backup'] }>()
/** settings of the form, in the order of the screen; the label of each one is `settings.<name>` */
const FIELDS = [
  'savesDir',
  'language',
  'itemLanguage',
  'muleRegex',
  'showMiscItems',
  'gameModeLocked',
  'datedCollections',
  'logLevel',
] as const
type Field = (typeof FIELDS)[number]
type Form = Pick<Settings, Field>

/** the settings of the form alone: the game mode (gameKind, hardcore) is chosen in the header, never sent from here */
const formOf = (s: Form) => Object.fromEntries(FIELDS.map((field) => [field, s[field]])) as Form

/** saves folder given at the start of the application: shown, never changed from here */
const imposed = computed(() => !!config.settings?.savesDirImposed)
const imposedId = useId()

/** default values, shown until the configuration is read */
const form = ref<Form>({
  savesDir: '',
  language: lang.value,
  itemLanguage: itemLang.value,
  muleRegex: '^(Mule|Toto)',
  showMiscItems: false,
  datedCollections: true,
  logLevel: 'info',
  gameModeLocked: false,
})
/** settings as the form sends them */
const typed = computed(() => ({ ...form.value, muleRegex: form.value.muleRegex.trim() }))
/** the same settings when the form was filled */
const received = ref(typed.value)
/** settings changed in the form and not saved: never the folder given at the start, even typed before it was known */
const changes = computed(() =>
  FIELDS.filter((field) => typed.value[field] !== received.value[field] && !(field === 'savesDir' && imposed.value)),
)
const isChanged = (field: Field) => changes.value.includes(field)

/** syntax error of the pattern, also checked in the browser, where it is applied */
const muleError = computed(() => {
  try {
    new RegExp(typed.value.muleRegex, 'i')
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

const logLevelField = ref<HTMLSelectElement | null>(null)
/** link of the Log tab: the field that sets the level written, which takes the focus of the link gone */
async function openLogLevel() {
  tab.value = 'general'
  await nextTick()
  logLevelField.value!.focus()
}

/** settings read again while the form was open, some of its fields having another value */
const reread = ref(false)

/** form filled from the kept configuration, then from the next ones: a field changed by the user keeps its value */
function fill(s: Settings | null, before?: Settings | null) {
  if (!s) return
  const next = formOf(s)
  if (before && FIELDS.some((field) => next[field] !== received.value[field])) reread.value = true
  const kept = Object.fromEntries(changes.value.map((field) => [field, form.value[field]]))
  form.value = { ...next, ...kept }
  received.value = next
}
watch(() => config.settings, fill, { immediate: true })

async function save() {
  if (muleError.value) {
    toastError(new Error(t('settings.muleInvalid', { error: muleError.value })))
    return
  }
  // turning them off pauses the dated collection in progress: what is found meanwhile will never count
  if (config.settings?.datedCollections && !typed.value.datedCollections) {
    const ok = await confirmDialog(
      t('settings.datedCollectionsOffTitle'),
      t('settings.datedCollectionsOffText'),
      t('settings.datedCollectionsOff'),
    )
    if (!ok) return
  }
  saving.value = true
  try {
    const { savesDir, ...others } = typed.value
    // a folder given at the start is not a choice of the user: it is not sent
    await saveSettings(imposed.value ? others : { savesDir, ...others })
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

/** names of the changed settings, in the order of the screen */
const changedNames = computed(() => changes.value.map((field) => t(`settings.${field}`)).join(', '))

/** closing of the window, whatever asks for it: a question first when changes would be lost; tells if it closed */
async function requestClose(): Promise<boolean> {
  if (changes.value.length) {
    const ok = await confirmDialog(
      t('settings.closeTitle'),
      t('settings.closeText', { names: changedNames.value }),
      t('settings.closeConfirm'),
    )
    if (!ok) return false
  }
  emit('close')
  return true
}

async function goToTab(target: 'scans' | 'backup') {
  if (await requestClose()) emit('openTab', target)
}
</script>

<template>
  <!-- same size on every tab: the window does not change from one tab to another -->
  <PopWindow :title="t('settings.title')" :width="1000" tall closable @close="requestClose">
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
          <!-- every setting is in the General tab -->
          <span
            v-if="k === 'general' && changes.length"
            class="tab-mark"
            role="img"
            :title="t('backup.unsaved')"
            :aria-label="t('backup.unsaved')"
            >●</span
          >
        </button>
      </div>
    </template>
    <div role="tabpanel" :class="{ fills: tab === 'log' }">
      <!-- kept while another tab is shown: the Save button of the foot submits it from there too -->
      <form v-show="tab === 'general'" id="settings-form" class="columns" @submit.prevent="save">
        <div>
          <section class="group">
            <h4 class="group-title">{{ t('settings.group.saves') }}</h4>
            <div class="form-field">
              <label class="form-field">
                <span class="name">
                  <span class="field-label">{{ t('settings.savesDir') }}</span>
                  <span v-if="isChanged('savesDir')" class="badge changed">{{ t('settings.changed') }}</span>
                </span>
                <input
                  v-model="form.savesDir"
                  type="text"
                  spellcheck="false"
                  :disabled="imposed"
                  :aria-describedby="imposed ? imposedId : undefined"
                />
                <span v-if="!imposed" class="field-hint">
                  Windows: <code>C:\Users\&lt;{{ t('settings.you') }}&gt;\Saved Games\Diablo II Resurrected</code>
                </span>
              </label>
              <!-- outside the label: it describes the field, it is not a part of its name -->
              <span v-if="imposed" :id="imposedId" class="field-hint">{{ t('settings.savesDirImposed') }}</span>
            </div>
          </section>
          <section class="group">
            <h4 class="group-title">{{ t('settings.group.languages') }}</h4>
            <div class="pair">
              <label class="form-field">
                <span class="name">
                  <span class="field-label">{{ t('settings.language') }}</span>
                  <span v-if="isChanged('language')" class="badge changed">{{ t('settings.changed') }}</span>
                </span>
                <select v-model="form.language">
                  <option v-for="(l, code) in LANGUAGES" :key="code" :value="code">{{ l.name }}</option>
                </select>
              </label>
              <label class="form-field">
                <span class="name">
                  <span class="field-label">{{ t('settings.itemLanguage') }}</span>
                  <span v-if="isChanged('itemLanguage')" class="badge changed">{{ t('settings.changed') }}</span>
                </span>
                <select v-model="form.itemLanguage">
                  <option v-for="(l, code) in LANGUAGES" :key="code" :value="code">{{ l.name }}</option>
                </select>
              </label>
            </div>
            <span class="field-hint">{{ t('settings.itemLanguageHint') }}</span>
          </section>
          <section class="group">
            <h4 class="group-title">{{ t('settings.group.characters') }}</h4>
            <label class="form-field">
              <span class="name">
                <span class="field-label">{{ t('settings.muleRegex') }}</span>
                <span v-if="isChanged('muleRegex')" class="badge changed">{{ t('settings.changed') }}</span>
              </span>
              <input
                v-model="form.muleRegex"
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
                <input v-model="form.showMiscItems" type="checkbox" />
                <span>{{ t('settings.showMiscItems') }}</span>
                <span v-if="isChanged('showMiscItems')" class="badge changed">{{ t('settings.changed') }}</span>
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
                <input v-model="form.gameModeLocked" class="lock" type="checkbox" />
                <span>{{ t('settings.gameModeLocked') }}</span>
                <span v-if="isChanged('gameModeLocked')" class="badge changed">{{ t('settings.changed') }}</span>
              </label>
              <span class="field-hint">{{ t('settings.gameModeLockedHint') }}</span>
            </div>
          </section>
          <section class="group">
            <h4 class="group-title">{{ t('settings.group.collection') }}</h4>
            <div class="form-field">
              <label class="check">
                <input v-model="form.datedCollections" class="dated" type="checkbox" />
                <span>{{ t('settings.datedCollections') }}</span>
                <span v-if="isChanged('datedCollections')" class="badge changed">{{ t('settings.changed') }}</span>
              </label>
              <span class="field-hint">{{ t('settings.datedCollectionsHint') }}</span>
            </div>
          </section>
          <section class="group">
            <h4 class="group-title">{{ t('settings.group.log') }}</h4>
            <label class="form-field">
              <span class="name">
                <span class="field-label">{{ t('settings.logLevel') }}</span>
                <span v-if="isChanged('logLevel')" class="badge changed">{{ t('settings.changed') }}</span>
              </span>
              <select ref="logLevelField" v-model="form.logLevel" class="level">
                <option v-for="l in LOG_LEVELS" :key="l" :value="l">{{ t(`log.level.${l}`) }}</option>
              </select>
              <span class="field-hint">{{ t('settings.logLevelHint') }}</span>
            </label>
          </section>
          <p class="scan-note">
            <SlottedText :text="t('settings.scanMoved')">
              <template #scans>
                <button type="button" class="link" @click="goToTab('scans')">{{ t('tab.scans') }}</button>
              </template>
              <template #backups>
                <button type="button" class="link" @click="goToTab('backup')">{{ t('tab.backup') }}</button>
              </template>
            </SlottedText>
          </p>
        </div>
      </form>
      <LogPanel v-if="tab === 'log'" @open-general="openLogLevel" />
      <DataPanel v-if="tab === 'data'" />
    </div>
    <!-- the same foot on the three tabs -->
    <template #message>
      <!-- not for the answer of a save, that the form already shows -->
      <p v-if="reread && !saving" class="reread" role="status">{{ t('settings.reread') }}</p>
    </template>
    <template #foot>
      <span v-if="changes.length" class="unsaved">
        {{ tCount('settings.unsaved', changes.length, { n: changes.length }) }}
        <b>{{ changedNames }}</b>
      </span>
      <span v-else class="no-change muted">{{ t('settings.noChange') }}</span>
      <template v-if="changes.length || saving">
        <button type="button" @click="requestClose">{{ t('cancel') }}</button>
        <!-- outside the form, which scrolls: the button names it -->
        <button type="submit" form="settings-form" class="primary" :disabled="saving">
          {{ t('settings.save') }}
        </button>
      </template>
      <button v-else type="button" @click="requestClose">{{ t('close') }}</button>
    </template>
  </PopWindow>
</template>

<style scoped>
.subtabs {
  margin: 8px 18px 0;
}
.tab-mark {
  margin-left: 4px;
  font-family: var(--body);
  color: var(--gold);
}
.unsaved b {
  font-weight: 600;
  color: var(--text);
}
.reread {
  margin: 0;
}
.no-change {
  flex: 1;
}
/* the log takes the height of the window and scrolls in its own list; in a very low window, the tab scrolls instead */
.fills {
  flex: 1 0 0;
  min-height: 240px;
  display: flex;
  flex-direction: column;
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
.name {
  display: flex;
  align-items: center;
  gap: 8px;
}
.changed {
  line-height: 16px;
  color: var(--gold-pale);
  border-color: var(--gold-deep);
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
/* a link inside a sentence: underlined at rest, to be told from the words around it */
.scan-note .link {
  color: var(--gold-pale);
  text-decoration-color: var(--gold-deep);
}
code {
  font-size: 12px;
  color: var(--text);
}
/* folder given at the start: greyed, not faded, since its path is still to be read */
input:disabled {
  color: var(--muted);
  background: var(--panel-3);
  cursor: not-allowed;
}
.invalid {
  border-color: var(--red);
}
</style>
