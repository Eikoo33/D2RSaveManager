<script setup lang="ts">
import { computed, onActivated, ref, watch } from 'vue'
import { api, LOG_LEVELS, MAX_LOG_LINES, type LogEntry, type LogLevel, type LogSource, type LogView } from '../../api'
import { toastError } from '../../store'
import { config } from '../../config'
import { formatNumber, t, tCount } from '../../i18n'
import ButtonIcon from '../common/ButtonIcon.vue'
import SlottedText from '../common/SlottedText.vue'

// Sub-tab of the Log tab of the settings: last events of a log, the most recent on top like the histories, one block
// per day, filtered by minimum level (the chosen level and the more serious ones) and by category.

const { source } = defineProps<{ source: LogSource }>()
/** `openGeneral`: the tab that sets the level written */
const emit = defineEmits<{ openGeneral: [] }>()

/**
 * level the application writes at present (setting kept by the front end), null as long as it is not known, and for the
 * overlay, which does not follow the setting
 */
const written = computed(() => (source === 'application' && config.settings?.logLevel) || null)
/** lowest level the overlay writes, whatever the setting */
const OVERLAY_LEVEL: LogLevel = 'info'
/** opens on the level written: nothing below it is written any more. Every level while it is not known */
const level = ref<LogLevel>(source === 'overlay' ? OVERLAY_LEVEL : (written.value ?? 'debug'))
const category = ref('')
/** events asked for, and added by "Show more events" */
const STEP = 200
const lines = ref(STEP)
const view = ref<LogView | null>(null)
/** events asked for by the answer shown */
const asked = ref(0)
const error = ref('')
/** unfolded entries, by index in the response */
const expanded = ref(new Set<number>())

/** events of each day, the most recent first, each one with its index in the response */
const days = computed(() => {
  const found: { day: string; events: { entry: LogEntry; index: number; time: string }[] }[] = []
  view.value?.entries.forEach((entry, index) => {
    const [day, time] = entry.time.split(' ')
    if (found[0]?.day !== day) found.unshift({ day, events: [] })
    found[0].events.unshift({ entry, index, time })
  })
  return found
})

const countOf = (l: LogEntry['level']) => view.value!.entries.filter((entry) => entry.level === l).length

/** the answer is full: the log may hold older events, and the route can still give more */
const hasMore = computed(() => view.value!.entries.length === asked.value && asked.value < MAX_LOG_LINES)

async function load() {
  const count = lines.value
  try {
    view.value = await api.logs(
      source === 'overlay'
        ? { source, level: level.value, lines: count }
        : { level: level.value, category: category.value, lines: count },
    )
    asked.value = count
    error.value = ''
  } catch (e) {
    error.value = t('log.loadError', { error: (e as Error).message })
  }
  expanded.value = new Set()
}

/** text of an empty answer: when the filter hides no level the overlay writes, the overlay has written nothing yet */
const emptyText = computed(() =>
  source === 'overlay' && LOG_LEVELS.indexOf(level.value) >= LOG_LEVELS.indexOf(OVERLAY_LEVEL)
    ? t('log.overlayEmpty')
    : t('log.empty'),
)

/** label of an entry of the filter, marked when the level is less serious than the one written at present */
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

const openFolder = () => api.openLogFolder().catch(toastError)

// each time its sub-tab opens, the first one included (LogPanel keeps the list alive)
onActivated(load)
watch([level, category, lines], load)
</script>

<template>
  <div class="log-list">
    <div class="filters">
      <label class="form-field">
        <span class="field-label">{{ t('log.minLevel') }}</span>
        <select v-model="level">
          <option v-for="l in LOG_LEVELS" :key="l" :value="l">{{ levelLabel(l) }}</option>
        </select>
      </label>
      <label v-if="source === 'application'" class="form-field">
        <span class="field-label">{{ t('log.category') }}</span>
        <select v-model="category">
          <option value="">{{ t('log.allCategories') }}</option>
          <option v-for="c in view?.categories" :key="c" :value="c">{{ c }}</option>
        </select>
      </label>
      <button type="button" @click="load">
        <ButtonIcon name="refresh" />
        {{ t('log.refresh') }}
      </button>
      <button type="button" class="open-folder" @click="openFolder">
        <ButtonIcon name="openFolder" />
        {{ t('log.openFolder') }}
      </button>
    </div>
    <p class="summary muted">
      <template v-if="view?.entries.length && !error">
        <span>{{ tCount('log.shown', view.entries.length, { n: formatNumber(view.entries.length) }) }}</span>
        <span class="counts">
          <b>{{ tCount('log.errors', countOf('ERROR'), { n: formatNumber(countOf('ERROR')) }) }}</b>
          {{ ' ' }}
          <b>{{ tCount('log.warnings', countOf('WARN'), { n: formatNumber(countOf('WARN')) }) }}</b>
        </span>
      </template>
      <span v-if="written">
        <SlottedText :text="t('log.writtenLevel')">
          <template #level><b>{{ t(`log.level.${written}`) }}</b></template>
          <template #tab>
            <button type="button" class="link" @click="emit('openGeneral')">{{ t('settings.tab.general') }}</button>
          </template>
        </SlottedText>
      </span>
    </p>
    <p v-if="error" class="error-text">{{ error }}</p>
    <p v-else-if="!view" class="empty faint">{{ t('loading') }}</p>
    <p v-else-if="!view.entries.length" class="empty faint">{{ emptyText }}</p>
    <!-- the only part of the tab that scrolls -->
    <div v-else class="table-wrap">
      <table>
        <thead>
          <tr>
            <th>{{ t('log.time') }}</th>
            <th>{{ t('log.level') }}</th>
            <th v-if="source === 'application'">{{ t('log.category') }}</th>
            <th>{{ t('log.message') }}</th>
          </tr>
        </thead>
        <tbody>
          <template v-for="{ day, events } in days" :key="day">
            <tr class="day">
              <td :colspan="source === 'application' ? 4 : 3">{{ day }}</td>
            </tr>
            <template v-for="{ entry, index, time } in events" :key="index">
              <tr class="entry" :class="{ error: entry.level === 'ERROR', warn: entry.level === 'WARN' }">
                <td class="time">{{ time }}</td>
                <td class="level" :class="{ 'error-text': entry.level === 'ERROR' }">
                  {{ t(`log.level.${entry.level.toLowerCase() as LogLevel}`) }}
                </td>
                <td v-if="source === 'application'" class="category">{{ entry.category }}</td>
                <td class="message" :class="{ 'error-text': entry.level === 'ERROR' }">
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
                <td :colspan="source === 'application' ? 3 : 2" />
                <td>
                  <pre>{{ entry.details.join('\n') }}</pre>
                </td>
              </tr>
            </template>
          </template>
        </tbody>
      </table>
      <button v-if="hasMore" type="button" class="more" @click="lines = asked + STEP">{{ t('log.showMore') }}</button>
    </div>
  </div>
</template>

<style scoped>
/* fills the height left by the sub-tabs */
.log-list {
  flex: 1 1 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.log-list > p {
  margin: 0;
}
.filters {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 8px 12px;
}
.open-folder {
  margin-left: auto;
}
.summary {
  display: flex;
  flex-wrap: wrap;
  gap: 2px 18px;
  font-size: 13px;
}
.summary b {
  font-weight: 600;
  color: var(--text);
}
.counts {
  display: inline-flex;
  gap: 12px;
}
/* a link inside a sentence: underlined at rest, to be told from the words around it */
.summary .link {
  color: var(--gold-pale);
  text-decoration-color: var(--gold-deep);
}
.table-wrap {
  flex: 1 1 0;
  min-height: 0;
  overflow: auto;
  border: 1px solid var(--border);
}
table {
  width: 100%;
  border-collapse: collapse;
  font-size: 13px;
}
th {
  position: sticky;
  top: 0;
  background: var(--panel);
  color: var(--muted);
  font-weight: normal;
  text-align: left;
}
th,
td {
  padding: 5px 10px;
  vertical-align: top;
}
.day,
.entry {
  border-top: 1px solid var(--border);
}
.day > td {
  background: var(--panel-2);
  color: var(--muted);
}
.time {
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
.level,
.category {
  white-space: nowrap;
}
.category {
  color: var(--muted);
}
/* an error and a warning are found by the edge of their row, not only by a word */
.error > td:first-child {
  box-shadow: inset 3px 0 0 var(--game-red);
}
.warn > td:first-child {
  box-shadow: inset 3px 0 0 var(--warn);
}
.entry.error {
  background: color-mix(in srgb, var(--game-red) 7%, transparent);
}
.error > .level {
  font-weight: 600;
}
.warn > .level {
  color: var(--warn);
}
.message {
  overflow-wrap: anywhere;
}
.message button {
  margin-left: 8px;
  color: var(--text);
}
pre {
  margin: 0;
  font-size: 12px;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  color: var(--muted);
}
/* after the oldest event, where the reading stops */
.more {
  display: block;
  margin: 10px auto;
}
</style>
