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
} from '../api'
import { t } from '../i18n'
import { ownerLabel } from '../ownerLabel'
import { prunePicks, togglePick } from '../selection'
import { isMule, store } from '../store'
import CarryConflicts from './CarryConflicts.vue'
import CharacterLayout from './CharacterLayout.vue'
import ItemGrid from './ItemGrid.vue'
import { unservedCells } from '../hiddenItems'

/**
 * Panel of an owner of the Transfer tab: a character or a shared stash is chosen, and its grids are shown (equipment,
 * mercenary, inventory, personal stash and cube; or the normal tabs of the stash). An item can be dragged to be dropped
 * elsewhere; a click picks it for "Move to…". The owner is read again each time the saves change.
 */
const props = defineProps<{ characters: CharacterInfo[]; stashes: StashInfo[] }>()
const emit = defineEmits<{
  /** dragged item */
  drag: [item: ItemRecord]
  /** hovered item */
  hover: [item: ItemRecord]
  /** items read, hidden items included, at each reading: none without an owner or when the reading fails */
  items: [items: ItemRecord[]]
  /** complete destination of the drop */
  drop: [destination: MoveDestination]
}>()

const STASH_COLS = 10
const STASH_ROWS = 10

const owner = ref('')
const items = ref<ItemRecord[]>([])
const hidden = ref<OccupiedCells[]>([])
/** hidden items of the character or of the stash: drawn, picked and dragged like items, never counted */
const hiddenItems = ref<ItemRecord[]>([])
/** "only one per inventory" groups that the inventory of the character holds several times */
const carryConflicts = ref<CarryConflict[]>([])
const loadError = ref<string | null>(null)
/** result of a reading: items, hidden cells and items, duplicated items, or the message of a failure */
interface Reading {
  items: ItemRecord[]
  hidden: OccupiedCells[]
  hiddenItems: ItemRecord[]
  conflicts: CarryConflict[]
  error: string | null
}

const character = computed(() => props.characters.find((c) => c.id === owner.value))
const stash = computed(() => props.stashes.find((s) => s.id === owner.value))

/**
  * lists of owners, side by side: active characters, mules, shared stashes, each with its prompt. An empty list is not
  * shown; only the one of the chosen owner shows it, the others stay on their prompt
 */
const lists = computed(() =>
  [
    { key: 'active', prompt: t('itemMove.chooseActive'), owners: props.characters.filter((c) => !isMule(c.name)) },
    { key: 'mules', prompt: t('itemMove.chooseMule'), owners: props.characters.filter((c) => isMule(c.name)) },
  ]
    .filter((l) => l.owners.length > 0)
    .map((l) => ({ ...l, value: l.owners.some((o) => o.id === owner.value) ? owner.value : '' })),
)

/** normal tabs of the stash, empty ones included, with their hidden items and the hidden cells without a served item */
const tabs = computed(() =>
  Array.from({ length: stash.value?.normalTabs ?? 0 }, (_, i) => {
    const key = `stash-tab-${i + 1}`
    const inTab = (r: { location: string }) => r.location === key
    return {
      key,
      label: t('stash.tabN', { n: i + 1 }),
      items: items.value.filter(inTab),
      hiddenItems: hiddenItems.value.filter(inTab),
      hidden: unservedCells(hidden.value, hiddenItems.value).filter(inTab),
    }
  }),
)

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
  }
  // without an owner: no item
  let next: Reading = { items: [], hidden: [], hiddenItems: [], conflicts: [], error: null }
  if (id !== '')
    try {
      const res = character.value
        ? await api.character(character.value.folder, character.value.name)
        : { ...(await api.stash(id)), inventoryCarryConflicts: [] }
      next = {
        items: res.items,
        hidden: res.hiddenCells,
        hiddenItems: res.hiddenItems,
        conflicts: res.inventoryCarryConflicts,
        error: null,
      }
    } catch (e) {
      next = { items: [], hidden: [], hiddenItems: [], conflicts: [], error: (e as Error).message }
    }
  if (read !== lastRead) return
  if (next.error === null) prunePicks(id, [...next.items, ...next.hiddenItems])
  items.value = next.items
  hidden.value = next.hidden
  hiddenItems.value = next.hiddenItems
  carryConflicts.value = next.conflicts
  loadError.value = next.error
  emit('items', [...items.value, ...hiddenItems.value])
}

watch([owner, () => store.revision], load)

const drop = (target: Omit<MoveDestination, 'owner'>) => emit('drop', { owner: owner.value, ...target })
</script>

<template>
  <div class="owner-panel window">
    <div class="window-body">
      <div class="owners">
        <select
          v-for="l in lists"
          :key="l.key"
          class="owner"
          :class="{ unset: l.value === '' }"
          :value="l.value"
          @change="owner = ($event.target as HTMLSelectElement).value"
        >
          <option value="">{{ l.prompt }}</option>
          <option v-for="o in l.owners" :key="o.id" :value="o.id">{{ ownerLabel(o) }}</option>
        </select>
        <!-- shared stashes of the mode shown: a button with their name -->
        <button
          v-for="s in stashes"
          :key="s.id"
          type="button"
          class="stash-owner"
          :class="{ on: owner === s.id }"
          :aria-pressed="owner === s.id"
          @click="owner = s.id"
        >
          {{ s.name }}
        </button>
      </div>
      <!-- duplicated items of a character: never with the message of a failure (successful reading only) -->
      <CarryConflicts :conflicts="carryConflicts" :items="items" />
      <p v-if="loadError" class="load-error error-text">{{ loadError }}</p>
      <CharacterLayout
        v-else-if="character"
        :name="character.name"
        :items="items"
        :hidden="hidden"
        :hidden-items="hiddenItems"
        :has-mercenary="character.hasMercenary"
        movable
        :owner="owner"
        @select="togglePick"
        @drag="emit('drag', $event)"
        @hover="emit('hover', $event)"
        @drop="drop"
      />
      <div v-else class="tabs">
        <section v-for="g in tabs" :key="g.key" class="grid-block">
          <div class="panel-title">{{ g.label }} <span class="faint">({{ g.items.length }})</span></div>
          <ItemGrid
            :items="[...g.items, ...g.hiddenItems]"
            :cols="STASH_COLS"
            :rows="STASH_ROWS"
            :hidden="g.hidden"
            movable
            :owner="owner"
            @select="togglePick"
            @drag="emit('drag', $event)"
            @hover="emit('hover', $event)"
            @drop="drop({ place: g.key, cell: $event })"
          />
        </section>
      </div>
    </div>
  </div>
</template>

<style scoped>
.window-body {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 10px;
  /* the content stays in its window: the grids wrap, and scroll only when the window is narrower than a grid */
}
/* the lists share the width of the row, each one wide enough for its prompt; a narrow window takes several rows */
.owners {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.owner {
  flex: 1 1 165px;
  min-width: 0;
}
/* a list on its prompt is grey; its options stay in the colour of the text */
.owner.unset {
  color: var(--muted);
}
.owner option {
  color: var(--text);
}
/* button of a shared stash: at its own width, after the lists; chosen, in gold like an open tab */
.stash-owner {
  flex: none;
  white-space: nowrap;
  color: var(--muted);
}
.stash-owner.on {
  color: var(--gold);
  border-color: var(--gold-dim);
}
.load-error {
  margin: 0;
}
.tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 12px 16px;
}
/* the layout (character or tabs) is centred in its window, wrapped lines included; `safe` puts it back on the left when
   it overflows, so that the horizontal scroll reaches its left edge. The character sheet (CharacterLayout outside this
   panel) is not concerned */
.tabs,
.owner-panel :deep(.layout-panels) {
  justify-content: safe center;
}
/* fixed width, like the grids of the character with drag and drop (10 cells of 34 px, CharacterLayout): every tab has
   the same size of cell, wraps without shrinking nor stretching */
.tabs .grid-block {
  flex: 0 0 340px;
}
</style>
