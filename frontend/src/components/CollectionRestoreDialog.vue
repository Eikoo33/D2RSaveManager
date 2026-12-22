<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import { api, ApiError, type CollectionBackup, type CollectionView, type DatedChoice } from '../api'
import {
  collection,
  collectionSummary,
  currentCollectionSummary,
  datedOutcomeSentences,
  restoreCollection,
} from '../collection'
import { confirmDialog } from '../dialogs'
import { formatDate, formatDay, formatNumber, t, tCount } from '../i18n'
import { toast } from '../store'

// Window "Restore a copy…" of the Collection tab: the copies of the collection of the mode shown, kept by the copies of
// the saves, the most recent first. Choosing a readable copy asks for a confirmation that compares it with the current
// collection (`current`, the one the tab has read); a successful restore is told in a toast and closes the window, a
// refusal is shown in the window, which stays open.
const props = defineProps<{ current: CollectionView }>()
const emit = defineEmits<{ close: [] }>()

const closeButton = ref<HTMLButtonElement | null>(null)
/** first radio button of the choice between two dated collections: it takes the focus when the question comes */
const firstChoice = ref<HTMLInputElement | null>(null)
const copies = ref<CollectionBackup[]>([])
const loading = ref(true)
/** reading of the copies refused: the message of the API */
const error = ref('')
/** a restore is running */
const restoring = ref(false)
/** restore refused: the message of the API, cleared by the next restore */
const restoreError = ref('')
/**
 * the dated collections are shown, as in the tab: setting on and dated collection read. Otherwise, nothing is said of
 * those of the copies
 */
const datedShown = computed(() => collection.dated?.enabled === true)
/** copy whose restore waits for the choice between its dated collection and the current one; otherwise null */
const choosing = ref<CollectionBackup | null>(null)
/** dated collection kept, chosen by the user; null until they choose */
const datedChoice = ref<DatedChoice | null>(null)

/**
 * the copy `c` keeps another dated collection than the current one, read by the tab: the restore asks which one to
 * keep. Not when a trophy of the copy ends the current one, nor when the one of the copy is already a trophy
 */
function choiceNeeded(c: CollectionBackup): boolean {
  const d = collection.dated
  if (!d || c.datedStartedAt === null || c.currentWonAsTrophy) return false
  if (d.trophies.some((trophy) => trophy.startedAt === c.datedStartedAt)) return false
  return d.dated.state !== 'none' && d.dated.startedAt !== c.datedStartedAt
}

/**
 * asks which of the two dated collections to keep; the restore starts on "Restore". The focus goes to the question: it
 * comes into view, and Escape still closes the window
 */
async function askChoice(c: CollectionBackup) {
  datedChoice.value = null
  choosing.value = c
  await nextTick()
  firstChoice.value!.focus()
}

/** restores the chosen copy, after a confirmation that compares it with the current collection */
async function choose(c: CollectionBackup) {
  const date = formatDay(c.date)
  let message = t('collection.restore.confirmText', {
    date,
    copy: collectionSummary(c.startedAt!, c.found!),
    current: currentCollectionSummary(props.current),
  })
  const { state, found } = props.current
  if (state === 'started' && c.found! < found) {
    message += ` ${t('collection.restore.fewer', { copy: formatNumber(c.found!), current: formatNumber(found) })}`
  }
  const ok = await confirmDialog(t('collection.restore.confirmTitle', { date }), message, t('restore.restore'))
  if (!ok) return
  if (choiceNeeded(c)) await askChoice(c)
  else await restore(c)
}

/** restores the copy `c`, with the choice `dated` between two dated collections if it was asked */
async function restore(c: CollectionBackup, dated?: DatedChoice) {
  const date = formatDay(c.date)
  // tells what became of the dated collection when it is shown, or when the user has chosen: read before the restore,
  // which reads the dated collection again
  const tellDated = datedShown.value || dated !== undefined
  choosing.value = null
  restoring.value = true
  restoreError.value = ''
  try {
    const r = await restoreCollection(c.day, dated)
    const said = [tCount('collection.restore.done', r.found, { date, found: formatNumber(r.found) })]
    if (r.setAside) said.push(t('collection.restore.setAside', { path: r.setAside }))
    if (tellDated) {
      said.push(...datedOutcomeSentences(r.dated, r.datedSetAside, r.datedWonAsTrophy))
      const count = r.trophiesAdded
      if (count > 0) said.push(t('collection.restore.trophiesAdded', { count: formatNumber(count) }))
    }
    // long: it stays until the user closes it
    toast(said.join(' '), 'ok', null)
    emit('close')
  } catch (e) {
    // the backend asks for the choice (setting off, or dated collection changed since it was read): the question comes,
    // unless the choice has just been sent (its message then tells the refusal)
    const choiceRequired = e instanceof ApiError && e.code === 'DATED_COLLECTION_CHOICE_REQUIRED'
    if (choiceRequired && dated === undefined) await askChoice(c)
    else restoreError.value = (e as Error).message
  } finally {
    restoring.value = false
  }
}

onMounted(async () => {
  // the focus goes into the window: Escape closes it at once
  closeButton.value!.focus()
  try {
    copies.value = await api.collectionCopies()
  } catch (e) {
    error.value = (e as Error).message
  } finally {
    loading.value = false
  }
})
</script>

<template>
  <div class="backdrop" @mousedown.self="emit('close')" @keydown.esc="emit('close')">
    <div class="dialog" role="dialog" aria-modal="true">
      <h3 class="dialog-title">{{ t('collection.restore.title') }}</h3>
      <div class="dialog-body">
        <p class="intro muted">{{ t('collection.restore.intro') }}</p>
        <p v-if="loading" class="loading muted">{{ t('loading') }}</p>
        <p v-else-if="error" class="error-text">{{ error }}</p>
        <p v-else-if="copies.length === 0" class="empty muted">{{ t('collection.restore.none') }}</p>
        <ul v-else class="copies">
          <li v-for="c in copies" :key="c.day">
            <button type="button" class="copy" :disabled="!c.readable || restoring || !!choosing" @click="choose(c)">
              <span class="date">{{ formatDay(c.date) }}</span>
              <span v-if="c.readable" class="summary">{{ collectionSummary(c.startedAt!, c.found!) }}</span>
              <span v-else class="error-text">{{ t('collection.restore.unreadable') }}</span>
              <span v-if="datedShown" class="extra">
                <span v-if="c.datedUnreadable" class="dated error-text">{{
                  t('collection.restore.datedUnreadable')
                }}</span>
                <span v-else-if="c.datedStartedAt !== null" class="dated">{{
                  t('collection.restore.dated', { started: formatDate(c.datedStartedAt) })
                }}</span>
                <span
                  v-if="(c.datedUnreadable || c.datedStartedAt !== null) && c.trophies !== 0"
                  class="separator"
                  aria-hidden="true"
                >·</span>
                <span v-if="c.trophies === null" class="trophies error-text">{{
                  t('collection.restore.trophiesUnreadable')
                }}</span>
                <span v-else-if="c.trophies > 0" class="trophies">{{
                  t('collection.restore.trophies', { count: formatNumber(c.trophies) })
                }}</span>
                <span v-if="c.currentWonAsTrophy" class="won">{{ t('collection.restore.won') }}</span>
              </span>
            </button>
          </li>
        </ul>
        <section v-if="choosing" class="dated-choice">
          <p class="question">
            {{ t('collection.restore.choiceQuestion', { started: formatDate(choosing.datedStartedAt!) }) }}
          </p>
          <label>
            <input ref="firstChoice" v-model="datedChoice" type="radio" value="keep" />{{
              t('collection.restore.choiceKeep')
            }}
          </label>
          <label>
            <input v-model="datedChoice" type="radio" value="replace" />{{ t('collection.restore.choiceReplace') }}
          </label>
          <div class="actions">
            <button type="button" class="cancel-choice" @click="choosing = null">{{ t('cancel') }}</button>
            <button
              type="button"
              class="restore-choice"
              :disabled="!datedChoice"
              @click="restore(choosing, datedChoice!)"
            >
              {{ t('restore.restore') }}
            </button>
          </div>
        </section>
        <p v-if="restoring" class="progress muted" role="status">{{ t('collection.restore.running') }}</p>
        <p v-if="restoreError" class="restore-error error-text">{{ restoreError }}</p>
        <div class="actions">
          <button ref="closeButton" type="button" @click="emit('close')">{{ t('close') }}</button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.backdrop {
  position: fixed;
  inset: 0;
  background: var(--veil);
  display: grid;
  place-items: center;
  z-index: 90;
}
.dialog {
  width: min(520px, calc(var(--screen-width) - 32px));
  max-height: calc(var(--screen-height) - 32px);
  gap: 12px;
}
.dialog p {
  margin: 0;
}
/* list of the copies: one frame, one line per copy (date on the left, start and finds on the right) */
.copies {
  list-style: none;
  margin: 0;
  padding: 0;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  background: var(--panel);
  overflow: hidden;
}
.copies li + li {
  border-top: 1px solid var(--border);
}
.copies .copy {
  width: 100%;
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 12px;
  padding: 9px 14px;
  border: 0;
  border-radius: 0;
  background: transparent;
  text-align: left;
}
.copies .copy:not(:disabled):hover {
  background: var(--panel-3);
}
.copies .copy:not(:disabled):hover .date {
  color: var(--gold);
}
.summary {
  color: var(--muted);
}
/* under the date: the dated collection and the trophies of the copy, on a line of their own, separated by a dot "·" */
.extra {
  flex-basis: 100%;
  display: flex;
  flex-wrap: wrap;
  gap: 2px 8px;
  color: var(--muted);
  font-size: 0.92em;
}
.extra:empty {
  display: none;
}
/* warning: yellow, like the other warnings */
.won {
  flex-basis: 100%;
  color: var(--warn);
}
/* choice between two dated collections: a frame under the list, one radio button per collection */
.dated-choice {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 14px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius);
  background: var(--panel);
}
.dated-choice label {
  display: flex;
  align-items: center;
  gap: 8px;
}
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
/* a refusal can hold a path without space nor hyphen: it wraps anywhere, like the toasts */
.restore-error {
  overflow-wrap: anywhere;
}
</style>
