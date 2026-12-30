<script setup lang="ts">
import { ref } from 'vue'
import { api, type DataImportInspection } from '../../api'
import { t } from '../../i18n'
import { toastError } from '../../store'
import DataImportDialog from './DataImportDialog.vue'
import ImportRule from './ImportRule.vue'
import ButtonIcon from '../common/ButtonIcon.vue'
import SlottedText from '../common/SlottedText.vue'

// Data tab of the settings, in three blocks: the export of the data of the application, their import, and where the
// files are. A chosen zip is first inspected by the backend, without writing anything; the window DataImportDialog
// shows what it holds and what it replaces, and imports it on confirmation only.

/** what the export holds, and what it leaves out */
const HELD = ['settings', 'collections', 'favourites', 'histories', 'overlayLog'] as const
const LEFT_OUT = ['buffer', 'setAside', 'applicationLog', 'saves'] as const

/** download link of the export, followed by the button of the tab: the backend names the file */
const download = ref<HTMLAnchorElement | null>(null)
const input = ref<HTMLInputElement | null>(null)
/** an inspection is running */
const inspecting = ref(false)
/** inspection refused: the message of the API, cleared by the next file */
const inspectError = ref('')
/** file inspected and what it holds, while the import window is open */
const chosen = ref<{ file: File; inspection: DataImportInspection } | null>(null)

async function inspect() {
  const file = input.value!.files![0]
  // emptied: the same file can be chosen again (otherwise no "change" comes)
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

const openFolder = () => api.openLogFolder().catch(toastError)
</script>

<template>
  <div class="data">
    <section class="block export">
      <h4 class="group-title">{{ t('data.group.export') }}</h4>
      <div class="lists">
        <div>
          <h5>{{ t('data.holds') }}</h5>
          <ul class="held">
            <li v-for="k in HELD" :key="k">{{ t(`data.holds.${k}`) }}</li>
          </ul>
        </div>
        <div>
          <h5>{{ t('data.leavesOut') }}</h5>
          <ul class="left-out muted">
            <li v-for="k in LEFT_OUT" :key="k">{{ t(`data.leavesOut.${k}`) }}</li>
          </ul>
        </div>
      </div>
      <div class="action">
        <button type="button" class="primary" :disabled="inspecting" @click="download!.click()">
          <ButtonIcon name="exportFile" />
          {{ t('data.export') }}
        </button>
        <a ref="download" :href="api.dataExportUrl()" download hidden></a>
        <span class="field-hint">{{ t('data.exportHint') }}</span>
      </div>
    </section>
    <section class="block import">
      <h4 class="group-title">{{ t('data.group.import') }}</h4>
      <p>{{ t('data.importText') }}</p>
      <ImportRule />
      <div class="action">
        <button type="button" :disabled="inspecting" @click="input!.click()">
          <ButtonIcon name="importFile" />
          {{ t('data.import') }}
        </button>
        <input ref="input" type="file" accept=".zip,application/zip" hidden @change="inspect" />
        <span v-if="inspecting" class="progress muted" role="status">{{ t('data.inspecting') }}</span>
      </div>
      <p v-if="inspectError" class="inspect-error error-text">{{ inspectError }}</p>
    </section>
    <section class="block files">
      <h4 class="group-title">{{ t('data.group.files') }}</h4>
      <p>
        <SlottedText :text="t('data.filesText')">
          <template #folder><code>logs</code></template>
        </SlottedText>
      </p>
      <div class="action">
        <button type="button" @click="openFolder">
          <ButtonIcon name="openFolder" />
          {{ t('log.openFolder') }}
        </button>
      </div>
    </section>
    <DataImportDialog v-if="chosen" :file="chosen.file" :inspection="chosen.inspection" @close="chosen = null" />
  </div>
</template>

<style scoped>
/* the export and the import side by side, the place of the files under them */
.data {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  align-items: start;
  gap: 14px;
}
.block {
  display: grid;
  gap: 10px;
  padding: 14px 16px;
  border: 1px solid var(--border);
}
.files {
  grid-column: 1 / -1;
}
p,
h4,
h5,
ul {
  margin: 0;
}
.group-title {
  font-size: 13px;
  letter-spacing: 0.1em;
  color: var(--gold);
}
.lists {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0 20px;
}
h5 {
  margin-bottom: 4px;
  font-size: 12.5px;
  font-weight: 600;
  color: var(--muted);
}
ul {
  padding: 0;
  list-style: none;
}
li {
  position: relative;
  padding: 2px 0 2px 20px;
}
li::before {
  position: absolute;
  left: 0;
}
.held li::before {
  content: '✓';
  color: var(--ok);
}
.left-out li::before {
  content: '✕';
}
.action {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 12px;
}
/* a refusal can hold a name without space: it wraps anywhere */
.inspect-error {
  overflow-wrap: anywhere;
}
</style>
