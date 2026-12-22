<script setup lang="ts">
// Restore sub-tab of the Backups tab: the dated backups (the most recent first), the characters of a backup, then the
// read-only sheet of one of them.
import { computed, onActivated, onDeactivated, onMounted, ref, watch } from 'vue'
import { api, ApiError, type BackupCopy, type CharacterInfo } from '../api'
import { backups, readOverview } from '../backups'
import { confirmDialog, folderLabel } from '../dialogs'
import { locale, t, tCount } from '../i18n'
import { usePolling } from '../polling'
import { changed, store } from '../store'
import { noSaveInMode } from '../gameMode'
import CharacterCard from './CharacterCard.vue'
import CharacterDetail from './CharacterDetail.vue'

const copies = ref<BackupCopy[]>([])
const loading = ref(true)
/** reading of the backups refused: the message of the API */
const error = ref('')
/** no backup folder set (`BAD_REQUEST`): sends to the Settings sub-tab */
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

/** reads the state of the backups (folder set, present on the disk, last run) */
async function readState() {
  try {
    await readOverview()
  } catch {
    // backend stopped: the banner of the header already says so, and the opening will answer its own refusal
  }
}

/** why the backup folder cannot be opened, or '' when it can */
const folderBlocked = computed(() => {
  const o = backups.overview
  if (!o || o.dirExists) return ''
  return o.dir ? t('restore.folderMissing', { dir: o.dir }) : t('restore.folderNotSet')
})

/** refused action on the backup folder (opening, deletion): the message of the API, cleared at the next try */
const actionError = ref('')

/** runs an action on a backup folder, its refusal shown above the list */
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
    await reload()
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

/** reads the backups again, with their state */
async function reload() {
  void readState()
  await readCopies()
}

// the state is read every 5 seconds while the sub-tab is shown: it tells the end of an automatic run
usePolling(readState, readState)

// the backups are read again each time the sub-tab comes back (kept alive): a backup made or a folder set in the
// meantime appears; and when a run ends while they are shown
let shown = true
onMounted(readCopies)
onActivated(() => {
  shown = true
  // first display: the mounting takes care of it
  if (!loading.value) void readCopies()
})
onDeactivated(() => (shown = false))
watch(
  () => backups.finishedRuns,
  () => {
    if (shown) void readCopies()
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
    void reload()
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
  <div class="backup-restore">
    <!-- read-only sheet of a character of the backup, under the banner of the backup -->
    <template v-if="copy && opened">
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
    </template>
    <!-- characters of the backup -->
    <div v-else-if="copy" class="window-page">
      <div class="page-window window">
        <div class="head title-strip">
          <button type="button" class="back small" @click="copy = null">← {{ t('restore.backToCopies') }}</button>
          <h2>{{ t('restore.backupOf', { date: formatDay(copy.date) }) }}</h2>
        </div>
        <div class="page window-body">
          <div v-if="charactersLoading" class="empty">{{ t('loading') }}</div>
          <p v-else-if="charactersError" class="error-text">{{ charactersError }}</p>
          <div v-else-if="characters.length === 0" class="empty">{{ t('restore.noCharacters') }}</div>
          <section v-for="sec in sections" :key="sec.folder" class="section">
            <h3 class="section-title">
              {{ sec.title }} <span class="faint">({{ sec.items.length }})</span>
            </h3>
            <div class="grid">
              <CharacterCard v-for="c in sec.items" :key="c.id" :character="c" @click="openCharacter(c)" />
            </div>
          </section>
        </div>
      </div>
    </div>
    <!-- dated backups -->
    <div v-else class="window-page">
      <div class="page-window window">
        <div class="page window-body">
          <div class="restore-head">
            <button
              type="button"
              class="open-folder"
              :disabled="!!folderBlocked"
              :title="folderBlocked || undefined"
              @click="act(api.openBackupFolder)"
            >
              {{ t('restore.openFolder') }}
            </button>
          </div>
          <p v-if="actionError" class="action-error error-text">{{ actionError }}</p>
          <div v-if="loading" class="empty">{{ t('loading') }}</div>
          <template v-else-if="error">
            <p class="error-text">{{ error }}</p>
            <p v-if="noFolder" class="hint muted">{{ t('restore.noFolder') }}</p>
          </template>
          <div v-else-if="copies.length === 0" class="empty">{{ noSaveInMode ?? t('restore.none') }}</div>
          <div v-else class="copies">
            <div v-for="c in copies" :key="c.day" class="copy-row">
              <button type="button" class="copy" @click="openCopy(c)">
                <span class="date">{{ formatDay(c.date) }}</span>
                <span class="count muted">{{
                  tCount('count.characters', c.characterCount, { n: c.characterCount })
                }}</span>
              </button>
              <button
                type="button"
                class="ghost open-copy-folder"
                :title="t('restore.openCopyFolder', { date: formatDay(c.date) })"
                :aria-label="t('restore.openCopyFolder', { date: formatDay(c.date) })"
                @click="act(() => api.openBackupCopyFolder(c.day))"
              >
                📂
              </button>
              <button
                type="button"
                class="ghost delete-copy"
                :title="t('restore.deleteCopy', { date: formatDay(c.date) })"
                :aria-label="t('restore.deleteCopy', { date: formatDay(c.date) })"
                @click="deleteCopy(c)"
              >
                🗑
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.backup-restore {
  height: 100%;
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
/* head of the sub-tab: the button that opens the backup folder, on the right */
.restore-head {
  display: flex;
  justify-content: flex-end;
  margin-bottom: 14px;
}
/* list of the backups: one line per backup (date on the left, number of characters, 📂 then 🗑 on the right) */
.copies {
  display: flex;
  flex-direction: column;
}
.copy-row {
  display: flex;
  align-items: center;
  padding-right: 8px;
}
.copy-row + .copy-row {
  border-top: 1px solid var(--border);
}
.copy-row:hover {
  background: var(--panel-3);
}
.copy-row:hover .date {
  color: var(--gold);
}
.copies .copy {
  flex: 1;
  display: flex;
  justify-content: space-between;
  gap: 12px;
  padding: 9px 14px;
  border: 0;
  border-radius: 0;
  background: transparent;
  text-align: left;
}
.head {
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: center;
  gap: 14px;
}
.head .back {
  justify-self: start;
}
/* groups of cards: those of the Characters tab */
.section + .section {
  margin-top: 18px;
}
.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
  gap: 10px;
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
