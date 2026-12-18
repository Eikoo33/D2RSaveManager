<script setup lang="ts">
import { computed, ref } from 'vue'
import { GAME_KINDS, type GameMode } from '../api'
import { t } from '../i18n'

/** `mode` : le mode affiché (`Status.gameMode`) */
const props = defineProps<{ mode: GameMode }>()

/** choix en cours, appliqué seulement par le bouton Basculer */
const gameKind = ref(props.mode.gameKind)
const hardcore = ref(props.mode.hardcore)
const unchanged = computed(() => gameKind.value === props.mode.gameKind && hardcore.value === props.mode.hardcore)
</script>

<template>
  <div class="game-mode">
    <select v-model="gameKind" class="kind" :aria-label="t('gameMode.kind')">
      <option v-for="k in GAME_KINDS" :key="k" :value="k">{{ t(`gameMode.kind.${k}`) }}</option>
    </select>
    <select v-model="hardcore" class="hardcore" :aria-label="t('gameMode.hardcore')">
      <option v-for="h in [false, true]" :key="String(h)" :value="h">{{ t(`gameMode.hardcore.${h}`) }}</option>
    </select>
    <button class="small" :title="t('gameMode.switchHint')" :disabled="unchanged">{{ t('gameMode.switch') }}</button>
  </div>
</template>

<style scoped>
.game-mode {
  display: flex;
  align-items: center;
  gap: 6px;
}
.game-mode select {
  padding: 3px 8px;
  font-size: 12.5px;
}
</style>
