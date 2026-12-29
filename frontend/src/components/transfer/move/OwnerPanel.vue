<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  api,
  type CarryConflict,
  type CharacterInfo,
  type ItemRecord,
  type MoveDestination,
  type OccupiedCells,
  type StashInfo,
} from '../../../api'
import type { Spot } from '../../../freeSpace'
import { prunePicks, togglePick } from '../../../selection'
import { store } from '../../../store'
import { hasSecondWeaponSet } from '../../../weaponSets'
import CarryConflicts from '../../common/item-move/CarryConflicts.vue'
import CharacterLayout from '../../common/item-layout/CharacterLayout.vue'
import FreeSpacePanel from '../../common/item-layout/FreeSpacePanel.vue'
import OwnerPicker from './OwnerPicker.vue'
import OwnerTitle from './OwnerTitle.vue'
import RefusedDrop, { type DropRefusal } from './RefusedDrop.vue'
import StashTabs from './StashTabs.vue'

/**
 * Panel of an owner of the Transfer tab: a character or a shared stash is chosen (`OwnerPicker`), named in a title
 * strip (`OwnerTitle`), and its grids are shown (equipment, mercenary, inventory, personal stash and cube; or the
 * tabs of the stash, `StashTabs`). The free space of a character is above its grids. An item can be dragged to be
 * dropped elsewhere; a click picks it for "Move to…". The owner is read again each time the saves change.
 */
const props = defineProps<{
  characters: CharacterInfo[]
  stashes: StashInfo[]
  /** last drop that this side refused, and the place where it was dropped */
  refusal?: DropRefusal & { place: string }
  /** API id of the item whose card was shown last: its tile is marked in gold */
  shownId?: string
  /** explains the free room of a character: the tab says it once for both sides */
  spaceHelp?: boolean
}>()
const emit = defineEmits<{
  /** dragged item */
  drag: [item: ItemRecord]
  /** hovered item */
  hover: [item: ItemRecord]
  /** items read, hidden items included, at each reading: none without an owner or when the reading fails */
  items: [items: ItemRecord[]]
  /** complete destination of the drop */
  drop: [destination: MoveDestination]
  /** the message of the refused drop is closed */
  closeRefusal: []
  /** the grids have moved in the window, or another tab of the stash is open */
  moved: []
}>()
/** API id of the owner shown, '' for none */
const owner = defineModel<string>('owner', { default: '' })

const items = ref<ItemRecord[]>([])
const hidden = ref<OccupiedCells[]>([])
/** hidden items of the character or of the stash: drawn, picked and dragged like items, never counted */
const hiddenItems = ref<ItemRecord[]>([])
/** "only one per inventory" groups that the inventory of the character holds several times */
const carryConflicts = ref<CarryConflict[]>([])
const loadError = ref<string | null>(null)
/** the items shown are those of the owner: false until its first reading is answered */
const loaded = ref(false)
/** free spots of the size hovered in the free space, shown in green in the grids */
const highlight = ref<Spot[]>([])
/** weapon set chosen for the character shown (0 = I, 1 = II): the one in hand at the last save when it opens */
const chosenWeaponSet = ref(0)
/** weapon set shown: the set I while the set II is empty, since the layout then offers no choice */
const weaponSet = computed({
  get: () => (hasSecondWeaponSet([...items.value, ...hiddenItems.value]) ? chosenWeaponSet.value : 0),
  set: (set) => (chosenWeaponSet.value = set),
})
/** result of a reading: items, hidden cells and items, duplicated items, set in hand, or the message of a failure */
interface Reading {
  items: ItemRecord[]
  hidden: OccupiedCells[]
  hiddenItems: ItemRecord[]
  conflicts: CarryConflict[]
  /** weapon set in hand at the last save, 1 or 2 */
  setInHand: number
  error: string | null
}

const character = computed(() => props.characters.find((c) => c.id === owner.value))
const stash = computed(() => props.stashes.find((s) => s.id === owner.value))
/** the owner named by the title */
const shown = computed(() => character.value ?? stash.value)

/** owner whose grids are shown, and number of the last reading started */
let shownOwner = ''
let lastRead = 0

/**
 * reads the chosen owner; the selection is emptied when one of its picked items is gone. The items read are sent, even
 * when there are none (no owner, failed reading). Another owner empties the grids at once; a new reading of the same
 * one keeps them until the answer (no blinking after a move). Only the answer of the last reading started counts: a
 * late answer (owner changed, more recent reading) is ignored
 */
async function load() {
  const read = ++lastRead
  const id = owner.value
  if (id !== shownOwner) {
    shownOwner = id
    items.value = []
    hidden.value = []
    hiddenItems.value = []
    carryConflicts.value = []
    loadError.value = null
    loaded.value = false
    highlight.value = []
  }
  // without an owner: no item
  const nothing: Reading = { items: [], hidden: [], hiddenItems: [], conflicts: [], setInHand: 1, error: null }
  let next = nothing
  if (id !== '')
    try {
      const res = character.value
        ? await api.character(character.value.folder, character.value.name)
        : { ...(await api.stash(id)), inventoryCarryConflicts: [], weaponSetInHand: 1 }
      next = {
        items: res.items,
        hidden: res.hiddenCells,
        hiddenItems: res.hiddenItems,
        conflicts: res.inventoryCarryConflicts,
        setInHand: res.weaponSetInHand,
        error: null,
      }
    } catch (e) {
      next = { ...nothing, error: (e as Error).message }
    }
  if (read !== lastRead) return
  const all = [...next.items, ...next.hiddenItems]
  if (next.error === null) prunePicks(id, all)
  // a new reading of the character shown keeps its set; an empty set II cannot be chosen
  if (!loaded.value) chosenWeaponSet.value = hasSecondWeaponSet(all) ? next.setInHand - 1 : 0
  items.value = next.items
  hidden.value = next.hidden
  hiddenItems.value = next.hiddenItems
  carryConflicts.value = next.conflicts
  loadError.value = next.error
  loaded.value = next.error === null
  emit('items', all)
}

watch([owner, () => store.revision], load)

// what is written above the grids pushes them down
watch([() => props.refusal, () => props.spaceHelp, () => carryConflicts.value.length], () => emit('moved'), {
  flush: 'post',
})

const drop = (target: Omit<MoveDestination, 'owner'>) => emit('drop', { owner: owner.value, ...target })
</script>

<template>
  <div class="owner-panel window">
    <OwnerPicker v-model="owner" :characters="characters" :stashes="stashes" />
    <OwnerTitle v-if="shown" :owner="shown" />
    <div class="window-body">
      <RefusedDrop v-if="refusal" :refusal="refusal" @close="emit('closeRefusal')" />
      <!-- duplicated items of a character: never with the message of a failure (successful reading only) -->
      <CarryConflicts :conflicts="carryConflicts" :items="items" />
      <p v-if="loadError" class="load-error error-text">{{ loadError }}</p>
      <FreeSpacePanel
        v-if="character && loaded"
        :items="items"
        :hidden="hidden"
        plain
        :help="spaceHelp"
        @highlight="highlight = $event"
      />
      <CharacterLayout
        v-if="character && !loadError"
        v-model:weapon-set="weaponSet"
        :name="character.name"
        :items="items"
        :hidden="hidden"
        :hidden-items="hiddenItems"
        :has-mercenary="character.hasMercenary"
        :highlight="highlight"
        movable
        :owner="owner"
        :refused-at="refusal?.place"
        :selected-id="shownId"
        @select="togglePick"
        @drag="emit('drag', $event)"
        @hover="emit('hover', $event)"
        @drop="drop"
      />
      <StashTabs
        v-else-if="stash && !loadError"
        :key="owner"
        :stash="stash"
        :items="items"
        :hidden="hidden"
        :hidden-items="hiddenItems"
        :read="loaded"
        :refused-at="refusal?.place"
        :selected-id="shownId"
        @select="togglePick"
        @drag="emit('drag', $event)"
        @hover="emit('hover', $event)"
        @drop="drop"
        @moved="emit('moved')"
      />
    </div>
  </div>
</template>

<style scoped>
/* --cell: size of the cells of every grid of the owner, from 24 to 34 px. It follows the width of the window, so that
   the equipment (8 cells) and the inventory (10) stay side by side as long as a cell keeps 24 px; in a narrower window,
   the columns wrap. The 28 px: 16 between the columns, 10 for the scroll bar, which 100cqi counts, 2 for the rounding */
.window-body {
  container-type: inline-size;
  --cell: clamp(24px, calc((100cqi - 28px) / 18), 34px);
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 10px;
  /* the content stays in its window: the grids wrap, and scroll only when the window is narrower than a grid */
}
.load-error {
  margin: 0;
}
/* the layout of a character is centred in its window, wrapped lines included; `safe` puts it back on the left when it
   overflows, so that the horizontal scroll reaches its left edge. The character sheet (CharacterLayout outside this
   panel) is not concerned */
.owner-panel :deep(.layout-panels) {
  justify-content: safe center;
}
</style>
