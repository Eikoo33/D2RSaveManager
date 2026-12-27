<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, useTemplateRef, watch } from 'vue'
import { type CatalogueMatch, instantMs, type ItemGroup } from '../api'
import { noSaveInMode } from '../gameMode'
import { formatDate, formatDayOf, formatHour, t, tCount, tItem } from '../i18n'
import { useListKeys } from '../listKeys'
import { isCommand, overlaySearch as search, QUICK_FILTERS, type QuickFilter, searchOverlay } from '../overlaySearch'
import {
  defaultCommand,
  forgetAnswers,
  matchingCommands,
  overlayBackup,
  type OverlayCommand,
  overlayScan,
} from '../overlayCommands'
import { usePostedHeight } from '../overlayHeight'
import { type CopyKey, openCopiesList, openedCard } from '../overlayOrders'
import { recentSearches, rememberSearch } from '../overlayRecent'
import { sendToShell } from '../overlayShell'
import { copiesId, copiesOf, isReference, referenceId } from '../overlayViews'
import { store } from '../store'
import OverlayAnswer from './OverlayAnswer.vue'
import OverlayButton from './OverlayButton.vue'
import OverlayResult from './OverlayResult.vue'
import OverlaySurface from './OverlaySurface.vue'

/** Open overlay: the search of an item. The field keeps the keyboard, whatever is clicked. */
const field = ref<HTMLInputElement | null>(null)
const takeKeyboard = () => field.value!.focus()
// the page stays loaded while its window is hidden: the window gets the keyboard again each time it shows
onMounted(() => {
  takeKeyboard()
  window.addEventListener('focus', takeKeyboard)
})
onUnmounted(() => window.removeEventListener('focus', takeKeyboard))

const typed = computed(() => search.q.trim())
/** what the text asks for: the recent searches while it is blank */
const mode = computed(() => {
  if (!typed.value) return 'recent'
  return isCommand(typed.value) ? 'commands' : 'results'
})
/** key of the chosen line of a list that is not the results */
const chosenLine = ref<string | null>(null)
/** Enter was pressed on a command that is not available yet */
const refused = ref(false)

let timer: number | undefined
watch([() => search.q, () => search.filter, () => store.revision], ([q], [before]) => {
  clearTimeout(timer)
  if (q !== before) {
    chosenLine.value = null
    refused.value = false
    if (typed.value) forgetAnswers()
    scroller.value!.scrollTop = 0
  }
  // a blank text and a command have nothing to wait for: the rows or the reason of a failure leave at once
  if (q !== before && mode.value === 'results') timer = window.setTimeout(searchOverlay, 220)
  else void searchOverlay()
})
function closeCopiesList() {
  if (openCopiesList.value === null) return
  sendToShell({ type: 'closeCopies' })
  // at once, not when the window says it: the keys are for the panel again
  openCopiesList.value = null
}
// an open list holds the copies of the search that opened it: it would no longer be the one of its row
watch([typed, () => search.filter], closeCopiesList)
// the settings take the place of the search: nothing would give the keys to the list any more
onUnmounted(closeCopiesList)
// a failed search is tried again at each status that the backend answers: the revision does not change when it comes
// back with the same saves
watch(
  () => store.status,
  () => {
    if (search.error || search.catalogueError) void searchOverlay()
  },
)
// the saves may have changed while the panel was closed
onMounted(searchOverlay)

function clearText() {
  search.q = ''
  takeKeyboard()
}

const filters = (Object.keys(QUICK_FILTERS) as QuickFilter[]).map((id) => ({
  id,
  // a quality is written in the language of the items, like on the rows
  label: () => (id === 'all' ? t('items.all') : tItem(`overlay.filter.${id}`)),
}))
function filterBy(id: QuickFilter) {
  search.filter = id
  takeKeyboard()
}

const rows = computed(() => search.results?.entries ?? [])
/** the rows of an entry: a runeword has one per family of bases, a rune one per place */
const rowsOf = ({ key }: CatalogueMatch) => rows.value.filter((g) => g.catalogueKey === key)
const matches = computed(() => search.catalogue.map((entry) => ({ entry, keys: rowsOf(entry).map((g) => g.key) })))
/** the entry of each row that is alone to show it: the row says what the line of the entry would */
const merged = computed(
  () => new Map(matches.value.filter(({ keys }) => keys.length === 1).map(({ entry, keys }) => [keys[0], entry])),
)
/** lines among the rows, a few: whether the player has what the text names. The panel keeps room for the rows */
const MAX_ANSWERS = 5
/** the entries that are not one row, those owned first: the player has no copy to show, or several rows share them */
const unmerged = computed(() => {
  const others = matches.value.filter(({ keys }) => keys.length !== 1)
  return [...others.filter(({ entry }) => entry.copyCount), ...others.filter(({ entry }) => !entry.copyCount)]
})
const answers = computed(() => unmerged.value.slice(0, MAX_ANSWERS))
const moreAnswers = computed(() => unmerged.value.length - answers.value.length)
/**
 * What the player owns comes first: the lines without a row, then the rows. The line of an entry with several rows is
 * just above the first one. The lines without a copy are under the rows.
 */
const answersAbove = computed(() => answers.value.filter(({ entry, keys }) => entry.copyCount && !keys.length))
const totals = computed(() => new Map(answers.value.map(({ entry, keys }) => [keys[0], entry])))
const answersBelow = computed(() => answers.value.filter(({ entry }) => !entry.copyCount))

/** a line of the list shown: its key, and what it does once chosen. Without `run`, it cannot be chosen */
interface Line {
  id: string
  run?: () => void
}
function choose(key: string) {
  rememberSearch(typed.value)
  search.selected = key
}
/** first copy of the open list, whose card the panel has opened */
let firstListed = ''
/**
 * Opens the card of the copy found, which may not be the first one of the item, and closes the list of another row.
 * With several copies found, asks for the list to choose from, with the text that found them, and for the card of its
 * first copy. The window opens the list in place of the one of another row, or closes it when it shows already: the
 * card then goes with it. The window puts each new card in place of the last one that is not pinned.
 */
function openRow({ key, items }: ItemGroup) {
  choose(key)
  if (items.length === 1) {
    closeCopiesList()
    openedCard.value = { itemId: key, copy: items[0].id }
    return sendToShell({ type: 'openCard', ...openedCard.value })
  }
  openedCard.value = null
  const list = copiesId(key, typed.value)
  const closes = openCopiesList.value === list
  openCopiesList.value = list
  firstListed = items[0].id
  sendToShell({ type: 'openCopies', itemId: list })
  sendToShell(closes ? { type: 'closeCards' } : { type: 'openCard', itemId: key, copy: items[0].id })
}
// a row chosen just after a keystroke: its list has the copies of the new text at once, but its card is the one of the
// former text. The answer to the new text gives the first copy of the list
watch(
  () => search.answered,
  () => {
    if (openCopiesList.value === null) return
    const { key } = copiesOf(openCopiesList.value)
    const first = rows.value.find((group) => group.key === key)?.items[0].id
    if (!first) closeCopiesList()
    else if (first !== firstListed) sendToShell({ type: 'openCard', itemId: key, copy: first })
  },
)
/** a second click on a row with a single copy closes its card, unless it is pinned. Enter never closes it */
function clickRow(group: ItemGroup) {
  const { itemId, copy } = openedCard.value ?? {}
  if (group.items.length > 1 || itemId !== group.key || copy !== group.items[0].id) return openRow(group)
  closeOpenedCard()
}
function closeOpenedCard() {
  openedCard.value = null
  sendToShell({ type: 'closeCards' })
}
function openReference(id: string) {
  choose(id)
  closeCopiesList()
  openedCard.value = { itemId: id }
  sendToShell({ type: 'openCard', itemId: id })
}
/** the same second click as on a row with a single copy */
function clickReference(id: string) {
  if (openedCard.value?.itemId === id) closeOpenedCard()
  else openReference(id)
}
function searchAgain(text: string) {
  rememberSearch(text)
  Object.assign(search, { q: text, filter: 'all' })
}
/** the lines that can be chosen among these: the uniques and the set items, which have a reference card */
const referencesOf = (lines: typeof answers.value): Line[] =>
  lines
    .filter(({ entry }) => ['unique', 'setItem'].includes(entry.kind))
    .map(({ entry }) => referenceId(entry.key))
    .map((id) => ({ id, run: () => openReference(id) }))
const referencesAbove = computed(() => referencesOf(answersAbove.value))
/** the lines that can be chosen, from top to bottom */
const cardLines = computed<Line[]>(() => [
  ...referencesAbove.value,
  ...rows.value.map((group) => ({ id: group.key, run: () => openRow(group) })),
  ...referencesOf(answersBelow.value),
])
/** place of a row among the lines that can be chosen */
const lineOfRow = (i: number) => referencesAbove.value.length + i
// a line that leaves the list is no longer chosen, even when it comes back. A failed answer takes no line away
watch(cardLines, (lines) => {
  const failed = search.error || (isReference(search.selected ?? '') && search.catalogueError)
  if (!failed && !lines.some(({ id }) => id === search.selected)) search.selected = null
})
/** what the line of an entry without a row is in the list: an option that opens its reference card, or a mere text */
function answerLine({ key }: CatalogueMatch) {
  const id = referenceId(key)
  const i = cardLines.value.findIndex((line) => line.id === id)
  if (i === -1) return { role: 'presentation' }
  return {
    id: `overlay-line-${i}`,
    class: 'option',
    role: 'option',
    'aria-selected': i === chosenIndex.value,
    onClick: () => clickReference(id),
  }
}
const commands = computed(() => matchingCommands(typed.value))
function runCommand({ run }: OverlayCommand) {
  if (!run) return
  search.q = ''
  run()
}
/** end of the line of a command: the key that runs the chosen one, or that it is still to come */
function mentionOf(command: OverlayCommand, chosen: boolean) {
  if (!command.run) return t('overlay.commandSoon')
  return chosen ? t('overlay.enterKey') : ''
}
/** the list shown: its name, its lines, and the key of the chosen one */
const shown = computed<{ title: string; lines: Line[]; chosen: string | null | undefined }>(() => {
  switch (mode.value) {
    case 'recent':
      return {
        title: t('overlay.recent'),
        lines: recentSearches.value.map((text) => ({ id: text, run: () => searchAgain(text) })),
        chosen: chosenLine.value,
      }
    case 'commands':
      return {
        title: t('overlay.commands'),
        lines: commands.value.map((c) => ({ id: c.name, run: c.run && (() => runCommand(c)) })),
        // one is chosen at once: its name and Enter are enough
        chosen: chosenLine.value ?? defaultCommand(typed.value)?.name,
      }
    case 'results':
      return {
        title: t('tab.items'),
        lines: cardLines.value,
        chosen: search.selected,
      }
  }
})
const chosenIndex = computed(() => shown.value.lines.findIndex((line) => line.id === shown.value.chosen))
const list = ref<HTMLElement | null>(null)
const scroller = useTemplateRef<HTMLElement>('scroller')
/** arrows on the lines that can be chosen; without a chosen one, they take the first one */
const moveChoice = useListKeys(
  () => shown.value.lines.filter((line) => line.run),
  computed({
    get: () => shown.value.lines[chosenIndex.value] ?? null,
    set: (line) => {
      if (mode.value === 'results') search.selected = line!.id
      else chosenLine.value = line!.id
    },
  }),
  list,
  '[aria-selected="true"]',
)

/** what a key does in the open list of the copies: the panel keeps the keyboard and sends the key */
const COPY_KEYS: Partial<Record<string, CopyKey['type']>> = {
  ArrowUp: 'previousCopy',
  ArrowDown: 'nextCopy',
  Enter: 'chooseCopy',
}

function onKey(e: KeyboardEvent) {
  const copyKey = COPY_KEYS[e.key]
  if (copyKey && openCopiesList.value !== null) {
    e.preventDefault()
    // held down, the Enter that opened the list would choose its first copy
    if (copyKey !== 'chooseCopy' || !e.repeat) sendToShell({ type: copyKey })
    return
  }
  if (e.key !== 'Enter') return moveChoice(e)
  if (mode.value === 'results') rememberSearch(typed.value)
  const chosen = shown.value.lines[chosenIndex.value]
  if (chosen) chosen.run!()
  else refused.value = mode.value === 'commands' && commands.value.some((c) => !c.run)
}

/** when the data were read: the time alone when it was today */
const readAt = computed(() => {
  const at = store.status?.scannedAt
  if (!at) return ''
  return formatDayOf(at) === formatDayOf(Date.now())
    ? t('overlay.readAt', { time: formatHour(at) })
    : t('overlay.readOn', { date: formatDate(at) })
})

const failure = computed(() => search.error || search.catalogueError || (store.offline ? t('offline') : ''))
/** text in place of the rows, empty while the first answer is awaited */
const message = computed(() => {
  if (mode.value === 'recent') return recentSearches.value.length ? '' : t('favourites.searchHelp')
  if (mode.value === 'commands') return commands.value.length ? '' : t('overlay.commandUnknown')
  if (!search.results || rows.value.length) return ''
  return noSaveInMode.value ?? (search.catalogue.length ? '' : t('items.none'))
})

/** a line that tells what a command did, or why it failed */
interface Report {
  text: string | null
  failed?: boolean
}
function backupReports(): Report[] {
  const { running, answer, refusal } = overlayBackup
  if (running) return [{ text: t('backup.running') }]
  if (refusal) return [{ text: refusal, failed: true }]
  const run = answer?.lastRun
  if (!run) return []
  if (run.error) return [{ text: run.error, failed: true }]
  const time = formatHour(instantMs(run.startedAt))
  const n = run.copiedFiles
  const done = { text: n ? tCount('overlay.backedUp', n, { time, n }) : t('overlay.backedUpNothing', { time }) }
  // the files are copied, but git refused the commit or the push
  return run.gitStatus === 'ERROR' ? [done, { text: run.gitMessage, failed: true }] : [done]
}
function scanReports(): Report[] {
  const { running, answer, refusal } = overlayScan
  if (running) return [{ text: t('overlay.scanning') }]
  if (refusal) return [{ text: refusal, failed: true }]
  return answer ? [{ text: t('overlay.scanned', { time: formatHour(answer.scannedAt) }) }] : []
}
const reports = computed(() => [...backupReports(), ...scanReports()])

const surface = useTemplateRef('surface')
usePostedHeight(computed(() => surface.value!.$el as HTMLElement))
</script>

<template>
  <OverlaySurface ref="surface" kind="panel" :title="t('items.searchLabel')">
    <template #title>
      <div class="search-field">
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <circle cx="10.5" cy="10.5" r="6.5" />
          <path d="M15.5 15.5L21 21" />
        </svg>
        <!-- of type "text": the browser empties a field of type "search" on Escape, which closes the list of the copies
             or folds the overlay here -->
        <input
          ref="field"
          v-model="search.q"
          type="text"
          autocomplete="off"
          spellcheck="false"
          :placeholder="t('items.search')"
          :aria-label="t('items.searchLabel')"
          role="combobox"
          aria-autocomplete="list"
          aria-controls="overlay-results"
          :aria-expanded="shown.lines.length > 0"
          :aria-activedescendant="chosenIndex === -1 ? undefined : `overlay-line-${chosenIndex}`"
          @keydown="onKey"
        />
        <button
          v-if="search.q"
          type="button"
          class="ghost"
          :title="t('items.clearSearch')"
          :aria-label="t('items.clearSearch')"
          @click="clearText"
        >
          ✕
        </button>
      </div>
    </template>
    <template #tools>
      <OverlayButton icon="settings" :label="t('settings')" @click="sendToShell({ type: 'openSettings' })" />
    </template>

    <div v-if="mode !== 'commands'" class="filters" role="group" :aria-label="t('items.quality')">
      <button
        v-for="{ id, label } in filters"
        :key="id"
        type="button"
        class="chip"
        :aria-pressed="search.filter === id"
        @click="filterBy(id)"
      >
        {{ label() }}
      </button>
    </div>
    <div v-if="reports.length" class="report" role="status">
      <p v-for="(line, i) in reports" :key="i" :class="{ 'error-text': line.failed }">{{ line.text }}</p>
    </div>
    <p v-if="failure" class="failure error-text" role="alert">{{ failure }}</p>
    <p v-else-if="message" class="empty">{{ message }}</p>
    <h2 v-if="mode !== 'results' && shown.lines.length" class="section-title">{{ shown.title }}</h2>
    <!-- the press of the mouse on a row does not take the keyboard from the field. A list of its own for each mode: it
         starts from its top -->
    <div
      :key="mode"
      v-show="shown.lines.length || answers.length"
      ref="scroller"
      class="results"
      @mousedown.prevent
    >
      <div id="overlay-results" ref="list" role="listbox" :aria-label="shown.title">
        <ul v-if="answersAbove.length" class="answers" role="group" :aria-label="t('overlay.answers')">
          <OverlayAnswer v-for="{ entry } in answersAbove" :key="entry.key" :entry="entry" v-bind="answerLine(entry)" />
        </ul>
        <ul role="presentation">
          <template v-if="mode === 'results'">
            <template v-for="(g, i) in rows" :key="g.key">
              <OverlayAnswer
                v-if="totals.has(g.key)"
                class="total"
                role="presentation"
                :entry="totals.get(g.key)!"
                opens
                @click="clickRow(g)"
              />
              <OverlayResult
                :id="`overlay-line-${lineOfRow(i)}`"
                class="option"
                :group="g"
                :entry="merged.get(g.key)"
                :selected="lineOfRow(i) === chosenIndex"
                @click="clickRow(g)"
              />
            </template>
          </template>
          <template v-else-if="mode === 'commands'">
            <li
              v-for="(c, i) in commands"
              :id="`overlay-line-${i}`"
              :key="c.name"
              class="option text command-line"
              role="option"
              :aria-selected="i === chosenIndex"
              :aria-disabled="c.run ? undefined : true"
              @click="runCommand(c)"
            >
              <span class="command">{{ c.name }}</span>
              <span class="what">{{ t(c.label) }}</span>
              <span class="key">{{ mentionOf(c, i === chosenIndex) }}</span>
            </li>
          </template>
          <template v-else>
            <li
              v-for="(text, i) in recentSearches"
              :id="`overlay-line-${i}`"
              :key="text"
              class="option text"
              role="option"
              :aria-selected="i === chosenIndex"
              @click="searchAgain(text)"
            >
              {{ text }}
            </li>
          </template>
        </ul>
        <ul
          v-if="answersBelow.length || moreAnswers"
          class="answers below"
          role="group"
          :aria-label="t('overlay.answers')"
        >
          <OverlayAnswer v-for="{ entry } in answersBelow" :key="entry.key" :entry="entry" v-bind="answerLine(entry)" />
          <li v-if="moreAnswers" class="more" role="presentation">
            {{ tCount('overlay.answers.more', moreAnswers, { n: moreAnswers }) }}
          </li>
        </ul>
      </div>
    </div>
    <p v-if="mode === 'recent'" class="hint command-hint">{{ t('overlay.commandHint') }}</p>
    <p v-if="refused" class="hint refused" role="status">{{ t('overlay.commandNotYet') }}</p>
    <footer class="foot">
      <span v-if="readAt" class="read-at">{{ readAt }}</span>
      <span v-if="search.results && search.results.entryTotal > rows.length" class="rows-shown">
        {{
          tCount('items.rowsShown', search.results.entryTotal, {
            shown: rows.length,
            total: search.results.entryTotal,
          })
        }}
      </span>
    </footer>
  </OverlaySurface>
</template>

<style scoped>
.search-field {
  display: flex;
  flex: 1;
  align-items: center;
  gap: 9px;
  height: 40px;
  padding: 0 6px 0 12px;
  border: 1px solid var(--gold-dim);
  background: var(--overlay-veil);
}
.search-field:focus-within {
  border-color: var(--gold);
}
.search-field svg {
  flex: none;
  width: 17px;
  height: 17px;
  fill: none;
  stroke: var(--muted);
  stroke-width: 2;
  stroke-linecap: round;
}
/* the frame around it is the one of the field */
.search-field input {
  flex: 1;
  min-width: 0;
  padding: 0;
  border: 0;
  outline: 0;
  background: none;
  font-size: 16px;
}
.filters {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-bottom: 8px;
}
.chip,
.chip:hover:not(:disabled) {
  height: 30px;
  padding: 0 12px;
  background: var(--overlay-veil);
  font-size: 13.5px;
}
.chip[aria-pressed='true'],
.chip[aria-pressed='true']:hover:not(:disabled) {
  border-color: var(--gold);
  background: color-mix(in srgb, var(--gold) 28%, transparent);
  color: var(--gold-pale);
}
.failure {
  margin: 0;
  padding: 10px 8px;
}
.results {
  max-height: 370px;
  margin: 0 -6px;
  overflow-y: auto;
}
.results ul {
  margin: 0;
  padding: 0;
  list-style: none;
}
/* a gold line, stronger than the one of a row, parts the answers from the rows */
.answers {
  border-bottom: 1px solid var(--gold-deep);
  background: var(--overlay-veil);
}
/* the line of an entry, over its several rows */
.total {
  border-bottom: 1px solid var(--border);
  background: var(--overlay-veil);
}
.below {
  border-top: 1px solid var(--gold-deep);
  border-bottom: 0;
}
.answers .entry + .entry {
  border-top: 1px solid var(--border);
}
.option {
  border-bottom: 1px solid var(--border);
  cursor: pointer;
}
.option:hover:not([aria-disabled]) {
  background: color-mix(in srgb, var(--gold) 12%, transparent);
}
/* the lines of the entries have their own separation */
.answers .option {
  border-bottom: 0;
}
/* the same gold bar as every selection, over a light gold veil: the game shows through */
.option[aria-selected='true'] {
  background: color-mix(in srgb, var(--gold) 28%, transparent);
  box-shadow: inset var(--selection-bar) 0 0 var(--gold);
}
.option[aria-disabled] {
  cursor: default;
}
.more {
  padding: 2px 8px 4px;
  text-align: right;
  font-size: 13px;
  color: var(--muted);
}
/* a line of text alone: 8 of them show without scrolling */
.text {
  padding: 0 8px;
  overflow: hidden;
  line-height: 34px;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.command-line {
  display: grid;
  grid-template-columns: 110px minmax(0, 1fr) auto;
  gap: 10px;
}
.command {
  font-weight: 600;
  color: var(--gold-pale);
}
.what {
  overflow: hidden;
  text-overflow: ellipsis;
}
.key {
  font-size: 13px;
  color: var(--muted);
}
/* command that is not available yet: pale like a disabled button, but for the mention that says why */
.command-line[aria-disabled] > :not(.key) {
  opacity: 0.45;
}
.section-title {
  margin: 0;
}
.hint {
  margin: 0;
  padding: 8px 2px 0;
  font-size: 13px;
  color: var(--muted);
}
/* a long reason of git scrolls: the panel keeps its height */
.report {
  max-height: 56px;
  padding: 0 2px 8px;
  overflow-y: auto;
  font-size: 13.5px;
}
.report p {
  margin: 0;
  overflow-wrap: anywhere;
}
/* room for the message above the rows, in the height of the window */
.failure ~ .results {
  max-height: 330px;
}
.report ~ .results {
  max-height: 314px;
}
.report ~ .failure ~ .results {
  max-height: 240px;
}
.foot {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 28px;
  margin-top: 8px;
  padding-top: 8px;
  border-top: 1px solid var(--border);
  font-size: 13px;
  color: var(--muted);
}
.rows-shown {
  margin-left: auto;
}
</style>
