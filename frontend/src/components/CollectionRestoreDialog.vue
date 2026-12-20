<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { api, type CollectionBackup, type CollectionView } from '../api'
import { restoreCollection } from '../collection'
import { confirmDialog } from '../dialogs'
import { formatDate, formatDay, formatNumber, t } from '../i18n'
import { toast } from '../store'

// Fenêtre « Restaurer une copie… » de l'onglet Collection : les copies de la collection du mode affiché gardées par les
// copies des sauvegardes, la plus récente d'abord. Choisir une copie lisible demande une confirmation qui la compare à
// la collection actuelle (`current`, celle que l'onglet a lue) ; la restauration réussie est dite dans un toast et
// ferme la fenêtre, un refus s'affiche dans la fenêtre, qui reste ouverte.
const props = defineProps<{ current: CollectionView }>()
const emit = defineEmits<{ close: [] }>()

const closeButton = ref<HTMLButtonElement | null>(null)
const copies = ref<CollectionBackup[]>([])
const loading = ref(true)
/** lecture des copies refusée : le message de l'API */
const error = ref('')
/** une restauration est en cours */
const restoring = ref(false)
/** restauration refusée : le message de l'API, effacé à la restauration suivante */
const restoreError = ref('')

/** début et trouvailles d'une collection commencée */
function summary(startedAt: number, found: number): string {
  return t('collection.restore.summary', { started: formatDate(startedAt), found: formatNumber(found) })
}

/** la collection actuelle, pour la comparaison de la confirmation */
function currentSummary(): string {
  const v = props.current
  if (v.state === 'started') return summary(v.startedAt!, v.found)
  return t(v.state === 'notStarted' ? 'collection.restore.notStarted' : 'collection.restore.unreadable')
}

/** restaure la copie choisie, après une confirmation qui la compare à la collection actuelle */
async function choose(c: CollectionBackup) {
  const date = formatDay(c.date)
  let message = t('collection.restore.confirmText', {
    date,
    copy: summary(c.startedAt!, c.found!),
    current: currentSummary(),
  })
  const { state, found } = props.current
  if (state === 'started' && c.found! < found) {
    message += ` ${t('collection.restore.fewer', { copy: formatNumber(c.found!), current: formatNumber(found) })}`
  }
  const ok = await confirmDialog(t('collection.restore.confirmTitle', { date }), message, t('restore.restore'))
  if (!ok) return
  restoring.value = true
  restoreError.value = ''
  try {
    const r = await restoreCollection(c.day)
    const done = t('collection.restore.done', { date, found: formatNumber(r.found) })
    toast(r.setAside ? `${done} ${t('collection.restore.setAside', { path: r.setAside })}` : done)
    emit('close')
  } catch (e) {
    restoreError.value = (e as Error).message
  } finally {
    restoring.value = false
  }
}

onMounted(async () => {
  // le focus dans la fenêtre : Échap la ferme aussitôt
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
      <h3>{{ t('collection.restore.title') }}</h3>
      <p class="intro muted">{{ t('collection.restore.intro') }}</p>
      <p v-if="loading" class="loading muted">{{ t('loading') }}</p>
      <p v-else-if="error" class="error-text">{{ error }}</p>
      <p v-else-if="copies.length === 0" class="empty muted">{{ t('collection.restore.none') }}</p>
      <ul v-else class="copies">
        <li v-for="c in copies" :key="c.day">
          <button type="button" class="copy" :disabled="!c.readable || restoring" @click="choose(c)">
            <span class="date">{{ formatDay(c.date) }}</span>
            <span v-if="c.readable" class="summary">{{ summary(c.startedAt!, c.found!) }}</span>
            <span v-else class="error-text">{{ t('collection.restore.unreadable') }}</span>
          </button>
        </li>
      </ul>
      <p v-if="restoring" class="progress muted" role="status">{{ t('collection.restore.running') }}</p>
      <p v-if="restoreError" class="restore-error error-text">{{ restoreError }}</p>
      <div class="actions">
        <button ref="closeButton" type="button" @click="emit('close')">{{ t('close') }}</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.backdrop {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.6);
  display: grid;
  place-items: center;
  z-index: 90;
}
.dialog {
  width: min(520px, calc(100vw - 32px));
  max-height: calc(100vh - 32px);
  overflow-y: auto;
  background: var(--panel-2);
  border: 1px solid var(--border-strong);
  border-radius: 10px;
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  box-shadow: var(--shadow);
}
.dialog p {
  margin: 0;
}
/* liste des copies : un cadre, une ligne par copie (date à gauche, début et trouvailles à droite) */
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
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
</style>
