<script setup lang="ts">
import { computed } from 'vue'
import type { ProgressPoint } from '../api'
import { CHART_HEIGHT, CHART_WIDTH, chartPoints, stepArea, stepLine } from '../collectionChart'
import { formatDay, formatNumber, t } from '../i18n'

/**
 * Progression de la collection dans le temps : le nombre d'entrées trouvées à la fin de chaque jour qui a une
 * trouvaille, en marches (un compte cumulé ne monte que par sauts), sur une hauteur qui va de 0 au total du catalogue.
 * Les mêmes nombres sont dits en mots (aria-label et légende).
 */
const props = defineProps<{
  /** un point par jour qui a une trouvaille, le plus ancien d'abord */
  progress: ProgressPoint[]
  /** entrées du catalogue du mode */
  total: number
}>()

const points = computed(() => chartPoints(props.progress, props.total))
const last = computed(() => points.value[points.value.length - 1])
const first = computed(() => formatDay(props.progress[0].date))
const end = computed(() => props.progress[props.progress.length - 1])

const summary = computed(() => {
  const found = formatNumber(end.value.found)
  const total = formatNumber(props.total)
  return props.progress.length === 1
    ? t('collection.stats.chartOne', { date: first.value, found, total })
    : t('collection.stats.chart', { from: first.value, to: formatDay(end.value.date), found, total })
})
</script>

<template>
  <p v-if="progress.length === 0" class="no-progress muted">{{ t('collection.stats.noProgress') }}</p>
  <figure v-else class="chart">
    <div class="plot">
      <div class="y-labels faint">
        <span class="y-total">{{ formatNumber(total) }}</span>
        <span class="y-zero">{{ formatNumber(0) }}</span>
      </div>
      <svg role="img" :aria-label="summary" :viewBox="`0 0 ${CHART_WIDTH} ${CHART_HEIGHT}`">
        <line class="frame" x1="0" y1="0" :x2="CHART_WIDTH" y2="0" />
        <line class="frame" x1="0" :y1="CHART_HEIGHT" :x2="CHART_WIDTH" :y2="CHART_HEIGHT" />
        <template v-if="points.length > 1">
          <path class="area" :d="stepArea(points)" />
          <path class="line" :d="stepLine(points)" />
        </template>
        <circle class="last" :cx="last.x" :cy="last.y" r="3" />
      </svg>
      <div class="y-side">
        <span class="y-found" :style="{ top: `${(last.y * 100) / CHART_HEIGHT}%` }">{{
          formatNumber(end.found)
        }}</span>
      </div>
    </div>
    <div class="x-labels faint">
      <span>{{ first }}</span>
      <span v-if="progress.length > 1">{{ formatDay(end.date) }}</span>
    </div>
    <figcaption class="muted">{{ summary }}</figcaption>
  </figure>
</template>

<style scoped>
.no-progress {
  margin: 0;
  font-size: 13px;
}
.chart {
  margin: 0;
}
/* trois colonnes : 0 et le total à gauche, le graphique, le compte trouvé à la hauteur du dernier point à droite */
.plot {
  display: grid;
  grid-template-columns: auto 1fr auto;
  gap: 6px;
  font-size: 11.5px;
  font-variant-numeric: tabular-nums;
}
.y-labels {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  text-align: right;
  line-height: 1;
}
svg {
  display: block;
  width: 100%;
  height: auto;
  overflow: visible;
}
.frame {
  stroke: var(--border);
  stroke-dasharray: 3 3;
  vector-effect: non-scaling-stroke;
}
.area {
  fill: var(--gold-dim);
  opacity: 0.35;
}
.line {
  fill: none;
  stroke: var(--gold);
  stroke-width: 1.5;
  vector-effect: non-scaling-stroke;
}
.last {
  fill: var(--gold);
}
.y-side {
  position: relative;
  min-width: 3ch;
}
.y-found {
  position: absolute;
  left: 0;
  transform: translateY(-50%);
  color: var(--gold);
  line-height: 1;
}
/* sous le graphique, alignées sur lui : la colonne de gauche et celle de droite restent vides */
.x-labels {
  display: flex;
  justify-content: space-between;
  margin: 3px 0 0;
  font-size: 11.5px;
}
figcaption {
  margin-top: 4px;
  font-size: 12px;
}
</style>
