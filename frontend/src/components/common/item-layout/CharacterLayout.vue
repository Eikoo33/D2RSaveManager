<script setup lang="ts">
import { computed } from 'vue'
import type { ItemRecord, MoveDestination, OccupiedCells } from '../../../api'
import { t } from '../../../i18n'
import { isMule } from '../../../store'
import ItemGrid from './ItemGrid.vue'
import EquipmentDoll from './EquipmentDoll.vue'
import RefusedHere from './RefusedHere.vue'
import ViewSelector from '../ViewSelector.vue'
import { DOLL_COLS, DOLL_ROWS, MERC_COLS, MERC_ROWS, MERC_SLOTS, SLOTS } from '../../../dollSlots'
import type { Spot } from '../../../freeSpace'
import { leftOut } from '../../../itemMatch'
import { unservedCells } from '../../../hiddenItems'
import { weaponSetOptions } from '../../../weaponSets'

/**
 * Layout of the items of a character, as in the game: equipment (doll), equipment of the mercenary, inventory (10 × 4),
 * Horadric Cube (3 × 4) and personal stash (10 × 10). The first column holds the dolls, the mercenary under the
 * equipment. In the Overview of the sheet, two more columns follow: the inventory and the cube, then the personal
 * stash. With drag and drop (Transfer tab), one more: the inventory, the personal stash and the cube. A click on an item
 * selects it. The hidden items (miscellaneous items not listed: potions, tomes, quivers…) are drawn there like items,
 * in their grid or on the doll, outside the count of their panel.
 * `part` shows only a part of it: the Character and Mercenary tabs of the sheet place the doll of their wearer there.
 */
const props = defineProps<{
  /** name of the character: never a cube for a mule, nor equipment with drag and drop */
  name: string
  items: ItemRecord[]
  hidden?: OccupiedCells[]
  /** hidden items of the grids and of the equipment: drawn and movable like items, never counted */
  hiddenItems?: ItemRecord[]
  selectedId?: string | null
  /** part alone: doll of the character or doll of the mercenary; without it, every panel */
  part?: 'equipment' | 'mercenary'
  /** shows the doll of the mercenary, even empty (the character has a mercenary) */
  hasMercenary?: boolean
  /** free places to show in green (hovering of a size in the free-space strip) */
  highlight?: Spot[]
  /** drag and drop (Transfer tab): movable items, cells and slots where to drop */
  movable?: boolean
  /** place that refused the last drop (Transfer tab): "refused here" is written next to its title */
  refusedAt?: string
  /** owner of the cells and slots (Transfer tab): a compact item of another one would not fit there */
  owner?: string
  /**
   * ids of the unusable items of the character (requirements not met), one list per weapon set: those of the set shown
   * have the red background of the game (worn items, charms of the inventory); sheet of the character only
   */
  unusable?: string[][]
  /** ids of the unusable items of the mercenary: red background on its doll */
  mercenaryUnusable?: string[]
  /** text of the filter: the tiles that do not match it are dimmed (`leftOut`); none with an empty text */
  filter?: string
  /** no choice of the weapon set: the parent offers it itself, or there is none to offer */
  hideWeaponSets?: boolean
  /** backup copy (read only): no mark of the buffer, of the favourites nor of the picks on its tiles */
  readOnly?: boolean
  /** the two weapons of the character are drawn in the hand of each other (simulation of the Character tab) */
  exchanged?: boolean
}>()
const emit = defineEmits<{
  select: [item: ItemRecord]
  /** item held */
  drag: [item: ItemRecord]
  /** item hovered */
  hover: [item: ItemRecord]
  /** place where the item is dropped: equipment slot or cell of a grid */
  drop: [target: Omit<MoveDestination, 'owner'>]
}>()
/**
 * - `summary`: a single block under the grids, beside the dolls when the columns hold on one row (Overview);
 * - `hands`: what stands between the right hand and the torso of the character, in its doll (Character tab)
 */
defineSlots<{ summary?(): unknown; hands?(): unknown }>()

/**
 * size of the cells, the same for every part (dolls alone or whole layout): the panels shrink down to MIN then wrap
 * rather than going below it, and do not grow beyond MAX; not used with drag and drop
 */
const MIN_CELL_PX = 18
const MAX_CELL_PX = 34
/**
 * width of a column by the number of columns of cells of its first panel (the next ones take their share of it): cells
 * of the same size from one panel to the other. The column starts from nothing and grows by its cells.
 * With drag and drop (Transfer tab), the window of the owner gives the size of the cells (`--cell`): the columns wrap
 * without shrinking.
 */
const columnStyle = (cols: number) =>
  props.movable
    ? { flexShrink: 0, flexBasis: `calc(${cols} * var(--cell))` }
    : {
        flexGrow: cols,
        flexBasis: '0px',
        minWidth: `${cols * MIN_CELL_PX}px`,
        maxWidth: `${cols * MAX_CELL_PX}px`,
      }
/** share of the panel in its column: `cols` columns of cells out of the `first` of the first panel */
const panelWidth = (cols: number, first: number) => ({
  width: `calc(100% * ${cols} / ${first})`,
})
/**
 * weapon set shown, numbered as the tabs of the game: 0 = tab I, 1 = tab II. Its parent chooses the one shown when the
 * character opens: the sheet, and the panel of an owner of the Transfer tab
 */
const weaponSet = defineModel<number>('weaponSet', { default: 0 })
/**
 * unusable items of the weapon set shown; also given to the grids, where only the charms of the inventory can appear in
 * it
 */
const ownUnusable = computed(() => props.unusable?.[weaponSet.value])

/** items that the filter leaves out, hidden ones included */
const dimmed = computed(() => leftOut(props.filter ?? '', [...props.items, ...(props.hiddenItems ?? [])]))

const inLocation = (loc: string) => props.items.filter((r) => r.location === loc)
const equipped = computed(() => inLocation('equipped'))
const hiddenIn = (loc: string) => (props.hiddenItems ?? []).filter((r) => r.location === loc)
/** items of the doll of the character, equipped hidden items (quiver) included */
const worn = computed(() => [...equipped.value, ...hiddenIn('equipped')])
const merc = computed(() => inLocation('mercenary'))
/** hidden cells of the grid, except those of a hidden item that is drawn */
const hiddenCellsIn = (loc: string) =>
  unservedCells(props.hidden ?? [], hiddenIn(loc)).filter((c) => c.location === loc)
const highlightIn = (loc: string) => (props.highlight ?? []).filter((s) => s.location === loc)

const showMerc = computed(() => props.hasMercenary || merc.value.length > 0)
/** item of the mercenary outside the four usual slots: complete doll */
const mercFullDoll = computed(() => merc.value.some((r) => !MERC_SLOTS.some((s) => s.locations.includes(r.x))))
const mercDoll = computed(() =>
  mercFullDoll.value
    ? { slots: SLOTS, cols: DOLL_COLS, rows: DOLL_ROWS }
    : { slots: MERC_SLOTS, cols: MERC_COLS, rows: MERC_ROWS },
)

/** Horadric Cube (code `box`) owned, in the inventory or the personal stash; never for a mule */
const showCube = computed(() => props.items.some((r) => r.item.code === 'box') && !isMule(props.name))

type GridKey = 'inventory' | 'stash' | 'cube'
type Panel =
  | { key: 'equipped'; cols: number }
  | { key: 'mercenary'; cols: number }
  | { key: GridKey; cols: number; rows: number; title: string; list: ItemRecord[] }
const grid = (key: GridKey, title: string, cols: number, rows: number): Panel => ({
  key,
  title,
  cols,
  rows,
  list: inLocation(key),
})
/**
 * panels, column by column: equipment then mercenary just under it, then the grids: inventory and cube, personal stash
 * next to them; with drag and drop, inventory, personal stash and cube in one column. Those of the requested part only.
 * A mule has neither equipment nor cube: no doll on its sheet; with drag and drop, only its mercenary, if it has one,
 * remains a place where to drop
 */
const columns = computed(() => {
  const equipment: Panel = { key: 'equipped', cols: DOLL_COLS }
  const mercenary: Panel[] = showMerc.value ? [{ key: 'mercenary', cols: mercDoll.value.cols }] : []
  const muleDolls = props.movable ? mercenary : []
  const dolls = isMule(props.name) ? muleDolls : [equipment, ...mercenary]
  const cube = showCube.value ? [grid('cube', t('group.cube'), 3, 4)] : []
  const inventory = grid('inventory', t('layout.inventory'), 10, 4)
  const stash = grid('stash', t('layout.stash'), 10, 10)
  const grids = props.movable ? [[inventory, stash, ...cube]] : [[inventory, ...cube], [stash]]
  const parts = { equipment: [[equipment]], mercenary: [mercenary] }
  return (props.part ? parts[props.part] : [dolls, ...grids]).filter((col) => col.length > 0)
})
</script>

<template>
  <div class="layout-panels" :class="{ 'with-summary': $slots.summary }">
    <div v-for="col in columns" :key="col[0].key" class="column" :style="columnStyle(col[0].cols)">
      <section v-for="p in col" :key="p.key" class="grid-block" :style="panelWidth(p.cols, col[0].cols)">
        <template v-if="p.key === 'equipped'">
          <div class="panel-title">
            {{ t('layout.equipment') }} <span class="faint">({{ equipped.length }})</span>
            <RefusedHere v-if="refusedAt === p.key" />
            <div v-if="!hideWeaponSets" class="swap">
              <ViewSelector
                v-model="weaponSet"
                :label="t('layout.weaponSets')"
                compact
                :options="weaponSetOptions()"
              />
            </div>
          </div>
          <EquipmentDoll
            :items="worn"
            :slots="SLOTS"
            :cols="DOLL_COLS"
            :rows="DOLL_ROWS"
            :weapon-set="weaponSet"
            :selected-id="selectedId"
            :unusable="ownUnusable"
            :dimmed="dimmed"
            :movable="movable"
            :owner="owner"
            :read-only="readOnly"
            :exchanged="exchanged"
            @select="emit('select', $event)"
            @drag="emit('drag', $event)"
            @hover="emit('hover', $event)"
            @drop="emit('drop', { place: 'equipped', slot: $event })"
          >
            <template #hands><slot name="hands" /></template>
          </EquipmentDoll>
        </template>
        <template v-else-if="p.key === 'mercenary'">
          <!-- in the block of the mercenary, its doll is its equipment -->
          <div class="panel-title">
            {{ part === 'mercenary' ? t('layout.equipment') : t('group.mercenary') }}
            <span class="faint">({{ merc.length }})</span>
            <RefusedHere v-if="refusedAt === p.key" />
          </div>
          <EquipmentDoll
            :items="merc"
            :slots="mercDoll.slots"
            :cols="mercDoll.cols"
            :rows="mercDoll.rows"
            :selected-id="selectedId"
            :unusable="mercenaryUnusable"
            :dimmed="dimmed"
            :movable="movable"
            :owner="owner"
            :read-only="readOnly"
            @select="emit('select', $event)"
            @drag="emit('drag', $event)"
            @hover="emit('hover', $event)"
            @drop="emit('drop', { place: 'mercenary', slot: $event })"
          />
        </template>
        <template v-else>
          <div class="panel-title" :class="{ narrow: p.cols < 4 }">
            {{ p.title }} <span class="faint">({{ p.list.length }})</span>
            <RefusedHere v-if="refusedAt === p.key" />
          </div>
          <ItemGrid
            :items="[...p.list, ...hiddenIn(p.key)]"
            :cols="p.cols"
            :rows="p.rows"
            :hidden="hiddenCellsIn(p.key)"
            :highlight="highlightIn(p.key)"
            :selected-id="selectedId"
            :unusable="ownUnusable"
            :dimmed="dimmed"
            :movable="movable"
            :owner="owner"
            :read-only="readOnly"
            @select="emit('select', $event)"
            @drag="emit('drag', $event)"
            @hover="emit('hover', $event)"
            @drop="emit('drop', { place: p.key, cell: $event })"
          />
        </template>
      </section>
    </div>
    <slot name="summary" />
  </div>
</template>

<style scoped>
/* columns side by side; each one grows by the number of columns of cells of its first panel */
.layout-panels {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 12px 16px;
  margin-bottom: 10px;
}
/* a summary under the grids (Overview), the last block of its tab: under every column when they wrap */
.with-summary {
  margin-bottom: 0;
}
.with-summary > :slotted(*) {
  flex: 1 1 100%;
}
/* the columns hold on one row: the summary starts under the inventory, beside the dolls. The columns keep the sizes
   that the flex rules give them: 28 cells and two gaps, from 18 to 34 px a cell. The height that long dolls add goes to the
   row of the summary, so that it stays right under the grids */
@container overview (width >= 536px) {
  .with-summary {
    --cell: min(34px, (100% - 32px) / 28);
    display: grid;
    grid-template-columns: calc(8 * var(--cell)) repeat(2, calc(10 * var(--cell)));
    grid-template-rows: auto 1fr;
  }
  .with-summary > .column:first-child {
    grid-row: 1 / span 2;
  }
  .with-summary > :slotted(*) {
    grid-column: 2 / -1;
  }
}
/* column of panels: the first one gives its width, the next ones take their share of it */
.column {
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-width: 0;
}
/* a grid and its title, without a frame. The title of the equipment (.panel-title of style.css) leaves its right to the
   choice of the weapon set; the one of the cube, wider than its three cells, goes past them on one line */
.grid-block {
  position: relative;
}
.panel-title:has(.swap) {
  padding-right: 62px;
}
.panel-title.narrow {
  white-space: nowrap;
}
.swap {
  position: absolute;
  top: -2px;
  right: 0;
}
</style>
