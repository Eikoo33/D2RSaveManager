<script setup lang="ts">
import { computed, onActivated, onDeactivated, ref, watch } from 'vue'
import type { FavouriteItem, FavouriteList } from '../../../api'
import { confirmDialog } from '../../../dialogs'
import {
  type BufferOutcome,
  favouritesToBuffer,
  outcomeParts,
  putBackInList,
  removeFromList,
} from '../../../favourites'
import { t, tCount } from '../../../i18n'
import { bufferEntryOf } from '../../../moveBuffer'
import { locationLabel, notFoundText, recordOwner } from '../../../ownerLabel'
import { keepRefusal } from '../../../refusal'
import { qualityClass, toast, toastError } from '../../../store'
import BufferToggle from '../../common/item-list/BufferToggle.vue'
import DuplicateMark from '../../common/item-list/DuplicateMark.vue'
import GrowingRows from '../../common/item-list/GrowingRows.vue'
import ItemTypeIcon from '../../common/item-list/ItemTypeIcon.vue'
import OwnerLink from '../../common/owner/OwnerLink.vue'

/**
 * Window of the chosen list of the Favourites sub-tab: its name, its numbers of items, then its items (image and name
 * of their snapshot, copies found at the last scan), drawn little by little, each with a ✕ that removes it from the
 * list. Another list starts from its top. An item not found has its image dimmed; its row gives the last place where it
 * was seen, why it may be missing, and the button "Remove from the list". The owner of a copy is a link that opens its
 * sheet on the item. An item with several copies says that the first one goes to the buffer: it is the one that the
 * buffer button of the row puts there; "In the buffer" is written on the place of the copy that is in it (the parent
 * follows the buffer). The items scroll alone; "Put in the buffer" stays in the foot, with what it does or why it is
 * disabled; its result is written above the foot. The row of an item found carries the id of its first copy (`data-
 * item-id`). The hovering of each row is signalled, for the card of its item.
 */
const props = defineProps<{
  /** none when there is no list to show: the window stays, and says so */
  list?: FavouriteList
  /** API id of an item: the favourite that has this copy is highlighted */
  askedId?: string
  /** API id of the item whose card was shown last: the row of the favourite that has this copy is marked */
  shownId?: string
}>()
/** refusal of the last action on the items, shown above them; kept by the parent, which clears it for another list */
const refusal = defineModel<string | null>('refusal', { default: null })
const emit = defineEmits<{
  /** item hovered, found or not */
  hover: [entry: FavouriteItem]
  /** the Move sub-tab is asked, where the buffer is */
  openMove: []
}>()

/** number of the lists opened: another list starts from its top. A renamed one, with the same items, keeps its place */
const opening = ref(0)
const itemIds = (list?: FavouriteList) => list?.entries.map(({ id }) => id).join()
watch(
  () => props.list,
  (list, former) => {
    if (list?.name !== former?.name && itemIds(list) !== itemIds(former)) opening.value++
  },
)

const holds = (e: FavouriteItem, id?: string) => e.copies.some((c) => c.id === id)

/** number of items of the open list that have a copy in the saves */
const found = computed(() => props.list!.entries.filter((e) => e.copies.length > 0).length)
const missing = computed(() => props.list!.entries.length - found.value)

/**
 * removes an item from the list, then offers for a moment to undo it. Nothing could put an item not found back in the
 * list: its removal is asked first, and not undone
 */
async function removeEntry(e: FavouriteItem) {
  const { name, entries } = props.list!
  const position = entries.indexOf(e)
  if (e.copies.length === 0) {
    const sure = await confirmDialog(
      t('favourites.removeLostTitle'),
      t('favourites.removeLostText'),
      t('favourites.remove'),
      true,
    )
    if (!sure) return
  }
  const removed = await keepRefusal(refusal, () => removeFromList(name, e.id))
  if (!removed || e.copies.length === 0) return
  toast(t('favourites.removed', { item: e.name, list: name }), 'ok', 4500, {
    label: t('favourites.undo'),
    run: () => void putBack(name, e.copies[0].id, position),
  })
}

/** the sub-tab is shown, not another one */
const active = ref(true)
onActivated(() => (active.value = true))
onDeactivated(() => (active.value = false))
/** a refusal is written above the items of the list, or is an error toast when this list is no longer on the screen */
async function putBack(name: string, itemId: string, position: number) {
  try {
    await putBackInList(name, itemId, position)
  } catch (error) {
    if (active.value && props.list?.name === name) refusal.value = (error as Error).message
    else toastError(error)
  }
}

/**
 * puts the items found of the list into the buffer (the list does not change; offered as soon as an item is found, as
 * in the favourites panel); what became of them is written above the foot, a refusal above the items
 */
async function toBuffer() {
  const { name } = props.list!
  outcome.value = null
  await keepRefusal(refusal, async () => {
    const result = await favouritesToBuffer(name)
    if (props.list?.name === name) outcome.value = result
  })
}
/** result of the last sending to the buffer, until ✕, the next sending, or the opening of another list */
const outcome = ref<BufferOutcome | null>(null)
watch(
  () => props.list?.name,
  () => (outcome.value = null),
)
</script>

<template>
  <section class="entries-column window">
    <h2 class="window-title">{{ list ? list.name : t('favourites.panelList') }}</h2>
    <p v-if="refusal" class="refused error-text">{{ refusal }}</p>
    <div :key="opening" class="window-body">
      <p v-if="!list" class="none-open muted">{{ t('favourites.noneOpen') }}</p>
      <p v-else-if="list.entries.length === 0" class="list-empty muted">{{ t('favourites.listEmpty') }}</p>
      <template v-else>
        <p class="summary">
          <strong>{{ tCount('count.items', list.entries.length, { n: list.entries.length }) }}</strong> ·
          {{ tCount('favourites.foundCount', found, { n: found }) }} ·
          <template v-if="missing > 0">
            <span class="not-found">{{ tCount('favourites.notFoundCount', missing, { n: missing }) }}</span> ·
          </template>
          <span class="muted">{{ t('favourites.order') }}</span>
        </p>
        <ul class="entries">
          <GrowingRows v-slot="{ shown }" :rows="list.entries">
            <li
              v-for="e in shown"
              :key="e.id"
              class="entry"
              :class="{ missing: e.copies.length === 0, target: holds(e, askedId), shown: holds(e, shownId) }"
              :aria-current="holds(e, shownId) || undefined"
              :data-item-id="e.copies[0]?.id"
              @mouseenter="emit('hover', e)"
            >
              <span class="icon-box">
                <ItemTypeIcon :item="e" />
                <DuplicateMark v-if="e.copies.length > 1" class="corner" />
              </span>
              <span class="text">
                <span class="title">
                  <span class="name item-name" :class="qualityClass(e.quality, false, e.category)">{{ e.name }}</span>
                  <template v-if="e.copies.length > 1">
                    <span class="times" :title="t('favourites.firstCopyGoes')">×{{ e.copies.length }}</span>
                    <span class="first-copy">{{ t('favourites.firstCopyGoes') }}</span>
                  </template>
                </span>
                <span v-for="c in e.copies" :key="c.id" class="copy">
                  <OwnerLink
                    :owner-type="c.ownerType"
                    :owner-id="c.ownerId"
                    :name="recordOwner(c)"
                    :item-id="c.id"
                    :detail="locationLabel(c.location, c.x)"
                  />
                  <span v-if="bufferEntryOf(c.id)" class="in-buffer">{{ t('buffer.in') }}</span>
                </span>
                <template v-if="e.copies.length === 0">
                  <span class="not-found">{{ notFoundText(e) }}</span>
                  <span class="why muted">{{ t('favourites.notFoundWhy') }}</span>
                </template>
              </span>
              <template v-if="e.copies.length > 0">
                <BufferToggle :item="e.copies[0]" />
                <button type="button" class="ghost remove" :title="t('favourites.remove')" @click="removeEntry(e)">
                  ✕
                </button>
              </template>
              <button v-else type="button" class="small remove" @click="removeEntry(e)">
                {{ t('favourites.remove') }}
              </button>
            </li>
          </GrowingRows>
        </ul>
      </template>
    </div>
    <div v-if="outcome" class="outcome" role="status">
      <div class="lines">
        <p v-for="{ kind, key, names } in outcomeParts(outcome)" :key="kind" :class="kind">
          {{
            key === 'favourites.notFoundNames'
              ? tCount(key, names.length, { names: names.join(', ') })
              : t(key, { names: names.join(', ') })
          }}
        </p>
      </div>
      <button type="button" class="small open-move" @click="emit('openMove')">{{ t('favourites.openMove') }}</button>
      <button type="button" class="ghost small close" :title="t('toast.close')" @click="outcome = null">✕</button>
    </div>
    <div class="window-foot">
      <template v-if="list">
        <p class="to-buffer-help muted">
          {{ found > 0 ? tCount('favourites.toBufferHelp', found, { n: found }) : t('favourites.noneFound') }}
        </p>
        <button type="button" class="primary to-buffer" :disabled="found === 0" @click="toBuffer">
          {{ t('buffer.put') }}
        </button>
      </template>
    </div>
  </section>
</template>

<style scoped>
.window-body {
  padding: 10px 14px 12px;
}
/* the feet of the lists and of the open list have the same height (FavouritesView): their top lines are level */
.window-foot {
  height: var(--foot-height);
}
/* out of the part that scrolls */
.refused {
  padding: 8px 14px 0;
}
/* result of "Put in the buffer", between the items and the foot. A long one scrolls: the items keep their room */
.outcome {
  flex: none;
  display: flex;
  align-items: flex-start;
  gap: 10px;
  margin: 0 14px 8px;
  padding: 7px 6px 7px 10px;
  border: 1px solid var(--ok-border);
  font-size: 13.5px;
}
.outcome .lines {
  flex: 1;
  min-width: 0;
  max-height: 112px;
  overflow-y: auto;
  overflow-wrap: anywhere;
}
.outcome .added {
  color: var(--ok);
}
.outcome .notFound {
  color: var(--warn);
}
.open-move {
  flex: none;
  white-space: nowrap;
}
p {
  margin: 0;
}
.summary {
  margin-bottom: 8px;
}
.summary .not-found {
  font-size: inherit;
}
.to-buffer-help {
  flex: 1;
  min-width: 0;
  font-size: 13px;
  line-height: 1.3;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: var(--tile-gap);
}
/* the look of a tile (.tile-grid of style.css, which also gives the size of the image): one height whatever the size
   of the item, more only when the texts need it */
.entry {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: var(--tile-height);
  padding: 5px 8px;
  border: 1px solid var(--border);
  border-radius: var(--radius-float);
  background: var(--panel-2);
}
.entry:hover {
  background: var(--panel-3);
}
/* asked item: its row is outlined in gold */
.entry.target {
  border-color: var(--gold);
}
/* item whose card was shown last: the lit row of style.css, in a gold frame */
.entry.shown {
  border-color: var(--gold);
}
/* item not found in the saves: only its image is dimmed, what to do about it stays readable */
.entry.missing .icon-box {
  opacity: 0.35;
}
/* the image, and the mark of a duplicated identifier set in its top left corner (like ItemTile) */
.icon-box {
  position: relative;
  display: flex;
  flex: none;
}
.corner {
  position: absolute;
  top: -2px;
  left: -2px;
  padding: 1px;
  border-radius: var(--radius);
  background: color-mix(in srgb, var(--bg) 80%, transparent);
}
.text {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
}
.times {
  margin-left: 6px;
  color: var(--duplicate);
}
/* the hint of ×N gives it too: it is hidden where the row has no room for it */
.first-copy {
  margin-left: 8px;
  color: var(--duplicate);
  font-size: 12.5px;
}
@container favourites-view (width <= 1300px) {
  .first-copy {
    display: none;
  }
}
.copy,
.not-found,
.why {
  font-size: 12px;
  line-height: 1.3;
}
.not-found {
  color: var(--warn);
}
.in-buffer {
  margin-left: 8px;
  color: var(--buffer);
}
.small.remove {
  flex: none;
  white-space: nowrap;
}
</style>
