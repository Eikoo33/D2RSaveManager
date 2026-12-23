<script setup lang="ts">
import { computed } from 'vue'
import { instantMs } from '../api'
import HistoryPager from './HistoryPager.vue'
import { formatDayOf, formatDuration, formatTime, t, tCount, type Key } from '../i18n'
import { contentRead, scans, triggerLabel } from '../scans'

// History of the Scans tab, in its main window under the state: the scans of the page read by the tab (scans.ts), which
// scroll alone, and their pager in the foot of the window.

const runs = computed(() => scans.runs.history)

/** scans of the page, each with its local time, and with its day when it is the first one of that day in the page */
const rows = computed(() => {
  let last = ''
  return (runs.value?.items ?? []).map((s) => {
    const at = instantMs(s.startedAt)
    const day = formatDayOf(at)
    const firstOfDay = day !== last
    last = day
    return { s, time: formatTime(at), day: firstOfDay ? day : '' }
  })
})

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
</script>

<template>
  <h3 class="section-title list-title">{{ t('scans.history') }}</h3>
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
      {{ t('scans.historyEmpty') }}
    </div>
    <ol v-else class="runs">
      <template v-for="{ s, time, day } in rows" :key="s.id">
        <li v-if="day" class="day">{{ day }}</li>
        <li class="history-row" :class="{ idle: !s.changed, error: s.errorCount }">
          <details>
            <summary class="row">
              <span class="when-col">{{ time }}</span>
              <span class="badge trigger-badge" :class="s.triggerType.toLowerCase()">{{
                triggerLabel(s.triggerType)
              }}</span>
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
              <span class="target muted">{{ contentRead(s) }}</span>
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
.run {
  border-bottom: 1px solid var(--border);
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
.run.error {
  background: color-mix(in srgb, var(--red) 6%, transparent);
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
.ok {
  color: var(--ok);
}
.badge.trig {
  justify-self: start;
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
