<script setup lang="ts">
import { ref } from 'vue'
import type { BufferedItem, BufferReference, CharacterInfo, StashInfo } from '../../../api'
import { bufferPlace } from '../../../bufferPlace'
import { confirmDialog } from '../../../dialogs'
import { t } from '../../../i18n'
import { ownerLabel } from '../../../ownerLabel'
import { endItemDrag, enterDropZone, itemDrag, leaveDropZone, startItemDrag } from '../../../itemDrag'
import { closeNotice, emptyBuffer, followBuffer, moveBuffer, takeOutOfBuffer } from '../../../moveBuffer'
import ButtonIcon from '../../common/ButtonIcon.vue'
import GrowingRows from '../../common/item-list/GrowingRows.vue'
import ItemTile from '../../common/item-move/ItemTile.vue'

/**
 * Buffer panel of the Transfer tab: the items set aside, as tiles (image, name, owner, and place under it), drawn
 * little by little. A note says that they stay in their save. The hovering of a tile is signalled, to show its card. An
 * item dragged onto the panel enters it; an item of the buffer is dragged onto a cell or a slot to be moved there. The
 * messages and the tiles scroll in the height left; the invitation to drop an item and the button that empties the
 * buffer stay in view under them. The messages of the references removed or not verified stay until they are closed.
 * The buffer is read again at each change of the saves.
 */
const props = defineProps<{
  characters: CharacterInfo[]
  stashes: StashInfo[]
  /** API id of the item whose card is in front: its tile is marked in gold */
  shownId?: string
}>()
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
const zone = Symbol('buffer')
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
    <h2 class="window-title">{{ t('buffer.title', { n: moveBuffer.entries.length }) }}</h2>
    <p class="note">{{ t('buffer.note') }}</p>
    <p v-if="moveBuffer.loadError" class="load-error error-text">{{ moveBuffer.loadError }}</p>
    <p v-if="refusal" class="refused error-text">{{ refusal }}</p>
    <div class="window-body">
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
            <ButtonIcon name="remove" />
            {{ t('buffer.remove') }}
          </button>
          <button type="button" class="ghost close" :title="t('close')" @click="closeNotice(n.key)">✕</button>
        </li>
      </ul>
      <ul v-if="moveBuffer.entries.length > 0" class="entries tile-grid">
        <GrowingRows v-slot="{ shown }" :rows="moveBuffer.entries">
          <li
            v-for="e in shown"
            :key="e.reference"
            class="entry"
            :class="{ shown: e.itemId === shownId }"
            :aria-current="e.itemId === shownId || undefined"
            :data-item-id="e.itemId"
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
        </GrowingRows>
      </ul>
    </div>
    <p class="drop-hint">{{ t('buffer.empty') }}</p>
    <button
      v-if="moveBuffer.entries.length > 0 || moveBuffer.unverified.length > 0"
      type="button"
      class="clear small"
      :title="t('buffer.clearHint')"
      @click="clear"
    >
      <ButtonIcon name="emptyBuffer" />
      {{ t('buffer.clear') }}
    </button>
  </section>
</template>

<style scoped>
.buffer-panel {
  --window-pad: 12px;
  gap: 8px;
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
/* the title and the note are as high as the choice and the title of an owner, next to them: their gold lines run
   level */
.window-title {
  display: grid;
  place-items: center;
  min-height: 46px;
}
/* a band of the full width, like the title: the negative margins take back the padding of the window. 6 px under the
   title */
.note {
  flex: none;
  display: grid;
  align-items: center;
  min-height: 48px;
  margin: -2px calc(4px - var(--window-pad)) 0;
  padding: 4px 10px;
  font-size: 12.5px;
  line-height: 1.3;
  background: var(--bg);
  border-top: 1px solid var(--gold-deep);
  border-bottom: 1px solid var(--gold);
}
p {
  margin: 0;
}
/* as high as its content, so that the invitation comes right under the tiles; in a window that is too low, it shrinks
   and scrolls */
.window-body {
  flex: 0 1 auto;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.window-body > * {
  flex: none;
}
.notices {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
/* in a narrow window, the buttons of a message go under its text */
.notice {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 4px 10px;
}
.notice .text {
  flex: 1 1 140px;
  color: var(--warn);
}
/* a tile is never wider than the window */
.entries {
  grid-template-columns: repeat(auto-fill, minmax(min(100%, var(--tile-width)), 1fr));
}
.entry {
  cursor: grab;
}
.drop-hint {
  flex: none;
  padding: 7px 8px;
  font-size: 12.5px;
  text-align: center;
  color: var(--muted);
  border: 1px dashed var(--border-strong);
  border-radius: var(--radius-float);
}
.drop-target .drop-hint {
  color: var(--text);
}
.clear {
  flex: none;
}
</style>
