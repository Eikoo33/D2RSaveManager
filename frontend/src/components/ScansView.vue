<script setup lang="ts">
import { computed, onActivated, onDeactivated, onMounted, onUnmounted, ref } from 'vue'
import { api, instantMs, type RunPage, type ScanRun } from '../api'
import HistoryPager from './HistoryPager.vue'
import { changed, refreshStatus, store, toast, toastError } from '../store'
import { formatDate, formatDuration, formatNumber, t, type Key } from '../i18n'

// Onglet Scans : réglages du scan automatique et du scan en continu, historique des scans.
// historique paginé : 20 lignes par défaut, taille mémorisée
const scans = ref<RunPage<ScanRun> | null>(null)
const page = ref(0)
const size = ref(Number(localStorage.getItem('d2r.scanPageSize')) || 20)

async function loadScans() {
  const r = await api.scans(page.value, size.value)
  if (!r.items.length && r.total && page.value > 0) {
    page.value = Math.max(0, Math.ceil(r.total / size.value) - 1)
    return loadScans()
  }
  scans.value = r
}

function setPage(p: number) {
  page.value = p
  void loadScans().catch(toastError)
}

function setSize(s: number) {
  page.value = Math.floor((page.value * size.value) / s)
  size.value = s
  localStorage.setItem('d2r.scanPageSize', String(s))
  void loadScans().catch(toastError)
}
const scanInterval = ref(10)
const liveSeconds = ref(2)
const savingScans = ref(false)
const scanning = ref(false)

const scanStatus = computed(() => {
  const s = store.status
  if (!s) return []
  return [
    t('scan.last', { date: formatDate(s.scannedAt) }),
    s.liveScan ? t('scan.live') : s.nextScanAt ? t('scan.next', { date: formatDate(s.nextScanAt) }) : t('scan.off'),
  ]
})

async function load() {
  try {
    const [, settings] = await Promise.all([loadScans(), api.settings()])
    scanInterval.value = settings.scanIntervalMinutes
    liveSeconds.value = settings.liveScanSeconds
  } catch (e) {
    toastError(e)
  }
}

/** rafraîchit l'historique, sans toucher au formulaire */
async function refresh() {
  try {
    await loadScans()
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

async function saveScans() {
  savingScans.value = true
  try {
    const s = await api.saveSettings({
      scanIntervalMinutes: Number(scanInterval.value) || 0,
      liveScanSeconds: Number(liveSeconds.value) || 0,
    })
    scanInterval.value = s.scanIntervalMinutes
    liveSeconds.value = s.liveScanSeconds
    await refreshStatus()
    toast(t('scans.saved'))
  } catch (e) {
    toastError(e)
  } finally {
    savingScans.value = false
  }
}

async function scanNow() {
  scanning.value = true
  try {
    await api.rescan()
    changed()
    page.value = 0
    await refresh()
    toast(t('rescan.done'), 'info', 2000)
  } catch (e) {
    toastError(e)
  } finally {
    scanning.value = false
  }
}

/** lignes du détail d'un scan : statut, fichier (identifiant du personnage ou du coffre), message d'erreur */
function detailLines(details: string) {
  return details.split('\n').map((line) => {
    const [status, owner, message] = line.split('\t')
    // « … » : détail tronqué
    // « /Azula » : personnage du dossier racine, affiché sans « / »
    return owner === undefined
      ? { status: '', owner: status, message: '' }
      : { status, owner: owner.replace(/^\//, ''), message: message ?? '' }
  })
}

function statusLabel(status: string): string {
  const key = `scans.status.${status}` as Key
  const label = t(key)
  return label === key ? status : label
}

function triggerLabel(trigger: string): string {
  const key = `scans.trigger.${trigger}` as Key
  const label = t(key)
  return label === key ? trigger : label
}
</script>

<template>
  <div class="scans-view scroll">
    <div class="page">
      <!-- ============================================================ scans -->
      <section class="card">
        <header class="card-head">
          <div>
            <h2>{{ t('scans.title') }}</h2>
            <p class="intro muted">{{ t('scans.intro') }}</p>
          </div>
          <div class="state">
            <span v-for="line in scanStatus" :key="line" class="state-line">{{ line }}</span>
          </div>
        </header>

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

        <h3 class="list-title">{{ t('scans.history') }}</h3>
        <div v-if="!scans?.items.length" class="list-empty faint">
          {{ t('scans.historyEmpty') }}
        </div>
        <ol v-else class="runs">
          <li v-for="s in scans.items" :key="s.id" class="run" :class="{ idle: !s.changed, error: s.errorCount }">
            <details>
              <summary class="row">
                <span class="when-col">{{ formatDate(instantMs(s.startedAt)) }}</span>
                <span class="badge trig" :class="s.triggerType.toLowerCase()">{{ triggerLabel(s.triggerType) }}</span>
                <span class="target muted">
                  {{
                    t('scans.content', {
                      chars: s.characterCount,
                      stashes: s.stashCount,
                      items: formatNumber(s.itemCount),
                    })
                  }}
                </span>
                <span class="result">
                  <span v-if="s.changed" class="ok">{{
                    t('scans.written', {
                      written: s.writtenFiles,
                      removed: s.removedFiles,
                    })
                  }}</span>
                  <span v-else class="faint">{{ t('scans.unchanged') }}</span>
                  <span v-if="s.errorCount" class="error-text"> · {{ t('scans.errors', { n: s.errorCount }) }}</span>
                </span>
                <span class="dur faint">{{ formatDuration(s.durationMs) }}</span>
              </summary>
              <div class="files">
                <div class="files-title faint">
                  {{ t('scans.reparsed', { reparsed: s.reparsedFiles, cached: s.cachedFiles }) }}
                  <template v-if="s.fullRewrite"> · {{ t('scans.fullRewrite') }}</template>
                  · <code>{{ s.savesDir }}</code>
                </div>
                <ul v-if="s.details">
                  <li v-for="(d, i) in detailLines(s.details)" :key="i" :class="d.status.toLowerCase()">
                    <span v-if="d.status" class="status">{{ statusLabel(d.status) }}</span>
                    <code>{{ d.owner }}</code>
                    <span v-if="d.message" class="error-text"> — {{ d.message }}</span>
                  </li>
                </ul>
                <div v-else class="faint">{{ t('scans.noFileChange') }}</div>
              </div>
            </details>
          </li>
        </ol>
        <HistoryPager
          v-if="scans && scans.total > 0"
          :total="scans.total"
          :page="scans.page"
          :size="size"
          @update:page="setPage"
          @update:size="setSize"
        />
      </section>
    </div>
  </div>
</template>

<style scoped>
.scans-view {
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
.list-title {
  font-size: 14px;
  color: var(--muted);
  margin: 16px 0 8px;
  font-family: inherit;
  text-transform: uppercase;
  letter-spacing: 0.06em;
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
.row {
  display: grid;
  grid-template-columns: 150px 120px minmax(120px, 1fr) minmax(200px, 2fr) 60px;
  align-items: center;
  gap: 12px;
  padding: 7px 12px;
  font-size: 13px;
}
/* fenêtre étroite (la ligne demande environ 810 px de fenêtre) : date, déclencheur et durée sur la première ligne,
   puis le contenu et le résultat chacun sur sa ligne */
@media (max-width: 900px) {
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
.badge.trig.scheduled {
  color: #9fc7e8;
  border-color: #2f4a61;
}
.badge.trig.live {
  color: #ffcc66;
  border-color: #6b5320;
}
.list-empty {
  padding: 10px 0;
}
.badge.trig.manual {
  color: var(--gold);
  border-color: var(--gold-dim);
}
.when-col {
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
summary {
  cursor: pointer;
  list-style: none;
}
summary::-webkit-details-marker {
  display: none;
}
summary:hover {
  background: var(--panel-2);
}
summary .when-col::before {
  content: '▸';
  color: var(--faint);
  display: inline-block;
  width: 12px;
}
details[open] > summary .when-col::before {
  content: '▾';
}
.files {
  padding: 4px 12px 12px 36px;
  font-size: 12.5px;
}
.files-title {
  margin-bottom: 6px;
}
.files ul {
  margin: 0;
  padding: 0;
  list-style: none;
  columns: 2 320px;
}
.files li {
  break-inside: avoid;
  padding: 1px 0;
}
code {
  font-size: 11.5px;
}
.status {
  display: inline-block;
  min-width: 74px;
  font-size: 11.5px;
  color: var(--muted);
}
li.new .status {
  color: #9fd49a;
}
li.modified .status,
li.rewritten .status {
  color: #9fc7e8;
}
li.removed .status {
  color: #e5c88f;
}
li.error .status {
  color: var(--error);
}
</style>
