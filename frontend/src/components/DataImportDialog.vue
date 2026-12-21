<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import {
  ApiError,
  type DataImportInspection,
  type DatedChoice,
  type GameMode,
  type ImportedCollection,
  type ImportedDatedCollection,
  type ImportedTrophies,
} from '../api'
import { collectionSummary, currentCollectionSummary, datedOutcomeSentences } from '../collection'
import { config } from '../config'
import { importData } from '../dataImport'
import { modeName, sameMode } from '../gameMode'
import { formatDate, formatNumber, t } from '../i18n'
import { toast } from '../store'

// Fenêtre « Importer des données » de l'onglet Données des réglages : ce que contient le zip choisi (`inspection`, lue
// par le backend sans rien écrire) et ce qu'il remplace. L'import n'a lieu que sur « Importer » (danger : rien n'est
// gardé de ce qui est remplacé) ; réussi, un toast donne les nombres et la fenêtre se ferme ; refusé, le message
// reste dans la fenêtre, ouverte. Montée dans la fenêtre des réglages : Échap ne ferme qu'elle. Le contenu défile
// seul : le pied (avancement, refus, boutons) reste visible en bas.
const props = defineProps<{ file: Blob; inspection: DataImportInspection }>()
const emit = defineEmits<{ close: [] }>()

const cancelButton = ref<HTMLButtonElement | null>(null)
/** premier bouton radio du choix entre les collections datées : il prend le focus quand le backend demande le choix */
const firstChoice = ref<HTMLInputElement | null>(null)
/** un import est en cours */
const importing = ref(false)
/** import refusé : le message de l'API, effacé à l'essai suivant */
const importError = ref('')

/** la collection importée perd des trouvailles par rapport à l'actuelle, commencée */
const fewer = (c: ImportedCollection) => c.current.state === 'started' && c.found < c.current.found!

/**
 * les collections datées se montrent : réglage actif, lu à l'ouverture (un import peut le changer). Sinon, rien d'elles
 * n'est dit, sauf le choix que l'import demande
 */
const datedShown = config.settings?.datedCollections === true

/** le backend a demandé le choix à l'import : une collection datée a commencé depuis l'inspection */
const choiceAsked = ref(false)
/** l'import demande le choix entre les collections datées du fichier et celles en cours, un pour tout le fichier */
const choiceNeeded = computed(
  () => choiceAsked.value || props.inspection.datedCollections.some((d) => d.choiceRequired),
)
/** collections datées gardées, choisies par l'utilisateur ; null tant qu'il n'a pas choisi */
const datedChoice = ref<DatedChoice | null>(null)

/** trophées du fichier montrés, avec les collections datées : les modes dont le fichier a au moins un trophée */
const trophies = computed(() => (datedShown ? props.inspection.trophies.filter((tr) => tr.trophies > 0) : []))

/** nombre de trophées du fichier pour un mode, au singulier pour un seul */
function trophiesInFile(tr: ImportedTrophies): string {
  if (tr.trophies === 1) return t('data.import.trophiesInFileOne')
  return t('data.import.trophiesInFile', { count: formatNumber(tr.trophies) })
}

/** trophées du fichier que l'import ajoute au mode : aucun (déjà là), un seul, ou plusieurs */
function trophiesNew(tr: ImportedTrophies): string {
  if (tr.trophiesAdded === 0) return t('data.import.trophiesNoneNew')
  if (tr.trophiesAdded === 1) return t('data.import.trophiesNewOne')
  return t('data.import.trophiesNew', { count: formatNumber(tr.trophiesAdded) })
}

/** ce que devient la collection datée apportée par le fichier pour son mode (`startedAt` non nul) */
function datedFate(d: ImportedDatedCollection): string {
  if (d.alreadyTrophy) return t('data.import.datedFate.alreadyTrophy')
  if (d.currentUnreadable) return t('data.import.datedFate.choiceUnreadable')
  if (d.choiceRequired) return t('data.import.datedFate.choice', { started: formatDate(d.currentStartedAt!) })
  if (d.currentStartedAt === d.startedAt) return t('data.import.datedFate.sameStart')
  return t('data.import.datedFate.putBack')
}

async function confirm() {
  const choice = datedChoice.value ?? undefined
  // dit ce que sont devenues les collections datées quand elles se montrent, ou quand l'utilisateur a choisi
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
    // par mode : ce qu'est devenue sa collection datée, puis ses trophées ajoutés. Les modes dont le zip n'apporte que
    // des trophées viennent après. Chaque ligne datée a au moins une phrase (collection datée apportée, ou celle en
    // cours finie par un trophée) ; un mode sans trophée ajouté n'a pas de phrase de trophées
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
    // long : il reste jusqu'à ce que l'utilisateur le ferme
    toast(said.join(' '), 'ok', null)
    emit('close')
  } catch (e) {
    // le backend demande le choix : la question vient et prend le focus, rien n'a été écrit. Sauf si le choix vient
    // d'être envoyé : son message dit alors le refus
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

// le focus sur Annuler, pas sur Importer : Entrée ne lance pas un import qui ne garde rien ; Échap ferme aussitôt.
// Sans défilement : la fenêtre s'ouvre en haut, sur son titre, la date de l'export et l'avertissement
onMounted(() => cancelButton.value!.focus({ preventScroll: true }))
</script>

<template>
  <div class="backdrop" @mousedown.self="emit('close')" @keydown.esc.stop="emit('close')">
    <div class="dialog" role="dialog" aria-modal="true">
      <div class="body">
        <h3>{{ t('data.import.title') }}</h3>
        <p class="origin muted">
          {{
            t('data.import.origin', { date: formatDate(inspection.exportedAt), version: inspection.applicationVersion })
          }}
        </p>
        <p class="rules">{{ t('data.import.rules') }}</p>
        <p class="settings">{{ t(`data.import.settings.${inspection.settings}`) }}</p>
        <section v-if="inspection.collections.length" class="collections">
          <h4>{{ t('data.import.collections') }}</h4>
          <ul>
            <li v-for="c in inspection.collections" :key="`${c.mode.gameKind}-${c.mode.hardcore}`">
              <span class="mode">{{ modeName(c.mode) }}</span>
              <span class="imported">{{
                t('data.import.imported', { summary: collectionSummary(c.startedAt, c.found) })
              }}</span>
              <span class="current muted">{{
                t('data.import.current', { summary: currentCollectionSummary(c.current) })
              }}</span>
              <span v-if="fewer(c)" class="fewer">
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
                <span class="imported">{{
                  t('data.import.datedImported', { started: formatDate(d.startedAt) })
                }}</span>
                <span class="fate muted">{{ datedFate(d) }}</span>
              </template>
              <span v-if="d.currentWonAsTrophy" class="won">{{ t('data.import.datedWon') }}</span>
            </li>
          </ul>
        </section>
        <section v-if="trophies.length" class="trophies">
          <h4>{{ t('data.import.trophies') }}</h4>
          <ul>
            <li v-for="tr in trophies" :key="`${tr.mode.gameKind}-${tr.mode.hardcore}`">
              <span class="mode">{{ modeName(tr.mode) }}</span>
              <span class="count">{{ trophiesInFile(tr) }}</span>
              <span class="fate muted">{{ trophiesNew(tr) }}</span>
            </li>
          </ul>
        </section>
        <section v-if="inspection.favouriteLists.length" class="lists">
          <h4>{{ t('data.import.lists') }}</h4>
          <ul>
            <li v-for="l in inspection.favouriteLists" :key="`${l.mode.gameKind}-${l.mode.hardcore}-${l.name}`">
              <span class="mode muted">{{ modeName(l.mode) }}</span>
              <span class="name">{{ l.name }}</span>
              <span class="fate muted">{{ t(`data.import.list.${l.exists}`) }}</span>
            </li>
          </ul>
        </section>
        <section v-if="inspection.histories.length" class="histories">
          <h4>{{ t('data.import.histories') }}</h4>
          <ul>
            <li v-for="h in inspection.histories" :key="h.history">
              <span class="name">{{ t(`data.import.history.${h.history}`) }}</span>
              <span class="fate muted">{{ t(`data.import.historyFate.${h.exists}`) }}</span>
            </li>
          </ul>
        </section>
        <section v-if="choiceNeeded" class="dated-choice">
          <p class="question">{{ t('data.import.choiceQuestion') }}</p>
          <label>
            <input ref="firstChoice" v-model="datedChoice" type="radio" value="keep" />{{
              t('data.import.choiceKeep')
            }}
          </label>
          <label><input v-model="datedChoice" type="radio" value="replace" />{{ t('data.import.choiceReplace') }}</label>
        </section>
      </div>
      <div class="footer">
        <p v-if="importing" class="progress muted" role="status">{{ t('data.import.running') }}</p>
        <p v-if="importError" class="import-error error-text">{{ importError }}</p>
        <div class="actions">
          <button ref="cancelButton" type="button" class="cancel" :disabled="importing" @click="emit('close')">
            {{ t('cancel') }}
          </button>
          <button type="button" class="danger" :disabled="importing || (choiceNeeded && !datedChoice)" @click="confirm">
            {{ t('data.import.confirm') }}
          </button>
        </div>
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
  z-index: 95;
}
.dialog {
  width: min(560px, calc(100vw - 32px));
  max-height: calc(100vh - 32px);
  background: var(--panel-2);
  border: 1px solid var(--border-strong);
  border-radius: 10px;
  display: flex;
  flex-direction: column;
  box-shadow: var(--shadow);
}
/* le contenu défile seul ; le pied (avancement, refus, boutons) reste visible en bas */
.body,
.footer {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 20px;
}
.body {
  overflow-y: auto;
  min-height: 0;
}
.footer {
  flex: none;
  padding-top: 12px;
  border-top: 1px solid var(--border);
}
.dialog p,
h4 {
  margin: 0;
}
h4 {
  color: var(--muted);
  font-weight: 600;
  margin-bottom: 6px;
}
/* une ligne encadrée par élément du fichier, comme la liste des copies de la collection */
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  background: var(--panel);
}
li {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 12px;
  padding: 8px 14px;
}
li + li {
  border-top: 1px solid var(--border);
}
.collections li,
.dated li {
  flex-direction: column;
}
.fate {
  margin-left: auto;
}
.dated .fate {
  margin-left: 0;
}
/* avertissement : jaune, comme les autres avertissements */
.fewer,
.won {
  border-left: 3px solid #ffcc66;
  padding-left: 8px;
  color: #ffcc66;
}
/* choix entre les collections datées : un cadre, un bouton radio par réponse */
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
.import-error {
  overflow-wrap: anywhere;
}
</style>
