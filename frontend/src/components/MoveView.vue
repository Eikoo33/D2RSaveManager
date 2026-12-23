<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import {
  api,
  type ApiError,
  type BufferedItem,
  type CharacterInfo,
  type DescribedItem,
  type ItemRecord,
  type MoveDestination,
  type StashInfo,
} from '../api'
import { bufferPlace, type ItemPlace } from '../bufferPlace'
import { alertDialog } from '../dialogs'
import { favourites } from '../favourites'
import { noSaveInMode } from '../gameMode'
import { t } from '../i18n'
import { isOwnSpot, itemDrag } from '../itemDrag'
import { moveBuffer, putInBuffer, takeOutOfBuffer } from '../moveBuffer'
import { ownerLabel } from '../ownerLabel'
import { unpick } from '../selection'
import { rememberOwner, shownOwner, type Side } from '../shownOwners'
import { changed, store, toast } from '../store'
import BufferPanel from './BufferPanel.vue'
import FavouritesPanel from './FavouritesPanel.vue'
import ItemCardColumn from './ItemCardColumn.vue'
import type { OwnerChoice } from './MoveSelectionBar.vue'
import OwnerPanel from './OwnerPanel.vue'
import RefusedDrop, { type DropRefusal } from './RefusedDrop.vue'

/**
 * Move sub-tab of the Transfer tab: an owner on each side, the buffer between them, the favourites under them. They
 * fill the height of the window, and each one scrolls its own content. An item dragged onto a cell or a slot, from
 * one panel to the other or inside the same one, is first checked by the preview; it is moved only when the preview
 * accepts it without a warning, otherwise the reason is shown at the top of the window of the owner that refused
 * it, whose grid is marked. A running game opens an alert, without a way to force the move. The panel of the buffer
 * takes the items dragged onto it; an item of the buffer dropped on a cell is moved there the same way, then
 * removed from the buffer. The panel of the favourites puts a list in the buffer. A floating card describes the
 * last hovered item, until it is closed: of the buffer, of a grid, or the first copy of a favourite. The owner
 * chosen on each side is remembered per game mode (`shownOwners.ts`): both come back at the next opening of the
 * application, and at each change of the mode shown.
 */
const emit = defineEmits<{
  /** the owners shown, at first then at each change: "Move to {owner}" of the bar of the selection, in the strip */
  owners: [owners: OwnerChoice[]]
}>()

const characters = ref<CharacterInfo[]>([])
const stashes = ref<StashInfo[]>([])
const loadError = ref<string | null>(null)
const SIDES: Side[] = ['left', 'right']
/** owner shown by each side ('' for none) */
const owners = ref(['', ''])
/** the owners shown, each one once, named as in the lists */
const shownOwners = computed<OwnerChoice[]>(() =>
  [
    ...characters.value.map((c) => ({ id: c.id, name: ownerLabel(c) })),
    ...stashes.value.map(({ id, name }) => ({ id, name })),
  ].filter((o) => owners.value.includes(o.id)),
)
watch(shownOwners, (shown) => emit('owners', shown), { immediate: true })
/** dragged item: API id, fingerprint, name, its current place, and its reference when it comes from the buffer */
interface Dragged {
  id: string
  contentHash: string
  name: string
  ownerId: string
  location: string
  x: number
  y: number
  reference?: string
}
/** dragged item, until it is dropped or the dragging is given up */
const dragged = ref<Dragged | null>(null)
const place = ({ ownerId, location, x, y }: ItemRecord | BufferedItem) => ({ ownerId, location, x, y })
/** start of a drag: the card closes, to leave the grids and the buffer in view, and does not come back */
function hold(item: Dragged) {
  dragged.value = item
  hoveredKey.value = null
}
const fromOwner = (r: ItemRecord) => hold({ id: r.id, contentHash: r.contentHash, name: r.item.name, ...place(r) })
const fromBuffer = (e: BufferedItem) =>
  hold({ id: e.itemId, contentHash: e.contentHash, name: e.name, reference: e.reference, ...place(e) })
/** the destination is the current place of the dragged item: same owner, same place, same cell or slot */
const isHere = (r: Dragged, dest: MoveDestination) =>
  dest.owner === r.ownerId && dest.place === r.location && isOwnSpot(dest, r)
/** last drop refused by the buffer, or whose item could not be taken out of it */
const bufferRefusal = ref<DropRefusal | null>(null)
/** last drop refused by the owner of a side: warnings of the preview, or reason; `place`: its grid, doll or tab */
const ownerRefusal = ref<(DropRefusal & { side: number; place: string }) | null>(null)
// the message goes with the owner that refused the drop
watch(
  () => ownerRefusal.value && owners.value[ownerRefusal.value.side],
  (owner, former) => {
    if (former && owner !== former) ownerRefusal.value = null
  },
)

/** items read by each panel, left then right */
const ownerItems = ref<ItemRecord[][]>([[], []])
/**
  * hovered item: the id of an item of a panel, the reference of an item of the buffer, or the game id of a favourite
 */
type HoverKey = { id: string } | { reference: string } | { favourite: string }
/** last hovered item, whose card is shown */
const hoveredKey = ref<HoverKey | null>(null)
const withPlace = (r?: ItemRecord) => r && { id: r.id, item: r.item, place: r }
/** the hovered item, with the owner and the place that the band of its card names */
const hovered = computed<{ id: string; item: DescribedItem; place: ItemPlace } | undefined>(() => {
  const k = hoveredKey.value
  if (!k) return undefined
  if ('id' in k) return withPlace(ownerItems.value.flat().find((r) => r.id === k.id))
  if ('reference' in k) {
    const e = moveBuffer.entries.find((e) => e.reference === k.reference)
    return e && { id: e.itemId, item: e.item, place: bufferPlace(e, characters.value, stashes.value) }
  }
  return withPlace(favourites.lists.flatMap((l) => l.entries).find((e) => e.id === k.favourite)?.copies[0])
})
// the hovered item leaves its owner (new reading, other owner) or the buffer, or the favourite has no copy left: its
// card goes too, even if it comes back
watch(hovered, (item) => {
  if (!item) hoveredKey.value = null
})
/** hovering of a tile: its card, except while an item is dragged */
function hover(key: HoverKey) {
  if (!itemDrag.item) hoveredKey.value = key
}

/** the mode shown, as a text that changes only with it; '' until the status is read */
const modeKey = () => {
  const mode = store.status?.gameMode
  return mode ? `${mode.gameKind} ${mode.hardcore}` : ''
}
/** number of the last reading of the owners started: the late answer of a former one is ignored */
let lastRead = 0
/** reads the owners, then puts on each side the one it shows or, without it, the remembered one; '' when it is gone */
async function loadOwners() {
  const read = ++lastRead
  try {
    const lists = await Promise.all([api.characters(), api.stashes()])
    if (read !== lastRead) return
    ;[characters.value, stashes.value] = lists
    loadError.value = null
    const mode = store.status?.gameMode
    const exists = (id: string) => lists.flat().some((o) => o.id === id)
    owners.value = SIDES.map(
      (side, i) => [owners.value[i], mode ? shownOwner(mode, side) : ''].find(exists) ?? '',
    )
  } catch (e) {
    if (read === lastRead) loadError.value = (e as Error).message
  }
}
onMounted(loadOwners)
watch(
  [modeKey, () => store.revision],
  ([mode], [formerMode]) => {
    // the owners of the former mode go at once: they are not read again in the new one
    if (mode !== formerMode) owners.value = ['', '']
    void loadOwners()
  },
)

/** choice of the owner of a side, remembered for the mode shown */
function choose(i: number, id: string) {
  owners.value[i] = id
  if (store.status) rememberOwner(store.status.gameMode, SIDES[i], id)
}

const ownerName = (id: string) => [...characters.value, ...stashes.value].find((o) => o.id === id)!.name

/** dragged item, forgotten once dropped */
function take() {
  const r = dragged.value
  dragged.value = null
  return r
}
/** clears the message of the previous drop */
function clearResult() {
  bufferRefusal.value = null
  ownerRefusal.value = null
}

/** drop on the owner of the side `side` */
async function drop(side: number, dest: MoveDestination) {
  const r = take()
  // drop that does not come from an item dragged here (a file, a text), or on its own place: nothing at all, the
    // message of the previous drop stays
  if (!r || isHere(r, dest)) return
  clearResult()
  const { place } = dest
  let moved = false
  try {
    const preview = await api.previewItemMove(r.id, dest)
    if (preview.warnings.length > 0) {
      const text = t('moveView.notMoved', { name: r.name })
      ownerRefusal.value = { side, place, text, warnings: preview.warnings.map((w) => w.message) }
      return
    }
    await api.moveItem(r.id, r.contentHash, dest)
    moved = true
    unpick(r.id)
    try {
      // removed from the buffer before everything is read again: otherwise the reading would report it gone
      if (r.reference) await takeOutOfBuffer(r.reference)
    } finally {
      // moved even when the removal from the buffer fails (its refusal is then shown)
      changed()
      toast(t('itemMove.doneOne', { name: r.name, owner: ownerName(dest.owner) }))
    }
  } catch (e) {
    if ((e as ApiError).code === 'GAME_RUNNING') void alertDialog(t('move.gameTitle'), t('itemMove.gameText'))
    else {
      const refusal = { text: t('itemMove.refused', { name: r.name, message: (e as Error).message }), warnings: [] }
      if (moved) bufferRefusal.value = refusal
      else ownerRefusal.value = { side, place, ...refusal }
    }
  }
}

/** drop on the panel of the buffer: the item dragged from a panel enters it, an item of the buffer stays there */
async function putDragged() {
  const r = take()
  clearResult()
  if (!r || r.reference) return
  const text = await putInBuffer(r)
  if (text) bufferRefusal.value = { text, warnings: [] }
}
</script>

<template>
  <div class="move-view" :class="{ dragging: dragged !== null }" @dragend="dragged = null">
    <p v-if="loadError" class="load-error error-text">{{ loadError }}</p>
    <!-- the mode shown has no save: no owner to choose, the windows of the owners stay empty -->
    <p v-if="noSaveInMode" class="no-save muted">{{ noSaveInMode }}</p>
    <RefusedDrop v-if="bufferRefusal" :refusal="bufferRefusal" @close="clearResult" />
    <div class="transfer">
      <template v-for="(side, i) in SIDES" :key="side">
        <!-- between the two owners -->
        <BufferPanel
          v-if="i === 1"
          :characters="characters"
          :stashes="stashes"
          :shown-id="hovered?.id"
          @drag="fromBuffer"
          @drop="putDragged"
          @hover="hover({ reference: $event.reference })"
        />
        <OwnerPanel
          :owner="owners[i]"
          :characters="characters"
          :stashes="stashes"
          :refusal="ownerRefusal?.side === i ? ownerRefusal : undefined"
          :shown-id="hovered?.id"
          @update:owner="choose(i, $event)"
          @drag="fromOwner"
          @hover="hover({ id: $event.id })"
          @items="ownerItems[i] = $event"
          @drop="drop(i, $event)"
          @close-refusal="clearResult"
        />
      </template>
    </div>
    <FavouritesPanel :shown-id="hovered?.id" @hover="hover({ favourite: $event.id })" />
    <aside v-if="hovered" class="item-card">
      <ItemCardColumn
        :item="hovered.item"
        :item-id="hovered.id"
        :place="hovered.place"
        :copies="false"
        floating
        @close="hoveredKey = null"
      />
    </aside>
  </div>
</template>

<style scoped>
/* the tab fills the height of the window and never scrolls as a whole: the content of each window does */
.move-view {
  position: relative;
  container: move-view / inline-size;
  height: 100%;
  display: flex;
  flex-direction: column;
  gap: var(--window-gap);
  padding: var(--window-gap) 12px 12px;
}
p {
  margin: 0;
}
/* an owner on each side, the buffer between them: they take the height that the favourites leave */
.transfer {
  flex: 1;
  min-height: 0;
  display: grid;
  grid-template-columns: minmax(0, 1fr) clamp(232px, 16%, 300px) minmax(0, 1fr);
  grid-template-rows: minmax(0, 1fr);
  gap: var(--window-gap);
}
@container move-view (width <= 1300px) {
  .transfer {
    grid-template-columns: minmax(0, 1fr) 212px minmax(0, 1fr);
  }
}
/* card of the hovered item, over the buffer until it is moved by its band: above the frames of the windows */
.item-card {
  position: absolute;
  z-index: 5;
  top: var(--window-gap);
  left: calc(50% - 150px);
  width: 300px;
}
/* while an item is dragged, the tiles let the drop through to the cells and the slots under them */
.move-view.dragging :deep(.tile) {
  pointer-events: none;
}
</style>
