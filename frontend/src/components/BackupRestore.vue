<script setup lang="ts">
// Restore window of the Backups tab: the dated backups (the most recent first), then the characters of a backup. A
// character asks for its read-only sheet (`open`), which the tab shows in a window over the page.
import { computed, onActivated, onDeactivated, onMounted, ref, watch } from 'vue'
import { api, ApiError, type BackupCopy, type CharacterInfo } from '../api'
import { backups, copyDay } from '../backups'
import { confirmDialog } from '../dialogs'
import { t, tCount } from '../i18n'
import { store } from '../store'
import { noSaveInMode } from '../gameMode'
import BinIcon from './BinIcon.vue'
import CharacterRow from './CharacterRow.vue'
import FolderIcon from './FolderIcon.vue'

const emit = defineEmits<{ open: [character: CharacterInfo, copy: BackupCopy] }>()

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
  const date = copyDay(c)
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
  * backend only serves those of the new mode) and the open backup closes.
 */
watch(
  () => JSON.stringify(store.status?.gameMode),
  () => {
    copy.value = null
    void readCopies()
  },
)
</script>

<template>
  <section class="restore window">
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
          <h3 class="copy-day">{{ t('restore.backupOf', { date: copyDay(copy) }) }}</h3>
        </div>
        <div v-if="charactersLoading" class="empty">{{ t('loading') }}</div>
        <p v-else-if="charactersError" class="error-text">{{ charactersError }}</p>
        <div v-else-if="characters.length === 0" class="empty">{{ t('restore.noCharacters') }}</div>
        <p v-else class="help field-hint">{{ t('restore.helpCharacters') }}</p>
        <section v-for="sec in sections" :key="sec.folder" class="section">
          <h3 class="section-title">
            {{ sec.title }} <span class="faint">({{ sec.items.length }})</span>
          </h3>
          <div
            v-for="c in sec.items"
            :key="c.id"
            class="character"
            role="button"
            tabindex="0"
            @click="emit('open', c, copy)"
            @keydown.enter="emit('open', c, copy)"
            @keydown.space.prevent="emit('open', c, copy)"
          >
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
              <span class="date">{{ copyDay(c) }}</span>
              <span class="count muted">{{
                tCount('count.characters', c.characterCount, { n: c.characterCount })
              }}</span>
              <!-- the row opens -->
              <span class="go" aria-hidden="true">›</span>
            </button>
            <button
              type="button"
              class="ghost open-copy-folder"
              :title="t('restore.openCopyFolder', { date: copyDay(c) })"
              :aria-label="t('restore.openCopyFolder', { date: copyDay(c) })"
              @click="act(() => api.openBackupCopyFolder(c.day))"
            >
              <FolderIcon class="icon" />
            </button>
            <button
              type="button"
              class="ghost delete-copy"
              :title="t('restore.deleteCopy', { date: copyDay(c) })"
              :aria-label="t('restore.deleteCopy', { date: copyDay(c) })"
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
.character:focus-visible {
  outline: 2px solid var(--gold);
  outline-offset: -2px;
}
.character > .character-row {
  flex: 1;
  min-width: 0;
  border-bottom: 0;
}
.character-row :deep(.check) {
  display: none;
}
</style>
