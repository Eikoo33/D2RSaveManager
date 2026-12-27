<script setup lang="ts">
import { computed, ref } from 'vue'
import type { ItemRecord, OccupiedCells } from '../../../api'
import { qualityClass } from '../../../store'
import { t } from '../../../i18n'
import { recordIcon } from '../../../itemTypeIcons'
import { isPicked } from '../../../selection'
import { endItemDrag, enterDropZone, itemDrag, leaveDropZone, outOfFile, startRecordDrag } from '../../../itemDrag'
import BufferMark from '../item-list/BufferMark.vue'
import DuplicateMark from '../item-list/DuplicateMark.vue'
import FavouriteMark from '../item-list/FavouriteMark.vue'
import PickMark from './PickMark.vue'

/**
 * Item grid as in the game (inventory, personal stash, tab of a shared stash): each item takes its real size
 * (invWidth × invHeight) at its position (x, y). The hidden cells (miscellaneous items not served as items) are
 * hatched.
 */
const props = defineProps<{
  items: ItemRecord[]
  cols: number
  rows: number
  hidden?: OccupiedCells[]
  selectedId?: string | null
  /** free places to show in green (hovering of a size in the free-space strip) */
  highlight?: { x: number; y: number; w: number; h: number }[]
  /** drag and drop (Transfer tab): draggable tiles, one drop cell under each cell */
  movable?: boolean
  /** owner of the cells (Transfer tab): a compact item of another owner would not fit there */
  owner?: string
  /** ids of the arriving items (preview of "Move to…"): outlined in the colour of the buffer */
  arriving?: string[]
  /** ids of the unusable items (requirements not met): red background, as in the game */
  unusable?: string[]
  /** ids of the items left out by a filter: dimmed, still clickable */
  dimmed?: string[]
  /** backup copy (read only): no mark of the buffer, of the favourites nor of the picks, as on its rows */
  readOnly?: boolean
}>()
const emit = defineEmits<{
  select: [item: ItemRecord]
  /** item held */
  drag: [item: ItemRecord]
  /** item hovered */
  hover: [item: ItemRecord]
  /** cell where the item is dropped: its top left corner */
  drop: [cell: { x: number; y: number }]
}>()

const area = (x: number, y: number, w: number, h: number) => ({
  gridColumn: `${x + 1} / span ${w}`,
  gridRow: `${y + 1} / span ${h}`,
})
function dragStart(e: DragEvent, r: ItemRecord) {
  startRecordDrag(e, r)
  emit('drag', r)
}
/** cells of the grid, row by row: each one accepts a drop */
const cells = computed(() =>
  Array.from({ length: props.cols * props.rows }, (_, i) => ({ x: i % props.cols, y: Math.floor(i / props.cols) })),
)
/** true if the item is picked for a move; never on a backup copy, whose items have the ids of the live ones */
const picked = (id: string) => !props.readOnly && isPicked(id)
/** colour of the border of a tile: the one of the quality, without the orange of the runes (kept for their name) */
const tileTone = (r: ItemRecord) => qualityClass(r.item.quality, r.item.runeword, '')
/** place of the item: one cell when its size is unknown */
const rect = (r: ItemRecord) => ({ x: r.x, y: r.y, w: r.item.invWidth ?? 1, h: r.item.invHeight ?? 1 })
const placed = (r: ItemRecord) => {
  const { x, y, w, h } = rect(r)
  return area(x, y, w, h)
}

/** this grid, as a zone where the dragged item leaves its footprint; the hovered cell, top left corner of the item */
const zone = Symbol('grid')
const over = ref({ x: 0, y: 0 })
function enter(c: { x: number; y: number }) {
  if (enterDropZone(zone)) over.value = c
}
function dropAt(c: { x: number; y: number }) {
  endItemDrag()
  emit('drop', c)
}
/**
 * Footprint of the dragged item on the hovered cell: cut to its part inside the grid; bad (red) if the item would leave
 * the grid or cover another item or a hidden cell, or if it is a compact item of another owner. The dragged item leaves
 * its own cells.
 */
const footprint = computed(() => {
  if (itemDrag.zone !== zone) return null
  const { id, width, height } = itemDrag.item!
  const { x, y } = over.value
  const taken = [
    ...props.items.filter((r) => r.id !== id).map(rect),
    ...(props.hidden ?? []).map((c) => ({ x: c.x, y: c.y, w: c.width, h: c.height })),
  ]
  const outside = x + width > props.cols || y + height > props.rows
  const covers = taken.some((t) => t.x < x + width && x < t.x + t.w && t.y < y + height && y < t.y + t.h)
  return {
    style: area(x, y, Math.min(width, props.cols - x), Math.min(height, props.rows - y)),
    bad: outside || covers || outOfFile(props.owner),
  }
})
</script>

<template>
  <div class="grid cells" :style="{ '--cols': cols, '--rows': rows }">
    <div
      v-for="(c, i) in hidden ?? []"
      :key="`h${i}`"
      class="hidden-cell"
      :style="area(c.x, c.y, c.width, c.height)"
      :title="t('layout.hidden')"
    />
    <template v-if="movable">
      <div
        v-for="c in cells"
        :key="`d${c.x}-${c.y}`"
        class="drop-cell"
        :style="area(c.x, c.y, 1, 1)"
        @dragover.prevent
        @dragenter="enter(c)"
        @dragleave="leaveDropZone(zone)"
        @drop.prevent="dropAt(c)"
      />
    </template>
    <div v-if="footprint" class="footprint" :class="{ bad: footprint.bad }" :style="footprint.style" />
    <div v-for="(s, i) in highlight ?? []" :key="`s${i}`" class="spot" :style="area(s.x, s.y, s.w, s.h)" />
    <button
      v-for="r in items"
      :key="r.id"
      type="button"
      class="tile"
      :class="[
        tileTone(r),
        {
          sel: r.id === selectedId,
          picked: picked(r.id),
          eth: r.item.ethereal,
          arriving: arriving?.includes(r.id),
          unusable: unusable?.includes(r.id),
          dimmed: dimmed?.includes(r.id),
        },
      ]"
      :style="placed(r)"
      :title="r.item.name"
      :data-item-id="r.id"
      :aria-pressed="picked(r.id)"
      :aria-current="r.id === selectedId || undefined"
      :draggable="movable"
      @click="emit('select', r)"
      @mouseenter="emit('hover', r)"
      @dragstart="dragStart($event, r)"
      @dragend="endItemDrag"
    >
      <img v-if="recordIcon(r).kind === 'image'" :src="(recordIcon(r) as { src: string }).src" alt="" />
      <svg v-else viewBox="0 0 24 24" aria-hidden="true">
        <path v-for="(d, i) in (recordIcon(r) as { paths: string[] }).paths" :key="i" :d="d" />
      </svg>
      <template v-if="!readOnly">
        <BufferMark class="corner" :item-id="r.id" />
        <FavouriteMark class="corner corner-bottom" :item-id="r.id" />
      </template>
      <DuplicateMark v-if="r.duplicateId" class="corner corner-left" />
      <PickMark v-if="picked(r.id)" class="corner corner-left corner-bottom" />
    </button>
  </div>
</template>

<style scoped>
/* grid of square cells: the height follows the width */
.grid {
  display: grid;
  grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
  grid-template-rows: repeat(var(--rows), minmax(0, 1fr));
  aspect-ratio: var(--cols) / var(--rows);
  gap: 1px;
}
/* deep well: dark cells, a shadow under the top edge, a double rim */
.cells {
  border: 1px solid var(--black);
  background-color: var(--well);
  background-image:
    linear-gradient(to right, #2a251f 1px, transparent 1px),
    linear-gradient(to bottom, #2a251f 1px, transparent 1px),
    radial-gradient(circle at 50% 40%, #12100e 0 45%, var(--well) 100%);
  background-size: calc(100% / var(--cols)) calc(100% / var(--rows));
  /* the rim is drawn around the grid, out of its size */
  box-shadow:
    inset 0 3px 8px var(--black),
    0 0 0 1px var(--black),
    0 0 0 2px #3f3933,
    0 0 0 3px var(--black);
}
.tile {
  position: relative;
  display: grid;
  place-items: center;
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
  padding: 2px;
  border: 1px solid currentColor;
  background: rgba(30, 25, 19, 0.85);
  cursor: pointer;
  overflow: hidden;
}
/* free spot of a size: thick green dashes, a very light fill */
.spot {
  border: 2px dashed var(--spot-line);
  background: var(--spot-bg);
  pointer-events: none;
}
/* footprint of the dragged item: white if it would fit, red otherwise; the cells under it still receive the drop */
.footprint {
  border: 2px solid var(--footprint);
  pointer-events: none;
  z-index: 1;
}
.footprint.bad {
  border-color: var(--red);
}
.hidden-cell {
  border: 1px dashed var(--border);
  background: repeating-linear-gradient(45deg, rgba(120, 100, 70, 0.18) 0 3px, transparent 3px 6px);
}
.tile:hover {
  background: rgba(60, 48, 34, 0.9);
}
/* unusable item: red background of the game, kept on hover and under the gold mark of the item shown
   or picked (style.css) */
.tile.unusable {
  background: var(--unusable-bg);
}
/* item of the buffer: its mark in the top right corner of the image */
.tile .corner {
  position: absolute;
  top: 1px;
  right: 1px;
  padding: 1px;
  background: var(--mark-bg);
}
/* duplicated game identifier: its mark in the top left corner */
.tile .corner-left {
  right: auto;
  left: 1px;
}
/* item of a favourite list: its mark in the bottom right corner */
.tile .corner-bottom {
  top: auto;
  bottom: 1px;
}
/* arriving item (preview of "Move to…"): outlined in the colour of the buffer */
.tile.arriving {
  outline: 2px solid var(--buffer);
  outline-offset: -1px;
}
.tile.eth {
  opacity: 0.7;
}
/* item left out by the filter, ethereal or not */
.tile.dimmed {
  opacity: 0.22;
}
.tile img {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
}
.tile svg {
  width: min(80%, 26px);
  height: min(80%, 26px);
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
