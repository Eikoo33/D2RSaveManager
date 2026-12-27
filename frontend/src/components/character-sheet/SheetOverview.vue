<script setup lang="ts">
import type { CharacterInfo, CharacterStats, ItemRecord, MercenaryStats, OccupiedCells } from '../../api'
import type { Spot } from '../../freeSpace'
import CharacterLayout from '../common/item-layout/CharacterLayout.vue'
import FreeSpacePanel from '../common/item-layout/FreeSpacePanel.vue'
import LayoutLegend from '../common/item-layout/LayoutLegend.vue'

/**
 * Overview of the character sheet, in three columns like the Transfer tab: the dolls (the one of the mercenary under
 * the one of the character, none for a mule), the inventory and the cube, the personal stash; above, the free space of
 * a mule and the legend of the marks of the tiles.
 */
defineProps<{
  character: CharacterInfo
  /** character whose name matches the mule pattern */
  mule: boolean
  items: ItemRecord[]
  /** cells of the grids taken by hidden items */
  hiddenCells: OccupiedCells[]
  /** hidden items of the grids and of the equipment */
  hiddenItems: ItemRecord[]
  stats: CharacterStats | null
  mercenaryStats: MercenaryStats | null
  /** weapon set shown (0 = I, 1 = II), chosen in the sheet */
  weaponSet: number
  selectedId?: string
  /** text of the filter: the tiles that do not match it are dimmed */
  filter: string
  /** sheet of a backup copy */
  readOnly?: boolean
}>()
const emit = defineEmits<{ select: [item: ItemRecord] }>()
/** free spots hovered in the free space strip, shown in green in the layout */
const highlight = defineModel<Spot[]>('highlight', { required: true })
</script>

<template>
  <div class="tab-panel" role="tabpanel">
    <FreeSpacePanel v-if="mule" :items="items" :hidden="hiddenCells" @highlight="highlight = $event" />
    <LayoutLegend :read-only="readOnly" />
    <CharacterLayout
      :name="character.name"
      :items="items"
      :hidden="hiddenCells"
      :hidden-items="hiddenItems"
      :has-mercenary="character.hasMercenary"
      :highlight="highlight"
      :weapon-set="weaponSet"
      hide-weapon-sets
      :selected-id="selectedId"
      :filter="filter"
      :unusable="stats?.unusableItems"
      :read-only="readOnly"
      :mercenary-unusable="mercenaryStats?.unusableItems"
      @select="emit('select', $event)"
    />
  </div>
</template>
