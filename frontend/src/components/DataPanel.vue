<script setup lang="ts">
import { ref } from 'vue'
import { api, type DataImportInspection } from '../api'
import { t } from '../i18n'
import DataImportDialog from './DataImportDialog.vue'

// Onglet Données des réglages : l'export des données de l'application (un lien de téléchargement, le backend nomme
// le fichier) et leur import. Un zip choisi est d'abord inspecté par le backend, sans rien écrire ; la fenêtre
// DataImportDialog montre ce qu'il contient et ce qu'il remplace, et n'importe que sur confirmation.
const input = ref<HTMLInputElement | null>(null)
/** une inspection est en cours */
const inspecting = ref(false)
/** inspection refusée : le message de l'API, effacé au fichier suivant */
const inspectError = ref('')
/** fichier inspecté et son contenu, tant que la fenêtre d'import est ouverte */
const chosen = ref<{ file: File; inspection: DataImportInspection } | null>(null)

async function inspect() {
  const file = input.value!.files![0]
  // vidé : le même fichier peut être choisi à nouveau (sinon aucun « change »)
  input.value!.value = ''
  if (!file) return
  inspecting.value = true
  inspectError.value = ''
  try {
    chosen.value = { file, inspection: await api.inspectDataImport(file) }
  } catch (e) {
    inspectError.value = (e as Error).message
  } finally {
    inspecting.value = false
  }
}

/** pas d'export lancé pendant une inspection */
function exportClick(e: MouseEvent) {
  if (inspecting.value) e.preventDefault()
}
</script>

<template>
  <div class="data">
    <p class="intro">{{ t('data.intro') }}</p>
    <div class="buttons">
      <a
        class="button export"
        :href="api.dataExportUrl()"
        download
        :aria-disabled="inspecting"
        @click="exportClick"
        >{{ t('data.export') }}</a
      >
      <button type="button" class="import" :disabled="inspecting" @click="input!.click()">
        {{ t('data.import') }}
      </button>
      <input ref="input" type="file" accept=".zip,application/zip" hidden @change="inspect" />
    </div>
    <p v-if="inspecting" class="progress muted" role="status">{{ t('data.inspecting') }}</p>
    <p v-if="inspectError" class="inspect-error error-text">{{ inspectError }}</p>
    <DataImportDialog v-if="chosen" :file="chosen.file" :inspection="chosen.inspection" @close="chosen = null" />
  </div>
</template>

<style scoped>
.data {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.data p {
  margin: 0;
}
.buttons {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
/* lien présenté en bouton, inactif pendant une inspection comme le bouton d'import */
.export[aria-disabled='true'] {
  opacity: 0.5;
  cursor: not-allowed;
}
</style>
