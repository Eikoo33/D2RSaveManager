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
} from '../api'
import { bufferPlace, type ItemPlace } from '../bufferPlace'
import { alertDialog } from '../dialogs'
import { favourites } from '../favourites'
import { useFloatingCards } from '../floatingCards'
import { noSaveInMode } from '../gameMode'
import { t } from '../i18n'
import { isOwnSpot, itemDrag } from '../itemDrag'
import { moveBuffer, putInBuffer, takeOutOfBuffer } from '../moveBuffer'
import { ownerLabel } from '../ownerLabel'
import { rereadItem } from '../rereadItem'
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
 * removed from the buffer. The panel of the favourites puts a list in the buffer. The hovering of an item opens its
 * floating card (`floatingCards.ts`): an item of the buffer, of a grid, or the first copy of a favourite. The next
 * item replaces it, unless it is pinned. The owner chosen on each side is remembered per game mode
 * (`shownOwners.ts`): both come back at the next opening of the application, and at each change of the mode shown.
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
/** where the item of a card was hovered: in the window of a side, in the buffer, or in the favourites (its game id) */
type Source = { side: number; record: ItemRecord } | { reference: string } | { favourite: string }
/** item of a card: its API id, its description, the owner and the place that the band names */
interface Described {
  id: string
  item: DescribedItem
  place: ItemPlace
  source: Source
  /** number of its card: another reading can give its id to another item */
  key: number
}
/** the item of this source, as it is now; undefined when it is no longer there */
function describe(source: Source, key: number): Described | undefined {
  if ('reference' in source) {
    const e = moveBuffer.entries.find((e) => e.reference === source.reference)
    return e && { id: e.itemId, item: e.item, place: bufferPlace(e, characters.value, stashes.value), source, key }
  }
  if ('side' in source) {
    const record = rereadItem(source.record, ownerItems.value[source.side])
    return record && { id: record.id, item: record.item, place: record, source: { ...source, record }, key }
  }
  const r = favourites.lists.flatMap((l) => l.entries).find((e) => e.id === source.favourite)?.copies[0]
  return r && { id: r.id, item: r.item, place: r, source, key }
}

const root = ref<HTMLElement | null>(null)
/** window that shows the item of a source */
function windowOf(source: Source): Element {
  if ('side' in source) return root.value!.querySelectorAll('.owner-panel')[source.side]
  return root.value!.querySelector('reference' in source ? '.buffer-panel' : '.favourites-panel')!
}
/** tile that has opened the card of this item, in the window where it was hovered; none in a closed tab of a stash */
function tileOf(id: string): HTMLElement | undefined {
  const { source } = cards.value.find((c) => c.item.id === id)!.item
  const tiles = windowOf(source).querySelectorAll<HTMLElement>('[data-item-id]')
  return [...tiles].find((tile) => tile.dataset.itemId === id && tile.checkVisibility())
}
/** floating cards of the hovered items: beside their grid or their doll, or beside their tile */
const {
  cards,
  front,
  open: openCard,
  closeUnpinned,
  refresh: refreshCards,
  follow: followTiles,
  bind: bindCard,
} = useFloatingCards<Described>({
  origin: () => root.value!,
  bar: () => root.value!,
  opener: tileOf,
  anchor: (tile) => tile?.closest('.grid, .entry') ?? root.value!,
  keep: '.tile, .entry',
})
let lastKey = 0
/** hovering of a tile: opens its card, or brings it to the front, without the focus; nothing during a drag */
function hover(source: Source) {
  if (itemDrag.item) return
  const item = describe(source, ++lastKey)!
  const already = cards.value.find((c) => c.item.id === item.id)
  if (already) bindCard(already).onMousedown()
  else openCard(item)
}
// the owners, the buffer or the favourites have been read again: each card shows its item as it is now, and closes when
// the item is gone (other owner, out of the buffer, favourite without a copy)
watch(
  () => [ownerItems.value.flat(), moveBuffer.entries, favourites.lists, characters.value, stashes.value],
  () => refreshCards(({ source, key }) => describe(source, key)),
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
    if (mode !== formerMode) owners.value = ['', '']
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
  <div ref="root" class="move-view" :class="{ dragging: dragged !== null }" @dragend="dragged = null">
    <p v-if="loadError" class="load-error error-text">{{ loadError }}</p>
    <!-- the mode shown has no save: no owner to choose, the windows of the owners stay empty -->
    <p v-if="noSaveInMode" class="no-save muted">{{ noSaveInMode }}</p>
    <RefusedDrop v-if="bufferRefusal" :refusal="bufferRefusal" @close="clearResult" />
    <div ref="windows" class="transfer">
      <template v-for="(side, i) in SIDES" :key="side">
        <!-- between the two owners -->
        <BufferPanel
          v-if="i === 1"
          :characters="characters"
          :stashes="stashes"
          :shown-id="front?.item.id"
          @drag="fromBuffer"
          @drop="putDragged"
          @hover="hover({ reference: $event.reference })"
        />
        <OwnerPanel
          :owner="owners[i]"
          :characters="characters"
          :stashes="stashes"
          :refusal="ownerRefusal?.side === i ? ownerRefusal : undefined"
          :shown-id="front?.item.id"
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
    <FavouritesPanel :shown-id="front?.item.id" @hover="hover({ favourite: $event.id })" />
    <div v-if="active" class="item-cards">
      <ItemCardColumn
        v-for="card in cards"
        :key="card.item.key"
        class="item-card"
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
