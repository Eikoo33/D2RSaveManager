<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { BackupSettings } from '../api'
import { backups, keepOverview } from '../backups'
import { store, toast, toastError } from '../store'
import { config, saveBackup as saveBackupSettings, settingsChanged } from '../config'
import { confirmDialog } from '../dialogs'
import { t, tCount } from '../i18n'

// Settings window of the Backups tab: the settings of the copy of the saves into a dated folder per mode.

// ------------------------------------------------------------------ introduction
// folded behind one line, choice remembered in the browser
const INTRO_KEY = 'backupIntro'
const introOpen = ref(localStorage.getItem(INTRO_KEY) === 'open')
function toggleIntro() {
  introOpen.value = !introOpen.value
  localStorage.setItem(INTRO_KEY, introOpen.value ? 'open' : 'closed')
}

// ------------------------------------------------------------------ state
const overview = computed(() => backups.overview)

// backup form: filled from the kept configuration. When it is read again later (another language saved, settings changed
// elsewhere), a form without change follows it; of a modified form, only an unmodified commit message does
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

/** settings as the form sends them */
const typed = computed(() => ({
  enabled: enabled.value,
  dir: dir.value.trim(),
  onStartup: onStartup.value,
  gameIntervalMinutes: Number(gameInterval.value) || 0,
  dailyTime: dailyOn.value ? dailyTime.value : '',
  git: git.value,
  gitMessage: gitMessage.value.trim(),
  gitSshKey: gitSshKey.value.trim(),
  keptCopies: Number(keptCopies.value) || 0,
}))
/** the same settings when the form was filled, null until then */
const received = ref<typeof typed.value | null>(null)
/** the form holds changes that are not saved */
const modified = computed(() => !!received.value && JSON.stringify(typed.value) !== JSON.stringify(received.value))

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

// ------------------------------------------------------------------ loading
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
  gitSshKey.value = o.gitSshKey
  received.value = typed.value
}

/** the message field of a modified form follows the configuration read again, unless the user modified it */
function followGitMessage(last: typeof typed.value, o: BackupSettings) {
  if (typed.value.gitMessage === last.gitMessage) gitMessage.value = o.gitMessage
  received.value = { ...last, gitMessage: o.gitMessage }
}

// kept configuration: fills the form as soon as it is read (on mount, or later if the backend was stopped when the
// interface loaded), then follows it as long as nothing is modified
watch(
  () => config.backup,
  (b) => {
    if (!b) return
    if (modified.value) followGitMessage(received.value!, b)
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
/** green if the repository is usable, red if git is missing or in error, plain text otherwise (not in a repository) */
const gitRepoClass = computed(() => {
  const r = overview.value?.gitRepo
  if (gitUsable.value) return 'ok'
  return r && (!r.gitFound || r.error) ? 'error-text' : ''
})

// ------------------------------------------------------------------ actions
/**
 * asks first when fewer dated backups will be kept (0 keeps them all): the next backup deletes the others for good.
 * The number compared is the one of the kept configuration, which another page may have changed
 */
async function confirmKeptCopies(): Promise<boolean> {
  const before = config.backup!.keptCopies
  const after = typed.value.keptCopies
  if (after === 0 || (before !== 0 && after >= before)) return true
  const text = tCount('backup.keepFewerText', after, { n: after })
  return confirmDialog(t('backup.keepFewerTitle'), text, t('backup.save'), true)
}

async function saveBackup() {
  if (!(await confirmKeptCopies())) return
  savingBackup.value = true
  try {
    const o = await saveBackupSettings(typed.value)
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
</script>

<template>
  <section class="settings window">
    <h2 class="window-title">{{ t('backup.tab.settings') }}</h2>
    <div class="window-body">
      <header class="intro-head">
        <button type="button" class="link intro-line" :aria-expanded="introOpen" @click="toggleIntro">
          {{ t('backup.introLine') }}
        </button>
        <p v-if="introOpen" class="intro muted">{{ t('backup.intro') }}</p>
      </header>

      <form id="backup-settings-form" class="form" @submit.prevent="saveBackup">
        <label class="check main">
          <input v-model="enabled" type="checkbox" />
          <span>{{ t('backup.enabled') }}</span>
        </label>

        <label class="form-field">
          <span class="field-label">{{ t('backup.dir') }}</span>
          <input v-model="dir" type="text" spellcheck="false" placeholder="D:\D2R Backups" />
          <small class="field-hint">
            {{ t('backup.dirHint') }} <code>{{ example }}</code>.
          </small>
        </label>

        <!-- outside the disabled blocks: the immediate copy also deletes the oldest copies -->
        <label class="form-field kept">
          <span class="field-label">{{ t('backup.keptCopies') }}</span>
          <input v-model.number="keptCopies" type="number" min="0" step="1" class="num" />
          <small class="field-hint">
            {{ t('backup.keptCopiesHint') }} <strong>{{ t('backup.keptCopiesDeleted') }}</strong>
            {{ t('backup.keptCopiesAll') }}
          </small>
        </label>

        <fieldset class="block" :disabled="!enabled">
          <legend class="group-title">{{ t('backup.when') }}</legend>
          <small v-if="!enabled" class="block-off field-hint">{{ t('backup.automaticOff') }}</small>
          <label class="check">
            <input v-model="onStartup" type="checkbox" />
            <span>{{ t('backup.onStartup') }}</span>
          </label>
          <div class="line">
            <span>{{ t('backup.game') }}</span>
            <input v-model.number="gameInterval" type="number" min="0" max="1440" step="1" class="num" />
            <span>{{ t('backup.gameAfter') }}</span>
          </div>
          <small class="field-hint">{{ t('backup.gameHint') }}</small>
          <div class="line">
            <label class="check">
              <input v-model="dailyOn" type="checkbox" />
              <span>{{ t('backup.daily') }}</span>
            </label>
            <span class="time">
              <select v-model="dailyHour" :disabled="!dailyOn" :aria-label="t('backup.hour')">
                <option v-for="h in HOURS" :key="h" :value="h">{{ h }}</option>
              </select>
              <span>:</span>
              <select v-model="dailyMinute" :disabled="!dailyOn" :aria-label="t('backup.minute')">
                <option v-for="m in MINUTES" :key="m" :value="m">{{ m }}</option>
              </select>
            </span>
            <small class="field-hint">{{ t('backup.dailyHint') }}</small>
          </div>
        </fieldset>

        <!-- git follows the checkbox of the automatic backup: disabled while it is not checked -->
        <fieldset class="block" :disabled="!enabled">
          <legend class="group-title">{{ t('backup.git') }}</legend>
          <small v-if="!enabled" class="block-off field-hint">{{ t('backup.automaticOff') }}</small>
          <label class="check">
            <input v-model="git" type="checkbox" :disabled="!gitUsable && !git" />
            <span>{{ t('backup.gitEnabled') }}</span>
          </label>
          <small class="git-repo" :class="gitRepoClass">{{ gitRepoLine }}</small>
          <label class="form-field">
            <span class="field-label">{{ t('backup.gitMessage') }}</span>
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
            <small class="field-hint">{{ t('backup.gitMessageHint', { example: gitMessageExample }) }}</small>
          </label>
          <label class="form-field ssh-key">
            <span class="field-label">{{ t('backup.gitSshKey') }}</span>
            <input
              v-model="gitSshKey"
              type="text"
              spellcheck="false"
              :disabled="!git"
              :placeholder="t('backup.gitSshKeyPlaceholder')"
            />
            <small class="field-hint">{{ t('backup.gitSshKeyHint') }}</small>
          </label>
          <small class="field-hint">{{ t('backup.gitHint') }}</small>
        </fieldset>
      </form>
    </div>
    <div class="window-foot">
      <span v-if="modified" class="unsaved">{{ t('backup.unsaved') }}</span>
      <!-- outside the form, which scrolls: the button names it -->
      <button type="submit" form="backup-settings-form" class="primary" :disabled="!modified || savingBackup">
        {{ t('backup.save') }}
      </button>
    </div>
  </section>
</template>

<style scoped>
.window-body {
  padding: 10px 16px;
}
@container settings-page (width <= 1300px) {
  .window-body {
    padding: 10px 12px;
  }
}
/* line that unfolds the introduction, with the chevron of the foldable titles */
.intro-line {
  color: var(--muted);
  font-size: 13px;
}
.intro-line::before {
  content: '▾';
  display: inline-block;
  margin-right: 6px;
  transition: transform 0.15s;
}
.intro-line[aria-expanded='false']::before {
  transform: rotate(-90deg);
}
.intro {
  margin: 6px 0 0;
  font-size: 13px;
}
.form {
  display: flex;
  flex-direction: column;
  gap: 7px;
  padding-top: 8px;
  /* a long path wraps: it never widens the window */
  overflow-wrap: anywhere;
}
.check {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
}
.check.main {
  font-weight: 600;
  font-size: 15px;
}
.check input {
  flex: none;
  accent-color: var(--gold);
  width: 15px;
  height: 15px;
}
/* group of settings under its title, without a frame */
.block {
  display: flex;
  flex-direction: column;
  gap: 7px;
  margin: 4px 0 0;
  padding: 0;
  border: 0;
  /* a fieldset is otherwise never narrower than its content */
  min-width: 0;
}
.group-title {
  width: 100%;
  margin-bottom: 7px;
  padding: 0 0 4px;
  border-bottom: 1px solid var(--border);
  font-size: 13px;
  color: var(--gold);
}
/* of a disabled block or field, only the controls are dimmed (the buttons are in style.css): the texts stay readable */
:is(input, select):disabled {
  opacity: 0.45;
}
.line {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 5px 8px;
}
.num {
  width: 64px;
}
.time {
  display: inline-flex;
  align-items: center;
  gap: 4px;
}
.time select {
  padding: 5px 6px;
  font-variant-numeric: tabular-nums;
}
code {
  font-size: 11.5px;
}
.msg-line {
  display: flex;
  gap: 6px;
}
.msg-line input {
  flex: 1;
  min-width: 0;
}
.msg-line button {
  white-space: nowrap;
}
.git-repo {
  font-size: 12.5px;
  line-height: 1.4;
}
.git-repo:not(.ok, .error-text) {
  font-weight: 600;
}
.ok {
  color: var(--ok);
}
/* mark of the changes not saved: at the left of the foot, it wraps in a narrow window */
.unsaved {
  flex: 1;
  min-width: 0;
  color: var(--gold-pale);
}
.unsaved::before {
  content: '●';
  margin-right: 8px;
  color: var(--gold);
}
</style>
