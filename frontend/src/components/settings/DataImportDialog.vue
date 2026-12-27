<script setup lang="ts">
import { computed, nextTick, ref, useId } from 'vue'
import {
  ApiError,
  type DataImportInspection,
  type DatedChoice,
  type GameMode,
  type ImportedCollection,
  type ImportedDatedCollection,
  type ImportedTrophies,
} from '../../api'
import { collectionSummary, currentCollectionSummary, datedOutcomeSentences } from '../../collection'
import { config } from '../../config'
import { importData } from '../../dataImport'
import { modeName, sameMode } from '../../gameMode'
import { formatDate, formatNumber, t, tCount } from '../../i18n'
import { toast } from '../../store'
import ImportRule from './ImportRule.vue'
import PopWindow from '../common/PopWindow.vue'

// Window "Import data" of the Data tab of the settings: what the chosen zip holds (`inspection`, read by the backend
// without writing anything) and what it replaces, the warning and the question first. The import only happens on
// "Import" (danger: nothing is kept of what is replaced); on success, a toast gives the numbers and the window closes;
// when refused, the message stays in the window, still open. Mounted inside the settings window: Escape closes this one
// only. The content scrolls alone: the title and the foot (progress, refusal, buttons) stay visible.
const props = defineProps<{ file: File; inspection: DataImportInspection }>()
const emit = defineEmits<{ close: [] }>()

/** first radio button of the choice between the dated collections: it takes the focus when the backend asks for it */
const firstChoice = ref<HTMLInputElement | null>(null)
/** an import is running */
const importing = ref(false)
/** import refused: the message of the API, cleared by the next try */
const importError = ref('')

/** the imported collection loses finds compared with the current one, already started */
const fewer = (c: ImportedCollection) => c.current.state === 'started' && c.found < c.current.found!

/** the current collection is not the imported one: another start or another count, or it cannot be read */
const replaces = (c: ImportedCollection) =>
  c.current.state !== 'notStarted' && (c.current.startedAt !== c.startedAt || c.current.found !== c.found)

/**
 * the dated collections are shown: setting on, read at the opening (an import can change it). Otherwise, nothing is
 * said of them, except the choice the import asks for
 */
const datedShown = config.settings?.datedCollections === true

/** the backend asked for the choice at the import: a dated collection has started since the inspection */
const choiceAsked = ref(false)
/** the import asks to choose between the dated collections of the file and the current ones, once for the whole file */
const choiceNeeded = computed(
  () => choiceAsked.value || props.inspection.datedCollections.some((d) => d.choiceRequired),
)
/** dated collections kept, chosen by the user; null until they choose */
const datedChoice = ref<DatedChoice | null>(null)
/** "Import" waits for that choice; the foot says so */
const waiting = computed(() => choiceNeeded.value && !datedChoice.value)
const waitingId = useId()

/** trophies of the file shown, with the dated collections: the modes for which the file has at least one trophy */
const trophies = computed(() => (datedShown ? props.inspection.trophies.filter((tr) => tr.trophies > 0) : []))

/** number of trophies of the file for a mode, in the singular for one */
function trophiesInFile(tr: ImportedTrophies): string {
  return tCount('data.import.trophiesInFile', tr.trophies, { count: formatNumber(tr.trophies) })
}

/** trophies of the file that the import adds to the mode: none (already there), one, or several */
function trophiesNew(tr: ImportedTrophies): string {
  if (tr.trophiesAdded === 0) return t('data.import.trophiesNoneNew')
  return tCount('data.import.trophiesNew', tr.trophiesAdded, { count: formatNumber(tr.trophiesAdded) })
}

/** the dated collection in progress, when the user chooses between it and the one of the file */
function datedInProgress(d: ImportedDatedCollection): string {
  if (d.currentUnreadable) return t('data.import.datedInProgressUnreadable')
  return t('data.import.datedInProgress', { started: formatDate(d.currentStartedAt!) })
}

/** what becomes of the dated collection brought by the file for its mode (`startedAt` not null) */
function datedFate(d: ImportedDatedCollection) {
  if (d.alreadyTrophy) return 'alreadyTrophy'
  if (d.choiceRequired) return 'choice'
  return d.currentStartedAt === d.startedAt ? 'sameStart' : 'putBack'
}
/** fates that touch the dated collection in progress */
const DATED_REPLACED = ['choice', 'sameStart']

async function confirm() {
  const choice = datedChoice.value ?? undefined
  // tells what became of the dated collections when they are shown, or when the user has chosen
  const tellDated = datedShown || choice !== undefined
  importing.value = true
  importError.value = ''
  try {
    const r = await importData(props.file, choice)
    const said = [
      t('data.import.done', {
        settings: t(`data.import.doneSettings.${r.settings}`),
        collections: formatNumber(r.collections),
        favouriteLists: formatNumber(r.favouriteLists),
        histories: formatNumber(r.histories),
      }),
    ]
    // per mode: what became of its dated collection, then its added trophies. The modes for which the zip only brings
    // trophies come after. Each dated line has at least one sentence (dated collection brought, or current one ended by
    // a trophy); a mode without an added trophy has no sentence about trophies
    if (tellDated) {
      const added = (mode: GameMode) => {
        const count = r.trophies.find((tr) => sameMode(tr.mode, mode))?.trophiesAdded ?? 0
        return count > 0 ? [t('collection.restore.trophiesAdded', { count: formatNumber(count) })] : []
      }
      const lines = r.datedCollections.map((d) => ({
        mode: d.mode,
        sentences: [...datedOutcomeSentences(d.dated, d.setAside, d.wonAsTrophy), ...added(d.mode)],
      }))
      for (const tr of r.trophies) {
        if (!lines.some((l) => sameMode(l.mode, tr.mode))) lines.push({ mode: tr.mode, sentences: added(tr.mode) })
      }
      for (const l of lines.filter((l) => l.sentences.length > 0)) {
        said.push(t('data.import.doneDated', { mode: modeName(l.mode), outcome: l.sentences.join(' ') }))
      }
    }
    // long: it stays until the user closes it
    toast(said.join(' '), 'ok', null)
    emit('close')
  } catch (e) {
    // the backend asks for the choice: the question comes and takes the focus, nothing was written. Unless the choice
    // has just been sent: its message then tells the refusal
    const choiceRequired = e instanceof ApiError && e.code === 'DATED_COLLECTION_CHOICE_REQUIRED'
    if (choiceRequired && choice === undefined) {
      choiceAsked.value = true
      await nextTick()
      firstChoice.value!.focus()
    } else importError.value = (e as Error).message
  } finally {
    importing.value = false
  }
}
</script>

<template>
  <PopWindow nested :title="t('data.import.title')" :width="640" @close="emit('close')">
    <div class="origin-lines muted">
      <p class="file-name">{{ file.name }}</p>
      <p class="origin">
        {{
          t('data.import.origin', { date: formatDate(inspection.exportedAt), version: inspection.applicationVersion })
        }}
      </p>
    </div>
    <ImportRule />
    <section v-if="choiceNeeded" class="dated-choice">
      <p class="question">{{ t('data.import.choiceQuestion') }}</p>
      <label>
        <input ref="firstChoice" v-model="datedChoice" type="radio" value="keep" />{{
          t('data.import.choiceKeep')
        }}
      </label>
      <label><input v-model="datedChoice" type="radio" value="replace" />{{ t('data.import.choiceReplace') }}</label>
    </section>
    <section class="settings">
      <h4>{{ t('data.import.settings') }}</h4>
      <ul>
        <li>
          <span>{{ t('data.import.settings') }}</span>
          <span class="fate" :class="{ replaced: inspection.settings }">{{
            t(`data.import.settings.${inspection.settings}`)
          }}</span>
          <span v-if="inspection.settings" class="sub">{{ t('data.import.settingsPaths') }}</span>
        </li>
      </ul>
    </section>
    <section v-if="inspection.collections.length" class="collections">
      <h4>{{ t('data.import.collections') }}</h4>
      <ul>
        <li v-for="c in inspection.collections" :key="`${c.mode.gameKind}-${c.mode.hardcore}`">
          <span class="mode">{{ modeName(c.mode) }}</span>
          <span v-if="replaces(c)" class="fate replaced">{{ t('data.import.replacesCollection') }}</span>
          <span class="sub imported">{{
            t('data.import.imported', { summary: collectionSummary(c.startedAt, c.found) })
          }}</span>
          <span class="sub current">{{
            t('data.import.current', { summary: currentCollectionSummary(c.current) })
          }}</span>
          <span v-if="fewer(c)" class="sub fewer">
            {{
              t('data.import.fewer', { imported: formatNumber(c.found), current: formatNumber(c.current.found!) })
            }}
          </span>
        </li>
      </ul>
    </section>
    <section v-if="datedShown && inspection.datedCollections.length" class="dated">
      <h4>{{ t('data.import.dated') }}</h4>
      <ul>
        <li v-for="d in inspection.datedCollections" :key="`${d.mode.gameKind}-${d.mode.hardcore}`">
          <span class="mode">{{ modeName(d.mode) }}</span>
          <template v-if="d.startedAt !== null">
            <span class="fate" :class="{ replaced: DATED_REPLACED.includes(datedFate(d)) }">{{
              t(`data.import.datedFate.${datedFate(d)}`)
            }}</span>
            <span class="sub imported">{{
              t('data.import.datedImported', { started: formatDate(d.startedAt) })
            }}</span>
            <span v-if="d.choiceRequired" class="sub in-progress">{{ datedInProgress(d) }}</span>
          </template>
          <span v-if="d.currentWonAsTrophy" class="sub won">{{ t('data.import.datedWon') }}</span>
        </li>
      </ul>
    </section>
    <section v-if="trophies.length" class="trophies">
      <h4>{{ t('data.import.trophies') }}</h4>
      <ul>
        <li v-for="tr in trophies" :key="`${tr.mode.gameKind}-${tr.mode.hardcore}`">
          <span
            ><span class="mode">{{ modeName(tr.mode) }}</span> ·
            <span class="count">{{ trophiesInFile(tr) }}</span></span
          >
          <span class="fate">{{ trophiesNew(tr) }}</span>
        </li>
      </ul>
    </section>
    <section v-if="inspection.favouriteLists.length" class="lists">
      <h4>{{ t('data.import.lists') }}</h4>
      <ul>
        <li v-for="l in inspection.favouriteLists" :key="`${l.mode.gameKind}-${l.mode.hardcore}-${l.name}`">
          <span
            ><span class="mode">{{ modeName(l.mode) }}</span> · <span class="name">{{ l.name }}</span></span
          >
          <span class="fate" :class="{ replaced: l.exists }">{{ t(`data.import.list.${l.exists}`) }}</span>
        </li>
      </ul>
    </section>
    <section v-if="inspection.histories.length" class="histories">
      <h4>{{ t('data.import.histories') }}</h4>
      <ul>
        <li v-for="h in inspection.histories" :key="h.history">
          <span class="name">{{ t(`data.import.history.${h.history}`) }}</span>
          <span class="fate" :class="{ replaced: h.exists }">{{ t(`data.import.historyFate.${h.exists}`) }}</span>
        </li>
      </ul>
    </section>
    <template #message>
      <p v-if="importing" class="progress muted" role="status">{{ t('data.import.running') }}</p>
      <p v-if="importError" class="import-error error-text">{{ importError }}</p>
    </template>
    <template #foot>
      <span v-if="waiting" :id="waitingId" class="waiting unsaved">{{ t('data.import.choiceMissing') }}</span>
      <!-- the focus goes to Cancel, not to Import: Enter does not start an import that keeps nothing; Escape closes
           at once -->
      <button type="button" class="cancel" autofocus :disabled="importing" @click="emit('close')">
        {{ t('cancel') }}
      </button>
      <button
        type="button"
        class="danger"
        :disabled="importing || waiting"
        :aria-describedby="waiting ? waitingId : undefined"
        @click="confirm"
      >
        {{ t('data.import.confirm') }}
      </button>
    </template>
  </PopWindow>
</template>

<style scoped>
p,
h4 {
  margin: 0;
}
.origin-lines {
  font-size: 13.5px;
  overflow-wrap: anywhere;
}
h4 {
  color: var(--muted);
  font-size: 12.5px;
  font-weight: 600;
  margin-bottom: 4px;
}
/* one framed row per element of the file: its name, what becomes of it on the right, its details under its name */
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  border: 1px solid var(--border);
}
li {
  display: grid;
  grid-template-columns: minmax(40%, 1fr) auto;
  gap: 0 12px;
  padding: 5px 12px;
}
li + li {
  border-top: 1px solid var(--border);
}
.sub {
  grid-column: 1;
  font-size: 13px;
  color: var(--muted);
}
.fate {
  grid-area: 1 / 2;
  font-size: 13px;
  text-align: right;
  color: var(--muted);
}
.fate.replaced {
  color: var(--warn);
}
/* warning: yellow, like the other warnings */
.fewer,
.won {
  border-left: 3px solid var(--warn);
  padding-left: 8px;
  color: var(--warn);
}
/* choice between the dated collections: a gold frame, one radio button per answer */
.dated-choice {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 10px 12px;
  border: 1px solid var(--gold);
  background: var(--chosen-bg);
}
.dated-choice label {
  display: flex;
  align-items: center;
  gap: 8px;
}
.dated-choice input {
  margin: 0;
  accent-color: var(--gold);
}
/* a refusal can hold a path without space nor hyphen: it wraps anywhere, like the toasts */
.import-error {
  overflow-wrap: anywhere;
}
</style>
