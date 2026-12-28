<script setup lang="ts">
import { computed, ref, useTemplateRef, watch } from 'vue'
import type { ItemRecord } from '../../api'
import { t, tCount } from '../../i18n'
import { useListSteps } from '../../listKeys'
import { usePostedHeight } from '../../overlayHeight'
import { useItemCopies } from '../../overlayItemCopies'
import { copyKey } from '../../overlayOrders'
import { sendToShell } from '../../overlayShell'
import { copiesOf } from '../../overlayViews'
import { qualityClass } from '../../store'
import CardTools from '../common/item-card/CardTools.vue'
import OverlayPlace from './OverlayPlace.vue'
import OverlaySurface from './OverlaySurface.vue'

/**
 * List of the copies of a row of the search, in its own window beside the panel: a menu, where a click on a copy opens
 * its card. The list stays open then. `itemId` is a `copiesId`: the key of the row, and the text that found it. So the
 * list holds the copies that the number of the row counts. It is never higher than its window: the copies scroll under
 * the head, which stays. The window stays where it is, so the head has no grip.
 *
 * The panel keeps the keyboard and sends Up, Down and Enter to this window (`copyKey`): they act on the highlighted
 * copy. This copy is the first one, then the one of the last arrow or of the last click.
 */
const props = defineProps<{ itemId: string }>()

const row = computed(() => copiesOf(props.itemId))
const { copies, failure } = useItemCopies(() => row.value.key, { q: () => row.value.q })

const surface = useTemplateRef('surface')
const list = useTemplateRef<HTMLElement>('list')

/** the copies that have a line */
const lines = computed(() => (failure.value ? [] : (copies.value ?? [])))
/** gives the name of the head: it is the same for every copy */
const item = computed(() => lines.value[0]?.item)
/** id of the first copy, then of the one of the last arrow or of the last click */
const chosen = ref<string | null>(null)
watch(
  () => props.itemId,
  () => (chosen.value = null),
)
const highlighted = computed({
  get: () => lines.value.find(({ id }) => id === chosen.value) ?? lines.value[0] ?? null,
  set: (copy) => (chosen.value = copy!.id),
})
function openCard(copy: ItemRecord) {
  highlighted.value = copy
  sendToShell({ type: 'openCard', itemId: row.value.key, copy: copy.id })
}
// The panel has opened a card at once, but just after a keystroke its first copy is the one of the former text: the
// first copies read give the right one, before the user can choose another. It stays the highlighted one when another
// copy comes before it
watch(lines, ([first]) => {
  if (first && chosen.value === null) openCard(first)
})
const move = useListSteps(() => lines.value, highlighted, list, '[aria-current="true"]')
watch(
  copyKey,
  (key) => {
    if (key!.type !== 'chooseCopy') move(key!.type === 'nextCopy' ? 1 : -1)
    else if (highlighted.value) openCard(highlighted.value)
  },
  // each key counts, even two before the next drawing
  { flush: 'sync' },
)

usePostedHeight(
  computed(() => surface.value?.$el as HTMLElement | undefined),
  [list],
)
</script>

<template>
  <OverlaySurface ref="surface" kind="card" fixed :title="t('overlay.copiesList')">
    <template v-if="item" #title>
      <span class="item-name name" :class="qualityClass(item.quality, item.runeword, item.category)">
        {{ item.name }}
      </span>
    </template>
    <template #tools><CardTools closable @close="sendToShell({ type: 'closeCopies' })" /></template>
    <p v-if="failure" class="note error-text">{{ failure }}</p>
    <p v-else-if="!copies" class="note faint">{{ t('loading') }}</p>
    <p v-else-if="!copies.length" class="note">{{ t('items.none') }}</p>
    <section v-else class="card-part">
      <h3 class="sub-title">{{ tCount('unique.copies', copies.length, { n: copies.length }) }}</h3>
      <!-- the press of the mouse does not take the keyboard from the field of the panel -->
      <div class="scroll" @mousedown.prevent>
        <ul ref="list">
          <li v-for="copy in copies" :key="copy.id">
            <button
              type="button"
              class="ghost line"
              :aria-current="copy === highlighted || undefined"
              @click="openCard(copy)"
            >
              <OverlayPlace :copy="copy" />
            </button>
          </li>
        </ul>
      </div>
    </section>
  </OverlaySurface>
</template>

<style scoped src="./overlayCardPart.css"></style>
<style scoped>
/* room for the ✕, in the corner of the head */
.name {
  flex: 1;
  min-width: 0;
  padding-right: 28px;
  overflow-wrap: anywhere;
}
/* nothing else is in the window: the list, or its message, has no line under the head */
.overlay-content > .note,
.card-part {
  border-top: 0;
}
.card-part .scroll {
  max-height: none;
}
/* the button is the whole line */
.card-part li {
  padding: 0;
}
.line {
  display: block;
  width: 100%;
  padding: 5px 8px;
  border: 0;
  background: none;
  text-align: left;
}
.line,
.line:hover:not(:disabled) {
  color: inherit;
}
.line:hover:not(:disabled) {
  background: color-mix(in srgb, var(--gold) 12%, transparent);
}
/* the look of the chosen row of the panel, which the mouse leaves as it is */
.line[aria-current],
.line[aria-current]:hover:not(:disabled) {
  background: color-mix(in srgb, var(--gold) 28%, transparent);
  box-shadow: inset var(--selection-bar) 0 0 var(--gold);
}
/* inside the line: the list cuts what goes over its edges */
.line:focus-visible {
  outline-offset: -2px;
}
</style>
