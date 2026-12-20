<script setup lang="ts">
import { onMounted, ref } from 'vue'
import type { CurrentCollection, DataImportInspection, ImportedCollection } from '../api'
import { importData } from '../dataImport'
import { modeName } from '../gameMode'
import { formatDate, formatNumber, t } from '../i18n'
import { toast } from '../store'

// Fenêtre « Importer des données » de l'onglet Données des réglages : ce que contient le zip choisi (`inspection`, lue
// par le backend sans rien écrire) et ce qu'il remplace. L'import n'a lieu que sur « Importer » (danger : rien n'est
// gardé de ce qui est remplacé) ; réussi, un toast donne les nombres et la fenêtre se ferme ; refusé, le message
// reste dans la fenêtre, ouverte. Montée dans la fenêtre des réglages : Échap ne ferme qu'elle.
const props = defineProps<{ file: Blob; inspection: DataImportInspection }>()
const emit = defineEmits<{ close: [] }>()

const cancelButton = ref<HTMLButtonElement | null>(null)
/** un import est en cours */
const importing = ref(false)
/** import refusé : le message de l'API, effacé à l'essai suivant */
const importError = ref('')

/** début et trouvailles d'une collection commencée */
function summary(startedAt: number, found: number): string {
  return t('collection.restore.summary', { started: formatDate(startedAt), found: formatNumber(found) })
}

/** la collection actuelle du mode : commencée, pas commencée ou illisible */
function currentSummary(c: CurrentCollection): string {
  if (c.state === 'started') return summary(c.startedAt!, c.found!)
  return t(c.state === 'notStarted' ? 'collection.restore.notStarted' : 'collection.restore.unreadable')
}

/** la collection importée perd des trouvailles par rapport à l'actuelle, commencée */
const fewer = (c: ImportedCollection) => c.current.state === 'started' && c.found < c.current.found!

async function confirm() {
  importing.value = true
  importError.value = ''
  try {
    const r = await importData(props.file)
    toast(
      t('data.import.done', {
        settings: t(`data.import.doneSettings.${r.settings}`),
        collections: formatNumber(r.collections),
        favouriteLists: formatNumber(r.favouriteLists),
        histories: formatNumber(r.histories),
      }),
    )
    emit('close')
  } catch (e) {
    importError.value = (e as Error).message
  } finally {
    importing.value = false
  }
}

// le focus sur Annuler, pas sur Importer : Entrée ne lance pas un import qui ne garde rien ; Échap ferme aussitôt
onMounted(() => cancelButton.value!.focus())
</script>

<template>
  <div class="backdrop" @mousedown.self="emit('close')" @keydown.esc.stop="emit('close')">
    <div class="dialog" role="dialog" aria-modal="true">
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
            <span class="imported">{{ t('data.import.imported', { summary: summary(c.startedAt, c.found) }) }}</span>
            <span class="current muted">{{ t('data.import.current', { summary: currentSummary(c.current) }) }}</span>
            <span v-if="fewer(c)" class="fewer">
              {{ t('data.import.fewer', { imported: formatNumber(c.found), current: formatNumber(c.current.found!) }) }}
            </span>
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
      <p v-if="importing" class="progress muted" role="status">{{ t('data.import.running') }}</p>
      <p v-if="importError" class="import-error error-text">{{ importError }}</p>
      <div class="actions">
        <button ref="cancelButton" type="button" class="cancel" :disabled="importing" @click="emit('close')">
          {{ t('cancel') }}
        </button>
        <button type="button" class="danger" :disabled="importing" @click="confirm">
          {{ t('data.import.confirm') }}
        </button>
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
.collections li {
  flex-direction: column;
}
.fate {
  margin-left: auto;
}
/* avertissement : jaune, comme les autres avertissements */
.fewer {
  border-left: 3px solid #ffcc66;
  padding-left: 8px;
  color: #ffcc66;
}
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
</style>
