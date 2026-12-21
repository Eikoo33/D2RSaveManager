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
import { formatDate, formatDay, formatNumber, t } from '../i18n'
import { toast } from '../store'

// Fenêtre « Restaurer une copie… » de l'onglet Collection : les copies de la collection du mode affiché gardées par les
// copies des sauvegardes, la plus récente d'abord. Choisir une copie lisible demande une confirmation qui la compare à
// la collection actuelle (`current`, celle que l'onglet a lue) ; la restauration réussie est dite dans un toast et
// ferme la fenêtre, un refus s'affiche dans la fenêtre, qui reste ouverte.
const props = defineProps<{ current: CollectionView }>()
const emit = defineEmits<{ close: [] }>()

const closeButton = ref<HTMLButtonElement | null>(null)
/** premier bouton radio du choix entre deux collections datées : il prend le focus quand la question vient */
const firstChoice = ref<HTMLInputElement | null>(null)
const copies = ref<CollectionBackup[]>([])
const loading = ref(true)
/** lecture des copies refusée : le message de l'API */
const error = ref('')
/** une restauration est en cours */
const restoring = ref(false)
/** restauration refusée : le message de l'API, effacé à la restauration suivante */
const restoreError = ref('')
/**
 * les collections datées se montrent, comme dans l'onglet : réglage actif et collection datée lue. Sinon, rien d'elles
 * n'est dit des copies
 */
const datedShown = computed(() => collection.dated?.enabled === true)
/** copie dont la restauration attend le choix entre sa collection datée et celle en cours ; null hors de ce choix */
const choosing = ref<CollectionBackup | null>(null)
/** collection datée gardée, choisie par l'utilisateur ; null tant qu'il n'a pas choisi */
const datedChoice = ref<DatedChoice | null>(null)

/**
 * la copie `c` garde une autre collection datée que celle en cours, lue par l'onglet : la restauration demande laquelle
 * garder. Pas quand un trophée de la copie finit celle en cours, ni quand celle de la copie est déjà un trophée
 */
function choiceNeeded(c: CollectionBackup): boolean {
  const d = collection.dated
  if (!d || c.datedStartedAt === null || c.currentWonAsTrophy) return false
  if (d.trophies.some((trophy) => trophy.startedAt === c.datedStartedAt)) return false
  return d.dated.state !== 'none' && d.dated.startedAt !== c.datedStartedAt
}

/**
 * demande laquelle des deux collections datées garder ; la restauration part sur « Restaurer ». Le focus va à la
 * question : elle se montre, et Échap ferme toujours la fenêtre
 */
async function askChoice(c: CollectionBackup) {
  datedChoice.value = null
  choosing.value = c
  await nextTick()
  firstChoice.value!.focus()
}

/** restaure la copie choisie, après une confirmation qui la compare à la collection actuelle */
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

/** restaure la copie `c`, avec le choix `dated` entre deux collections datées s'il a été demandé */
async function restore(c: CollectionBackup, dated?: DatedChoice) {
  const date = formatDay(c.date)
  // dit ce qu'est devenue la collection datée quand elle se montre, ou quand l'utilisateur a choisi : lu avant la
  // restauration, qui relit la collection datée
  const tellDated = datedShown.value || dated !== undefined
  choosing.value = null
  restoring.value = true
  restoreError.value = ''
  try {
    const r = await restoreCollection(c.day, dated)
    const done = r.found === 1 ? 'collection.restore.doneOne' : 'collection.restore.done'
    const said = [t(done, { date, found: formatNumber(r.found) })]
    if (r.setAside) said.push(t('collection.restore.setAside', { path: r.setAside }))
    if (tellDated) {
      said.push(...datedOutcomeSentences(r.dated, r.datedSetAside, r.datedWonAsTrophy))
      const count = r.trophiesAdded
      if (count > 0) said.push(t('collection.restore.trophiesAdded', { count: formatNumber(count) }))
    }
    // long : il reste jusqu'à ce que l'utilisateur le ferme
    toast(said.join(' '), 'ok', null)
    emit('close')
  } catch (e) {
    // le backend demande le choix (réglage coupé, ou collection datée changée depuis sa lecture) : la question vient,
    // sauf si le choix vient d'être envoyé (son message dit alors le refus)
    const choiceRequired = e instanceof ApiError && e.code === 'DATED_COLLECTION_CHOICE_REQUIRED'
    if (choiceRequired && dated === undefined) await askChoice(c)
    else restoreError.value = (e as Error).message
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
/* sous la date : la collection datée et les trophées de la copie, sur une ligne à part, séparés par un point « · » */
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
/* avertissement : jaune, comme les autres avertissements */
.won {
  flex-basis: 100%;
  color: #ffcc66;
}
/* choix entre deux collections datées : un cadre sous la liste, un bouton radio par collection */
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
/* un refus peut donner un chemin sans espace ni tiret : il passe à la ligne n'importe où, comme les toasts */
.restore-error {
  overflow-wrap: anywhere;
}
</style>
