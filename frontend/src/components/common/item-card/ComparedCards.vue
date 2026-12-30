<script setup lang="ts">
import { computed, useTemplateRef } from 'vue'
import { type CardPair, type CardSide, FOLDED_ROWS } from '../../../cardPair'
import { t } from '../../../i18n'
import CardBand from './CardBand.vue'
import ItemTooltip from './ItemTooltip.vue'
import RollsPanel from './RollsPanel.vue'

/**
 * Two cards of an item side by side (`cardPair`): each one has its band, the text of its copy with what differs from
 * the other one, then its rolls. Shared by the pages, which give the rest through the slots:
 * - `tools`: the buttons of the pair, in its top right corner. The band under them leaves them their room;
 * - `place`: where the copy is, up to five lines, in the class `where`: its
 *   children, or those of `lines` beside a portrait;
 * - `lists`: the block between the text of the copy and its rolls, in the class `item-favourite-lists` (its favourite
 *   lists) or `card-actions` (its buttons in the overlay).
 * `press`: the pointer is down on a band. `folded` leaves the bands and what tells the items.
 *
 * Both cards share the rows of one grid (`CardPair.rows`), down to the lines of their text and of their rolls: each
 * part starts at the same height on both, and the row of a missing part stays empty. In less than 510 px, the second card
 * goes under the first one, and each one has its own rows. A page that limits the height of the pair gives it in
 * `--pair-height`: both cards then scroll together, under their bands. One under the other, the band of the second card
 * stays at the bottom until it is reached: the player sees that there is a second card.
 */
const props = defineProps<{ pair: CardPair; folded?: boolean }>()
const emit = defineEmits<{ press: [down: PointerEvent] }>()
/** both cards, whole: a page follows their size there when it limits the height of the pair */
defineExpose({ cards: useTemplateRef<HTMLElement>('cards') })

/** the description takes them too: one card under the other, it has its own height of band and its own gaps */
const rows = computed(() => ({ '--rows': props.folded ? FOLDED_ROWS : props.pair.rows }))

/** name of a card for a screen reader: the words of its band, then the item */
function label({ title, note, record }: CardSide) {
  const band = note ? `${t(title)}, ${t(note)}` : t(title)
  return t('itemCard.compared', { band, name: record.item.name })
}
</script>

<template>
  <div class="compared-cards" :class="{ 'with-tools': $slots.tools }">
    <slot name="tools" />
    <div class="scroll">
      <div ref="cards" class="cards" :style="rows">
        <section
          v-for="(side, i) in pair.sides"
          :key="i"
          role="group"
          class="card-column floating card"
          :class="side.tone"
          :aria-label="label(side)"
        >
          <CardBand
            :tone="side.tone"
            :title="t(side.title)"
            :note="side.note && t(side.note)"
            @pointerdown="emit('press', $event)"
          />
          <div class="card-block description" :style="rows">
            <slot v-if="!folded" name="place" :copy="side.record" />
            <ItemTooltip :item="side.record.item" :compact="folded" :compared="side.lines" />
          </div>
          <template v-if="!folded">
            <slot name="lists" :copy="side.record" />
            <RollsPanel :item="side.record.item" />
          </template>
        </section>
      </div>
    </div>
  </div>
</template>

<style scoped>
.compared-cards {
  container-type: inline-size;
  position: relative;
  /* around the cards, not around each block: what scrolls would cut a shadow */
  filter: drop-shadow(0 0 1px var(--black)) drop-shadow(0 12px 14px rgba(0, 0, 0, 0.8));
}
.scroll {
  max-height: var(--pair-height, none);
  overflow-y: auto;
}
.cards {
  --band: 31px;
  --block-gap: 6px;
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  grid-template-rows: var(--rows);
  column-gap: 10px;
}
/* no row has a name in -start or -end: CSS gives these names another meaning */
/* a subgrid in both directions at each level: with a column of its own, a level would count its lines too high */
.card,
.description,
.card :deep(:is(.where, .rolls-panel, .rolls)) {
  display: grid;
  grid-template: subgrid / subgrid;
}
.card {
  grid-row: 1 / -1;
}
/* the band spans every row: the grid would put the other blocks beside it */
.card > :deep(*) {
  grid-column: 1;
}
/* the band spans the card to stay in view while the card scrolls: its own row has its height */
.band {
  position: sticky;
  z-index: 1;
  top: 0;
  grid-row: 1 / -1;
  align-self: start;
  height: var(--band);
}
/* 21 px high, in the middle of the band of 31 px */
.compared-cards > :deep(.tools) {
  z-index: 2;
  top: 5px;
}
.with-tools .card:last-child .band {
  padding-right: 98px;
}
/* it ends above the next block of its card: the rows that this card does not use lengthen it */
.card.floating > .description {
  grid-row: place / -1;
  border-top: 0;
  border-top-left-radius: 0;
  border-top-right-radius: 0;
}
.card.floating:has(> .rolls-panel) > .description {
  grid-row-end: rolls-gap;
}
.card.floating:has(> :is(.item-favourite-lists, .card-actions:not([style*='none']))) > .description {
  grid-row-end: lists-gap;
}
.card.worse > .description {
  border-color: var(--worse-border);
}
.card.better > .description {
  border-color: var(--better-border);
}
/* no longer a container: its lines would not be in the rows of the pair */
.card :deep(.where) {
  container: none;
  grid-row: place / text;
  row-gap: 0;
}
/* at the left of the lines, out of the rows, in its size of a narrow card */
.card :deep(.owner-portrait) {
  position: absolute;
  top: 9px;
  left: 14px;
  width: 52px;
  height: 68px;
}
.card :deep(.where > .lines) {
  display: grid;
  grid-row: 1 / -1;
  grid-template: subgrid / subgrid;
  padding-left: 63px;
}
.card :deep(.where > .lines::before) {
  content: none;
}
.description > .tooltip {
  grid-row: text / after-text;
}
.card :deep(:is(.item-favourite-lists, .card-actions)) {
  grid-row: lists;
}
.card :deep(.rolls-panel) {
  grid-row: rolls / -1;
}
.card :deep(.rolls) {
  grid-row: 2 / -1;
}
@container (width < 560px) {
  .with-tools .card:last-child .band {
    padding-right: 88px;
  }
}
@container (width < 510px) {
  .cards {
    display: block;
  }
  /* a band stays in view inside its block: this block is the one of both cards */
  .card {
    display: contents;
  }
  .card.floating > .description {
    --band: 0px;
    --block-gap: 0px;
    grid-template: var(--rows) / minmax(0, 1fr);
  }
  .card :deep(:is(.rolls-panel, .rolls)) {
    display: block;
  }
  .card > :deep(.card-block:not(.description)) {
    margin-top: 6px;
  }
  .card:last-child .band {
    bottom: 0;
    margin-top: 10px;
  }
  .with-tools .card:first-child .band,
  .with-tools .card:last-child .band {
    padding-right: 98px;
  }
}
</style>
