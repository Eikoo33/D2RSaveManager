<script setup lang="ts">
import type { CarryConflict, ItemRecord } from '../../../api'
import { t } from '../../../i18n'

/**
 * Warning, one line per "only one per inventory" group of the game that the inventory of a character holds several
 * times (a state the application never produces), with the names of its items; nothing without a conflict.
 */
const props = defineProps<{ conflicts: CarryConflict[]; items: ItemRecord[] }>()

/** names of the items of the group, in the language of the items like the lists */
const names = (c: CarryConflict) => c.itemIds.map((id) => props.items.find((r) => r.id === id)!.item.name).join(', ')
</script>

<template>
  <p v-for="(c, i) in conflicts" :key="i" class="carry-conflict">
    {{ t('itemMove.carryConflict', { names: names(c) }) }}
  </p>
</template>

<style scoped>
/* a warning, not an error: the yellow of the warnings, a bar on the left like the warning of a partial move */
.carry-conflict {
  margin: 0;
  padding-left: 10px;
  border-left: 3px solid var(--warn);
  color: var(--warn);
}
</style>
