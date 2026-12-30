<script setup lang="ts">
import { computed, onActivated, onBeforeUnmount, onDeactivated, onMounted, ref, watch } from 'vue'
import {
  api,
  type ApiError,
  type BufferedItem,
  type CharacterInfo,
  type DescribedItem,
  type ItemRecord,
  type MoveDestination,
  type StashInfo,
} from '../../../api'
import { bufferPlace, type ItemPlace } from '../../../bufferPlace'
import { alertDialog } from '../../../dialogs'
import { favourites } from '../../../favourites'
import { noSaveInMode } from '../../../gameMode'
import { justMoved, useHoverCards, type ItemSpot } from '../../../hoverCards'
import { t } from '../../../i18n'
import { isOwnSpot } from '../../../itemDrag'
import { moveBuffer, putInBuffer, takeOutOfBuffer } from '../../../moveBuffer'
import { offerUndo, withdrawUndo } from '../../../moveUndo'
import { ownerLabel } from '../../../ownerLabel'
import { rereadItem } from '../../../rereadItem'
import { unpick } from '../../../selection'
import { rememberOwner, shownOwner, type Side } from '../../../shownOwners'
import { changed, store, toast } from '../../../store'
import BufferPanel from './BufferPanel.vue'
import FavouritesPanel from './FavouritesPanel.vue'
import ItemCardColumn from '../../common/item-card/ItemCardColumn.vue'
import type { OwnerChoice } from '../../common/item-move/MoveSelectionBar.vue'
import OwnerPanel from './OwnerPanel.vue'
import RefusedDrop, { type DropRefusal } from './RefusedDrop.vue'

/**
 * Move sub-tab of the Transfer tab: an owner on each side, the buffer between them, the favourites under them. They
 * fill the height of the window, and each one scrolls its own content. An item dragged onto a cell or a slot, from
 * one panel to the other or inside the same one, is first checked by the preview; it is moved only when the preview
 * accepts it without a warning, otherwise the reason is shown at the top of the window of the owner that refused
 * it, whose grid is marked. A running game opens an alert, without a way to force the move. The panel of the buffer
 * takes the items dragged onto it; an item of the buffer dropped on a cell is moved there the same way, then
 * removed from the buffer. The panel of the favourites puts a list in the buffer. The hovering of an item opens its
 * floating card (`hoverCards.ts`): an item of the buffer, of a grid, or the first copy of a favourite. The next
 * item replaces it, unless it is pinned. It closes by itself 0.5 second after the pointer has left the item and the
 * card, and the item stays marked. An item just moved opens none while the pointer stays on it. The message of
 * a drop offers for a moment to undo it (`moveUndo.ts`): a second move puts the item back to its place of origin. The
 * owner chosen on each side is remembered per game mode (`shownOwners.ts`): both come back at the next opening of the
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
/** start of a drag: the card that is not pinned closes, to leave the grids in view, and does not come back */
function startDrag(item: Dragged) {
  dragged.value = item
  closeUnpinned()
}
const fromOwner = (r: ItemRecord) =>
  startDrag({ id: r.id, contentHash: r.contentHash, name: r.item.name, ...place(r) })
const fromBuffer = (e: BufferedItem) =>
  startDrag({ id: e.itemId, contentHash: e.contentHash, name: e.name, reference: e.reference, ...place(e) })
/** the destination is the current place of the dragged item: same owner, same place, same cell or slot */
const isHere = (r: Dragged, dest: MoveDestination) =>
  dest.owner === r.ownerId && dest.place === r.location && isOwnSpot(dest, r)
/** refusal written above the windows: a drop on the buffer, a removal from it, or an undo towards an owner not shown */
const viewRefusal = ref<DropRefusal | null>(null)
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
/** where the item of a card was hovered: in the window of a side, in the buffer, or in the favourites (its game id) */
type Source = { side: number; record: ItemRecord } | { reference: string } | { favourite: string }
/** item of a card: its API id, its description, the owner and the place that the band names */
interface Described {
  id: string
  item: DescribedItem
  place: ItemPlace
  source: Source
}
/** the item of this source, as it is now; undefined when it is no longer there */
function describe(source: Source): Described | undefined {
  if ('reference' in source) {
    const e = moveBuffer.entries.find((e) => e.reference === source.reference)
    return e && { id: e.itemId, item: e.item, place: bufferPlace(e, characters.value, stashes.value), source }
  }
  if ('side' in source) {
    const record = rereadItem(source.record, ownerItems.value[source.side])
    return record && { id: record.id, item: record.item, place: record, source: { ...source, record } }
  }
  const r = favourites.lists.flatMap((l) => l.entries).find((e) => e.id === source.favourite)?.copies[0]
  return r && { id: r.id, item: r.item, place: r, source }
}

/** id of the item at this spot, among those */
const idIn = (items: ItemRecord[], spot: ItemSpot) =>
  items.find((r) => (['ownerId', 'location', 'x', 'y', 'contentHash'] as const).every((k) => r[k] === spot[k]))?.id
/** id of the item that a side has read at this spot */
const idAt = (spot: ItemSpot) => idIn(ownerItems.value.flat(), spot)

const root = ref<HTMLElement | null>(null)
/** window that shows the item of a source */
function windowOf(source: Source): Element {
  if ('side' in source) return root.value!.querySelectorAll('.owner-panel')[source.side]
  return root.value!.querySelector('reference' in source ? '.buffer-panel' : '.favourites-panel')!
}
/** tiles shown in the window of a source: those of a closed tab of a stash are left out */
const tilesOf = (source: Source) =>
  [...windowOf(source).querySelectorAll<HTMLElement>('[data-item-id]')].filter((tile) => tile.checkVisibility())
/**
 * floating cards of the hovered items: beside their grid or their doll, beside their tile in the buffer, or above the
 * favourites panel, whose tiles and buttons stay in view
 */
const {
  cards,
  shownId,
  hover,
  closeUnpinned,
  refresh: refreshCards,
  follow: followTiles,
  bind: bindCard,
} = useHoverCards<Source, Described>({
  root: () => root.value!,
  describe,
  openers: tilesOf,
  anchor: '.grid, .entry',
  above: (source) => ('favourite' in source ? windowOf(source) : undefined),
  keep: '.tile, .entry',
  idAt,
})
// the owners, the buffer or the favourites have been read again: each card shows its item as it is now, and closes when
// the item is gone (other owner, out of the buffer, favourite without a copy)
watch(
  () => [ownerItems.value.flat(), moveBuffer.entries, favourites.lists, characters.value, stashes.value],
  refreshCards,
)
// what opens the cards moves when the windows change their size, or when a tile or a message goes from the buffer; each
// owner panel tells when its grids move (`moved`)
const windows = ref<HTMLElement | null>(null)
const resizes = new ResizeObserver(followTiles)
onMounted(() => resizes.observe(windows.value!))
onBeforeUnmount(() => resizes.disconnect())
watch([() => moveBuffer.entries.length, () => moveBuffer.notices.length], followTiles, { flush: 'post' })
/** the tab is shown: another one takes the cards away, and finds them open when it comes back */
const active = ref(true)
onActivated(() => (active.value = true))
onDeactivated(() => (active.value = false))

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
    if (mode !== formerMode) {
      owners.value = ['', '']
      withdrawUndo()
    }
    void loadOwners()
  },
)

/** side that explains the free room, once for both: the right one, or the left one when the right shows no character */
const helpSide = computed(() => (characters.value.some((c) => c.id === owners.value[1]) ? 1 : 0))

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
  viewRefusal.value = null
  ownerRefusal.value = null
}

/** moves the item `id`, now at `from`; gives its new spot. It opens no card there until the pointer has left it */
async function moveTo(dest: MoveDestination, id: string, from: ItemSpot): Promise<ItemSpot> {
  const arrival = { ...(await api.moveItem(id, from.contentHash, dest)), ownerId: dest.owner }
  justMoved([{ from, to: arrival }])
  unpick(id)
  return arrival
}

/**
 * id, now, of an item that had the id `id` and is at `spot`. The identifier of the game stays the same. An id with "#"
 * is a number in the save, which each write gives again: the save is read, and the item found by its place
 */
async function currentId(id: string, spot: ItemSpot): Promise<string> {
  if (!id.includes('#')) return id
  const character = characters.value.find((c) => c.id === spot.ownerId)
  const { items, hiddenItems } = character
    ? await api.character(character.folder, character.name)
    : await api.stash(spot.ownerId)
  const found = idIn([...items, ...hiddenItems], spot)
  if (!found) throw new Error(t('itemMove.notFound', { owner: ownerName(spot.ownerId) }))
  return found
}

/** the running game opens an alert; any other refusal names the item, and `show` writes it */
function refused(e: unknown, name: string, show: (refusal: DropRefusal) => void, message = (e as Error).message) {
  if ((e as ApiError).code === 'GAME_RUNNING') void alertDialog(t('move.gameTitle'), t('itemMove.gameText'))
  else show({ text: t('itemMove.refused', { name, message }), warnings: [] })
}

/**
 * the undo of the drop of `r` was refused because another item is on its place of origin. A slot is refused with one
 * code for every reason: the items read tell whether it is taken (`contentHash`: not by the item itself, read there
 * before its drop)
 */
function originTaken({ code }: ApiError, r: Dragged): boolean {
  const onOrigin = (o: ItemRecord) => o.ownerId === r.ownerId && o.location === r.location && o.x === r.x
  return (
    code === 'CELL_REFUSED' ||
    (code === 'EQUIP_REFUSED' &&
      ownerItems.value.flat().some((o) => onOrigin(o) && o.contentHash !== r.contentHash))
  )
}
/** refusal of an undo: in the window of the owner of origin, else above the windows, else in a message */
function showUndoRefusal(r: Dragged, refusal: DropRefusal) {
  const side = owners.value.indexOf(r.ownerId)
  if (!active.value) toast(refusal.text, 'error', 7000)
  else if (side < 0) viewRefusal.value = refusal
  else ownerRefusal.value = { side, place: r.location, ...refusal }
}

/** undoes the drop of `r`, now at `at`: it goes back to its cell or its slot, whatever the warnings: it was there */
async function undo(r: Dragged, at: ItemSpot) {
  clearResult()
  const { ownerId: owner, location: place, x, y } = r
  const worn = ['equipped', 'mercenary'].includes(place)
  try {
    await moveTo({ owner, place, ...(worn ? { slot: x } : { cell: { x, y } }) }, await currentId(r.id, at), at)
    changed()
    toast(t('itemMove.undone', { name: r.name }))
  } catch (e) {
    const message = originTaken(e as ApiError, r) ? t('itemMove.originTaken') : undefined
    refused(e, r.name, (refusal) => showUndoRefusal(r, refusal), message)
  }
}

/** the item is a hidden one of a shared stash: it can leave it, not go back. Its save says so: the buffer does not */
async function isHiddenInStash(r: Dragged): Promise<boolean> {
  if (!stashes.value.some(({ id }) => id === r.ownerId)) return false
  const { hiddenItems } = await api.stash(r.ownerId)
  return hiddenItems.some(({ id }) => id === r.id)
}

/** drop on the owner of the side `side`; once moved, the item can be put back for a moment */
async function drop(side: number, dest: MoveDestination) {
  const r = take()
  // drop that does not come from an item dragged here (a file, a text), or on its own place: nothing at all, the
  // message of the previous drop stays
  if (!r || isHere(r, dest)) return
  clearResult()
  withdrawUndo()
  const { place } = dest
  let moved = false
  // it can still be drawn under the pointer until the move ends: dropped on a cell next to its own
  justMoved([{ from: r }])
  try {
    const [preview, oneWay] = await Promise.all([api.previewItemMove(r.id, dest), isHiddenInStash(r)])
    if (preview.warnings.length > 0) {
      const text = t('moveView.notMoved', { name: r.name })
      ownerRefusal.value = { side, place, text, warnings: preview.warnings.map((w) => w.message) }
      return
    }
    const arrival = await moveTo(dest, r.id, r)
    moved = true
    try {
      // removed from the buffer before everything is read again: otherwise the reading would report it gone
      if (r.reference) await takeOutOfBuffer(r.reference)
    } finally {
      // moved even when the removal from the buffer fails (its refusal is then shown)
      changed()
      const done = t('itemMove.doneOne', { name: r.name, owner: ownerName(dest.owner) })
      if (oneWay) toast(done)
      else offerUndo(done, () => void undo(r, arrival))
    }
  } catch (e) {
    refused(e, r.name, (refusal) => {
      if (moved) viewRefusal.value = refusal
      else ownerRefusal.value = { side, place, ...refusal }
    })
  } finally {
    if (!moved) justMoved([])
  }
}

/** drop on the panel of the buffer: the item dragged from a panel enters it, an item of the buffer stays there */
async function putDragged() {
  const r = take()
  clearResult()
  if (!r || r.reference) return
  const text = await putInBuffer(r)
  if (text) viewRefusal.value = { text, warnings: [] }
  // it stays at its place in its save
  else justMoved([{ to: r }])
}
</script>

<template>
  <div ref="root" class="move-view" :class="{ dragging: dragged !== null }" @dragend="dragged = null">
    <p v-if="loadError" class="load-error error-text">{{ loadError }}</p>
    <!-- the mode shown has no save: no owner to choose, the windows of the owners stay empty -->
    <p v-if="noSaveInMode" class="no-save muted">{{ noSaveInMode }}</p>
    <RefusedDrop v-if="viewRefusal" :refusal="viewRefusal" @close="clearResult" />
    <div ref="windows" class="transfer">
      <template v-for="(side, i) in SIDES" :key="side">
        <!-- between the two owners -->
        <BufferPanel
          v-if="i === 1"
          :characters="characters"
          :stashes="stashes"
          :shown-id="shownId"
          @drag="fromBuffer"
          @drop="putDragged"
          @hover="hover({ reference: $event.reference })"
        />
        <OwnerPanel
          :owner="owners[i]"
          :characters="characters"
          :stashes="stashes"
          :refusal="ownerRefusal?.side === i ? ownerRefusal : undefined"
          :shown-id="shownId"
          :space-help="i === helpSide"
          @update:owner="choose(i, $event)"
          @drag="fromOwner"
          @hover="hover({ side: i, record: $event })"
          @items="ownerItems[i] = $event"
          @drop="drop(i, $event)"
          @close-refusal="clearResult"
          @moved="followTiles"
        />
      </template>
    </div>
    <FavouritesPanel :shown-id="shownId" @hover="hover({ favourite: $event.id })" />
    <div v-if="active" class="item-cards">
      <ItemCardColumn
        v-for="card in cards"
        :key="card.item.key"
        class="item-card in-view"
        :item="card.item.item"
        :item-id="card.item.id"
        :place="card.item.place"
        :copies="false"
        floating
        v-bind="bindCard(card)"
      />
    </div>
  </div>
</template>

<style scoped>
/* the tab fills the height of the window: the content of each window scrolls. It never scrolls
   as a whole: a floating card stays inside it (.in-view of style.css) */
.move-view {
  position: relative;
  container: move-view / size;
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
/* floating cards, above the frames of the windows: an empty box in the corner of the tab. The place and the order of
   each card are computed (floatingCards.ts) */
.item-cards {
  position: absolute;
  z-index: 5;
  top: 0;
  left: 0;
}
.item-card {
  position: absolute;
  width: 300px;
}
.item-card:focus {
  outline: none;
}
@container move-view (width <= 1300px) {
  .transfer {
    grid-template-columns: minmax(0, 1fr) 212px minmax(0, 1fr);
  }
  .item-card {
    width: 268px;
  }
}
/* while an item is dragged, the tiles let the drop through to the cells and the slots under them */
.move-view.dragging :deep(.tile) {
  pointer-events: none;
}
</style>
