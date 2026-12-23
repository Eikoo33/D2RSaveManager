<script setup lang="ts">
import type { FavouriteItem, FavouriteList } from '../api'
import { favouritesToBuffer, removeFromList } from '../favourites'
import { t } from '../i18n'
import { notFoundText, recordPlace } from '../ownerLabel'
import { keepRefusal } from '../refusal'
import { qualityClass } from '../store'
import DuplicateMark from './DuplicateMark.vue'
import ItemTypeIcon from './ItemTypeIcon.vue'

/**
 * Window of the chosen list of the Favourites sub-tab: its name, "Put in the buffer", then its items (image and name of
 * their snapshot, copies found at the last scan, "not found" greyed, with the last place where it was seen), each with
 * a ✕ that removes it from the list. The row of an item found carries the id of its first copy (`data-item-id`), and
 * its hovering is signalled, to show the card of this copy. The slot goes under the items.
 */
const props = defineProps<{
  list: FavouriteList
  /** API id of an item: the favourite that has this copy is highlighted */
  askedId?: string | null
}>()
/** refusal of the last action on the items, shown above them; kept by the parent, which clears it for another list */
const refusal = defineModel<string | null>('refusal', { default: null })
const emit = defineEmits<{
  /** found item hovered */
  hover: [entry: FavouriteItem]
}>()

const isAsked = (e: FavouriteItem) => e.copies.some((c) => c.id === props.askedId)

function removeEntry(e: FavouriteItem) {
  void keepRefusal(refusal, () => removeFromList(props.list.name, e.id))
}

/**
 * puts the items found of the list into the buffer (the list does not change; offered as soon as an item is found, as
 * in the favourites panel); a refusal is shown above its items
 */
function toBuffer() {
  void keepRefusal(refusal, () => favouritesToBuffer(props.list.name))
}
</script>

<template>
  <section class="entries-column window">
    <div class="entries-head title-strip">
      <h3>{{ list.name }}</h3>
      <button
        type="button"
        class="small to-buffer"
        :disabled="!list.entries.some((e) => e.copies.length > 0)"
        :title="t('favourites.toBufferHint')"
        @click="toBuffer"
      >
        {{ t('buffer.put') }}
      </button>
    </div>
    <p v-if="refusal" class="refused error-text">{{ refusal }}</p>
    <ul v-if="list.entries.length > 0" class="entries">
      <li
        v-for="e in list.entries"
        :key="e.id"
        class="entry"
        :class="{ missing: e.copies.length === 0, target: isAsked(e) }"
        :data-item-id="e.copies[0]?.id"
        @mouseenter="e.copies.length > 0 && emit('hover', e)"
      >
        <span class="icon-box">
          <ItemTypeIcon :code="e.code" :category="e.category" :quality="e.quality" :hints="e" />
          <DuplicateMark v-if="e.copies.length > 1" class="corner" />
        </span>
        <span class="text">
          <span class="title">
            <span class="name item-name" :class="qualityClass(e.quality, false, e.category)">{{ e.name }}</span>
            <span v-if="e.copies.length > 1" class="times">×{{ e.copies.length }}</span>
          </span>
          <span v-for="c in e.copies" :key="c.id" class="copy muted">{{ recordPlace(c) }}</span>
          <span v-if="e.copies.length === 0" class="not-found">{{ notFoundText(e) }}</span>
        </span>
        <button type="button" class="ghost remove" :title="t('favourites.remove')" @click="removeEntry(e)">
          ✕
        </button>
      </li>
    </ul>
    <p v-else class="list-empty muted">{{ t('favourites.listEmpty') }}</p>
    <slot />
  </section>
</template>

<style scoped>
.entries-column {
  --window-pad: 12px;
  gap: 10px;
}
p {
  margin: 0;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
/* the name of the list centred in the strip, its button at the right edge */
.entries-head {
  display: grid;
  grid-template-columns: 1fr minmax(0, auto) 1fr;
  align-items: center;
  gap: 12px;
}
.entries-head h3 {
  grid-column: 2;
}
.to-buffer {
  justify-self: end;
}
.entry {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 4px 6px;
  border: 1px solid var(--border);
  border-radius: var(--radius-float);
}
.entry:hover {
  background: var(--panel-3);
}
/* asked item: its row is outlined in gold */
.entry.target {
  border-color: var(--gold);
}
/* item not found in the saves: greyed */
.entry.missing {
  opacity: 0.5;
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
.copy,
.not-found {
  font-size: 12px;
  line-height: 1.3;
}
</style>
