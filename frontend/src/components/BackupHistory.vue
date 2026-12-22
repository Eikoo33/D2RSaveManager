<script setup lang="ts">
import { computed } from 'vue'
import { instantMs, type BackupRun } from '../api'
import { backups, causes } from '../backups'
import HistoryPager from './HistoryPager.vue'
import { formatBytes, formatDate, formatDuration, formatNumber, t, tCount, type Key } from '../i18n'

// History window of the Backups tab: the runs of the page read by the tab (backups.ts), and their pager in its foot.

const runs = computed(() => backups.runs.history)

function gitLabel(r: BackupRun): string {
  if (r.gitStatus === 'PUSHED' && !r.gitCommit) return t('backup.gitStatus.PUSHED_ONLY')
  if (r.gitStatus === 'ERROR' && r.gitCommit) return t('backup.gitStatus.PUSH_FAILED', { commit: r.gitCommit })
  return t(`backup.gitStatus.${r.gitStatus}` as Key, { commit: r.gitCommit ?? '' })
}

function triggerLabel(trigger: string): string {
  return t(`backup.trigger.${trigger}` as Key)
}

/** last folder of the path (YYYYMMDD-ROTW) */
function lastSegment(path: string): string {
  return path.slice(Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\')) + 1)
}

/** folders filled by a copy, by name (`20261218-ROTW, 20261218-EXPANSION`), or a dash if there is none */
function targetNames(dirs: string[]): string {
  return dirs.map(lastSegment).join(', ') || '—'
}

function copiedList(names: string): string[] {
  return names.split('\n')
}
</script>

<template>
  <section class="history window">
    <h2 class="window-title">{{ t('backup.history') }}</h2>
    <div class="window-body">
      <div v-if="!runs?.items.length" class="list-empty faint">
        {{ t('backup.historyEmpty') }}
      </div>
      <ol v-else class="runs">
        <li
          v-for="r in runs.items"
          :key="r.id"
          class="history-row"
          :class="{ error: r.error, idle: !r.error && !r.copiedFiles }"
        >
          <details :class="{ plain: !r.copiedNames && !r.gitMessage }">
            <summary>
              <span class="when-col">{{ formatDate(instantMs(r.startedAt)) }}</span>
              <span class="badge trigger-badge" :class="r.triggerType.toLowerCase()">{{
                triggerLabel(r.triggerType)
              }}</span>
              <span class="target" :title="r.targetDirs.join('\n') || undefined">
                {{ targetNames(r.targetDirs) }}
                <span v-if="r.createdFolder" class="badge new">{{ t('backup.newFolder') }}</span>
              </span>
              <span class="result">
                <!-- the whole run failed: no file to count, only its cause -->
                <template v-if="!r.error || r.copiedFiles || r.unchangedFiles">
                  <span v-if="r.copiedFiles" class="ok">
                    {{
                      tCount('backup.copied', r.copiedFiles, {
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
                  <span v-else class="muted">{{
                    tCount('backup.nothing', r.unchangedFiles, { n: formatNumber(r.unchangedFiles) })
                  }}</span>
                  {{ ' '
                  }}<span v-if="r.failedFiles" class="error-text" :title="r.error as string">
                    · {{ tCount('backup.failed', r.failedFiles, { n: r.failedFiles }) }}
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
              <span v-for="cause in causes(r)" :key="cause" class="history-cause">{{ cause }}</span>
            </summary>
            <div v-if="r.copiedNames || r.gitMessage" class="files">
              <template v-if="r.copiedNames">
                <div class="files-title faint">{{ t('backup.files') }} —</div>
                <!-- one filled dated folder per line -->
                <ul class="dirs">
                  <li v-for="d in r.targetDirs" :key="d">
                    <code>{{ d }}</code>
                  </li>
                </ul>
                <ul class="names">
                  <li v-for="f in copiedList(r.copiedNames)" :key="f">
                    <code>{{ f }}</code>
                  </li>
                </ul>
              </template>
              <div v-if="r.error" class="error-text">{{ r.error }}</div>
              <div v-if="r.gitMessage" :class="r.gitStatus === 'ERROR' ? 'error-text' : 'faint'" class="git-msg">
                {{ r.gitMessage }}
              </div>
            </div>
          </details>
        </li>
      </ol>
    </div>
    <HistoryPager
      v-if="runs && runs.total > 0"
      :total="runs.total"
      :page="runs.page"
      :size="backups.runs.size"
      @update:page="backups.runs.setPage"
      @update:size="backups.runs.setSize"
    />
  </section>
</template>

<style scoped>
.window-body {
  padding: 6px 8px 0;
}
.list-empty {
  padding: 10px 0;
}
.runs {
  list-style: none;
  margin: 0;
  padding: 0;
}
.history-row:last-child {
  border-bottom: none;
}
summary {
  display: grid;
  grid-template-columns: 150px 120px minmax(120px, 1fr) minmax(200px, 2fr) 60px;
  align-items: center;
  gap: 2px 12px;
  padding: 7px 12px;
  font-size: 13px;
}
/* narrow window (the line needs a window of about 810 px): date, trigger and duration on the first line, then the
   target folder, the result and each cause of a failure on its own line */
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
  .trigger-badge {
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
  .history-cause {
    grid-column: 1 / -1;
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
details.plain summary .when-col {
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
.history-row.idle .when-col,
.history-row.idle .target {
  color: var(--muted);
}
.ok {
  color: var(--ok);
}
code {
  font-size: 11.5px;
}
.badge.new {
  margin-left: 6px;
  color: var(--ok);
  border-color: var(--ok-border);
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
  color: var(--ok);
  border-color: var(--ok-border);
}
.badge.git.error {
  color: var(--error);
  border-color: #6b2f2a;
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
}
.files ul.dirs {
  margin-bottom: 4px;
  list-style: none;
}
.files ul.names {
  columns: 3 220px;
}
</style>
