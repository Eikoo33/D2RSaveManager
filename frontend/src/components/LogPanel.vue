<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { api, LOG_LEVELS, type LogEntry, type LogLevel, type LogView } from '../api'
import { toastError } from '../store'
import { t } from '../i18n'

// Onglet Journal des réglages : dernières lignes du journal, la plus récente en haut comme les historiques,
// filtrées par niveau minimal (le niveau choisi et les plus graves) et par catégorie.
const level = ref<LogLevel>('debug')
const category = ref('')
const view = ref<LogView | null>(null)
const error = ref('')
/** niveau que le backend écrit actuellement (réglage), null tant qu'il n'est pas connu */
const written = ref<LogLevel | null>(null)
/** entrées dépliées, par indice dans la réponse */
const expanded = ref(new Set<number>())

/** entrées avec leur indice dans la réponse, la plus récente d'abord */
function newestFirst(entries: LogEntry[]) {
  return entries.map((entry, index) => ({ entry, index })).reverse()
}

async function load() {
  // le réglage est relu à chaque lecture : un niveau enregistré entre-temps est reflété
  const settings = api.settings().then((s) => s.logLevel, () => null)
  try {
    view.value = await api.logs({ level: level.value, category: category.value })
    error.value = ''
  } catch (e) {
    error.value = t('log.loadError', { error: (e as Error).message })
  }
  expanded.value = new Set()
  written.value = await settings
}

/** libellé d'une entrée du filtre, marqué si le niveau est moins grave que celui écrit actuellement */
function levelLabel(l: LogLevel) {
  const label = t(`log.minLevel.${l}`)
  return written.value && LOG_LEVELS.indexOf(l) > LOG_LEVELS.indexOf(written.value)
    ? t('log.notWritten', { label })
    : label
}

function toggle(index: number) {
  const next = new Set(expanded.value)
  if (!next.delete(index)) next.add(index)
  expanded.value = next
}

async function openFolder() {
  try {
    await api.openLogFolder()
  } catch (e) {
    toastError(e)
  }
}

onMounted(load)
watch([level, category], load)
</script>

<template>
  <div class="log-panel">
    <div class="filters">
      <label>
        <span>{{ t('log.minLevel') }}</span>
        <select v-model="level">
          <option v-for="l in LOG_LEVELS" :key="l" :value="l">{{ levelLabel(l) }}</option>
        </select>
      </label>
      <label>
        <span>{{ t('log.category') }}</span>
        <select v-model="category">
          <option value="">{{ t('log.allCategories') }}</option>
          <option v-for="c in view?.categories" :key="c" :value="c">{{ c }}</option>
        </select>
      </label>
      <button type="button" @click="load">{{ t('log.refresh') }}</button>
      <button type="button" @click="openFolder">{{ t('log.openFolder') }}</button>
    </div>
    <p class="hierarchy faint">{{ t('log.hierarchy') }}</p>
    <p v-if="written" class="written faint">{{ t('log.writtenLevel', { level: t(`log.level.${written}`) }) }}</p>
    <p v-if="error" class="error-text">{{ error }}</p>
    <p v-else-if="!view" class="empty faint">{{ t('loading') }}</p>
    <p v-else-if="!view.entries.length" class="empty faint">{{ t('log.empty') }}</p>
    <div v-else class="table-wrap">
      <table>
        <thead>
          <tr>
            <th class="time">{{ t('log.time') }}</th>
            <th class="level">{{ t('log.level') }}</th>
            <th class="category">{{ t('log.category') }}</th>
            <th>{{ t('log.message') }}</th>
          </tr>
        </thead>
        <tbody>
          <template v-for="{ entry, index } in newestFirst(view.entries)" :key="index">
            <tr class="entry">
              <td class="time">{{ entry.time }}</td>
              <td
                class="level"
                :class="{ 'error-text': entry.level === 'ERROR', warn: entry.level === 'WARN' }"
              >
                {{ t(`log.level.${entry.level.toLowerCase() as LogLevel}`) }}
              </td>
              <td class="category">{{ entry.category }}</td>
              <td class="message">
                {{ entry.message }}
                <button
                  v-if="entry.details.length"
                  type="button"
                  class="small"
                  :aria-expanded="expanded.has(index)"
                  @click="toggle(index)"
                >
                  {{ t('log.details', { n: entry.details.length }) }}
                </button>
              </td>
            </tr>
            <tr v-if="expanded.has(index)" class="details">
              <td colspan="4">
                <pre>{{ entry.details.join('\n') }}</pre>
              </td>
            </tr>
          </template>
        </tbody>
      </table>
    </div>
  </div>
</template>

<style scoped>
.log-panel {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.filters {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 8px 12px;
}
.filters label {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.filters label > span {
  color: var(--muted);
}
.hierarchy,
.written,
.empty {
  margin: 0;
}
.table-wrap {
  max-height: 60vh;
  overflow: auto;
  border: 1px solid var(--border);
  border-radius: 8px;
}
table {
  width: 100%;
  border-collapse: collapse;
  font-size: 12.5px;
}
th {
  position: sticky;
  top: 0;
  background: var(--panel-2);
  color: var(--muted);
  font-weight: normal;
  text-align: left;
}
th,
td {
  padding: 5px 10px;
  vertical-align: top;
}
tr.entry {
  border-top: 1px solid var(--border);
}
.time {
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
.level,
.category {
  white-space: nowrap;
}
/* avertissement : le jaune des avertissements (ui-design.md) */
.level.warn {
  color: #ffcc66;
}
.message {
  overflow-wrap: anywhere;
}
.message button {
  margin-left: 8px;
}
pre {
  margin: 0;
  font-size: 11.5px;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  color: var(--muted);
}
</style>
