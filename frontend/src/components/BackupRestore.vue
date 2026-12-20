<script setup lang="ts">
// Sous-onglet Restauration de l'onglet Sauvegardes : les copies datées (la plus récente d'abord), les personnages d'une
// copie, puis la fiche en lecture seule de l'un d'eux.
import { computed, onActivated, onMounted, ref, watch } from 'vue'
import { api, ApiError, type BackupCopy, type BackupOverview, type CharacterInfo } from '../api'
import { confirmDialog, folderLabel } from '../dialogs'
import { locale, t } from '../i18n'
import { changed, store } from '../store'
import { noSaveInMode } from '../gameMode'
import CharacterCard from './CharacterCard.vue'
import CharacterDetail from './CharacterDetail.vue'

const copies = ref<BackupCopy[]>([])
const loading = ref(true)
/** lecture des copies refusée : le message de l'API */
const error = ref('')
/** aucun dossier des copies réglé (`BAD_REQUEST`) : renvoi au sous-onglet Paramétrage */
const noFolder = ref(false)

/** copie ouverte, ses personnages et leur lecture */
const copy = ref<BackupCopy | null>(null)
const characters = ref<CharacterInfo[]>([])
const charactersLoading = ref(false)
const charactersError = ref('')
/** personnage de la copie dont la fiche est ouverte */
const opened = ref<CharacterInfo | null>(null)
/** restauration du personnage ouvert : en cours, son compte rendu ou son refus */
const restoring = ref(false)
/**
 * compte rendu d'une restauration réussie, en deux lignes : la place du personnage, puis le sort du remplacé ; le
 * chemin de sa mise de côté est rendu à part, entre le texte qui le précède et celui qui le suit
 */
const restored = ref<{ done: string; setAside: { before: string; path: string; after: string } | null } | null>(null)
const restoreError = ref('')

/** état des sauvegardes (dossier réglé, présent sur le disque), relu avec les copies */
const backupState = ref<BackupOverview | null>(null)

async function readBackupState() {
  try {
    backupState.value = await api.backup()
  } catch {
    // backend arrêté : la bannière de l'en-tête le signale déjà, et l'ouverture répondra son propre refus
  }
}

/** raison pour laquelle le dossier de sauvegarde ne peut pas être ouvert, ou '' s'il peut l'être */
const folderBlocked = computed(() => {
  const o = backupState.value
  if (!o || o.dirExists) return ''
  return o.dir ? t('restore.folderMissing', { dir: o.dir }) : t('restore.folderNotSet')
})

/** action sur le dossier des copies refusée (ouverture, suppression) : le message de l'API, effacé à l'essai suivant */
const actionError = ref('')

/** lance une action sur un dossier des copies, son refus affiché au-dessus de la liste */
async function act(action: () => Promise<void>) {
  actionError.value = ''
  try {
    await action()
  } catch (e) {
    actionError.value = (e as Error).message
  }
}

/** envoie une copie datée à la corbeille de Windows, après confirmation, puis relit la liste */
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
    await loadCopies()
  })
}

/** date d'une copie (`2026-12-16`) en toutes lettres, dans la langue de l'interface */
function formatDay(iso: string): string {
  return new Date(`${iso}T00:00:00`).toLocaleDateString(locale.value, { dateStyle: 'full' })
}

/** personnages de la copie par dossier : les actifs, puis chaque dossier d'archive par ordre alphabétique */
const sections = computed(() => {
  const folders = [...new Set(characters.value.map((c) => c.folder))].sort((a, b) => a.localeCompare(b))
  return folders.map((folder) => ({
    folder,
    title: folder === '' ? t('activeCharacters') : folder,
    items: characters.value.filter((c) => c.folder === folder),
  }))
})

async function loadCopies() {
  void readBackupState()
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

// relue à chaque retour sur le sous-onglet (gardé en vie) : une copie faite ou un dossier réglé entre-temps apparaît
let mounted = false
onMounted(async () => {
  await loadCopies()
  mounted = true
})
onActivated(() => {
  // premier affichage : le montage s'en charge
  if (mounted) void loadCopies()
})

/**
 * numéro de la dernière lecture des personnages : la réponse d'une lecture dépassée (copie quittée, ou rouverte) est
 * ignorée, pour que la liste affichée soit toujours celle de la copie ouverte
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
 * Le mode affiché a changé (bascule de l'en-tête) : chaque copie est le dossier d'un mode, la liste est relue (le
 * backend n'en sert que celles du nouveau mode) et la copie ouverte, avec sa fiche, se ferme.
 */
watch(
  () => JSON.stringify(store.status?.gameMode),
  () => {
    copy.value = null
    opened.value = null
    void loadCopies()
  },
)

function openCharacter(c: CharacterInfo) {
  opened.value = c
  restored.value = null
  restoreError.value = ''
}

/**
 * restaure le personnage ouvert, après confirmation : la version de la copie remplace celui du même nom, mis de côté
 * dans le dossier `set-aside` du dossier de données de l'application ; les vues des sauvegardes se rechargent ensuite.
 * Seul le résultat de la dernière restauration confirmée reste affiché.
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
    <!-- fiche en lecture seule d'un personnage de la copie, sous le bandeau de la copie -->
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
      <div class="sheet">
        <CharacterDetail :character="opened" :backup-day="copy.day" :folders="[]" @close="opened = null" />
      </div>
    </template>
    <!-- personnages de la copie -->
    <div v-else-if="copy" class="page scroll">
      <div class="head">
        <button type="button" class="back small" @click="copy = null">← {{ t('restore.backToCopies') }}</button>
        <h2>{{ t('restore.backupOf', { date: formatDay(copy.date) }) }}</h2>
      </div>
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
    <!-- copies datées -->
    <div v-else class="page scroll">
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
              c.characterCount === 1 ? t('restore.charactersOne') : t('restore.characters', { n: c.characterCount })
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
</template>

<style scoped>
.backup-restore {
  height: 100%;
  display: flex;
  flex-direction: column;
}
/* listes (copies, personnages) : la page des réglages (1180 px au plus, centrée), qui défile seule */
.page {
  flex: 1;
  min-height: 0;
  width: 100%;
  max-width: 1180px;
  margin: 0 auto;
  padding: 20px 22px 40px;
}
.page > p {
  margin: 0 0 6px;
}
/* en-tête du sous-onglet : le bouton qui ouvre le dossier de sauvegarde, à droite */
.restore-head {
  display: flex;
  justify-content: flex-end;
  margin-bottom: 14px;
}
/* liste des copies : un cadre, une ligne par copie (date à gauche, nombre de personnages, 📂 puis 🗑 à droite) */
.copies {
  display: flex;
  flex-direction: column;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  background: var(--panel);
  overflow: hidden;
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
  display: flex;
  align-items: center;
  gap: 14px;
  margin-bottom: 14px;
}
.head h2 {
  margin: 0;
  font-size: 18px;
  color: var(--gold);
}
/* groupes de cartes : ceux de l'onglet Personnages */
.section + .section {
  margin-top: 18px;
}
.section-title {
  font-size: 11.5px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
  margin: 4px 0 8px;
  padding-bottom: 4px;
  border-bottom: 1px solid var(--border);
}
.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(230px, 1fr));
  gap: 10px;
}
/* bandeau de la copie au-dessus de la fiche : le fond chaud de la barre de sélection, la date en or */
.backup-banner {
  display: flex;
  align-items: center;
  gap: 12px;
  margin: 12px 18px 0;
  padding: 8px 12px;
  border: 1px solid var(--gold-dim);
  border-radius: var(--radius);
  background: #2a2118;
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
/* restauration réussie : deux lignes plus grandes, du vert d'un état positif */
.restored {
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 16px;
  font-weight: 600;
  color: #9fd49a;
}
.restored p {
  margin: 0;
}
/* chemin complet de la mise de côté, long et sans espace : passe à la ligne n'importe où, reste sélectionnable */
.restored .path {
  font-size: 14px;
  word-break: break-all;
}
/* la fiche prend le reste de la hauteur et défile en elle-même */
.sheet {
  flex: 1;
  min-height: 0;
}
</style>
