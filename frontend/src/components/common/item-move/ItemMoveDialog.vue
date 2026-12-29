<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import {
  api,
  type ApiError,
  type CharacterInfo,
  type ItemRecord,
  type MoveDestination,
  type MovePreview,
  type MoveSeriesItem,
  type OccupiedCells,
  type StashInfo,
} from '../../../api'
import { alertDialog } from '../../../dialogs'
import { DOLL_COLS, DOLL_ROWS, MERC_COLS, MERC_ROWS, MERC_SLOTS, SLOTS } from '../../../dollSlots'
import { justMoved } from '../../../hoverCards'
import { t } from '../../../i18n'
import { ownerLabel, recordOwner } from '../../../ownerLabel'
import { isOwnSpot } from '../../../itemDrag'
import { unservedCells } from '../../../hiddenItems'
import { withdrawUndo } from '../../../moveUndo'
import { unpick } from '../../../selection'
import { changed, isMule, toast } from '../../../store'
import { hasSecondWeaponSet } from '../../../weaponSets'
import EquipmentDoll from '../item-layout/EquipmentDoll.vue'
import ItemGrid from '../item-layout/ItemGrid.vue'
import ItemTile from './ItemTile.vue'
import PopWindow from '../PopWindow.vue'

/**
 * Window "Move to…" of the chosen items: owner (character or shared stash), then place (a grid, the equipment, the one
 * of the mercenary or a tab). The preview of the series (a single call) places each item after the previous ones, on
 * the first free cell or in the first free slot that accepts it (chosen by the server); the chosen place is drawn (grid
 * or doll) with its items and the arriving items, outlined in the colour of the buffer, which can be dragged to another
 * cell or another slot. The items of the series are shown as tiles, all included at first; a click excludes a tile or
 * includes it again, and the preview is asked again for the included items only (an excluded item is not moved and
 * stays ticked). Only the warnings and the refusals are written, under the tile, greyed, of their item, which is not
 * moved. As soon as one included item can be moved, the move is available: a warning then names those that will go and
 * refers to the greyed tiles for the others. The movable items go one by one, in the order of placement, each to the
 * place of its preview, and the first refusal stops the series. An item already in the place can also be dragged to
 * another cell or another slot: it is a rearrangement, asked and done before the series, in the order of the drops.
 */
const props = defineProps<{
  items: ItemRecord[]
  /** owner chosen at the opening, by its API id; the place is left to choose */
  owner?: string
}>()
const emit = defineEmits<{ close: [] }>()

/** size of the grids of the character; a tab of a shared stash is 10 × 10 */
const GRID_SIZES: Record<string, [number, number]> = { inventory: [10, 4], stash: [10, 10], cube: [3, 4] }
/** size of a cell of the preview, in px (the largest one of the grids of the Transfer tab) */
const CELL_PX = 34

interface PlaceOption {
  value: string
  label: string
}

const characters = ref<CharacterInfo[]>([])
const stashes = ref<StashInfo[]>([])
const owner = ref(props.owner ?? '')
const place = ref('')
/** previews accepted (arrival place, warnings) and refused (reason, written under the tile), by item id */
const previews = ref(new Map<string, MovePreview>())
const refusals = ref(new Map<string, string>())
const running = ref(false)
/** message of the series stopped by a refusal */
const stopped = ref<string | null>(null)
/** the owners could not be read: no destination is offered */
const loadError = ref<string | null>(null)
/** items (hidden items included) and hidden cells of the chosen owner, or the error of their reading */
const ownerItems = ref<ItemRecord[]>([])
const ownerHidden = ref<OccupiedCells[]>([])
/** weapon set in hand of the chosen character at its last save: 1 or 2 */
const ownerSetInHand = ref(1)
const layoutError = ref<string | null>(null)
/** cell or slot chosen by dragging, by item id; forgotten when the destination changes */
const chosen = ref(new Map<string, Omit<MoveSeriesItem, 'itemId'>>())
/**
 * rearrangements: items already in the place dragged elsewhere, with their chosen cell or slot, in the order of the
 * drops (an item dropped again goes last); forgotten when the place changes
 */
const rearranged = ref(new Map<string, { item: ItemRecord; at: Omit<MoveSeriesItem, 'itemId'> }>())
/** arrival places of the rearrangements accepted without a warning, by item id */
const moved = ref(new Map<string, MovePreview>())
/** rearrangements cancelled by the server (refusal or warning), written above the preview */
const rearrangeErrors = ref<string[]>([])
/** item held in the preview, at the place where it is drawn */
const dragged = ref<ItemRecord | null>(null)
/** ids of the items excluded from the series: neither in the preview nor moved */
const excluded = ref(new Set<string>())
/** included items, in the order of the selection */
const included = computed(() => props.items.filter((r) => !excluded.value.has(r.id)))

onMounted(async () => {
  try {
    ;[characters.value, stashes.value] = await Promise.all([api.characters(), api.stashes()])
  } catch (e) {
    loadError.value = (e as Error).message
  }
})

const title = computed(() =>
  props.items.length === 1
    ? t('itemMove.titleOne', { name: props.items[0].item.name })
    : t('itemMove.title', { n: props.items.length }),
)

/** characters of the list of owners, the active ones then the mules, each in the order received */
const activeCharacters = computed(() => characters.value.filter((c) => !isMule(c.name)))
const mules = computed(() => characters.value.filter((c) => isMule(c.name)))
const character = computed(() => characters.value.find((c) => c.id === owner.value))
const stash = computed(() => stashes.value.find((s) => s.id === owner.value))

/**
 * places of the character: its grids (the cube if it has one, except for a mule), its equipment (except for a mule) and
 * the one of its mercenary if it has one, without a slot (the server puts each item in the first free slot that accepts
 * it);
 * or normal tabs of the shared stash
 */
const places = computed<PlaceOption[]>(() => {
  const c = character.value
  if (c) {
    const mule = isMule(c.name)
    return [
      { value: 'inventory', label: t('group.inventory') },
      { value: 'stash', label: t('group.stash') },
      ...(c.hasCube && !mule ? [{ value: 'cube', label: t('group.cube') }] : []),
      ...(mule ? [] : [{ value: 'equipped', label: t('group.equipped') }]),
      ...(c.hasMercenary ? [{ value: 'mercenary', label: t('group.mercenary') }] : []),
    ]
  }
  return Array.from({ length: stash.value?.normalTabs ?? 0 }, (_, i) => ({
    value: `stash-tab-${i + 1}`,
    label: t('stash.tabN', { n: i + 1 }),
  }))
})
/** chosen destination, without cell nor slot: those of each item come from its preview or from the dragging */
const destination = (): MoveDestination => ({ owner: owner.value, place: place.value })

const isGameRunning = (e: unknown) => (e as ApiError).code === 'GAME_RUNNING'
const warnGameRunning = () => alertDialog(t('move.gameTitle'), t('itemMove.gameText'))
/** refusal that names the item: "Shako: <reason of the backend>" */
const refusal = (r: ItemRecord, e: unknown) =>
  t('itemMove.refused', { name: r.item.name, message: (e as Error).message })

watch(owner, () => {
  place.value = ''
})

/** reads the items of the chosen owner, to draw the place */
async function readOwner() {
  try {
    const res = character.value
      ? await api.character(character.value.folder, character.value.name)
      : { ...(await api.stash(owner.value)), weaponSetInHand: 1 }
    ownerSetInHand.value = res.weaponSetInHand
    ownerItems.value = [...res.items, ...res.hiddenItems]
    ownerHidden.value = unservedCells(res.hiddenCells, res.hiddenItems)
  } catch (e) {
    layoutError.value = (e as Error).message
  }
}

/**
 * placement key of an item: its place is chosen, otherwise its height and its area (the largest first), otherwise it
 * has no size
 */
function placingKey(r: ItemRecord): number[] {
  const { invWidth: w, invHeight: h } = r.item
  if (chosen.value.has(r.id)) return [0, 0, 0]
  return w && h ? [1, -h, -w * h] : [2, 0, 0]
}

/**
 * order of placement of the series, the one of the preview and of the move (the server puts each item without a chosen
 * place on the first free cell): the chosen places, then the largest, then the items without a size; when equal, the
 * order of the series (stable sort)
 */
function inPlacingOrder(items: ItemRecord[]): ItemRecord[] {
  return [...items].sort((a, b) => {
    const [ka, kb] = [placingKey(a), placingKey(b)]
    return ka[0] - kb[0] || ka[1] - kb[1] || ka[2] - kb[2]
  })
}

/**
 * preview of the rearrangements, in the order of the drops, then of the series of included items, in the order of
 * placement, with the places chosen by dragging; an error of the request refuses each item of the series. A
 * rearrangement refused or warned about is cancelled, its message written, and the preview asked again without it.
 * Without an item to ask for, nothing is asked (the server refuses an empty series): nothing arrives.
 */
async function previewSeries(): Promise<void> {
  const settled = [...rearranged.value.values()]
  const series = inPlacingOrder(included.value)
  const accepted = new Map<string, MovePreview>()
  const refused = new Map<string, string>()
  const placed = new Map<string, MovePreview>()
  if (settled.length + series.length > 0) {
    try {
      const res = await api.previewItemMoveSeries(destination(), [
        ...settled.map(({ item, at }) => ({ itemId: item.id, ...at })),
        ...series.map((r) => ({ itemId: r.id, ...chosen.value.get(r.id) })),
      ])
      let cancelled = false
      settled.forEach(({ item }, i) => {
        const { preview, error } = res.items[i]
        if (preview?.warnings.length === 0) placed.set(item.id, preview)
        else {
          const message = error?.message ?? preview!.warnings.map((w) => w.message).join(', ')
          rearrangeErrors.value.push(t('itemMove.refused', { name: item.item.name, message }))
          rearranged.value.delete(item.id)
          cancelled = true
        }
      })
      if (cancelled) return previewSeries()
      res.items.slice(settled.length).forEach((e, i) => {
        if (e.preview) accepted.set(series[i].id, e.preview)
        else refused.set(series[i].id, e.error!.message)
      })
    } catch (e) {
      if (isGameRunning(e)) void warnGameRunning()
      else for (const r of series) refused.set(r.id, (e as Error).message)
    }
  }
  previews.value = accepted
  refusals.value = refused
  moved.value = placed
}

watch(place, async () => {
  previews.value = new Map()
  refusals.value = new Map()
  stopped.value = null
  chosen.value = new Map()
  rearranged.value = new Map()
  moved.value = new Map()
  rearrangeErrors.value = []
  ownerItems.value = []
  ownerHidden.value = []
  layoutError.value = null
  if (place.value === '') return
  await Promise.all([readOwner(), previewSeries()])
})

/**
 * includes or excludes the item (which then loses its chosen place), then asks for the preview of the series again; an
 * item included again is no longer a rearrangement: it arrives with the series
 */
async function toggle(r: ItemRecord) {
  if (excluded.value.delete(r.id)) rearranged.value.delete(r.id)
  else {
    excluded.value.add(r.id)
    chosen.value.delete(r.id)
  }
  if (place.value !== '') await previewSeries()
}

/** movable items: preview accepted without a warning, in the order of the series */
const movable = computed(() => props.items.filter((r) => previews.value.get(r.id)?.warnings.length === 0))
const canMove = computed(() => !running.value && stopped.value === null && movable.value.length > 0)
/** tooltip of "Move": what it does, or why it is disabled */
const moveHint = computed(() =>
  running.value
    ? t('itemMove.submitRunning')
    : stopped.value !== null
      ? t('itemMove.submitStopped')
      : movable.value.length === 0
        ? t('itemMove.submitNoRoom')
        : t('itemMove.submitHint'),
)
/** only a part of the series will be moved: the warning names the items that will go */
const partial = computed(() => movable.value.length > 0 && movable.value.length < included.value.length)
const partialMoved = computed(() =>
  t('itemMove.partialMoved', {
    n: movable.value.length,
    total: included.value.length,
    names: movable.value.map((r) => r.item.name).join(', '),
  }),
)

const isDoll = computed(() => place.value === 'equipped' || place.value === 'mercenary')
const doll = computed(() =>
  place.value === 'mercenary'
    ? { slots: MERC_SLOTS, cols: MERC_COLS, rows: MERC_ROWS }
    : { slots: SLOTS, cols: DOLL_COLS, rows: DOLL_ROWS },
)
const gridSize = computed(() => GRID_SIZES[place.value] ?? [10, 10])
const layoutCols = computed(() => (isDoll.value ? doll.value.cols : gridSize.value[0]))
/** arriving items, each at the place of its preview */
const arriving = computed(() =>
  props.items.flatMap((r) => {
    const p = previews.value.get(r.id)
    return p ? [{ ...r, location: p.location, x: p.x, y: p.y }] : []
  }),
)
/** items already in this place (the included items are only drawn there at their arrival), at their original place */
const settledItems = computed(() =>
  ownerItems.value.filter((r) => r.location === place.value && !included.value.some((p) => p.id === r.id)),
)
/** items already in this place, the rearranged ones at their new place, then the arriving ones */
const layoutItems = computed(() => [
  ...settledItems.value.map((r) => {
    const p = moved.value.get(r.id)
    return p ? { ...r, x: p.x, y: p.y } : r
  }),
  ...arriving.value,
])
/**
 * weapon set shown (0 = I, 1 = II): the one of the hand where an item arrives (4 and 5: I; 11 and 12: II), the set II
 * if items arrive in both; otherwise the one in hand at the last save, or the set I when the set II is empty
 */
const weaponSet = computed(() => {
  const slots = arriving.value.map((r) => r.x)
  if (slots.some((x) => x > 10)) return 1
  if (slots.some((x) => x === 4 || x === 5)) return 0
  return hasSecondWeaponSet(ownerItems.value) ? ownerSetInHand.value - 1 : 0
})
const arrivingIds = computed(() => arriving.value.map((r) => r.id))
const hiddenHere = computed(() => ownerHidden.value.filter((c) => c.location === place.value))

/** item held in the preview: an arriving one, or an item already in the place */
function drag(r: ItemRecord) {
  dragged.value = r
}
/**
 * drop of the held item, nothing on the place where it is drawn: an arriving item takes its chosen place there; an item
 * already in the place becomes a rearrangement, the last one, cancelled if it is dropped back on its original place.
 * The preview is asked again.
 */
async function drop(choice: Omit<MoveSeriesItem, 'itemId'>) {
  const r = dragged.value
  dragged.value = null
  if (r === null || isOwnSpot(choice, r)) return
  if (arrivingIds.value.includes(r.id)) chosen.value.set(r.id, choice)
  else {
    const origin = settledItems.value.find((o) => o.id === r.id)!
    rearranged.value.delete(r.id)
    if (!isOwnSpot(choice, origin)) rearranged.value.set(r.id, { item: origin, at: choice })
  }
  rearrangeErrors.value = []
  await previewSeries()
}

/** destination of an item: the cell (grid) or the slot (doll) of its preview */
function arrivalOf(p: MovePreview): MoveDestination {
  const { owner, place } = destination()
  return isDoll.value ? { owner, place, slot: p.x } : { owner, place, cell: { x: p.x, y: p.y } }
}

/** current items of the owner of the chosen item, hidden items included */
async function itemsOfOwner(picked: ItemRecord): Promise<ItemRecord[]> {
  const res =
    picked.ownerType === 'stash'
      ? await api.stash(picked.ownerId)
      : await api.character(picked.folder, picked.ownerName)
  return [...res.items, ...res.hiddenItems]
}

/**
 * The chosen item as it is now at its owner: the ids are sequence numbers, which a previous move may have shifted. It
 * is found again by its fingerprint; among identical items, those that the series has just put at this owner are set
 * aside (`done`: arrival places).
 */
async function current(picked: ItemRecord, done: MovePreview[]): Promise<ItemRecord> {
  const items = await itemsOfOwner(picked)
  const justMoved = (r: ItemRecord) =>
    r.ownerId === owner.value && done.some((p) => p.location === r.location && p.x === r.x && p.y === r.y)
  const found = items.find((r) => r.contentHash === picked.contentHash && !justMoved(r))
  if (!found) throw new Error(t('itemMove.notFound', { owner: picked.ownerName }))
  return found
}

/**
 * runs the rearrangements, in the order of the drops, then the movable items of the series, in the order of placement,
 * each to the place of its preview; the first refusal stops everything. Only the arriving items leave the selection and
 * are counted by the toast.
 */
async function move() {
  running.value = true
  // the drop made before is no longer the last move
  withdrawUndo()
  const done: MovePreview[] = []
  const series = inPlacingOrder(movable.value)
  const steps = [
    ...[...moved.value].map(([id, at]) => ({ picked: rearranged.value.get(id)!.item, at, arrives: false })),
    ...series.map((picked) => ({ picked, at: previews.value.get(picked.id)!, arrives: true })),
  ]
  for (const { picked, at, arrives } of steps) {
    try {
      const r = done.length === 0 ? picked : await current(picked, done)
      done.push(await api.moveItem(r.id, r.contentHash, arrivalOf(at)))
      if (arrives) unpick(picked.id)
    } catch (e) {
      if (isGameRunning(e)) void warnGameRunning()
      else stopped.value = t('itemMove.stopped', { refusal: refusal(picked, e) })
      break
    }
  }
  running.value = false
  if (done.length > 0) {
    justMoved(done.map((p) => ({ to: { ...p, ownerId: owner.value } })))
    changed()
  }
  if (done.length === steps.length) {
    const to = (character.value ?? stash.value)!.name
    const total = included.value.length
    const n = series.length
    toast(
      n < total
        ? t('itemMove.donePartial', { n, total, owner: to })
        : n === 1
          ? t('itemMove.doneOne', { name: series[0].item.name, owner: to })
          : t('itemMove.done', { n, owner: to }),
    )
    emit('close')
  }
}
</script>

<template>
  <PopWindow :title="title" :width="560" @close="emit('close')">
    <ul class="series">
      <li
        v-for="r in items"
        :key="r.id"
        class="member"
        :class="{ excluded: excluded.has(r.id), blocked: refusals.has(r.id) || previews.get(r.id)?.warnings.length }"
      >
        <label class="item-frame">
          <input type="checkbox" :checked="!excluded.has(r.id)" @change="toggle(r)" />
          <ItemTile :item="r.item" :owner="recordOwner(r)" :place="r.locationLabel" />
        </label>
        <p v-if="refusals.has(r.id)" class="reason refused error-text">{{ refusals.get(r.id) }}</p>
        <ul v-else-if="previews.get(r.id)?.warnings.length" class="reason warnings">
          <li v-for="(w, i) in previews.get(r.id)!.warnings" :key="i">{{ w.message }}</li>
        </ul>
      </li>
    </ul>
    <p v-if="loadError" class="load-error error-text">{{ loadError }}</p>
    <div class="destination">
      <select v-model="owner" class="owner">
        <option value="">{{ t('itemMove.chooseOwner') }}</option>
        <optgroup v-if="activeCharacters.length" :label="t('activeCharacters')">
          <option v-for="c in activeCharacters" :key="c.id" :value="c.id">{{ ownerLabel(c) }}</option>
        </optgroup>
        <optgroup v-if="mules.length" :label="t('chars.mules')">
          <option v-for="c in mules" :key="c.id" :value="c.id">{{ ownerLabel(c) }}</option>
        </optgroup>
        <optgroup v-if="stashes.length" :label="t('itemMove.stashes')">
          <option v-for="s in stashes" :key="s.id" :value="s.id">{{ s.name }}</option>
        </optgroup>
      </select>
      <select v-model="place" class="place" :disabled="owner === ''">
        <option value="">{{ t('itemMove.choosePlace') }}</option>
        <option v-for="o in places" :key="o.value" :value="o.value">{{ o.label }}</option>
      </select>
    </div>
    <p v-for="(m, i) in rearrangeErrors" :key="i" class="rearrange-error error-text">{{ m }}</p>
    <p v-if="layoutError" class="layout-error error-text">{{ layoutError }}</p>
    <div
      v-else-if="place !== ''"
      class="preview-layout"
      :class="{ dragging: dragged !== null }"
      :style="{ width: `${layoutCols * CELL_PX}px` }"
      @dragend="dragged = null"
    >
      <EquipmentDoll
        v-if="isDoll"
        :items="layoutItems"
        :slots="doll.slots"
        :cols="doll.cols"
        :rows="doll.rows"
        :weapon-set="weaponSet"
        :arriving="arrivingIds"
        movable
        @drag="drag"
        @drop="drop({ slot: $event })"
      />
      <ItemGrid
        v-else
        :items="layoutItems"
        :cols="gridSize[0]"
        :rows="gridSize[1]"
        :hidden="hiddenHere"
        :arriving="arrivingIds"
        movable
        @drag="drag"
        @drop="drop({ cell: $event })"
      />
    </div>
    <p v-if="rearranged.size > 0" class="rearrange-note muted">{{ t('itemMove.rearrangeNote') }}</p>
    <div v-if="partial" class="partial">
      <p>{{ partialMoved }}</p>
      <p>{{ t('itemMove.partialNotMoved') }}</p>
    </div>
    <p v-if="stopped" class="stopped error-text">{{ stopped }}</p>
    <template #foot>
      <button type="button" :title="t('itemMove.cancelHint')" @click="emit('close')">{{ t('cancel') }}</button>
      <button type="button" class="primary" :disabled="!canMove" :title="moveHint" @click="move">
        {{ t('itemMove.submit') }}
      </button>
    </template>
  </PopWindow>
</template>

<style scoped>
p {
  margin: 0;
}
.destination {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.destination select {
  flex: 1 1 200px;
}
/* tiles of the items of the series, like those of the buffer: the same columns, that fill the width */
.series {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(var(--tile-width), 1fr));
  gap: var(--tile-gap);
  align-items: start;
}
.member {
  display: flex;
  flex-direction: column;
  gap: 3px;
}
/* the whole tile includes or excludes the item (its checkbox); included: dimmed gold border. Its look is the one of a
   tile of the buffer (.item-frame of style.css) */
.member label {
  min-height: var(--tile-height);
  border-color: var(--gold-dim);
  cursor: pointer;
}
.member input {
  flex: none;
  margin: 0;
  accent-color: var(--gold);
}
/* excluded: neutral dashed border, dimmed tile */
.member.excluded label {
  border: 1px dashed var(--border);
  opacity: 0.45;
}
/* refused or warned about: image and text greyed; the reason, under it, keeps its colour */
.member.blocked .item-tile {
  filter: grayscale(1);
  opacity: 0.6;
}
.reason {
  margin: 0;
  padding: 0 6px;
  font-size: 12px;
}
.preview-layout {
  max-width: 100%;
  align-self: center;
}
/* during the dragging, the tiles let the pointer through: the drop reaches the cells and the slots */
.preview-layout.dragging :deep(.tile) {
  pointer-events: none;
}
/* warning of the partial move: yellow of the warnings, line on the left; the reasons are under the tiles */
.partial {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding-left: 10px;
  border-left: 3px solid var(--warn);
  color: var(--warn);
}
.warnings {
  padding-left: 24px;
  color: var(--warn);
}
</style>
