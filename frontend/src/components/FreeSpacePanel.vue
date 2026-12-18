<script setup lang="ts">
import { computed } from 'vue'
import type { GridSize, ItemRecord, OccupiedCells } from '../api'
import { t, formatNumber } from '../i18n'
import { freeSpace, type Spot } from '../freeSpace'

/**
 * Place libre d'une mule : cases libres de l'inventaire et du coffre personnel, et objets qu'on peut encore y ranger.
 * Au survol d'une taille, ses emplacements libres sont envoyés au layout (`highlight`), qui les montre en vert.
 */
/** `stashSize` : taille du coffre personnel du personnage (`CharacterDetail.personalStashSize`) */
const props = defineProps<{ items: ItemRecord[]; hidden?: OccupiedCells[]; stashSize: GridSize }>()
const emit = defineEmits<{ highlight: [spots: Spot[]] }>()
const space = computed(() => freeSpace(props.items, props.hidden ?? [], props.stashSize))
</script>

<template>
  <div class="free-space">
    <div class="line">
      <strong>{{ t('mule.free', { n: formatNumber(space.free), total: formatNumber(space.total) }) }}</strong>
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
        :title="t('mule.fitTitle', { n: f.n, w: f.w, h: f.h })"
        :tabindex="f.n ? 0 : undefined"
        @mouseenter="emit('highlight', f.spots)"
        @mouseleave="emit('highlight', [])"
        @focus="emit('highlight', f.spots)"
        @blur="emit('highlight', [])"
      >
        <!-- forme de l'objet, case par case -->
        <span class="shape" :style="{ '--w': f.w, '--h': f.h }" aria-hidden="true">
          <span v-for="c in f.w * f.h" :key="c" class="cell" />
        </span>
        {{ f.w }}×{{ f.h }} <strong>{{ f.n }}</strong>
      </span>
    </div>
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
  color: #3f9a4c;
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
  border-radius: 2px;
}
.cell {
  border-radius: 1px;
  background: currentColor;
  opacity: 0.45;
}
</style>
