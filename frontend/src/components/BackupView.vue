<script setup lang="ts">
import BackupHistory from './BackupHistory.vue'
import BackupRestore from './BackupRestore.vue'
import BackupSettings from './BackupSettings.vue'
import BackupState from './BackupState.vue'
import { readBackups } from '../backups'
import { usePolling } from '../polling'
import { toastError } from '../store'

// Backups tab: one page of four windows. The state, the backups to restore and the history on the left, the settings
// on the right. The tab reads the state and the history for all of them (backups.ts).

async function load() {
  try {
    await readBackups()
  } catch (e) {
    toastError(e)
  }
}

async function refresh() {
  try {
    await readBackups()
  } catch {
    // backend stopped: the banner of the header already says so
  }
}

usePolling(load, refresh)
</script>

<template>
  <div class="backup-view settings-page">
    <div class="settings-grid">
      <div class="work">
        <div class="top-row">
          <BackupState />
          <BackupRestore />
        </div>
        <BackupHistory />
      </div>
      <BackupSettings />
    </div>
  </div>
</template>

<style scoped>
/* position: the sheet of a character of a backup (BackupRestore) covers the page */
.backup-view {
  --side-width: 488px;
  --side-width-narrow: 380px;
  position: relative;
}
/* the windows under the sheet keep their place, out of sight and out of reach of the keyboard */
.settings-grid:has(.backup-sheet) {
  visibility: hidden;
}
/* the first row has the height of its content, half of the page at most: beyond, its windows scroll. The history takes
   the rest */
.work {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  grid-template-rows: fit-content(50%) minmax(0, 1fr);
  gap: var(--window-gap);
  min-height: 0;
}
.top-row {
  display: grid;
  grid-template-columns: 372px minmax(0, 1fr);
  grid-template-rows: minmax(0, 1fr);
  gap: var(--window-gap);
  min-height: 0;
}
@container settings-page (width <= 1300px) {
  .top-row {
    grid-template-columns: 256px minmax(0, 1fr);
  }
}
</style>
