<script setup lang="ts">
import { computed, ref } from 'vue'
import { api, instantMs } from '../../api'
import { backups, nothingCopied, runBackup, triggerLabel } from '../../backups'
import { formatDate, t, tCount } from '../../i18n'
import { toastError } from '../../store'
import ButtonIcon from '../common/ButtonIcon.vue'

// State window of the Backups tab: the last and the next backups, the immediate backup with its result, and the backup
// folder. The tab reads the state (backups.ts); this window only shows it.

const overview = computed(() => backups.overview)
/** the automatic backups are on, with a folder to write to */
const automatic = computed(() => !!overview.value?.enabled && !!overview.value.dir)

// ------------------------------------------------------------------ immediate backup
/** immediate backup asked here, whose answer is awaited */
const asked = ref(false)

/** why “Back up now” is disabled, or '' when it can be pressed */
const blocked = computed(() => {
  const o = overview.value
  if (!o) return t('loading')
  if (asked.value || o.running) return t('backup.running')
  return o.dir ? '' : t('restore.folderNotSet')
})

/** last run, whose result is written under the button; hidden while the next one is running */
const ended = computed(() => (asked.value || overview.value?.running ? null : (overview.value?.lastRun ?? null)))

/**
 * files copied by the last run, null when it copied none or failed. The backup folder alone is named: the History window
 * lists the dated folders filled. The folder is rendered apart, between the text before it and after it; a dash when the
 * run names no dated folder or no folder is set
 */
const copied = computed(() => {
  const o = overview.value
  const run = ended.value
  if (!o || !run || run.error || !run.copiedFiles) return null
  const [before, after] = tCount('backup.done', run.copiedFiles, { copied: run.copiedFiles }).split('{dir}')
  return { before, dir: (run.targetDirs.length && o.dir) || '—', after }
})

async function backUpNow() {
  asked.value = true
  try {
    await runBackup()
  } catch (e) {
    // a refused backup is not recorded: there is no last run to write under the button
    toastError(e)
  } finally {
    asked.value = false
  }
}

// ------------------------------------------------------------------ backup folder
/** why the backup folder cannot be opened, or '' when it can */
const folderBlocked = computed(() => {
  const o = overview.value
  if (!o || o.dirExists) return ''
  return o.dir ? t('restore.folderMissing', { dir: o.dir }) : t('restore.folderNotSet')
})

/** refused opening: the message of the API, cleared at the next try */
const openError = ref('')

async function openFolder() {
  openError.value = ''
  try {
    await api.openBackupFolder()
  } catch (e) {
    openError.value = (e as Error).message
  }
}
</script>

<template>
  <section class="state window">
    <h2 class="window-title">{{ t('backup.title') }}</h2>
    <div class="window-body">
      <template v-if="overview">
        <dl class="state-facts">
          <dt>{{ t('backup.last') }}</dt>
          <dd v-if="overview.lastRun">
            {{ formatDate(instantMs(overview.lastRun.startedAt)) }}
            <span class="badge trigger-badge" :class="overview.lastRun.triggerType.toLowerCase()">{{
              triggerLabel(overview.lastRun)
            }}</span>
          </dd>
          <dd v-else>{{ t('backup.historyEmpty') }}</dd>
          <template v-if="automatic && overview.nextDailyAt">
            <dt>{{ t('backup.nextDaily') }}</dt>
            <dd>{{ formatDate(overview.nextDailyAt) }}</dd>
          </template>
          <template v-if="automatic && overview.nextGameAt">
            <dt>{{ t('backup.nextGame') }}</dt>
            <dd>{{ formatDate(overview.nextGameAt) }}</dd>
          </template>
        </dl>
        <p v-if="!automatic" class="automatic-off field-hint">{{ t('backup.off') }}</p>
      </template>

      <button type="button" class="run" :disabled="!!blocked" @click="backUpNow">
        <ButtonIcon name="backUp" />
        {{ t('backup.runNow') }}
      </button>
      <p v-if="blocked" class="run-reason field-hint">{{ blocked }}</p>
      <template v-if="ended">
        <p v-if="copied" class="run-result copied">
          {{ copied.before }}<code>{{ copied.dir }}</code
          >{{ copied.after }}
        </p>
        <p v-else-if="ended.error" class="run-result error-text">{{ ended.error }}</p>
        <p v-else class="run-result">{{ nothingCopied(ended) }}</p>
        <p v-if="ended.gitStatus === 'ERROR'" class="run-result error-text">{{ ended.gitMessage }}</p>
      </template>

      <div class="folder">
        <button
          type="button"
          class="open-folder small"
          :disabled="!!folderBlocked"
          :title="folderBlocked || undefined"
          @click="openFolder"
        >
          <ButtonIcon name="openFolder" />
          {{ t('restore.openFolder') }}
        </button>
        <p v-if="openError" class="open-error error-text">{{ openError }}</p>
      </div>
    </div>
  </section>
</template>

<style scoped>
.window-body {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 12px 14px;
}
.run-result {
  margin: 0;
  font-size: 13.5px;
  line-height: 1.4;
  overflow-wrap: anywhere;
}
.run-result.copied {
  color: var(--ok);
}
.run-result code {
  font-size: 12px;
}
/* narrow page: each value under its label */
@container settings-page (width <= 1300px) {
  .state-facts {
    grid-template-columns: minmax(0, 1fr);
    gap: 0;
  }
  .state-facts dd {
    margin-bottom: 4px;
  }
}
/* at the bottom of the window, whatever its height */
.folder {
  margin-top: auto;
}
/* aligned on its text, its line would be 1 px higher than the button */
.open-folder {
  vertical-align: top;
}
.open-error {
  margin: 6px 0 0;
  font-size: 13px;
}
</style>
