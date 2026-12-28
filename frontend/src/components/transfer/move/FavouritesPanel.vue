<script setup lang="ts">
import { computed, ref } from 'vue'
import type { FavouriteItem } from '../../../api'
import { favourites, favouritesToBuffer, followFavourites, outcomeParts } from '../../../favourites'
import { t } from '../../../i18n'
import { locationLabel, recordOwner } from '../../../ownerLabel'
import { toast } from '../../../store'
import GrowingRows from '../../common/item-list/GrowingRows.vue'
import ItemTile from '../../common/item-move/ItemTile.vue'

/**
 * Favourites panel of Transfer › Move: a strip folded by default, opened or folded by ▸ / ▾ (state remembered). Open,
 * its title holds the choice of a list (the last one chosen is remembered; the first one when it does not exist or no
 * longer does) and "Put in the buffer". The items of the list are on one row, which scrolls sideways and is drawn
 * little by little, as tiles like those of the buffer (`ItemTile`: image, name in the colour of its quality, ×N when it
 * has several copies, then the owner and the place of its first copy, each on its line; without a copy, the tile is
 * greyed and says "Not found", followed by the owner where it was last seen, its place under it). The hovering of an
 * item found is signalled, to show the card of its first copy. A brief toast sums up what became of the items put into
 * the buffer, a success if at least one entered it, an information otherwise. A refusal stays shown until another list
 * is chosen or the next try.
 */
/** `shownId`: API id of the item whose card was shown last, the favourite that has this copy is marked in gold */
const props = defineProps<{ shownId?: string }>()
const isShown = (e: FavouriteItem) => e.copies.some((c) => c.id === props.shownId)
const emit = defineEmits<{
  /** found item hovered */
  hover: [entry: FavouriteItem]
}>()

followFavourites()

const OPEN_KEY = 'favouritesPanel'
const LIST_KEY = 'favouritesPanelList'

const open = ref(localStorage.getItem(OPEN_KEY) === 'open')
function fold() {
  open.value = !open.value
  localStorage.setItem(OPEN_KEY, open.value ? 'open' : 'closed')
}

/** name of the chosen list; the first one when it does not exist (or no longer does) */
const chosenName = ref(localStorage.getItem(LIST_KEY))
const current = computed(() => favourites.lists.find((l) => l.name === chosenName.value) ?? favourites.lists[0])
function choose(name: string) {
  chosenName.value = name
  localStorage.setItem(LIST_KEY, name)
  refusal.value = null
}

/** lines 2 and 3 of the tile: the owner and the place of the first copy, or of the last place seen */
function lines(e: FavouriteItem): [string, string] {
  const r = e.copies[0] ?? e.lastSeen
  if (!r) return [t('favourites.notFound'), '']
  const owner = recordOwner(r)
  const shown = e.copies.length > 0 ? owner : t('favourites.notFoundLastSeen', { place: owner })
  return [shown, locationLabel(r.location, r.x)]
}

/** refusal of the last try to put into the buffer */
const refusal = ref<string | null>(null)
async function toBuffer() {
  refusal.value = null
  try {
    const outcome = await favouritesToBuffer(current.value!.name)
    const parts = outcomeParts(outcome).map(({ key, names }) => t(key, { names: names.join(', ') }))
    toast(parts.join(' '), outcome.added.length > 0 ? 'ok' : 'info')
  } catch (e) {
    refusal.value = (e as Error).message
  }
}
</script>

<template>
  <section class="favourites-panel window">
    <div class="head title-strip">
      <button
        type="button"
        class="ghost fold"
        :title="open ? t('favourites.panelHide') : t('favourites.panelShow')"
        :aria-expanded="open"
        @click="fold"
      >
        {{ open ? '▾' : '▸' }}
      </button>
      <div class="panel-title">{{ t('favourites.panelTitle') }}</div>
      <template v-if="open && current">
        <select
          class="list-select"
          :value="current.name"
          :title="t('favourites.panelList')"
          @change="choose(($event.target as HTMLSelectElement).value)"
        >
          <option v-for="l in favourites.lists" :key="l.name" :value="l.name">{{ l.name }}</option>
        </select>
        <button
          type="button"
          class="small to-buffer"
          :disabled="!current.entries.some((e) => e.copies.length > 0)"
          :title="t('favourites.toBufferHint')"
          @click="toBuffer"
        >
          {{ t('buffer.put') }}
        </button>
      </template>
    </div>
    <div v-if="open" class="body">
      <p v-if="!current" class="empty muted">{{ t('favourites.empty') }}</p>
      <template v-else>
        <p v-if="refusal" class="refused error-text">{{ refusal }}</p>
        <ul v-if="current.entries.length > 0" :key="current.name" class="entries tile-grid">
          <GrowingRows v-slot="{ shown }" :rows="current.entries">
            <li
              v-for="e in shown"
              :key="e.id"
              class="entry"
              :class="{ missing: e.copies.length === 0, shown: isShown(e) }"
              :aria-current="isShown(e) || undefined"
              :data-item-id="e.copies[0]?.id"
              @mouseenter="e.copies.length > 0 && emit('hover', e)"
            >
              <ItemTile
                :item="e"
                :owner="lines(e)[0]"
                :place="lines(e)[1]"
                :times="e.copies.length > 1 ? e.copies.length : undefined"
              />
            </li>
          </GrowingRows>
        </ul>
        <p v-else class="list-empty muted">{{ t('favourites.listEmpty') }}</p>
      </template>
    </div>
  </section>
</template>

<style scoped>
.favourites-panel {
  flex: none;
  --window-pad: 12px;
  gap: 10px;
}
/* folded: the strip alone, down to the frame */
.favourites-panel:not(:has(> .body)) {
  padding-bottom: 4px;
}
/* ▸ / ▾, the title, the choice of the list and its button, one after the other from the left */
.head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px 14px;
}
.body {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.list-select {
  width: 170px;
  min-width: 0;
  letter-spacing: normal;
  color: var(--text);
}
/* the items on one row over the full width; a long list scrolls sideways */
.entries {
  grid-template-columns: none;
  grid-template-rows: var(--tile-height);
  grid-auto-flow: column;
  grid-auto-columns: minmax(212px, 262px);
  justify-content: start;
  overflow-x: auto;
}
p {
  margin: 0;
}
/* item not found in the saves: greyed tile */
.entry.missing {
  opacity: 0.5;
}
</style>
