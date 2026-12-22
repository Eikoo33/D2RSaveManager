<script setup lang="ts">
import { ref } from 'vue'
import BackupRestore from './BackupRestore.vue'
import BackupSettings from './BackupSettings.vue'
import { t } from '../i18n'

// Backups tab: two sub-tabs, Settings (by default) and Restore; the last one chosen is remembered.

type SubTab = 'restore' | 'settings'
const SUB_TABS: SubTab[] = ['settings', 'restore']
const TAB_KEY = 'backupTab'
const saved = localStorage.getItem(TAB_KEY) as SubTab | null
const tab = ref<SubTab>(saved && SUB_TABS.includes(saved) ? saved : 'settings')

function choose(k: SubTab) {
  tab.value = k
  localStorage.setItem(TAB_KEY, k)
}
</script>

<template>
  <div class="backup-view">
    <!-- sub-tab bar: shared style of style.css (.subtabs) -->
    <div class="subtabs" role="tablist">
      <button
        v-for="k in SUB_TABS"
        :key="k"
        type="button"
        role="tab"
        :class="{ on: tab === k }"
        :aria-selected="tab === k"
        @click="choose(k)"
      >
        {{ t(`backup.tab.${k}`) }}
      </button>
    </div>
    <div class="tab-panel" role="tabpanel">
      <!-- KeepAlive: the unsaved input of the settings survives a visit to Restore -->
      <KeepAlive>
        <BackupSettings v-if="tab === 'settings'" />
        <BackupRestore v-else />
      </KeepAlive>
    </div>
  </div>
</template>

<style scoped>
.backup-view {
  height: 100%;
  display: flex;
  flex-direction: column;
}
/* bar aligned with the settings page (same maximum width, centred) */
.subtabs {
  width: 100%;
  max-width: 1180px;
  margin: 0 auto;
  padding: 14px 22px 0;
}
.tab-panel {
  flex: 1;
  min-height: 0;
}
</style>
