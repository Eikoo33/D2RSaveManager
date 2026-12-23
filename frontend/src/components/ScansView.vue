<script setup lang="ts">
import { computed } from 'vue'
import { instantMs } from '../api'
import HistoryPager from './HistoryPager.vue'
import ScanSettings from './ScanSettings.vue'
import ScanState from './ScanState.vue'
import { usePolling } from '../polling'
import { toastError } from '../store'
import { refreshScans, scans as state } from '../scans'
import { formatDate, formatDuration, formatNumber, t, tCount, type Key } from '../i18n'

// Scans tab: settings of the automatic scan and of the continuous scan, history of the scans.
const scans = computed(() => state.runs.history)
async function load() {
  try {
    await state.runs.load()
  } catch (e) {
    toastError(e)
  }
}

usePolling(load, refreshScans)

/** lines of the detail of a scan: status, file (identifier of the character or of the stash), error message */
function detailLines(details: string) {
  return details.split('\n').map((line) => {
    const [status, owner, message] = line.split('\t')
    // "…": truncated detail
    // "/Azula": character of the root folder, shown without "/"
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
  <div class="scans-view">
    <div class="window-page">
      <!-- ============================================================ scans -->
      <section class="card window">
        <h2 class="window-title">{{ t('scans.title') }}</h2>
        <div class="window-body">
          <ScanState />

          <ScanSettings />

          <h3 class="section-title list-title">{{ t('scans.history') }}</h3>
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
                    {{ tCount('count.characters', s.characterCount, { n: s.characterCount }) }} ·
                    {{ tCount('count.stashes', s.stashCount, { n: s.stashCount }) }} ·
                    {{ tCount('count.items', s.itemCount, { n: formatNumber(s.itemCount) }) }}
                  </span>
                  <span class="result">
                    <span v-if="s.changed" class="ok"
                      >{{ tCount('scans.written', s.writtenFiles, { written: s.writtenFiles }) }},
                      {{ tCount('scans.removed', s.removedFiles, { removed: s.removedFiles }) }}</span
                    >
                    <span v-else class="faint">{{ t('scans.unchanged') }}</span>
                    <span v-if="s.errorCount" class="error-text">
                      · {{ tCount('scans.errors', s.errorCount, { n: s.errorCount }) }}</span
                    >
                  </span>
                  <span class="dur faint">{{ formatDuration(s.durationMs) }}</span>
                </summary>
                <div class="files">
                  <div class="files-title faint">
                    {{ tCount('scans.reparsed', s.reparsedFiles, { reparsed: s.reparsedFiles }) }},
                    {{ tCount('scans.cached', s.cachedFiles, { cached: s.cachedFiles }) }}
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
            :size="state.runs.size"
            @update:page="state.runs.setPage"
            @update:size="state.runs.setSize"
          />
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.scans-view {
  height: 100%;
}
.window-body {
  padding: 14px 16px 18px;
}
.list-title {
  margin-top: 16px;
}
.runs {
  list-style: none;
  margin: 0;
  padding: 0;
}
.run {
  border-bottom: 1px solid var(--border);
}
.run:last-child {
  border-bottom: none;
}
.run.error {
  background: color-mix(in srgb, var(--red) 6%, transparent);
}
.row {
  display: grid;
  grid-template-columns: 150px 120px minmax(120px, 1fr) minmax(200px, 2fr) 60px;
  align-items: center;
  gap: 12px;
  padding: 7px 12px;
  font-size: 13px;
}
/* narrow window (the line needs a window of about 810 px): date, trigger and duration on the first line, then the
   content and the result each on its own line */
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
  color: var(--ok);
}
.badge.trig {
  justify-self: start;
}
.badge.trig.scheduled {
  color: #9fc7e8;
  border-color: #2f4a61;
}
.badge.trig.live {
  color: var(--warn);
  border-color: var(--warn-border);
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
  color: var(--ok);
}
li.modified .status,
li.rewritten .status {
  color: #9fc7e8;
}
li.removed .status {
  color: var(--gold-pale);
}
li.error .status {
  color: var(--error);
}
</style>
