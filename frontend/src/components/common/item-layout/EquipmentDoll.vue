<script setup lang="ts">
import { ref } from 'vue'
import type { ItemRecord } from '../../../api'
import { qualityClass } from '../../../store'
import { t } from '../../../i18n'
import { recordIcon } from '../../../itemTypeIcons'
import { isPicked } from '../../../selection'
import { endItemDrag, enterDropZone, itemDrag, leaveDropZone, outOfFile, startRecordDrag } from '../../../itemDrag'
import BufferMark from '../item-list/BufferMark.vue'
import DuplicateMark from '../item-list/DuplicateMark.vue'
import FavouriteMark from '../item-list/FavouriteMark.vue'
import PickMark from './PickMark.vue'

/** slot of the doll: position and size in cells; numbers of the slot (weapon set I, then II) */
export interface DollSlot {
  key: string
  locations: number[]
  x: number
  y: number
  w: number
  h: number
}

/**
 * Equipment doll (character or mercenary): each equipped item in its slot, the empty slots stay visible.
 * `items`: equipped items, `x` = slot number.
 */
const props = defineProps<{
  items: ItemRecord[]
  slots: DollSlot[]
  cols: number
  rows: number
  /** weapon set shown: 0 = I, 1 = II */
  weaponSet?: number
  selectedId?: string | null
  /** drag and drop (Transfer tab): movable items, slots where to drop */
  movable?: boolean
  /** owner of the slots (Transfer tab): a compact item of another owner would not fit there */
  owner?: string
  /** ids of the arriving items (preview of "Move to…"): outlined in the colour of the buffer */
  arriving?: string[]
  /** ids of the unusable items (requirements not met): red background, as in the game */
  unusable?: string[]
  /** ids of the items left out by a filter: dimmed, still clickable */
  dimmed?: string[]
  /** backup copy (read only): no mark of the buffer, of the favourites nor of the picks, as on its rows */
  readOnly?: boolean
  /** the items of the two hands are drawn in the cell of each other, outlined; they keep their real slots */
  exchanged?: boolean
}>()
const emit = defineEmits<{
  select: [item: ItemRecord]
  /** item held */
  drag: [item: ItemRecord]
  /** item hovered */
  hover: [item: ItemRecord]
  /** number of the game of the slot where the item is dropped */
  drop: [slot: number]
}>()
/** `hands`: what stands between the right hand and the torso, in the free cells of the doll (column 3, rows 2 to 5) */
defineSlots<{ hands?(): unknown }>()

/** number of the game of the slot, for the weapon set shown */
const slotLocation = (slot: DollSlot) => slot.locations[Math.min(props.weaponSet ?? 0, slot.locations.length - 1)]

/** key of the other hand */
const OTHER_HAND: Record<string, string> = { rhand: 'lhand', lhand: 'rhand' }
/** slot whose item is drawn in the cell of the other hand, for a hand of exchanged weapons */
const exchangedSlot = (slot: DollSlot) =>
  props.exchanged ? props.slots.find((s) => s.key === OTHER_HAND[slot.key]) : undefined

/** item drawn in the slot */
function slotItem(slot: DollSlot): ItemRecord | undefined {
  const location = slotLocation(exchangedSlot(slot) ?? slot)
  return props.items.find((r) => r.x === location)
}

/** true if the item is picked for a move; never on a backup copy, whose items have the ids of the live ones */
const picked = (id: string) => !props.readOnly && isPicked(id)

/** hovering of a slot: accepted only with drag and drop */
function dragOver(e: DragEvent) {
  if (props.movable) e.preventDefault()
}

function dragStart(e: DragEvent, r: ItemRecord) {
  startRecordDrag(e, r)
  emit('drag', r)
}

/** this doll, as a zone where the dragged item leaves its footprint; the key of the hovered slot */
const zone = Symbol('doll')
const over = ref('')
function enter(slot: DollSlot) {
  if (props.movable && enterDropZone(zone)) over.value = slot.key
}
function dropAt(slot: DollSlot) {
  endItemDrag()
  emit('drop', slotLocation(slot))
}
/**
 * outline of the hovered slot: red if it is taken by another item than the dragged one, or if it does not accept the
 * dragged item (its number, in the weapon set shown, is not one of its equipment slots), or if it is a compact item of
 * another owner
 */
function outline(slot: DollSlot) {
  if (itemDrag.zone !== zone || over.value !== slot.key) return null
  const { id, equipSlots } = itemDrag.item!
  const r = slotItem(slot)
  const taken = r !== undefined && r.id !== id
  return { footprint: true, bad: taken || !equipSlots.includes(slotLocation(slot)) || outOfFile(props.owner) }
}

const gridArea = (s: DollSlot) => ({ gridColumn: `${s.x + 1} / span ${s.w}`, gridRow: `${s.y + 1} / span ${s.h}` })
/** gap between two cells, in px (the same as the one of the grid) */
const GAP = 3
/**
 * Size of the item in its slot: its inventory size (a 1 × 3 weapon in a 2 × 4 hand slot), never larger than the slot;
 * the tile is centred. Unknown size: the whole slot.
 */
function tileSize(slot: DollSlot, r: ItemRecord) {
  const size = (n: number | null, max: number) =>
    n == null || n >= max ? '100%' : `calc((100% - ${(max - 1) * GAP}px) / ${max} * ${n} + ${(n - 1) * GAP}px)`
  return { width: size(r.item.invWidth, slot.w), height: size(r.item.invHeight, slot.h) }
}
</script>

<template>
  <div class="grid doll" :style="{ '--cols': cols, '--rows': rows }">
    <div
      v-for="slot in slots"
      :key="slot.key"
      class="slot"
      :class="outline(slot)"
      :style="gridArea(slot)"
      :title="slotItem(slot) ? undefined : t(`layout.slot.${slot.key}` as Parameters<typeof t>[0])"
      @dragover="dragOver"
      @dragenter="enter(slot)"
      @dragleave="leaveDropZone(zone)"
      @drop.prevent="dropAt(slot)"
    >
      <button
        v-if="slotItem(slot)"
        type="button"
        class="tile"
        :class="[
          qualityClass(slotItem(slot)!.item.quality, slotItem(slot)!.item.runeword, slotItem(slot)!.item.category),
          {
            sel: slotItem(slot)!.id === selectedId,
            picked: picked(slotItem(slot)!.id),
            eth: slotItem(slot)!.item.ethereal,
            arriving: arriving?.includes(slotItem(slot)!.id),
            unusable: unusable?.includes(slotItem(slot)!.id),
            dimmed: dimmed?.includes(slotItem(slot)!.id),
            exchanged: exchangedSlot(slot),
          },
        ]"
        :title="slotItem(slot)!.item.name"
        :data-item-id="slotItem(slot)!.id"
        :style="tileSize(slot, slotItem(slot)!)"
        :aria-pressed="picked(slotItem(slot)!.id)"
        :aria-current="slotItem(slot)!.id === selectedId || undefined"
        :draggable="movable"
        @click="emit('select', slotItem(slot)!)"
        @mouseenter="emit('hover', slotItem(slot)!)"
        @dragstart="dragStart($event, slotItem(slot)!)"
        @dragend="endItemDrag"
      >
        <img v-if="recordIcon(slotItem(slot)!).kind === 'image'" :src="(recordIcon(slotItem(slot)!) as { src: string }).src" alt="" />
        <svg v-else viewBox="0 0 24 24" aria-hidden="true">
          <path v-for="(d, i) in (recordIcon(slotItem(slot)!) as { paths: string[] }).paths" :key="i" :d="d" />
        </svg>
        <template v-if="!readOnly">
          <BufferMark class="corner" :item-id="slotItem(slot)!.id" />
          <FavouriteMark class="corner corner-bottom" :item-id="slotItem(slot)!.id" />
        </template>
        <DuplicateMark v-if="slotItem(slot)!.duplicateId" class="corner corner-left" />
        <PickMark v-if="picked(slotItem(slot)!.id)" class="corner corner-left corner-bottom" />
      </button>
    </div>
    <slot name="hands" />
  </div>
</template>

<style scoped>
/* grid of square cells: the height follows the width */
.grid {
  display: grid;
  grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
  grid-template-rows: repeat(var(--rows), minmax(0, 1fr));
  aspect-ratio: var(--cols) / var(--rows);
  gap: 3px;
}
/* each slot is a well, like the grids */
.slot {
  display: flex;
  /* item smaller than the slot: centred */
  align-items: center;
  justify-content: center;
  border: 1px solid var(--black);
  background: var(--well);
  /* the rim is drawn in the gap between two slots */
  box-shadow:
    inset 0 2px 6px var(--black),
    0 0 0 1px #3f3933;
}
/* footprint of the dragged item: white slot if it is free and accepts the item, red otherwise */
.slot.footprint {
  border-color: var(--footprint);
  box-shadow: inset 0 0 0 1px var(--footprint);
}
.slot.footprint.bad {
  border-color: var(--red);
  box-shadow: inset 0 0 0 1px var(--red);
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
/* weapon drawn in the cell of the other hand (simulation of the Character tab): gold dashes over its border. A tile
   that has the focus keeps the outline of the focus */
.tile.exchanged:not(:focus-visible) {
  outline: 2px dashed var(--gold);
  outline-offset: -2px;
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
