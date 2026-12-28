<script setup lang="ts">
import { computed, onActivated, onBeforeUnmount, onDeactivated, onMounted, ref, watch } from 'vue'
import type { ItemRecord } from '../../../api'
import { noSaveInMode } from '../../../gameMode'
import { useHoverCards } from '../../../hoverCards'
import { type Key, t, tCount } from '../../../i18n'
import { followBuffer } from '../../../moveBuffer'
import { followSpareCopies, spareCopies, spareSending, spareToBuffer } from '../../../spareCopies'
import ItemCardColumn from '../../common/item-card/ItemCardColumn.vue'
import SpareOutcome from '../../common/item-list/SpareOutcome.vue'
import SpareRow from './SpareRow.vue'

/**
 * Spare copies sub-tab of the Transfer tab, in two windows as high as the tab, each scrolling inside its frame: the
 * stored copies better than a worn one, and the copies that can be given away, with "Put all in the buffer" in its
 * foot. The hovering of a row opens the floating card of its copy, as in the Favourites sub-tab.
 */
followSpareCopies()
followBuffer()

/** rows of the two lists, each with its key: a stored copy can be better than several worn ones */
const better = computed(() =>
  (spareCopies.lists?.better ?? []).map(({ worn, stored }) => ({ key: `${worn.id} ${stored.id}`, copy: stored, worn })),
)
const spare = computed(() => (spareCopies.lists?.spare ?? []).map((row) => ({ ...row, key: row.copy.id })))
/** what a window without a row says, from the text of its empty list; null when the lists could not be read */
const lacking = computed(() => {
  if (spareCopies.lists) return (none: Key) => noSaveInMode.value ?? t(none)
  return spareCopies.error === null ? () => t('loading') : null
})

/** row that was hovered */
interface Source {
  list: 'better' | 'spare'
  key: string
}
interface Shown {
  id: string
  record: ItemRecord
  source: Source
}
function describe(source: Source): Shown | undefined {
  const rows: { key: string; copy: ItemRecord }[] = source.list === 'better' ? better.value : spare.value
  const record = rows.find(({ key }) => key === source.key)?.copy
  return record && { id: record.id, record, source }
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
  openers: ({ list, key }) =>
    root.value!.querySelectorAll<HTMLElement>(`.${list}-column [data-key="${CSS.escape(key)}"]`),
  anchor: '.entry',
  keep: '.entry',
})
// the lists have been read again: each card shows its copy as it is now, and closes when its row is gone
watch(() => spareCopies.lists, refreshCards)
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
    <p v-if="spareCopies.error" class="load-error error-text">{{ spareCopies.error }}</p>
    <!-- capture: a scroll does not bubble -->
    <div ref="windows" class="layout" @scroll.capture="closeUnpinned">
      <section class="better-column window">
        <h2 class="window-title">{{ t('spare.better') }}</h2>
        <div class="window-body">
          <ul v-if="better.length">
            <SpareRow
              v-for="{ key, copy, worn } in better"
              :key="key"
              :data-key="key"
              :copy="copy"
              :other="worn"
              against="worn"
              :shown="copy.id === shownId"
              @hover="hover({ list: 'better', key })"
            />
          </ul>
          <p v-else-if="lacking" class="empty muted">{{ lacking('spare.noBetter') }}</p>
        </div>
      </section>
      <section class="spare-column window">
        <h2 class="window-title">
          {{
            spare.length
              ? tCount('spare.title', spareCopies.lists!.cells, { n: spareCopies.lists!.cells })
              : t('transfer.tab.spare')
          }}
        </h2>
        <div class="window-body">
          <ul v-if="spare.length">
            <SpareRow
              v-for="row in spare"
              :key="row.key"
              :data-key="row.key"
              :copy="row.copy"
              :other="row.kept"
              against="kept"
              :cells="row.cells"
              :shown="row.copy.id === shownId"
              @hover="hover({ list: 'spare', key: row.key })"
            />
          </ul>
          <p v-else-if="lacking" class="empty muted">{{ lacking('spare.none') }}</p>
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
            {{ t(spareSending.running ? 'spare.sending' : 'spare.toBuffer') }}
          </button>
        </div>
      </section>
    </div>
    <div v-if="active" class="item-cards">
      <ItemCardColumn
        v-for="card in cards"
        :key="card.item.key"
        class="item-card in-view"
        :item="card.item.record.item"
        :item-id="card.item.id"
        :place="card.item.record"
        :copies="false"
        floating
        v-bind="bindCard(card)"
      />
    </div>
  </div>
</template>

<style scoped>
/* the tab fills the height of the window and never scrolls as a whole: a floating card stays inside it (.in-view of
   style.css) */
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
   of each card are computed (floatingCards.ts), its width is fixed */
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
</style>
