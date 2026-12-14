<script setup lang="ts">
import { computed } from 'vue'
import { formatNumber, t } from '../i18n'

/**
 * Niveau puis barre de progression de l'expérience vers le niveau suivant (pleine au niveau maximum) et son texte :
 * sur la carte du mercenaire et en tête de l'onglet Personnage.
 */
const props = defineProps<{
  level: number
  experience: number
  /** expérience au début du niveau actuel */
  levelExperience: number
  /** expérience du niveau suivant ; null au niveau maximum */
  nextLevelExperience: number | null
}>()

/** progression dans le niveau, en pour cent arrondis à l'inférieur ; 100 au niveau maximum */
const percent = computed(() => {
  const { experience, levelExperience, nextLevelExperience } = props
  if (nextLevelExperience === null) return 100
  return Math.floor(((experience - levelExperience) * 100) / (nextLevelExperience - levelExperience))
})

const text = computed(() => {
  const xp = formatNumber(props.experience)
  return props.nextLevelExperience === null
    ? t('mercenary.experienceMax', { xp })
    : t('mercenary.experience', { xp, percent: t('stats.percent', { n: formatNumber(percent.value) }) })
})
</script>

<template>
  <div class="xp-level">{{ t('mercenary.level', { n: level }) }}</div>
  <div
    class="xp-bar"
    role="progressbar"
    aria-valuemin="0"
    aria-valuemax="100"
    :aria-valuenow="percent"
    :aria-label="t('mercenary.experienceBar')"
  >
    <div class="xp-fill" :style="{ width: `${percent}%` }" />
  </div>
  <div class="xp-text faint">{{ text }}</div>
</template>

<style scoped>
.xp-level {
  margin-top: 4px;
}
/* barre d'expérience : fond des pastilles, remplie en or-sombre jusqu'à la progression */
.xp-bar {
  height: 6px;
  margin-top: 3px;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--panel-2);
  overflow: hidden;
}
.xp-fill {
  height: 100%;
  background: var(--gold-dim);
}
.xp-text {
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}
</style>
