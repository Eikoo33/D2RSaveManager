<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { GAME_KINDS, type GameMode } from '../../api'
import { changed, refreshStatus, store, toast, toastError } from '../../store'
import { config, saveSettings, settingsChanged } from '../../config'
import { modeName, sameMode } from '../../gameMode'
import { t } from '../../i18n'

// mounted by App only once the status is read
/** mode shown (status): the backend only serves the saves of this mode */
const shown = computed(() => store.status!.gameMode)

/** choice in progress, applied only by the Switch button */
const gameKind = ref(shown.value.gameKind)
const hardcore = ref(shown.value.hardcore)
const switching = ref(false)

/**
 * Locked mode (setting `gameModeLocked`, absent from the status): the selectors are not shown. It is read in the kept
 * configuration, which the Settings window replaces when it saves. It is null while the configuration is not read
 * (backend unreachable at loading: the banner of the application already says so): nothing is shown.
 */
const locked = computed(() => config.settings?.gameModeLocked ?? null)
const unchanged = computed(() => gameKind.value === shown.value.gameKind && hardcore.value === shown.value.hardcore)

/** the selectors start again from the mode shown */
function followShown() {
  gameKind.value = shown.value.gameKind
  hardcore.value = shown.value.hardcore
}
// the mode shown has changed (switch, status read again): the selectors follow it
watch(() => `${shown.value.gameKind}:${shown.value.hardcore}`, followShown)

/**
 * Saves the chosen mode (only it: the other settings do not change). The backend then reads the saves again. Then the
 * status is read again and `changed()` is called: every view reloads on the new mode.
 */
async function switchMode() {
  switching.value = true
  const asked: GameMode = { gameKind: gameKind.value, hardcore: hardcore.value }
  try {
    await saveSettings(asked)
    await refreshStatus()
    // the status is authoritative, even when it shows another mode than the one asked for: a message then says which
    if (!sameMode(shown.value, asked)) {
      toast(t('gameMode.notShown', { asked: modeName(asked), shown: modeName(shown.value) }), 'info', 7000)
    }
    followShown()
    changed()
  } catch (e) {
    // settings changed elsewhere (read again): the choice is dropped, to be made again from the mode shown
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
/* same height as the small button beside it */
.game-mode select {
  padding: 3px 8px;
  font-size: 12.5px;
}
</style>
