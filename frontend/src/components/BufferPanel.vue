<script setup lang="ts">
import { ref } from 'vue'
import type { BufferedItem, BufferReference, CharacterInfo, StashInfo } from '../api'
import { bufferPlace } from '../bufferPlace'
import { confirmDialog } from '../dialogs'
import { t } from '../i18n'
import { ownerLabel } from '../ownerLabel'
import { endItemDrag, enterDropZone, itemDrag, leaveDropZone, startItemDrag } from '../itemDrag'
import { closeNotice, emptyBuffer, followBuffer, moveBuffer, takeOutOfBuffer } from '../moveBuffer'
import ItemTile from './ItemTile.vue'

/**
 * Buffer panel of the Transfer tab: the items set aside (they stay in their save), as tiles (image, name, owner, and
 * place under it); the hovering of a tile is signalled, to show its card. An item dragged onto the panel enters it; an
 * item of the buffer is dragged onto a cell or a slot to be moved there. The messages of the references removed or not
 * verified stay until they are closed. The buffer is read again at each change of the saves.
 */
const props = defineProps<{ characters: CharacterInfo[]; stashes: StashInfo[] }>()
const emit = defineEmits<{
  /** item of the buffer held */
  drag: [entry: BufferedItem]
  /** drop on the panel */
  drop: []
  /** tile hovered */
  hover: [entry: BufferedItem]
}>()

/** failure of the last action of the panel (remove, clear) */
const refusal = ref<string | null>(null)

followBuffer()

/** name of the owner, as in the lists of owners; its id until it is read */
function entryOwner(entry: BufferedItem) {
  const { ownerName: name, folder, archived } = bufferPlace(entry, props.characters, props.stashes)
  return ownerLabel({ name, folder, archived })
}

async function remove(reference: BufferReference, name: string) {
  refusal.value = null
  try {
    await takeOutOfBuffer(reference)
  } catch (e) {
    refusal.value = t('itemMove.refused', { name, message: (e as Error).message })
  }
}

async function clear() {
  refusal.value = null
  if (!(await confirmDialog(t('buffer.clearTitle'), t('buffer.clearText'), t('buffer.clearOk')))) return
  try {
    await emptyBuffer()
  } catch (e) {
    refusal.value = (e as Error).message
  }
}

/**
 * The panel, as a drop zone: outlined in white while a dragged item is over it (the entry counter of `itemDrag` ignores
 * the passage from one tile to the other), except an entry of the buffer, which is already there. A compact item (rune,
 * gem, potion…) never goes into the buffer: neither the drop nor the outline is offered to it.
 */
const zone = Symbol('tampon')
/** an entry of the buffer is being dragged */
const ownDrag = ref(false)
/** the dragged item is a compact item */
const compactDrag = () => !!itemDrag.item?.stayIn
function enter() {
  if (!ownDrag.value && !compactDrag()) enterDropZone(zone)
}
/** hovering: the drop is accepted, except for a compact item */
function over(e: DragEvent) {
  if (!compactDrag()) e.preventDefault()
}
function dropHere() {
  endItemDrag()
  emit('drop')
}

function dragStart(e: DragEvent, entry: BufferedItem) {
  startItemDrag(e, entry.itemId, entry.invWidth, entry.invHeight, entry.equipSlots)
  ownDrag.value = true
  emit('drag', entry)
}
function dragEnd() {
  ownDrag.value = false
  endItemDrag()
}
</script>

<template>
  <section
    class="buffer-panel window"
    :class="{ 'drop-target': itemDrag.zone === zone }"
    @dragenter="enter"
    @dragleave="leaveDropZone(zone)"
    @dragover="over"
    @drop.prevent="dropHere"
  >
    <div class="head title-strip">
      <div class="panel-title">{{ t('buffer.title', { n: moveBuffer.entries.length }) }}</div>
      <button
        v-if="moveBuffer.entries.length > 0 || moveBuffer.unverified.length > 0"
        type="button"
        class="small clear"
        :title="t('buffer.clearHint')"
        @click="clear"
      >
        {{ t('buffer.clear') }}
      </button>
    </div>
    <p v-if="moveBuffer.loadError" class="load-error error-text">{{ moveBuffer.loadError }}</p>
    <p v-if="refusal" class="refused error-text">{{ refusal }}</p>
    <ul v-if="moveBuffer.notices.length > 0" class="notices">
      <li v-for="n in moveBuffer.notices" :key="n.key" class="notice" :class="n.kind">
        <span class="text">{{
          n.kind === 'removed'
            ? t('buffer.removed', { name: n.name, message: n.message! })
            : t('buffer.unverified', { name: n.name, file: n.file! })
        }}</span>
        <button
          v-if="n.kind === 'unverified'"
          type="button"
          class="small remove-reference"
          :title="t('buffer.removeUnverifiedHint')"
          @click="remove(n.reference!, n.name)"
        >
          {{ t('buffer.remove') }}
        </button>
        <button type="button" class="ghost close" :title="t('close')" @click="closeNotice(n.key)">✕</button>
      </li>
    </ul>
    <ul v-if="moveBuffer.entries.length > 0" class="entries tile-grid">
      <li
        v-for="e in moveBuffer.entries"
        :key="e.reference"
        class="entry"
        draggable="true"
        @mouseenter="emit('hover', e)"
        @dragstart="dragStart($event, e)"
        @dragend="dragEnd"
      >
        <ItemTile :item="e.item" :owner="entryOwner(e)" :place="e.locationLabel" :duplicate-id="e.duplicateId" />
        <button type="button" class="ghost remove" :title="t('buffer.remove')" @click="remove(e.reference, e.name)">
          ✕
        </button>
      </li>
    </ul>
    <p v-else class="empty muted">{{ t('buffer.empty') }}</p>
  </section>
</template>

<style scoped>
/* each block on its line; the list and the invitation of the empty buffer have the same height (three rows of tiles),
   so that the panel keeps its size with or without items (size of the tiles: .tile-grid of style.css) */
.buffer-panel {
  --entries-height: calc(3 * var(--tile-height) + 2 * var(--tile-gap));
  --window-pad: 12px;
  gap: 10px;
}
/* item dragged over it: white frame of 2 px, like the footprint, in the place of the gold frame, without changing the
   size of the panel */
.buffer-panel.drop-target {
  border-color: var(--footprint);
  box-shadow: inset 0 0 0 1px var(--footprint);
}
.buffer-panel.drop-target::before {
  content: none;
}
/* empty buffer: the invitation, centred in the place of the list */
.buffer-panel > .empty {
  height: var(--entries-height);
  padding: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  text-align: center;
}
/* title centred in the strip, "Empty" at its right edge; same height with or without the button */
.head {
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: center;
  gap: 12px;
  min-height: 42px;
}
/* panel title (.panel-title of style.css) in the title strip, without a margin under it */
.panel-title {
  grid-column: 2;
  margin: 0;
}
.clear {
  justify-self: end;
}
p {
  margin: 0;
}
.notices {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.notice {
  display: flex;
  align-items: center;
  gap: 10px;
}
.notice .text {
  flex: 1;
  color: var(--warn);
}
/* three rows of tiles high; beyond, the list scrolls */
.entries {
  height: var(--entries-height);
  overflow-y: auto;
}
.entry {
  cursor: grab;
}
</style>
