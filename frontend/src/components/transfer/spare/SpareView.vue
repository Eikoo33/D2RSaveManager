<script setup lang="ts">
import { computed, onActivated, onBeforeUnmount, onDeactivated, onMounted, ref, watch } from 'vue'
import { cardPair, type CardPair } from '../../../cardPair'
import { followFavourites } from '../../../favourites'
import { emptyText, followFoundItems, foundItems } from '../../../foundItems'
import { noSaveInMode } from '../../../gameMode'
import { useHoverCards } from '../../../hoverCards'
import { type Key, t } from '../../../i18n'
import { followBuffer } from '../../../moveBuffer'
import {
  followSpareCopies,
  shownBetter,
  shownSpare,
  spareCopies,
  spareSending,
  spareTitle,
  spareToBuffer,
  toBufferText,
} from '../../../spareCopies'
import ButtonIcon from '../../common/ButtonIcon.vue'
import ItemPairCard from '../../common/item-card/ItemPairCard.vue'
import GrowingRows from '../../common/item-list/GrowingRows.vue'
import SpareOutcome from '../../common/item-list/SpareOutcome.vue'
import SpareRow from './SpareRow.vue'

/**
 * Sort out sub-tab of the Transfer tab: a search field, then two windows that it filters, as high as the room left,
 * each scrolling inside its frame. They hold the stored copies better than a worn one, and the copies that the player
 * does not need, with the button that puts those shown in the buffer in its foot. The hovering of a row opens the
 * floating cards of its two copies, side by side, which are one card (`ItemPairCard`).
 */
followSpareCopies()
followBuffer()
followFavourites()
const q = ref('')
followFoundItems(() => q.value)

/** rows of the two lists, each with its id: a stored copy can be better than several worn ones */
const better = computed(() =>
  shownBetter.value.map(({ worn, stored }) => ({ id: `${worn.id} ${stored.id}`, copy: stored, other: worn })),
)
const spare = computed(() =>
  shownSpare.value.map(({ copy, kept, cells }) => ({ id: copy.id, copy, other: kept, cells })),
)
/** what a window without a row says, from the text of its empty list; null when the lists could not be read */
const lacking = computed(() => {
  const { lists } = spareCopies
  if (lists) return (list: 'better' | 'spare', none: Key) => noSaveInMode.value ?? emptyText(lists[list], none)
  return spareCopies.error === null ? () => t('loading') : null
})

const errors = computed(
  () => new Set([spareCopies.error, foundItems.error].filter((message) => message !== null)),
)

/** row that was hovered */
interface Source {
  list: 'better' | 'spare'
  id: string
}
interface Shown {
  /** the id of the row, which names the pair */
  id: string
  pair: CardPair
  source: Source
}
function describe(source: Source): Shown | undefined {
  const { list, id } = source
  const row = (list === 'better' ? better.value : spare.value).find((r) => r.id === id)
  return row && { id, pair: cardPair(row.copy, row.other, list === 'better' ? 'worn' : 'kept'), source }
}

const root = ref<HTMLElement | null>(null)
const {
  cards,
  shownId,
  hover,
  closeUnpinned,
  refresh: refreshCards,
  follow: followRows,
  bind: bindCard,
} = useHoverCards<Source, Shown>({
  root: () => root.value!,
  describe,
  openers: ({ list }) => root.value!.querySelectorAll<HTMLElement>(`.${list}-column .entry`),
  anchor: '.entry',
  keep: '.entry',
})
// other rows, read again or for another text: a card shows its copies as they are now, and closes when its row is gone
watch([better, spare], refreshCards)
// the rows move with the size of the windows, and with a message above them
const windows = ref<HTMLElement | null>(null)
const resizes = new ResizeObserver(followRows)
onMounted(() => resizes.observe(windows.value!))
onBeforeUnmount(() => resizes.disconnect())
/** the sub-tab is shown: another one takes the cards away, and finds them open when it comes back */
const active = ref(true)
onActivated(() => (active.value = true))
onDeactivated(() => (active.value = false))
</script>

<template>
  <div ref="root" class="spare-view">
    <input
      v-model="q"
      type="search"
      class="search"
      :placeholder="t('items.search')"
      :aria-label="t('items.searchLabel')"
    />
    <p v-for="error in errors" :key="error" class="load-error error-text">{{ error }}</p>
    <!-- capture: a scroll does not bubble -->
    <div ref="windows" class="layout" @scroll.capture="closeUnpinned">
      <section class="better-column window">
        <h2 class="window-title">{{ t('spare.better') }}</h2>
        <div :key="foundItems.text" class="window-body">
          <ul v-if="better.length">
            <GrowingRows v-slot="{ shown }" :rows="better">
              <SpareRow
                v-for="{ id, copy, other } in shown"
                :key="id"
                :row-id="id"
                :copy="copy"
                :other="other"
                against="worn"
                :shown="id === shownId"
                @hover="hover({ list: 'better', id })"
              />
            </GrowingRows>
          </ul>
          <p v-else-if="lacking" class="empty muted">{{ lacking('better', 'spare.noBetter') }}</p>
        </div>
      </section>
      <section class="spare-column window">
        <h2 class="window-title">{{ spareTitle() }}</h2>
        <div :key="foundItems.text" class="window-body">
          <ul v-if="spare.length">
            <GrowingRows v-slot="{ shown }" :rows="spare">
              <SpareRow
                v-for="{ id, copy, other, cells } in shown"
                :key="id"
                :row-id="id"
                :copy="copy"
                :other="other"
                against="kept"
                :cells="cells"
                :shown="id === shownId"
                @hover="hover({ list: 'spare', id })"
              />
            </GrowingRows>
          </ul>
          <p v-else-if="lacking" class="empty muted">{{ lacking('spare', 'spare.none') }}</p>
        </div>
        <SpareOutcome class="outcome" />
        <div class="window-foot">
          <p class="help muted">{{ t('spare.toBufferHelp') }}</p>
          <button
            type="button"
            class="primary put-all"
            :disabled="spareSending.running || !spare.length"
            @click="spareToBuffer"
          >
            <ButtonIcon name="buffer" />
            {{ toBufferText() }}
          </button>
        </div>
      </section>
    </div>
    <div v-if="active" class="item-cards">
      <ItemPairCard
        v-for="card in cards"
        :key="card.item.key"
        class="item-card"
        :class="card.item.source.list"
        :pair="card.item.pair"
        v-bind="bindCard(card)"
      />
    </div>
  </div>
</template>

<style scoped>
/* the tab fills the height of the window and never scrolls as a whole: a floating card stays inside it */
.spare-view {
  position: relative;
  container: spare-view / size;
  height: 100%;
  display: flex;
  flex-direction: column;
}
.layout {
  flex: 1;
  min-height: 0;
  display: grid;
  grid-template-columns: minmax(0, 2fr) minmax(0, 3fr);
  grid-template-rows: minmax(0, 1fr);
  gap: var(--window-gap);
  padding: var(--window-gap) 12px 12px;
}
/* its sides line up with the windows */
.search {
  flex: none;
  width: min(420px, 100% - 24px);
  margin: 8px 12px 0;
}
.load-error {
  flex: none;
  padding: 8px 14px 0;
}
.window-body {
  padding: 10px 14px 12px;
}
ul {
  display: flex;
  flex-direction: column;
  gap: var(--tile-gap);
  margin: 0;
  padding: 0;
  list-style: none;
}
p {
  margin: 0;
}
.outcome {
  margin: 0 14px 8px;
}
.help {
  flex: 1;
  min-width: 0;
  font-size: 13px;
  line-height: 1.3;
}
/* floating cards, above the frames of the windows: an empty box in the corner of the sub-tab. The place and the order
   of each card are computed (floatingCards.ts) */
.item-cards {
  position: absolute;
  z-index: 5;
  top: 0;
  left: 0;
}
/* two cards of 304 px, less when the room beside the row is smaller: the window of the other list. Where they would be
   narrower than 250 px, the second one goes under the first one (ComparedCards) */
.item-card {
  --pair-height: 100cqh;
  position: absolute;
  width: min(618px, 40cqw + 12px);
}
.item-card.better {
  width: min(618px, 60cqw - 5px);
}
@container spare-view (width < 1245px) {
  .item-card.spare {
    width: 320px;
  }
}
@container spare-view (width < 860px) {
  .item-card.better {
    width: 320px;
  }
}
.item-card:focus {
  outline: none;
}
</style>
