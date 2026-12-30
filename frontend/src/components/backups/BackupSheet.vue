<script setup lang="ts">
// Window over the Backups tab: the read-only sheet of a character of a dated backup. Its header also holds the day of
// the backup, the mark "Read only" and the button that restores the character; the result of a restore is a band under
// it.
import { ref, watch } from 'vue'
import { api, type BackupCopy, type CharacterInfo } from '../../api'
import { copyDay } from '../../backups'
import { confirmDialog, folderLabel } from '../../dialogs'
import { t } from '../../i18n'
import { changed, store } from '../../store'
import CharacterDetail from '../character-sheet/CharacterDetail.vue'
import FolderBadge from '../common/owner/FolderBadge.vue'
import PopWindow from '../common/PopWindow.vue'
import ButtonIcon from '../common/ButtonIcon.vue'

const props = defineProps<{ character: CharacterInfo; copy: BackupCopy }>()
const emit = defineEmits<{ close: [] }>()

/** restore of the character: running, its report or its refusal */
const restoring = ref(false)
/**
 * report of a successful restore, on two lines: the place of the character, then what became of the replaced one; the
 * path where it was set aside is rendered apart, between the text before it and the text after it
 */
const restored = ref<{ done: string; setAside: { before: string; path: string; after: string } | null } | null>(null)
const restoreError = ref('')

// each backup is the folder of a game mode: the one shown has changed, the backup is no longer listed
watch(
  () => JSON.stringify(store.status?.gameMode),
  () => emit('close'),
)

/**
 * restores the character, after a confirmation: the version of the backup replaces the one of the same name, set aside
 * in the `set-aside` folder of the data folder of the application; the views of the saves are then loaded again. Only
 * the result of the last confirmed restore stays shown.
 */
async function restore(e: Event) {
  const box = (e.currentTarget as HTMLElement).closest<HTMLElement>('[role="dialog"]')!
  const { character, copy } = props
  const ok = await confirmDialog(
    t('restore.confirmTitle', { name: character.name }),
    t('restore.confirmText', { name: character.name, date: copyDay(copy) }),
    t('restore.restore'),
  )
  if (!ok) return
  restored.value = null
  restoreError.value = ''
  restoring.value = true
  // the button is disabled meanwhile: the focus would leave the window, which would no longer hear Escape
  box.focus()
  try {
    const r = await api.restoreCharacter(copy.day, character.folder, character.name)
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
  <!-- the size of the sheet in its mockup -->
  <PopWindow
    :width="900"
    :height="730"
    :aria-label="`${character.name} · ${t('restore.backupOf', { date: copyDay(copy) })}`"
    @close="emit('close')"
  >
    <CharacterDetail :character="character" :backup-day="copy.day" :folders="[]" @close="emit('close')">
      <template #marks>
        <FolderBadge>{{ t('restore.backupOf', { date: copyDay(copy) }) }}</FolderBadge>
        <span class="badge archived">{{ t('restore.readOnly') }}</span>
      </template>
      <template #actions>
        <button type="button" class="restore primary" :disabled="restoring" @click="restore">
          <ButtonIcon name="restore" />
          {{ t('restore.restore') }}
        </button>
        <div v-if="restored" class="outcome restored">
          <p>{{ restored.done }}</p>
          <p v-if="restored.setAside">
            {{ restored.setAside.before }}<code class="path">{{ restored.setAside.path }}</code
            >{{ restored.setAside.after }}
          </p>
          <p v-else>{{ t('restore.notReplaced') }}</p>
        </div>
        <p v-if="restoreError" class="outcome error-text">{{ restoreError }}</p>
      </template>
    </CharacterDetail>
  </PopWindow>
</template>

<style scoped>
.restore {
  flex: none;
}
/* band of the result of a restore: a line of its own in the header of the sheet, under everything else. The path where
   the character was set aside is long, without a space: it wraps anywhere, and can be selected */
.outcome {
  order: 1;
  flex: 0 0 100%;
  margin: 0;
  padding: 8px 12px;
  border: 1px solid var(--red);
  background: var(--panel-2);
  font-size: 14px;
  overflow-wrap: anywhere;
}
.restored {
  display: flex;
  flex-direction: column;
  gap: 4px;
  border-color: var(--ok-border);
  font-weight: 600;
  color: var(--ok);
}
.restored p {
  margin: 0;
}
</style>
