<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { BackupSettings } from '../api'
import { backups, keepOverview, readBackups, runBackup } from '../backups'
import BackupHistory from './BackupHistory.vue'
import { usePolling } from '../polling'
import { store, toast, toastError } from '../store'
import { config, saveBackup as saveBackupSettings, settingsChanged } from '../config'
import { formatDate, t, tCount } from '../i18n'

// Settings sub-tab of the Backups tab: copy of the saves into a dated folder per mode, and its settings.

// ------------------------------------------------------------------ state
const overview = computed(() => backups.overview)

// backup form: filled from the kept configuration; when it is read again later (another language saved), only an
// unmodified commit message follows it
const enabled = ref(false)
const dir = ref('')
const onStartup = ref(true)
const gameInterval = ref(30)
/** dated copies kept per game mode; empty = 0, all kept */
const keptCopies = ref(10)
const dailyOn = ref(true)
const dailyTime = ref('22:00')
const git = ref(false)
/** template of the default commit message, served by the backend in the language of the interface */
const defaultGitMessage = computed(() => overview.value?.defaultGitMessage ?? '')
const gitMessage = ref('')
/** last commit message received from the configuration: the field that still holds it has not been modified */
const receivedGitMessage = ref('')
/** example of the git message: the trigger is written as in the message of the backend (« Manuelle » in French) */
const gitMessageExample = computed(() => {
  const d = new Date()
  const p = (n: number) => String(n).padStart(2, '0')
  return (gitMessage.value.trim() || defaultGitMessage.value)
    .replaceAll('{date}', `${p(d.getDate())}/${p(d.getMonth() + 1)}/${d.getFullYear()}`)
    .replaceAll('{time}', `${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`)
    .replaceAll('{trigger}', t('backup.gitMessageExampleTrigger'))
})
/** path of the private SSH key of the push, empty = ssh of the machine */
const gitSshKey = ref('')
/** hour and minute of the daily copy, in 24 h (the native "time" field follows the language of the browser: AM/PM) */
const HOURS = Array.from({ length: 24 }, (_, i) => String(i).padStart(2, '0'))
const MINUTES = Array.from({ length: 60 }, (_, i) => String(i).padStart(2, '0'))
const dailyHour = computed({
  get: () => dailyTime.value.split(':')[0].padStart(2, '0'),
  set: (h: string) => (dailyTime.value = `${h}:${dailyMinute.value}`),
})
const dailyMinute = computed({
  get: () => dailyTime.value.split(':')[1],
  set: (m: string) => (dailyTime.value = `${dailyHour.value}:${m}`),
})
const savingBackup = ref(false)
const runningBackup = ref(false)

/**
 * suffix of the folder of a mode (`ROTW`, `EXPANSION-HC`…): the one of the mode shown, Reign of the Warlock without a
 * status
 */
const modeSuffix = computed(() => {
  const mode = store.status?.gameMode
  const kind = mode?.gameKind === 'expansion' ? 'EXPANSION' : 'ROTW'
  return mode?.hardcore ? `${kind}-HC` : kind
})

/** folder of the day for the mode shown (`20261218-ROTW`), for the example under the field */
const today = computed(() => {
  const d = new Date()
  const day = `${d.getFullYear()}${String(d.getMonth() + 1).padStart(2, '0')}${String(d.getDate()).padStart(2, '0')}`
  return `${day}-${modeSuffix.value}`
})
const sep = computed(() => (dir.value.includes('\\') || /^[A-Za-z]:/.test(dir.value) ? '\\' : '/'))
const example = computed(() => `${dir.value.replace(/[\\/]+$/, '') || '…'}${sep.value}${today.value}`)

const backupStatus = computed(() => {
  const o = overview.value
  if (!o) return []
  if (o.running) return [t('backup.running')]
  if (!o.enabled || !o.dir) return [t('backup.off')]
  const lines: string[] = []
  if (o.nextGameAt) lines.push(t('backup.nextGame', { date: formatDate(o.nextGameAt) }))
  if (o.nextDailyAt) lines.push(t('backup.nextDaily', { date: formatDate(o.nextDailyAt) }))
  return lines
})

// ------------------------------------------------------------------ loading
/** true once the form is filled: a configuration read afterwards only changes the unmodified message */
let formFilled = false
function fillBackupForm(o: BackupSettings) {
  enabled.value = o.enabled
  dir.value = o.dir
  onStartup.value = o.onStartup
  gameInterval.value = o.gameIntervalMinutes
  keptCopies.value = o.keptCopies
  dailyOn.value = !!o.dailyTime
  if (o.dailyTime) dailyTime.value = o.dailyTime.padStart(5, '0')
  git.value = o.git
  gitMessage.value = o.gitMessage
  receivedGitMessage.value = o.gitMessage
  gitSshKey.value = o.gitSshKey
  formFilled = true
}

/** the message field follows the configuration read again, unless the user modified it */
function followGitMessage(o: BackupSettings) {
  if (gitMessage.value === receivedGitMessage.value) gitMessage.value = o.gitMessage
  receivedGitMessage.value = o.gitMessage
}

// kept configuration: fills the form as soon as it is read (on mount, or later if the backend was stopped when the
// interface loaded), then only makes the message follow it
watch(
  () => config.backup,
  (b) => {
    if (!b) return
    if (formFilled) followGitMessage(b)
    else fillBackupForm(b)
  },
  { immediate: true },
)

/** git repository of the saves folder, in one line */
const gitRepoLine = computed(() => {
  const r = overview.value?.gitRepo
  if (!r) return ''
  if (!r.gitFound) return t('backup.gitNotFound')
  if (!r.repo) return r.error ?? t('backup.gitNoRepo')
  const line = t('backup.gitRepo', { repo: r.repo, branch: r.branch ?? t('backup.gitDetached') })
  return `${line} · ${r.upstream ? t('backup.gitUpstream', { upstream: r.upstream }) : t('backup.gitNoUpstream')}`
})
const gitUsable = computed(() => !!overview.value?.gitRepo?.repo)
/** green if the repository is usable, red if git is missing or in error, grey otherwise (not in a repository) */
const gitRepoClass = computed(() => {
  const r = overview.value?.gitRepo
  if (gitUsable.value) return 'ok'
  return r && (!r.gitFound || r.error) ? 'error-text' : 'faint'
})

/**
 * Reads the state and the history. The route of the state also serves the settings, ignored here: the form is only
 * filled from the kept configuration.
 */
async function load() {
  try {
    await readBackups()
  } catch (e) {
    toastError(e)
  }
}

/** refreshes the state and the history, without touching the form */
async function refresh() {
  try {
    await readBackups()
  } catch {
    // backend stopped: the banner of the header already says so
  }
}

usePolling(load, refresh)

// ------------------------------------------------------------------ actions
async function saveBackup() {
  savingBackup.value = true
  try {
    const o = await saveBackupSettings({
      enabled: enabled.value,
      dir: dir.value.trim(),
      onStartup: onStartup.value,
      gameIntervalMinutes: Number(gameInterval.value) || 0,
      dailyTime: dailyOn.value ? dailyTime.value : '',
      git: git.value,
      gitMessage: gitMessage.value.trim(),
      gitSshKey: gitSshKey.value.trim(),
      keptCopies: Number(keptCopies.value) || 0,
    })
    keepOverview(o)
    fillBackupForm(o)
    toast(t('backup.saved'))
  } catch (e) {
    // settings modified elsewhere: the form takes the configuration read again (the refusal implies a version was sent,
    // so a configuration was read)
    if (settingsChanged(e)) fillBackupForm(config.backup!)
    toastError(e)
  } finally {
    savingBackup.value = false
  }
}

async function backUpNow() {
  runningBackup.value = true
  try {
    const last = await runBackup()
    if (last.error) toastError(new Error(last.error))
    else
      toast(
        tCount('backup.done', last.copiedFiles, { copied: last.copiedFiles, dir: last.targetDirs.join(', ') || '—' }),
      )
    // a git error always carries its message (GitSync.commitAndPush)
    if (last.gitStatus === 'ERROR') toastError(new Error(last.gitMessage as string))
  } catch (e) {
    toastError(e)
  } finally {
    runningBackup.value = false
  }
}
</script>

<template>
  <div class="backup-settings">
    <div class="window-page">
      <!-- ============================================================ copies -->
      <section class="card window">
        <h2 class="window-title">{{ t('backup.title') }}</h2>
        <div class="window-body">
          <header class="card-head">
            <p class="intro muted">{{ t('backup.intro') }}</p>
            <div class="state">
              <span v-for="line in backupStatus" :key="line" class="state-line">{{ line }}</span>
            </div>
          </header>

          <form class="form" @submit.prevent="saveBackup">
            <label class="check main">
              <input v-model="enabled" type="checkbox" />
              <span>{{ t('backup.enabled') }}</span>
            </label>

            <label class="field">
              <span class="label">{{ t('backup.dir') }}</span>
              <input v-model="dir" type="text" spellcheck="false" placeholder="D:\D2R Backups" />
              <small class="faint">
                {{ t('backup.dirHint') }} <code>{{ example }}</code>.
              </small>
            </label>

            <!-- outside the greyed frames: the immediate copy also deletes the oldest copies -->
            <label class="field kept">
              <span class="label">{{ t('backup.keptCopies') }}</span>
              <input v-model.number="keptCopies" type="number" min="0" step="1" class="num" />
              <small class="faint">{{ t('backup.keptCopiesHint') }}</small>
            </label>

            <fieldset class="when" :disabled="!enabled">
              <legend class="label">{{ t('backup.when') }}</legend>
              <label class="check">
                <input v-model="onStartup" type="checkbox" />
                <span>{{ t('backup.onStartup') }}</span>
              </label>
              <div class="line">
                <span>{{ t('backup.game') }}</span>
                <input v-model.number="gameInterval" type="number" min="0" max="1440" step="1" class="num" />
                <span>{{ t('backup.gameAfter') }}</span>
                <small class="faint">{{ t('backup.gameHint') }}</small>
              </div>
              <div class="line">
                <label class="check">
                  <input v-model="dailyOn" type="checkbox" />
                  <span>{{ t('backup.daily') }}</span>
                </label>
                <span class="time" :class="{ off: !dailyOn }">
                  <select v-model="dailyHour" :disabled="!dailyOn" :aria-label="t('backup.hour')">
                    <option v-for="h in HOURS" :key="h" :value="h">{{ h }}</option>
                  </select>
                  <span>:</span>
                  <select v-model="dailyMinute" :disabled="!dailyOn" :aria-label="t('backup.minute')">
                    <option v-for="m in MINUTES" :key="m" :value="m">{{ m }}</option>
                  </select>
                </span>
                <small class="faint">{{ t('backup.dailyHint') }}</small>
              </div>
            </fieldset>

            <!-- git follows the checkbox of the automatic copy: greyed while it is not checked -->
            <fieldset class="when" :disabled="!enabled">
              <legend class="label">{{ t('backup.git') }}</legend>
              <label class="check">
                <input v-model="git" type="checkbox" :disabled="!gitUsable && !git" />
                <span>{{ t('backup.gitEnabled') }}</span>
              </label>
              <small v-if="!enabled" class="faint">{{ t('backup.gitOff') }}</small>
              <small class="git-repo" :class="gitRepoClass">{{ gitRepoLine }}</small>
              <label class="field" :class="{ off: !git }">
                <span class="label">{{ t('backup.gitMessage') }}</span>
                <span class="msg-line">
                  <input
                    v-model="gitMessage"
                    type="text"
                    maxlength="200"
                    spellcheck="false"
                    :disabled="!git"
                    :placeholder="defaultGitMessage"
                  />
                  <button
                    type="button"
                    class="small"
                    :disabled="!git || gitMessage === defaultGitMessage"
                    @click="gitMessage = defaultGitMessage"
                  >
                    {{ t('backup.gitMessageReset') }}
                  </button>
                </span>
                <small class="faint">{{ t('backup.gitMessageHint', { example: gitMessageExample }) }}</small>
              </label>
              <label class="field ssh-key" :class="{ off: !git }">
                <span class="label">{{ t('backup.gitSshKey') }}</span>
                <input
                  v-model="gitSshKey"
                  type="text"
                  spellcheck="false"
                  :disabled="!git"
                  :placeholder="t('backup.gitSshKeyPlaceholder')"
                />
                <small class="faint">{{ t('backup.gitSshKeyHint') }}</small>
              </label>
              <small class="faint">{{ t('backup.gitHint') }}</small>
            </fieldset>

            <div class="actions">
              <button type="button" :disabled="runningBackup || !overview?.dir || overview?.running" @click="backUpNow">
                {{ runningBackup ? t('backup.running') : t('backup.runNow') }}
              </button>
              <button type="submit" class="primary" :disabled="savingBackup">
                {{ t('backup.save') }}
              </button>
            </div>
          </form>
        </div>
      </section>

      <BackupHistory />
    </div>
  </div>
</template>

<style scoped>
.backup-settings {
  height: 100%;
}
.window-page {
  gap: var(--window-gap);
}
.window-body {
  padding: 14px 16px 18px;
}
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
.form {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 16px 0 18px;
  border-bottom: 1px solid var(--border);
}
.field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.label {
  color: var(--muted);
}
.check {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
}
.check.main {
  font-weight: 600;
}
.check input {
  accent-color: var(--gold);
  width: 15px;
  height: 15px;
}
.when {
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 10px 14px 12px;
  margin: 0;
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.when:disabled {
  opacity: 0.5;
}
.when legend {
  padding: 0 6px;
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
.time {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}
.time.off {
  opacity: 0.5;
}
.time select {
  padding: 5px 6px;
  font-variant-numeric: tabular-nums;
}
code {
  font-size: 11.5px;
}
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
.ok {
  color: var(--ok);
}
.field.off {
  opacity: 0.6;
}
.msg-line {
  display: flex;
  gap: 8px;
}
.msg-line input {
  flex: 1;
}
.msg-line button {
  white-space: nowrap;
}
.git-repo {
  word-break: break-all;
}
</style>
