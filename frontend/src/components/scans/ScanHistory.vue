<script setup lang="ts">
import { computed } from 'vue'
import { instantMs, type ScanRun } from '../../api'
import HistoryPager from '../common/HistoryPager.vue'
import OwnerLink from '../common/owner/OwnerLink.vue'
import { formatDayOf, formatDuration, formatTime, t, tCount, type Key } from '../../i18n'
import { contentRead, scans, setHideUnchanged, triggerLabel } from '../../scans'

// History of the Scans tab, in its main window under the state: the scans of the page read by the tab (scans.ts), which
// scroll alone, and their pager in the foot of the window.

const runs = computed(() => scans.runs.history)

const hideUnchanged = computed({ get: () => scans.hideUnchanged, set: setHideUnchanged })

/** scans of the page, each with its local time, and with its day when it is the first one of that day in the page */
const rows = computed(() => {
  let last = ''
  return (runs.value?.items ?? []).map((s) => {
    const at = instantMs(s.startedAt)
    const day = formatDayOf(at)
    const firstOfDay = day !== last
    last = day
    return { s, time: formatTime(at), day: firstOfDay ? day : '', lists: detailOf(s) }
  })
})

/** a line of the detail of a scan: status, owner of the file, why it could not be read */
interface DetailLine {
  status: string
  /** identifier of the owner in the API; '' for "…", the mark of a detail cut by the server */
  id: string
  /** the same without the "/" of the root folder */
  name: string
  message: string
}

function detailLines(details: string): DetailLine[] {
  return details.split('\n').map((line) => {
    const [status, id, message = ''] = line.split('\t')
    return id === undefined
      ? { status: '', id: '', name: status, message }
      : { status, id, name: id.replace(/^\//, ''), message }
  })
}

/** lists of the detail of a scan: the files that could not be read, then the others; an empty list is left out */
function detailOf(run: ScanRun) {
  const lines = run.details ? detailLines(run.details) : []
  return [
    { kind: 'problems', lines: lines.filter((line) => line.status === 'ERROR') },
    { kind: 'others', lines: lines.filter((line) => line.status !== 'ERROR') },
  ].filter((list) => list.lines.length)
}

function statusLabel(status: string): string {
  const key = `scans.status.${status}` as Key
  const label = t(key)
  return label === key ? status : label
}
</script>

<template>
  <h3 class="section-title list-title">{{ t('scans.history') }}</h3>
  <!-- always there: it is the only way back from a filtered list left empty -->
  <div class="filter">
    <label class="check">
      <input v-model="hideUnchanged" type="checkbox" />
      <span>{{ t('scans.hideUnchanged') }}</span>
    </label>
    <span class="field-hint">{{ t('scans.hideUnchangedHint') }}</span>
  </div>
  <p v-if="rows.length" class="counts-hint field-hint">{{ t('scans.countsHint') }}</p>
  <!-- above the list, which scrolls: the headers stay visible -->
  <div v-if="rows.length" class="columns-line">
    <div class="columns row">
      <span>{{ t('scans.column.time') }}</span>
      <span>{{ t('scans.column.trigger') }}</span>
      <span>{{ t('scans.column.result') }}</span>
      <span class="target">{{ t('scans.column.content') }}</span>
      <span class="dur">{{ t('scans.column.duration') }}</span>
    </div>
  </div>
  <div class="window-body">
    <div v-if="!rows.length" class="list-empty faint">
      {{ t(hideUnchanged ? 'scans.changedEmpty' : 'scans.historyEmpty') }}
    </div>
    <ol v-else class="runs">
      <template v-for="{ s, time, day, lists } in rows" :key="s.id">
        <li v-if="day" class="day">{{ day }}</li>
        <li class="history-row" :class="{ idle: !s.changed, error: s.errorCount }">
          <details>
            <summary class="row">
              <span class="when-col">{{ time }}</span>
              <span class="badge trigger-badge" :class="s.triggerType.toLowerCase()">{{
                triggerLabel(s.triggerType)
              }}</span>
              <span class="result">
                <span v-if="s.changed" class="changed"
                  >{{ tCount('scans.written', s.writtenFiles, { written: s.writtenFiles }) }},
                  {{ tCount('scans.removed', s.removedFiles, { removed: s.removedFiles }) }}</span
                >
                <span v-else class="faint">{{ t('scans.unchanged') }}</span>
                <span v-if="s.errorCount" class="error-text">
                  · {{ tCount('scans.errors', s.errorCount, { n: s.errorCount }) }}</span
                >
              </span>
              <span class="target muted">{{ contentRead(s) }}</span>
              <span class="dur faint">{{ formatDuration(s.durationMs) }}</span>
            </summary>
            <div class="files">
              <ul v-for="list in lists" :key="list.kind" :class="list.kind">
                <li v-for="d in list.lines" :key="d.id" :class="d.status.toLowerCase()">
                  <span v-if="d.status" class="status">{{ statusLabel(d.status) }}</span>
                  {{ ' '
                  }}<OwnerLink
                    v-if="scans.owners[d.id]"
                    :owner-type="scans.owners[d.id]"
                    :owner-id="d.id"
                    :name="d.name"
                  />
                  <span v-else class="owner">{{ d.name }}</span>
                  <span v-if="d.message" class="error-text"> — {{ d.message }}</span>
                </li>
              </ul>
              <div v-if="!s.details" class="no-file faint">{{ t('scans.noFileChange') }}</div>
              <div class="files-title faint">
                {{ tCount('scans.reparsed', s.reparsedFiles, { reparsed: s.reparsedFiles }) }},
                {{ tCount('scans.cached', s.cachedFiles, { cached: s.cachedFiles }) }}
                <template v-if="s.fullRewrite"> · {{ t('scans.fullRewrite') }}</template>
                · <code>{{ s.savesDir }}</code>
              </div>
            </div>
          </details>
        </li>
      </template>
    </ol>
  </div>
  <HistoryPager
    v-if="runs && runs.total > 0"
    :total="runs.total"
    :page="runs.page"
    :size="scans.runs.size"
    @update:page="scans.runs.setPage"
    @update:size="scans.runs.setSize"
  />
</template>

<style scoped>
.list-title {
  flex: none;
  margin: 14px 16px 0;
}
/* the hint follows its box on the same line, or goes under it when the window is too narrow */
.filter {
  flex: none;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 2px 14px;
  margin: 8px 18px 0;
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
.counts-hint {
  flex: none;
  margin: 6px 18px 0;
}
/* the headers and the list leave the same room for the scroll bar of the list: the columns stay aligned */
.columns-line {
  flex: none;
  overflow: hidden;
  scrollbar-gutter: stable;
  padding: 0 16px;
}
.window-body {
  scrollbar-gutter: stable;
  padding: 0 16px;
}
.runs {
  list-style: none;
  margin: 0;
  padding: 0;
}
/* day of the scans under it */
.day {
  padding: 7px 12px 5px;
  font-size: 12.5px;
  font-variant-numeric: tabular-nums;
  color: var(--muted);
  background: var(--panel);
  border-bottom: 1px solid var(--border);
}
.history-row:last-child {
  border-bottom: none;
}
.row {
  display: grid;
  grid-template-columns: 116px 110px minmax(250px, 1.2fr) minmax(210px, 1fr) 60px;
  align-items: center;
  gap: 12px;
  padding: 7px 12px;
  font-size: 13px;
}
.columns {
  font-size: 12px;
  color: var(--muted);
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
.history-row.idle .when-col,
.history-row.idle .target {
  color: var(--muted);
}
.changed {
  font-weight: 600;
}
.list-empty {
  padding: 10px 0;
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
/* under the trigger of the row: its first column, then the gap */
.files {
  padding: 8px 12px 14px 140px;
  font-size: 13px;
}
.files ul {
  margin: 0 0 8px;
  padding: 0;
  list-style: none;
}
.files li {
  padding: 2px 0;
  overflow-wrap: anywhere;
}
/* one unreadable file per line, with its reason; the others in columns */
.others {
  columns: 3 220px;
}
.others li {
  break-inside: avoid;
}
.files .owner-link {
  color: var(--gold-pale);
}
.no-file {
  margin-bottom: 8px;
}
.files-title {
  font-size: 12.5px;
  overflow-wrap: anywhere;
}
code {
  font-size: 11.5px;
}
.status {
  display: inline-block;
  min-width: 92px;
  font-size: 12px;
  color: var(--muted);
}
li.new .status {
  color: var(--text);
}
li.modified .status,
li.rewritten .status {
  color: var(--automatic);
}
li.removed .status {
  color: var(--gold-pale);
}
li.error .status {
  color: var(--error);
}
/* narrow page: the content read goes under the result, on a second line of the row */
@container settings-page (width <= 1300px) {
  .row {
    grid-template-columns: 116px 110px minmax(0, 1fr) 60px;
    grid-template-areas:
      'when trig result dur'
      '. . target target';
    row-gap: 3px;
  }
  .columns .target {
    display: none;
  }
  .target {
    grid-area: target;
  }
}
</style>
