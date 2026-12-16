<script setup lang="ts">
import { ref } from 'vue'
import BackupRestore from './BackupRestore.vue'
import BackupSettings from './BackupSettings.vue'
import { t } from '../i18n'

// Onglet Sauvegardes : deux sous-onglets, Paramétrage (par défaut) et Restauration ; le dernier choisi est mémorisé.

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
    <!-- barre des sous-onglets : le style des onglets de la fiche d'un personnage -->
    <div class="tabs" role="tablist">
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
      <!-- KeepAlive : la saisie non enregistrée des réglages survit au passage par Restauration -->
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
/* barre alignée sur la page des réglages (même largeur maximale, centrée) */
.tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  width: 100%;
  max-width: 1180px;
  margin: 0 auto;
  padding: 14px 22px 0;
}
.tabs button {
  background: transparent;
  border: 1px solid transparent;
  padding: 6px 14px;
  color: var(--muted);
}
.tabs button.on {
  color: var(--gold);
  border-color: var(--border-strong);
  background: var(--panel-3);
}
.tab-panel {
  flex: 1;
  min-height: 0;
}
</style>
