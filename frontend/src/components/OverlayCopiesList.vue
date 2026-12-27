<script setup lang="ts">
import { computed, useTemplateRef } from 'vue'
import { t, tCount } from '../i18n'
import { usePostedHeight } from '../overlayHeight'
import { useItemCopies } from '../overlayItemCopies'
import { sendToShell } from '../overlayShell'
import { copiesOf } from '../overlayViews'
import { qualityClass } from '../store'
import CardTools from './CardTools.vue'
import OverlayPlace from './OverlayPlace.vue'
import OverlaySurface from './OverlaySurface.vue'

/**
 * List of the copies of a row of the search, in its own window beside the panel: a menu, where a click on a copy opens
 * its card. The list stays open then. `itemId` is a `copiesId`: the key of the row, and the text that found it. So the
 * list holds the copies that the number of the row counts. It is never higher than its window: the copies scroll under
 * the head, which stays. The window stays where it is, so the head has no grip.
 */
const props = defineProps<{ itemId: string }>()

const row = computed(() => copiesOf(props.itemId))
const { copies, described: first, failure } = useItemCopies(() => row.value.key, { q: () => row.value.q })
const item = computed(() => first.value?.item)

const surface = useTemplateRef('surface')
const list = useTemplateRef<HTMLElement>('list')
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
      <div class="scroll">
        <ul ref="list">
          <li v-for="copy in copies" :key="copy.id">
            <button
              type="button"
              class="ghost line"
              @click="sendToShell({ type: 'openCard', itemId: row.key, copy: copy.id })"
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
/* nothing else is in the window: the list takes its whole height, and the line of the head is enough */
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
.line,
.line:hover:not(:disabled) {
  display: block;
  width: 100%;
  padding: 5px 8px;
  border: 0;
  background: none;
  color: inherit;
  text-align: left;
}
.line:hover:not(:disabled) {
  background: color-mix(in srgb, var(--gold) 12%, transparent);
}
/* inside the line: the list cuts what goes over its edges */
.line:focus-visible {
  outline-offset: -2px;
}
</style>
