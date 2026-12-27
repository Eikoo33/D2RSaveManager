<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import type { ProgressPoint } from '../../api'
import { collection } from '../../collection'
import {
  CHART_HEIGHT,
  CHART_WIDTH,
  chartPoints,
  foundSince,
  PACE_DAYS,
  type PacePeriod,
  stepArea,
  stepLine,
} from '../../collectionChart'
import { useDropdown } from '../../dropdown'
import { formatDay, formatNumber, t, tCount } from '../../i18n'
import ViewSelector from '../common/ViewSelector.vue'

/**
 * Progress of the collection over time: the number of entries found at the end of each day that has a find, in steps (a
 * running count only rises by jumps), on a height that goes from 0 to the total of the catalogue. The same numbers are
 * said in words (aria-label and caption). Under them, the recent pace: the finds of a period, chosen in a floating
 * selector and kept in the browser (`d2r.collectionPacePeriod`). A trophy, which is over, has none.
 */
const props = defineProps<{
  /** one point per day that has a find, the oldest first */
  progress: ProgressPoint[]
  /** entries of the catalogue of the mode */
  total: number
  /** moment the collection started, in ms */
  startedAt: number | null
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

const PERIOD_KEY = 'd2r.collectionPacePeriod'
const keptPeriod = localStorage.getItem(PERIOD_KEY) ?? ''
const period = ref(Object.hasOwn(PACE_DAYS, keptPeriod) ? (keptPeriod as PacePeriod) : 'days30')
watch(period, (chosen) => localStorage.setItem(PERIOD_KEY, chosen))
const periods = computed(() =>
  (Object.keys(PACE_DAYS) as PacePeriod[]).map((value) => ({ value, label: t(`collection.pace.choice.${value}`) })),
)

/** moment the items already owned were taken over: only the global collection does it, at its start */
const takeOver = computed(() =>
  collection.choice.which === 'global' && props.startedAt !== null ? new Date(props.startedAt) : null,
)
const pace = computed(() => {
  const n = foundSince(props.progress, PACE_DAYS[period.value], new Date(), takeOver.value)
  const params = { n: formatNumber(n), during: t(`collection.pace.during.${period.value}`) }
  return n === 0 ? t('collection.pace.none', params) : tCount('collection.pace.finds', n, params)
})

/** button of the period and its open selector */
const picker = ref<HTMLElement | null>(null)
const { open, show, close } = useDropdown(picker)

async function openPeriods() {
  show()
  await nextTick()
  picker.value!.querySelector<HTMLElement>('.periods .on')!.focus()
}

function closePeriods() {
  close()
  picker.value!.querySelector<HTMLElement>('.period-button')!.focus()
}
</script>

<template>
  <p v-if="progress.length === 0" class="no-progress muted">{{ t('collection.stats.noProgress') }}</p>
  <div v-else>
    <figure class="chart">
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
    <div v-if="collection.choice.which !== 'trophy'" class="pace">
      <span class="pace-text">{{ pace }}</span>
      <span ref="picker" class="period" @keydown.esc="closePeriods">
        <button
          type="button"
          class="small period-button"
          :aria-expanded="open"
          @click="open ? closePeriods() : openPeriods()"
        >
          {{ t('collection.pace.period') }}
        </button>
        <div v-if="open" class="periods floats">
          <ViewSelector
            v-model="period"
            :label="t('collection.pace.period')"
            :options="periods"
            stacked
            @click="closePeriods"
          />
        </div>
      </span>
    </div>
  </div>
</template>

<style scoped>
.no-progress {
  margin: 0;
  font-size: 13px;
}
.chart {
  margin: 0;
}
/* three columns: 0 and the total, the chart, then the count found, at the height of the last point */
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
/* under the chart, aligned with it: the left column and the right one stay empty */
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
/* sentence of the pace, and its period at the right edge */
.pace {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-top: 8px;
  font-size: 13px;
}
.period {
  position: relative;
  flex: none;
}
/* under its button, aligned with its right edge; the frame is the one of what floats (.floats of style.css) */
.periods {
  position: absolute;
  top: calc(100% + 4px);
  right: 0;
  z-index: 30;
  padding: 10px;
}
</style>
