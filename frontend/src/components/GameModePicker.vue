<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { api, GAME_KINDS } from '../api'
import { changed, refreshStatus, store, toastError } from '../store'
import { t } from '../i18n'

// monté par App seulement une fois le statut lu
/** mode affiché (statut) : le backend ne sert que les sauvegardes de ce mode */
const shown = computed(() => store.status!.gameMode)

/** choix en cours, appliqué seulement par le bouton Basculer */
const gameKind = ref(shown.value.gameKind)
const hardcore = ref(shown.value.hardcore)
const switching = ref(false)

/**
 * Mode verrouillé (réglage `gameModeLocked`, absent du statut) : les sélecteurs ne sont pas montrés. Lu au montage puis
 * à chaque `changed()` (la fenêtre Réglages l'appelle après avoir enregistré) ; null tant qu'il n'est pas lu, ou si sa
 * lecture échoue (backend injoignable : le bandeau de l'application le dit déjà) : rien n'est montré.
 */
const locked = ref<boolean | null>(null)
watch(
  () => store.revision,
  async () => {
    try {
      locked.value = (await api.settings()).gameModeLocked
    } catch {
      locked.value = null
    }
  },
  { immediate: true },
)
const unchanged = computed(() => gameKind.value === shown.value.gameKind && hardcore.value === shown.value.hardcore)

/** les sélecteurs repartent du mode affiché */
function followShown() {
  gameKind.value = shown.value.gameKind
  hardcore.value = shown.value.hardcore
}
// le mode affiché a changé (bascule, statut relu) : les sélecteurs le suivent
watch(() => `${shown.value.gameKind}:${shown.value.hardcore}`, followShown)

/**
 * Enregistre le mode choisi (seulement lui : les autres réglages ne changent pas) ; le backend relit alors les
 * sauvegardes. Puis statut relu et `changed()` : toutes les vues se rechargent sur le nouveau mode.
 */
async function switchMode() {
  switching.value = true
  try {
    await api.saveSettings({ gameKind: gameKind.value, hardcore: hardcore.value })
    await refreshStatus()
    // le statut fait foi, même s'il n'affiche pas le mode demandé
    followShown()
    changed()
  } catch (e) {
    toastError(e)
  } finally {
    switching.value = false
  }
}
</script>

<template>
  <div v-if="locked === false" class="game-mode">
    <select v-model="gameKind" class="kind" :aria-label="t('gameMode.kind')">
      <option v-for="k in GAME_KINDS" :key="k" :value="k">{{ t(`gameMode.kind.${k}`) }}</option>
    </select>
    <select v-model="hardcore" class="hardcore" :aria-label="t('gameMode.hardcore')">
      <option v-for="h in [false, true]" :key="String(h)" :value="h">{{ t(`gameMode.hardcore.${h}`) }}</option>
    </select>
    <button class="small" :title="t('gameMode.switchHint')" :disabled="unchanged || switching" @click="switchMode">
      {{ t('gameMode.switch') }}
    </button>
  </div>
</template>

<style scoped>
.game-mode {
  display: flex;
  align-items: center;
  gap: 6px;
}
/* même hauteur que le bouton small voisin */
.game-mode select {
  padding: 3px 8px;
  font-size: 12.5px;
}
</style>
