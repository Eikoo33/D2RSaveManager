<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { ItemRecord } from '../../api'
import { useDropdown } from '../../dropdown'
import {
  changeFavourite,
  favouriteHint,
  favourites,
  followFavourites,
  listsOf,
  readFavourites,
} from '../../favourites'
import { t } from '../../i18n'
import {
  bufferEntryOf,
  changeBuffer,
  closeNotice,
  followBuffer,
  isBufferable,
  moveBuffer,
  readBuffer,
} from '../../moveBuffer'
import { panelOpen } from '../../overlayOrders'
import { keepRefusal } from '../../refusal'
import { store } from '../../store'
import FavouriteListMenu from '../common/item-list/FavouriteListMenu.vue'

/**
 * Buttons of the copy described on the card of the overlay: the buffer, then the favourite lists, whose menu opens
 * under them, in the card. A list is created in the application only: the window of the card never takes the keyboard
 * from the game, so the card has no field. They follow the rules of the buttons of a row (BufferToggle,
 * FavouriteButtons). The page has no toast: a refusal is under the buttons, until the next action or the next change
 * of the saves. The items that have left the buffer are there too: the backend tells them once, to the first page that
 * reads the buffer.
 */
const props = defineProps<{ item: ItemRecord }>()

followBuffer()
followFavourites()

const inBuffer = computed(() => !!bufferEntryOf(props.item.id))
const inLists = computed(() => listsOf(props.item.id))

const refusal = ref<string | null>(null)
const errors = computed(
  () => new Set([refusal.value, moveBuffer.loadError, favourites.loadError].filter((message) => message !== null)),
)
const removed = computed(() => moveBuffer.notices.filter((notice) => notice.kind === 'removed'))
/** a folded overlay leaves the mouse to the game: the buttons keep no room, and the window gets lower */
const reachable = computed(() => panelOpen.value !== false)

/** after a refusal, the buffer and the lists are read again: another window may have changed them */
async function act(action: () => Promise<unknown>) {
  if (await keepRefusal(refusal, action)) return
  void readBuffer()
  void readFavourites()
}
watch(
  () => store.revision,
  () => (refusal.value = null),
)
// a failed reading is tried again at each status that the backend answers, like the one of the item (OverlayCard)
watch(
  () => store.status,
  () => {
    if (moveBuffer.loadError) void readBuffer()
    if (favourites.loadError) void readFavourites()
  },
)

const root = ref<HTMLElement | null>(null)
const { open, show, close } = useDropdown(root)
// the card of a folded overlay draws no button, so no menu either
watch(panelOpen, close)

/** the lists are read again: one may have been created in the application since the card opened */
function openLists() {
  show()
  void readFavourites()
}
function toggleList(list: string, on: boolean) {
  close()
  void act(() => changeFavourite(list, props.item, on))
}
</script>

<template>
  <section v-show="reachable || errors.size || removed.length" ref="root" class="card-actions">
    <div v-if="reachable" class="buttons">
      <button
        v-if="isBufferable(item)"
        type="button"
        class="buffer"
        :class="{ on: inBuffer }"
        :title="t(inBuffer ? 'buffer.remove' : 'buffer.put')"
        :aria-pressed="inBuffer"
        @click="act(() => changeBuffer(item))"
      >
        {{ t(inBuffer ? 'buffer.in' : 'buffer.put') }}
      </button>
      <button
        type="button"
        class="favourite"
        :class="{ on: inLists.length > 0 }"
        :title="favouriteHint(inLists, item.compact)"
        :disabled="item.compact"
        aria-haspopup="menu"
        :aria-expanded="open"
        @click="open ? close() : openLists()"
      >
        {{ inLists.length ? '★' : '☆' }} {{ t('overlay.cardFavourite') }}
      </button>
    </div>
    <p v-for="message in errors" :key="message" class="message error-text">{{ message }}</p>
    <p v-for="notice in removed" :key="notice.key" class="message notice">
      <span>{{ t('buffer.removed', { name: notice.name, message: notice.message! }) }}</span>
      <button type="button" class="ghost" :title="t('close')" :aria-label="t('close')" @click="closeNotice(notice.key)">
        ✕
      </button>
    </p>
    <FavouriteListMenu
      v-if="open && favourites.lists.length"
      class="lists-menu"
      :lists="favourites.lists"
      :checked="inLists"
      unmanaged
      @toggle="toggleList"
      @escape="close"
    />
    <p v-else-if="open && !favourites.loadError" class="message no-list">{{ t('overlay.noFavouriteList') }}</p>
  </section>
</template>

<style scoped>
.card-actions {
  flex: none;
  padding: 0 10px 10px;
}
/* with the menu open, the last part of the card to give its height, down to the buttons and one list
   (overlayCardPart.css): the card would cut what its window has no room for */
.card-actions:has(> .lists-menu) {
  display: flex;
  flex-direction: column;
  flex-shrink: 1;
  min-height: 118px;
}
.buttons,
.message {
  flex: none;
}
/* two halves, and the text that needs more takes more; alone, a button takes the whole width */
.buttons {
  display: flex;
  gap: 6px;
}
.buttons button {
  flex: 1 1 auto;
  height: 36px;
  padding: 0 8px;
  white-space: nowrap;
}
.buffer.on {
  color: var(--buffer);
  border-color: var(--buffer);
}
.favourite.on,
.favourite[aria-expanded='true'] {
  color: var(--gold-pale);
  border-color: var(--gold);
}
.message {
  margin: 8px 4px 0;
  font-size: 13px;
  text-align: center;
}
.notice {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--warn);
  text-align: left;
}
/* no plate on hover: it would be an opaque surface over the game */
.notice button:hover:not(:disabled) {
  border-color: transparent;
  background: none;
}
/* the menu is in the card, not over it: the window has the height of the card and would cut it. Its backgrounds let the
   game show through, like the ones of the overlay */
.card-actions .lists-menu {
  position: static;
  display: flex;
  flex-direction: column;
  width: auto;
  min-height: 0;
  margin-top: 8px;
  background: none;
  box-shadow: none;
}
/* whole as long as the window has room */
.card-actions .lists-menu :deep(.lines) {
  max-height: none;
}
.card-actions .lists-menu :deep(.card-band) {
  border-bottom: 1px solid var(--gold-deep);
  background: none;
  box-shadow: none;
  text-shadow: inherit;
}
.card-actions .lists-menu :deep(.line:is(:hover, :focus-within)) {
  background: color-mix(in srgb, var(--gold) 12%, transparent);
}
.card-actions .lists-menu :deep(.line.on) {
  background: color-mix(in srgb, var(--gold) 28%, transparent);
}
</style>
