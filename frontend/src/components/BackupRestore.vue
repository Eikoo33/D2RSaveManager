<script setup lang="ts">
// Restore window of the Backups tab: the dated backups (the most recent first), then the characters of a backup. The
// read-only sheet of one of them takes the place of the whole page.
import { computed, onActivated, onDeactivated, onMounted, ref, watch } from 'vue'
import { api, ApiError, type BackupCopy, type CharacterInfo } from '../api'
import { backups } from '../backups'
import { confirmDialog, folderLabel } from '../dialogs'
import { locale, t, tCount } from '../i18n'
import { changed, store } from '../store'
import { noSaveInMode } from '../gameMode'
import BinIcon from './BinIcon.vue'
import CharacterDetail from './CharacterDetail.vue'
import CharacterRow from './CharacterRow.vue'
import FolderIcon from './FolderIcon.vue'

const copies = ref<BackupCopy[]>([])
const loading = ref(true)
/** reading of the backups refused: the message of the API */
const error = ref('')
/** no backup folder set (`BAD_REQUEST`): sends to the Settings window */
const noFolder = ref(false)

/** open backup, its characters and their reading */
const copy = ref<BackupCopy | null>(null)
const characters = ref<CharacterInfo[]>([])
const charactersLoading = ref(false)
const charactersError = ref('')
/** character of the backup whose sheet is open */
const opened = ref<CharacterInfo | null>(null)
/** restoration of the open character: running, its report or its refusal */
const restoring = ref(false)
/**
 * report of a successful restoration, on two lines: the place of the character, then what became of the replaced one;
 * the path where it was set aside is rendered apart, between the text before it and the text after it
 */
const restored = ref<{ done: string; setAside: { before: string; path: string; after: string } | null } | null>(null)
const restoreError = ref('')

/** refused action on a dated backup (folder opened, deletion): the message of the API, cleared at the next try */
const actionError = ref('')

/** runs an action on a dated backup, its refusal shown above the list */
async function act(action: () => Promise<void>) {
  actionError.value = ''
  try {
    await action()
  } catch (e) {
    actionError.value = (e as Error).message
  }
}

/** sends a dated backup to the Windows recycle bin, after a confirmation, then reads the list again */
async function deleteCopy(c: BackupCopy) {
  const date = formatDay(c.date)
  const ok = await confirmDialog(
    t('restore.deleteTitle', { date }),
    t('restore.deleteText', { date }),
    t('restore.delete'),
    true,
  )
  if (!ok) return
  await act(async () => {
    await api.deleteBackupCopy(c.day)
    await readCopies()
  })
}

/** date of a backup (`2026-12-16`) in full, in the language of the interface */
function formatDay(iso: string): string {
  return new Date(`${iso}T00:00:00`).toLocaleDateString(locale.value, { dateStyle: 'full' })
}

/** characters of the backup by folder: the active ones, then each archive folder in alphabetical order */
const sections = computed(() => {
  const folders = [...new Set(characters.value.map((c) => c.folder))].sort((a, b) => a.localeCompare(b))
  return folders.map((folder) => ({
    folder,
    title: folder === '' ? t('activeCharacters') : folder,
    items: characters.value.filter((c) => c.folder === folder),
  }))
})

async function readCopies() {
  try {
    copies.value = await api.backupCopies()
    error.value = ''
  } catch (e) {
    error.value = (e as Error).message
    noFolder.value = e instanceof ApiError && e.code === 'BAD_REQUEST'
  } finally {
    loading.value = false
  }
}

// the backups are read again each time the tab comes back (kept alive): a backup made in the meantime appears; and,
// while they are shown, when a run ends or when another backup folder is set
let shown = true
onMounted(readCopies)
onActivated(() => {
  shown = true
  // first display: the mounting takes care of it
  if (!loading.value) void readCopies()
})
onDeactivated(() => (shown = false))
watch(
  [() => backups.finishedRuns, () => backups.overview?.dir],
  ([runs, dir], [runsBefore, dirBefore]) => {
    // the first state known names the folder whose backups are already being read
    const otherFolder = dirBefore !== undefined && dir !== dirBefore
    if (shown && (runs !== runsBefore || otherFolder)) void readCopies()
  },
)

/**
  * number of the last reading of the characters: the answer of an outdated reading (backup left, or opened again) is
  * ignored, so that the list shown is always the one of the open backup
 */
let charactersRequest = 0

async function openCopy(c: BackupCopy) {
  const request = ++charactersRequest
  copy.value = c
  characters.value = []
  charactersError.value = ''
  charactersLoading.value = true
  try {
    const read = await api.backupCharacters(c.day)
    if (request !== charactersRequest) return
    characters.value = read
  } catch (e) {
    if (request !== charactersRequest) return
    charactersError.value = (e as Error).message
  }
  charactersLoading.value = false
}

/**
  * The mode shown has changed (switch of the header): each backup is the folder of a mode, the list is read again (the
  * backend only serves those of the new mode) and the open backup, with its sheet, closes.
 */
watch(
  () => JSON.stringify(store.status?.gameMode),
  () => {
    copy.value = null
    opened.value = null
    void readCopies()
  },
)

function openCharacter(c: CharacterInfo) {
  opened.value = c
  restored.value = null
  restoreError.value = ''
}

/**
  * restores the open character, after a confirmation: the version of the backup replaces the one of the same name, set
  * aside in the `set-aside` folder of the data folder of the application; the views of the saves are then loaded again.
  * Only the result of the last confirmed restoration stays shown.
 */
async function restore(c: CharacterInfo, day: BackupCopy) {
  const ok = await confirmDialog(
    t('restore.confirmTitle', { name: c.name }),
    t('restore.confirmText', { name: c.name, date: formatDay(day.date) }),
    t('restore.restore'),
  )
  if (!ok) return
  restored.value = null
  restoreError.value = ''
  restoring.value = true
  try {
    const r = await api.restoreCharacter(day.day, c.folder, c.name)
    const [before, after] = t('restore.setAside').split('{path}')
    restored.value = {
      done: t('restore.done', { name: r.name, folder: folderLabel(r.folder) }),
      setAside: r.setAside ? { before, path: r.setAside, after } : null,
    }
    changed()
  } catch (e) {
    restoreError.value = (e as Error).message
  } finally {
    restoring.value = false
  }
}
</script>

<template>
  <!-- read-only sheet of a character of the backup, under the banner of the backup: it covers the page -->
  <div v-if="copy && opened" class="backup-sheet">
    <div class="backup-banner">
      <button type="button" class="back small" @click="opened = null">← {{ t('restore.backToCharacters') }}</button>
      <span class="label">{{ t('restore.backupOf', { date: formatDay(copy.date) }) }}</span>
      <button type="button" class="restore primary" :disabled="restoring" @click="restore(opened, copy)">
        {{ t('restore.restore') }}
      </button>
    </div>
    <div v-if="restored" class="outcome restored">
      <p>{{ restored.done }}</p>
      <p v-if="restored.setAside">
        {{ restored.setAside.before }}<code class="path">{{ restored.setAside.path }}</code
        >{{ restored.setAside.after }}
      </p>
      <p v-else>{{ t('restore.notReplaced') }}</p>
    </div>
    <p v-if="restoreError" class="outcome error-text">{{ restoreError }}</p>
    <div class="sheet window">
      <CharacterDetail :character="opened" :backup-day="copy.day" :folders="[]" @close="opened = null" />
    </div>
  </div>
  <section v-else class="restore window">
    <h2 class="window-title">{{ t('backup.tab.restore') }}</h2>
    <!-- a new element for each content: it starts at the top -->
    <div :key="copy?.day" class="page window-body">
      <p v-if="store.status" class="mode-line">
        <span>{{ t(`gameMode.kind.${store.status.gameMode.gameKind}`) }}</span>
        <span>{{ t(`gameMode.hardcore.${store.status.gameMode.hardcore}`) }}</span>
      </p>
      <!-- characters of the open backup, by folder -->
      <template v-if="copy">
        <div class="copy-head">
          <button type="button" class="back small" @click="copy = null">← {{ t('restore.backToCopies') }}</button>
          <h3 class="copy-day">{{ t('restore.backupOf', { date: formatDay(copy.date) }) }}</h3>
        </div>
        <div v-if="charactersLoading" class="empty">{{ t('loading') }}</div>
        <p v-else-if="charactersError" class="error-text">{{ charactersError }}</p>
        <div v-else-if="characters.length === 0" class="empty">{{ t('restore.noCharacters') }}</div>
        <p v-else class="help field-hint">{{ t('restore.helpCharacters') }}</p>
        <section v-for="sec in sections" :key="sec.folder" class="section">
          <h3 class="section-title">
            {{ sec.title }} <span class="faint">({{ sec.items.length }})</span>
          </h3>
          <div v-for="c in sec.items" :key="c.id" class="character" @click="openCharacter(c)">
            <CharacterRow :character="c" draggable="false" />
            <span class="go" aria-hidden="true">›</span>
          </div>
        </section>
      </template>
      <!-- dated backups -->
      <template v-else>
        <p v-if="actionError" class="action-error error-text">{{ actionError }}</p>
        <div v-if="loading" class="empty">{{ t('loading') }}</div>
        <template v-else-if="error">
          <p class="error-text">{{ error }}</p>
          <p v-if="noFolder" class="hint muted">{{ t('restore.noFolder') }}</p>
        </template>
        <div v-else-if="copies.length === 0" class="empty">{{ noSaveInMode ?? t('restore.none') }}</div>
        <template v-else>
          <p class="help field-hint">{{ t('restore.help') }}</p>
          <div v-for="c in copies" :key="c.day" class="copy-row">
            <button type="button" class="copy" @click="openCopy(c)">
              <span class="date">{{ formatDay(c.date) }}</span>
              <span class="count muted">{{
                tCount('count.characters', c.characterCount, { n: c.characterCount })
              }}</span>
              <!-- the row opens -->
              <span class="go" aria-hidden="true">›</span>
            </button>
            <button
              type="button"
              class="ghost open-copy-folder"
              :title="t('restore.openCopyFolder', { date: formatDay(c.date) })"
              :aria-label="t('restore.openCopyFolder', { date: formatDay(c.date) })"
              @click="act(() => api.openBackupCopyFolder(c.day))"
            >
              <FolderIcon class="icon" />
            </button>
            <button
              type="button"
              class="ghost delete-copy"
              :title="t('restore.deleteCopy', { date: formatDay(c.date) })"
              :aria-label="t('restore.deleteCopy', { date: formatDay(c.date) })"
              @click="deleteCopy(c)"
            >
              <BinIcon class="icon" />
            </button>
          </div>
        </template>
      </template>
    </div>
  </section>
</template>

<style scoped>
/* over the four windows, which BackupView hides */
.backup-sheet {
  position: absolute;
  inset: 0;
  visibility: visible;
  display: flex;
  flex-direction: column;
}
/* the backups, or the characters of one of them: the part that scrolls in the window */
.page {
  padding: 14px 16px 18px;
}
.page > p {
  margin: 0 0 6px;
}
/* game mode shown, whose backups are listed: the two names on each side of a thin line */
.mode-line {
  display: flex;
  gap: 8px;
  font-size: 13px;
  color: var(--gold-pale);
}
.mode-line span + span {
  padding-left: 8px;
  border-left: 1px solid var(--border-strong);
}
/* one row per dated backup: its date, its number of characters, the mark that says it opens, then its folder and its
   bin */
.copy-row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding-right: 4px;
  border-bottom: 1px solid var(--border);
}
.help + .copy-row {
  border-top: 1px solid var(--border);
}
.copy-row:hover {
  background: var(--panel-3);
}
.copy-row:hover .date {
  color: var(--gold-pale);
}
.copy-row .copy {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 0 8px 8px;
  border: 0;
  background: transparent;
  text-align: left;
}
.date {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 14.5px;
  font-weight: 600;
}
.count {
  flex: none;
  font-size: 13px;
}
.go {
  flex: none;
  width: 14px;
  text-align: center;
  font-size: 16px;
  line-height: 1;
  color: var(--gold);
}
.copy-row .ghost {
  flex: none;
  display: grid;
  place-items: center;
  width: 30px;
  height: 28px;
  padding: 0;
  color: var(--text);
}
.copy-row .ghost:hover {
  color: var(--gold-pale);
}
.icon {
  width: 18px;
  height: 18px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
}
/* narrow page: the date keeps as much room as it can */
@container settings-page (width <= 1300px) {
  .page {
    padding: 12px 10px;
  }
  .copy-row,
  .copy-row .copy {
    gap: 6px;
  }
  .copy-row .copy {
    padding-left: 4px;
  }
  .date {
    font-size: 14px;
  }
  .copy-row .ghost {
    width: 28px;
  }
}
/* open backup: the way back, then its day */
.copy-head {
  display: flex;
  align-items: center;
  gap: 12px;
  margin: 6px 0;
}
.copy-head .back {
  flex: none;
}
.copy-day {
  min-width: 0;
  font-size: 14.5px;
  overflow-wrap: anywhere;
  color: var(--gold-pale);
}
.section {
  margin-top: 12px;
}
.section .section-title {
  margin-bottom: 0;
}
/* a character of the backup: its row of the Characters tab, then the mark that says it opens. Nothing is selected here:
   the box of the row is hidden */
.character {
  display: flex;
  align-items: center;
  gap: 4px;
  padding-right: 4px;
  border-bottom: 1px solid var(--border);
  cursor: pointer;
}
.character:hover {
  background: var(--panel-2);
}
.character > .character-row {
  flex: 1;
  min-width: 0;
  border-bottom: 0;
}
.character-row :deep(.check) {
  display: none;
}
/* banner of the backup above the sheet: the warm background of the selection bar, the date in gold */
.backup-banner {
  display: flex;
  align-items: center;
  gap: 12px;
  margin: 12px 18px 0;
  padding: 8px 12px;
  border: 1px solid var(--gold-dim);
  border-radius: var(--radius);
  background: var(--chosen-bg);
}
.backup-banner .label {
  flex: 1;
  color: var(--gold);
  font-weight: 600;
}
.outcome {
  margin: 8px 18px 0;
  font-size: 13px;
}
/* successful restoration: two larger lines, in the green of a success */
.restored {
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 16px;
  font-weight: 600;
  color: var(--ok);
}
.restored p {
  margin: 0;
}
/* full path where the character was set aside, long and without a space: wraps anywhere, can be selected */
.restored .path {
  font-size: 14px;
  word-break: break-all;
}
/* the sheet takes the rest of the height and scrolls in its window */
.sheet {
  flex: 1;
  margin: var(--window-gap);
}
</style>
