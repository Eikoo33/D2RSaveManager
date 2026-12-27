<script setup lang="ts">
import { t } from '../../../i18n'
import { BUFFER_ICON } from '../../../moveBuffer'
import LegendRow from '../LegendRow.vue'

/**
 * Legend of the dolls and of the grids (`CharacterLayout`, `ItemGrid`): each mark that a tile can have, with its words.
 * On a backup copy (`readOnly`), the tiles have neither the favourites nor the buffer of the saves. In a shared stash
 * (`noWearer`), no one wears the items: no requirement is unmet.
 */
defineProps<{ readOnly?: boolean; noWearer?: boolean }>()
</script>

<template>
  <LegendRow>
    <span v-if="!noWearer"
      ><span class="unusable" aria-hidden="true" /><span class="words">{{ t('layout.legend.unusable') }}</span></span
    >
    <span v-if="!readOnly"
      ><span class="favourite" aria-hidden="true">★</span
      ><span class="words">{{ t('layout.legend.favourite') }}</span></span
    >
    <span v-if="!readOnly"
      ><svg class="buffer" viewBox="0 0 24 24" aria-hidden="true"><path v-for="d in BUFFER_ICON" :key="d" :d="d" /></svg
      ><span class="words">{{ t('buffer.in') }}</span></span
    >
    <span
      ><span class="duplicate" aria-hidden="true">⧉</span
      ><span class="words">{{ t('layout.legend.duplicate') }}</span></span
    >
    <template #help>{{ t('detail.pick') }}</template>
  </LegendRow>
</template>

<style scoped>
/* samples: the background of an unusable tile, then the marks of the corners in their colour */
.unusable {
  width: 11px;
  height: 11px;
  border: 1px solid var(--red);
  background: var(--unusable-bg);
}
.favourite {
  color: var(--gold);
}
.buffer {
  width: 13px;
  height: 13px;
  fill: none;
  stroke: var(--buffer);
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.duplicate {
  color: var(--duplicate);
}
</style>
