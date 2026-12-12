<script setup lang="ts">
import { computed, onActivated, onDeactivated, onMounted, onUnmounted, ref } from 'vue'
import { api, instantMs, type BackupOverview, type BackupRun, type RunPage } from '../api'
import HistoryPager from './HistoryPager.vue'
import { toast, toastError } from '../store'
import { formatBytes, formatDate, formatDuration, formatNumber, t, type Key } from '../i18n'

// Onglet Sauvegardes : copie des sauvegardes dans un dossier daté, réglages et historique.

// ------------------------------------------------------------------ état
const overview = ref<BackupOverview | null>(null)

// formulaire de copie : rempli au chargement ; le rafraîchissement n'y change que le message de commit non modifié
const enabled = ref(false)
const dir = ref('')
const onStartup = ref(true)
const gameInterval = ref(30)
const dailyOn = ref(true)
const dailyTime = ref('22:00')
const git = ref(false)
/** modèle du message de commit par défaut, servi par le backend dans la langue de l'interface */
const defaultGitMessage = computed(() => overview.value?.defaultGitMessage ?? '')
const gitMessage = ref('')
/** dernier message de commit reçu de l'API : le champ qui le contient encore n'a pas été modifié */
const receivedGitMessage = ref('')
const gitMessageExample = computed(() => {
  const d = new Date()
  const p = (n: number) => String(n).padStart(2, '0')
  return (gitMessage.value.trim() || defaultGitMessage.value)
    .replaceAll('{date}', `${p(d.getDate())}/${p(d.getMonth() + 1)}/${d.getFullYear()}`)
    .replaceAll('{time}', `${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`)
    .replaceAll('{trigger}', t('backup.trigger.MANUAL'))
})
/** chemin de la clé SSH privée du push, vide = ssh de la machine */
const gitSshKey = ref('')
/** heure et minute de la copie quotidienne, en 24 h (le champ « time » natif suit la langue du navigateur : AM/PM) */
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

/** dossier du jour, pour l'exemple sous le champ */
const today = computed(() => {
  const d = new Date()
  return `${d.getFullYear()}${String(d.getMonth() + 1).padStart(2, '0')}${String(d.getDate()).padStart(2, '0')}`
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

// ------------------------------------------------------------------ chargement
function fillBackupForm(o: BackupOverview) {
  enabled.value = o.enabled
  dir.value = o.dir
  onStartup.value = o.onStartup
  gameInterval.value = o.gameIntervalMinutes
  dailyOn.value = !!o.dailyTime
  if (o.dailyTime) dailyTime.value = o.dailyTime.padStart(5, '0')
  git.value = o.git
  gitMessage.value = o.gitMessage
  receivedGitMessage.value = o.gitMessage
  gitSshKey.value = o.gitSshKey
}

/** le champ du message suit la réponse de l'API, sauf si l'utilisateur l'a modifié */
function followGitMessage(o: BackupOverview) {
  if (gitMessage.value === receivedGitMessage.value) gitMessage.value = o.gitMessage
  receivedGitMessage.value = o.gitMessage
}

/** dépôt git du dossier des sauvegardes, en une ligne */
const gitRepoLine = computed(() => {
  const r = overview.value?.gitRepo
  if (!r) return ''
  if (!r.gitFound) return t('backup.gitNotFound')
  if (!r.repo) return r.error ?? t('backup.gitNoRepo')
  const line = t('backup.gitRepo', { repo: r.repo, branch: r.branch ?? t('backup.gitDetached') })
  return `${line} · ${r.upstream ? t('backup.gitUpstream', { upstream: r.upstream }) : t('backup.gitNoUpstream')}`
})
const gitUsable = computed(() => !!overview.value?.gitRepo?.repo)
/** vert si le dépôt est utilisable, rouge si git est introuvable ou en erreur, gris sinon (hors dépôt) */
const gitRepoClass = computed(() => {
  const r = overview.value?.gitRepo
  if (gitUsable.value) return 'ok'
  return r && (!r.gitFound || r.error) ? 'error-text' : 'faint'
})

function gitLabel(r: BackupRun): string {
  if (r.gitStatus === 'PUSHED' && !r.gitCommit) return t('backup.gitStatus.PUSHED_ONLY')
  if (r.gitStatus === 'ERROR' && r.gitCommit) return t('backup.gitStatus.PUSH_FAILED', { commit: r.gitCommit })
  return t(`backup.gitStatus.${r.gitStatus}` as Key, { commit: r.gitCommit ?? '' })
}

// historique paginé : 20 lignes par défaut, taille mémorisée
const runs = ref<RunPage<BackupRun> | null>(null)
const page = ref(0)
const size = ref(Number(localStorage.getItem('d2r.backupPageSize')) || 20)

async function loadRuns() {
  const r = await api.backupRuns(page.value, size.value)
  // page devenue vide (historique raccourci) : retour à la dernière page
  if (!r.items.length && r.total && page.value > 0) {
    page.value = Math.max(0, Math.ceil(r.total / size.value) - 1)
    return loadRuns()
  }
  runs.value = r
}

function setPage(p: number) {
  page.value = p
  void loadRuns().catch(toastError)
}

function setSize(s: number) {
  // garde la première ligne affichée visible
  page.value = Math.floor((page.value * size.value) / s)
  size.value = s
  localStorage.setItem('d2r.backupPageSize', String(s))
  void loadRuns().catch(toastError)
}

async function load() {
  try {
    const [o] = await Promise.all([api.backup(), loadRuns()])
    overview.value = o
    fillBackupForm(o)
  } catch (e) {
    toastError(e)
  }
}

/** rafraîchit l'état et l'historique (page courante) ; du formulaire, seul le message de commit suit */
async function refresh() {
  try {
    const [o] = await Promise.all([api.backup(), loadRuns()])
    overview.value = o
    followGitMessage(o)
  } catch {
    // backend arrêté : la bannière de l'en-tête le signale déjà
  }
}

let timer: number | undefined
function startPolling() {
  stopPolling()
  timer = window.setInterval(refresh, 5000)
}
function stopPolling() {
  if (timer !== undefined) window.clearInterval(timer)
  timer = undefined
}
let mounted = false
onMounted(async () => {
  await load()
  mounted = true
  startPolling()
})
onActivated(() => {
  if (!mounted) return
  void refresh()
  startPolling()
})
onDeactivated(stopPolling)
onUnmounted(stopPolling)

// ------------------------------------------------------------------ actions
async function saveBackup() {
  savingBackup.value = true
  try {
    const o = await api.saveBackup({
      enabled: enabled.value,
      dir: dir.value.trim(),
      onStartup: onStartup.value,
      gameIntervalMinutes: Number(gameInterval.value) || 0,
      dailyTime: dailyOn.value ? dailyTime.value : '',
      git: git.value,
      gitMessage: gitMessage.value.trim(),
      gitSshKey: gitSshKey.value.trim(),
    })
    overview.value = o
    fillBackupForm(o)
    toast(t('backup.saved'))
  } catch (e) {
    toastError(e)
  } finally {
    savingBackup.value = false
  }
}

async function runBackup() {
  runningBackup.value = true
  try {
    const o = await api.runBackup()
    overview.value = o
    followGitMessage(o)
    page.value = 0
    await loadRuns()
    // une copie manuelle est toujours enregistrée : lastRun est celle qui vient d'avoir lieu
    const last = o.lastRun as BackupRun
    if (last.error) toastError(new Error(last.error))
    else toast(t('backup.done', { copied: last.copiedFiles, dir: last.targetDir }))
    // une erreur git porte toujours son message (GitSync.commitAndPush)
    if (last.gitStatus === 'ERROR') toastError(new Error(last.gitMessage as string))
  } catch (e) {
    toastError(e)
  } finally {
    runningBackup.value = false
  }
}

// ------------------------------------------------------------------ libellés
function triggerLabel(trigger: string): string {
  return t(`backup.trigger.${trigger}` as Key)
}

/** dernier dossier du chemin (AAAAMMJJ) */
function lastSegment(path: string): string {
  return path.slice(Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\')) + 1)
}

function copiedList(names: string): string[] {
  return names.split('\n')
}
</script>

<template>
  <div class="backup-view scroll">
    <div class="page">
      <!-- ============================================================ copies -->
      <section class="card">
        <header class="card-head">
          <div>
            <h2>{{ t('backup.title') }}</h2>
            <p class="intro muted">{{ t('backup.intro') }}</p>
          </div>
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

          <!-- git suit la case de la copie automatique : grisé tant qu'elle n'est pas cochée -->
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
            <button type="button" :disabled="runningBackup || !overview?.dir || overview?.running" @click="runBackup">
              {{ runningBackup ? t('backup.running') : t('backup.runNow') }}
            </button>
            <button type="submit" class="primary" :disabled="savingBackup">
              {{ t('backup.save') }}
            </button>
          </div>
        </form>

        <h3 class="list-title">{{ t('backup.history') }}</h3>
        <div v-if="!runs?.items.length" class="list-empty faint">
          {{ t('backup.historyEmpty') }}
        </div>
        <ol v-else class="runs">
          <li
            v-for="r in runs.items"
            :key="r.id"
            class="run"
            :class="{ error: r.error, idle: !r.error && !r.copiedFiles }"
          >
            <details :class="{ plain: !r.copiedNames && !r.gitMessage }">
              <summary>
                <span class="when-col">{{ formatDate(instantMs(r.startedAt)) }}</span>
                <span class="badge trig" :class="r.triggerType.toLowerCase()">{{ triggerLabel(r.triggerType) }}</span>
                <span class="target" :title="r.targetDir">
                  {{ lastSegment(r.targetDir) }}
                  <span v-if="r.createdFolder" class="badge new">{{ t('backup.newFolder') }}</span>
                </span>
                <span class="result">
                  <template v-if="r.error && !r.copiedFiles && !r.unchangedFiles">
                    <span class="error-text">{{ r.error }}</span>
                  </template>
                  <template v-else>
                    <span v-if="r.copiedFiles" class="ok">
                      {{
                        t('backup.copied', {
                          n: formatNumber(r.copiedFiles),
                          size: formatBytes(r.copiedBytes),
                        })
                      }}
                    </span>
                    {{ ' '
                    }}<span v-if="r.copiedFiles" class="faint"
                      >·
                      {{
                        t('backup.unchanged', {
                          n: formatNumber(r.unchangedFiles),
                        })
                      }}</span
                    >
                    <span v-else class="muted">{{ t('backup.nothing', { n: formatNumber(r.unchangedFiles) }) }}</span>
                    {{ ' '
                    }}<span v-if="r.failedFiles" class="error-text" :title="r.error as string">
                      · {{ t('backup.failed', { n: r.failedFiles }) }}
                    </span>
                  </template>
                  {{ ' '
                  }}<span
                    v-if="r.gitStatus"
                    class="badge git"
                    :class="r.gitStatus.toLowerCase()"
                    :title="r.gitMessage ?? ''"
                    >{{ gitLabel(r) }}</span
                  >
                </span>
                <span class="dur faint">{{ formatDuration(r.durationMs) }}</span>
              </summary>
              <div v-if="r.copiedNames || r.gitMessage" class="files">
                <div v-if="r.copiedNames" class="files-title faint">
                  {{ t('backup.files') }} — <code>{{ r.targetDir }}</code>
                </div>
                <ul v-if="r.copiedNames">
                  <li v-for="f in copiedList(r.copiedNames)" :key="f">
                    <code>{{ f }}</code>
                  </li>
                </ul>
                <div v-if="r.error" class="error-text">{{ r.error }}</div>
                <div v-if="r.gitMessage" :class="r.gitStatus === 'ERROR' ? 'error-text' : 'faint'" class="git-msg">
                  {{ r.gitMessage }}
                </div>
              </div>
            </details>
          </li>
        </ol>
        <HistoryPager
          v-if="runs && runs.total > 0"
          :total="runs.total"
          :page="runs.page"
          :size="size"
          @update:page="setPage"
          @update:size="setSize"
        />
      </section>
    </div>
  </div>
</template>

<style scoped>
.backup-view {
  height: 100%;
}
.page {
  max-width: 1180px;
  margin: 0 auto;
  padding: 20px 22px 40px;
  display: grid;
  gap: 22px;
}
.card {
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 10px;
  padding: 18px 20px;
}
.card-head {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 24px;
  padding-bottom: 14px;
  border-bottom: 1px solid var(--border);
}
.card-head h2 {
  font-size: 18px;
  color: var(--gold);
}
.intro {
  margin: 6px 0 0;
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
  border-radius: 8px;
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
.list-title {
  font-size: 14px;
  color: var(--muted);
  margin: 16px 0 8px;
  font-family: inherit;
  text-transform: uppercase;
  letter-spacing: 0.06em;
}
.list-empty {
  padding: 10px 0;
}
.runs {
  list-style: none;
  margin: 0;
  padding: 0;
  border: 1px solid var(--border);
  border-radius: 8px;
}
.run {
  border-bottom: 1px solid var(--border);
}
.run:last-child {
  border-bottom: none;
}
.run.error {
  background: rgba(217, 83, 74, 0.06);
}
summary,
.row {
  display: grid;
  grid-template-columns: 150px 120px minmax(120px, 1fr) minmax(200px, 2fr) 60px;
  align-items: center;
  gap: 12px;
  padding: 7px 12px;
  font-size: 13px;
}
/* fenêtre étroite (la ligne demande environ 810 px de fenêtre) : date, déclencheur et durée sur la première ligne,
   puis le dossier cible et le résultat chacun sur sa ligne */
@media (max-width: 900px) {
  summary,
  .row {
    grid-template-columns: 150px minmax(0, 1fr) 60px;
    grid-template-areas:
      'when trig dur'
      'target target target'
      'result result result';
    row-gap: 4px;
  }
  .when-col {
    grid-area: when;
  }
  .badge.trig {
    grid-area: trig;
  }
  .target {
    grid-area: target;
  }
  .result {
    grid-area: result;
  }
  .dur {
    grid-area: dur;
  }
}
summary {
  cursor: pointer;
  list-style: none;
}
summary::-webkit-details-marker {
  display: none;
}
details.plain summary {
  cursor: default;
}
details:not(.plain) summary:hover {
  background: var(--panel-2);
}
details:not(.plain) > summary .when-col::before {
  content: '▸';
  color: var(--faint);
  display: inline-block;
  width: 12px;
}
details[open]:not(.plain) > summary .when-col::before {
  content: '▾';
}
details.plain summary .when-col,
.row .when-col {
  padding-left: 12px;
}
.when-col {
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
.target {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
.result {
  min-width: 0;
}
.dur {
  text-align: right;
  font-variant-numeric: tabular-nums;
}
.run.idle .when-col,
.run.idle .target {
  color: var(--muted);
}
.ok {
  color: #9fd49a;
}
.badge.trig {
  justify-self: start;
}
.badge.trig.manual {
  color: var(--gold);
  border-color: var(--gold-dim);
}
.badge.trig.daily {
  color: #9fc7e8;
  border-color: #2f4a61;
}
.badge.trig.game_start,
.badge.trig.game,
.badge.trig.game_stop {
  color: #ffcc66;
  border-color: #6b5320;
}
.badge.new {
  margin-left: 6px;
  color: #9fd49a;
  border-color: #35603a;
}
.files {
  padding: 4px 12px 12px 36px;
  font-size: 12.5px;
}
.files-title {
  margin-bottom: 4px;
}
.badge.git {
  margin-left: 6px;
  font-variant-numeric: tabular-nums;
}
.badge.git.pushed,
.badge.git.committed {
  color: #9fd49a;
  border-color: #35603a;
}
.badge.git.error {
  color: var(--error);
  border-color: #6b2f2a;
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
.git-msg {
  margin-top: 6px;
  white-space: pre-wrap;
  font-family: var(--mono, monospace);
  font-size: 11.5px;
}
.files ul {
  margin: 0;
  padding-left: 16px;
  columns: 3 220px;
}
</style>
