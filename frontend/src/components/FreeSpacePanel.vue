<script setup lang="ts">
import { computed } from 'vue'
import type { ItemRecord, OccupiedCells } from '../api'
import { t, tCount, formatNumber } from '../i18n'
import { freeSpace, type Spot } from '../freeSpace'

/**
 * Free room of a character: free cells of the inventory and of the personal stash, and items that can still be put there.
 * When a size is hovered, its free spots are sent to the layout (`highlight`), which shows them in green.
 */
const props = withDefaults(
  defineProps<{
    items: ItemRecord[]
    hidden?: OccupiedCells[]
    /** without a frame, on compact lines (Transfer tab) */
    plain?: boolean
    /** says under the sizes what their numbers mean */
    help?: boolean
  }>(),
  { help: true },
)
const emit = defineEmits<{ highlight: [spots: Spot[]] }>()
const space = computed(() => freeSpace(props.items, props.hidden))
</script>

<template>
  <div class="free-space" :class="{ plain }">
    <div class="line">
      <strong>{{
        tCount('mule.free', space.free, { n: formatNumber(space.free), total: formatNumber(space.total) })
      }}</strong>
      <span class="muted">
        <template v-for="(g, i) in space.grids" :key="g.key">
          <template v-if="i"> · </template>{{ t(g.key === 'inventory' ? 'layout.inventory' : 'layout.stash') }} {{ g.free }} / {{ g.total }}
        </template>
      </span>
    </div>
    <div class="line fits">
      <span class="faint">{{ t('mule.fits') }}</span>
      <span
        v-for="f in space.fits"
        :key="`${f.w}x${f.h}`"
        class="fit"
        :class="{ none: f.n === 0 }"
        :title="tCount('mule.fitTitle', f.n, { n: f.n, w: f.w, h: f.h })"
        :tabindex="f.n ? 0 : undefined"
        @mouseenter="emit('highlight', f.spots)"
        @mouseleave="emit('highlight', [])"
        @focus="emit('highlight', f.spots)"
        @blur="emit('highlight', [])"
      >
        <!-- shape of the item, cell by cell -->
        <span class="shape" :style="{ '--w': f.w, '--h': f.h }" aria-hidden="true">
          <span v-for="c in f.w * f.h" :key="c" class="cell" />
        </span>
        {{ f.w }}×{{ f.h }} <strong>{{ f.n }}</strong>
      </span>
    </div>
    <p v-if="help" class="fits-help muted">{{ t('mule.fitsHelp') }}</p>
  </div>
</template>

<style scoped>
.free-space {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 8px 10px;
  margin-bottom: 4px;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  background: var(--panel-2);
  font-size: 13px;
}
.free-space.plain {
  gap: 4px;
  margin: 0;
  padding: 0;
  border: none;
  background: none;
}
.line {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.fits {
  font-size: 12px;
  gap: 12px;
}
.plain .fits {
  gap: 4px 6px;
}
.fits-help {
  margin: 0;
  font-size: 12.5px;
}
.fit {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  color: var(--muted);
}
.fit:not(.none) {
  cursor: default;
}
.fit:not(.none):hover,
.fit:not(.none):focus-visible {
  color: var(--spot-line);
  outline: none;
}
.fit strong {
  color: var(--text);
}
.fit.none {
  opacity: 0.45;
}
.shape {
  display: inline-grid;
  grid-template-columns: repeat(var(--w), 5px);
  grid-template-rows: repeat(var(--h), 5px);
  gap: 1px;
  padding: 1px;
  border: 1px solid currentColor;
}
.cell {
  background: currentColor;
  opacity: 0.45;
}
</style>
