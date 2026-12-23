<script setup lang="ts">
import { ref } from 'vue'
import type { CharacterInfo, CharacterStats, ItemRecord, MercenaryStats, OccupiedCells } from '../api'
import type { Spot } from '../freeSpace'
import CharacterLayout from './CharacterLayout.vue'
import FreeSpacePanel from './FreeSpacePanel.vue'

/**
 * Overview of the character sheet, in three columns like the Transfer tab: the dolls (the one of the mercenary under
 * the one of the character, none for a mule), the inventory and the cube, the personal stash; the free space of a mule
 * above.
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
  /** sheet of a backup copy */
  readOnly?: boolean
}>()
const emit = defineEmits<{ select: [item: ItemRecord] }>()
/** free spots hovered in the free space strip, shown in green in the layout */
const highlight = defineModel<Spot[]>('highlight', { required: true })

/** what the floating cards of the sheet are placed beside */
const layout = ref<InstanceType<typeof CharacterLayout> | null>(null)
defineExpose({ layout })
</script>

<template>
  <div class="tab-panel" role="tabpanel">
    <FreeSpacePanel v-if="mule" :items="items" :hidden="hiddenCells" @highlight="highlight = $event" />
    <CharacterLayout
      ref="layout"
      :name="character.name"
      :items="items"
      :hidden="hiddenCells"
      :hidden-items="hiddenItems"
      :has-mercenary="character.hasMercenary"
      :highlight="highlight"
      :weapon-set="weaponSet"
      hide-weapon-sets
      :selected-id="selectedId"
      :unusable="stats?.unusableItems"
      :read-only="readOnly"
      :mercenary-unusable="mercenaryStats?.unusableItems"
      @select="emit('select', $event)"
    />
  </div>
</template>
