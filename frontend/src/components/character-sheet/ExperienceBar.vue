<script setup lang="ts">
import { computed } from 'vue'
import { formatNumber, t } from '../../i18n'

/**
 * Level, then bar of the experience towards the next level (full at the maximum level) and its text: on the card of the
 * mercenary and at the top of the Character tab.
 */
const props = defineProps<{
  level: number
  experience: number
  /** experience at the start of the current level */
  levelExperience: number
  /** experience of the next level; null at the maximum level */
  nextLevelExperience: number | null
}>()

/** progress in the level, in per cent rounded down; 100 at the maximum level */
const percent = computed(() => {
  const { experience, levelExperience, nextLevelExperience } = props
  if (nextLevelExperience === null) return 100
  return Math.floor(((experience - levelExperience) * 100) / (nextLevelExperience - levelExperience))
})

const text = computed(() => {
  const xp = formatNumber(props.experience)
  return props.nextLevelExperience === null
    ? t('experience.max', { xp })
    : t('experience.text', { xp, percent: t('stats.percent', { n: formatNumber(percent.value) }) })
})
</script>

<template>
  <div class="xp-level">{{ t('experience.level', { n: level }) }}</div>
  <div
    class="xp-bar"
    role="progressbar"
    aria-valuemin="0"
    aria-valuemax="100"
    :aria-valuenow="percent"
    :aria-label="t('experience.bar')"
  >
    <div class="xp-fill" :style="{ width: `${percent}%` }" />
  </div>
  <div class="xp-text faint">{{ text }}</div>
</template>

<style scoped>
.xp-level {
  margin-top: 4px;
}
/* experience bar: background of the badges, filled in dark gold up to the progress */
.xp-bar {
  height: 6px;
  margin-top: 3px;
  border: 1px solid var(--border);
  border-radius: var(--radius);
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
