<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { GAME_KINDS, type GameMode } from '../api'
import { changed, refreshStatus, store, toast, toastError } from '../store'
import { config, saveSettings, settingsChanged } from '../config'
import { modeName, sameMode } from '../gameMode'
import { t } from '../i18n'

// monté par App seulement une fois le statut lu
/** mode affiché (statut) : le backend ne sert que les sauvegardes de ce mode */
const shown = computed(() => store.status!.gameMode)

/** choix en cours, appliqué seulement par le bouton Basculer */
const gameKind = ref(shown.value.gameKind)
const hardcore = ref(shown.value.hardcore)
const switching = ref(false)

/**
 * Mode verrouillé (réglage `gameModeLocked`, absent du statut) : les sélecteurs ne sont pas montrés. Lu dans la
 * configuration gardée, que la fenêtre Réglages remplace en enregistrant ; null tant qu'elle n'est pas lue (backend
 * injoignable au chargement : le bandeau de l'application le dit déjà) : rien n'est montré.
 */
const locked = computed(() => config.settings?.gameModeLocked ?? null)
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
  const asked: GameMode = { gameKind: gameKind.value, hardcore: hardcore.value }
  try {
    await saveSettings(asked)
    await refreshStatus()
    // le statut fait foi, même s'il n'affiche pas le mode demandé : un message dit alors lequel est affiché
    if (!sameMode(shown.value, asked)) {
      toast(t('gameMode.notShown', { asked: modeName(asked), shown: modeName(shown.value) }), 'info', 7000)
    }
    followShown()
    changed()
  } catch (e) {
    // réglages modifiés ailleurs (relus) : le choix est abandonné, à refaire depuis le mode affiché
    if (settingsChanged(e)) followShown()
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
