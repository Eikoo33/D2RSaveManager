<script setup lang="ts">
import { computed, ref, shallowRef, useTemplateRef, watch, type Ref } from 'vue'
import { api, type ItemRecord } from '../api'
import { t, tCount } from '../i18n'
import { usePostedHeight } from '../overlayHeight'
import { moveWindow } from '../overlayMove'
import { panelOpen } from '../overlayOrders'
import { sendToShell, type PageMessage } from '../overlayShell'
import { store } from '../store'
import CardTools from './CardTools.vue'
import ItemTooltip from './ItemTooltip.vue'
import OverlayCardActions from './OverlayCardActions.vue'
import OverlayPlace from './OverlayPlace.vue'
import OverlaySurface from './OverlaySurface.vue'

/**
 * Card of an item, in its own window beside the panel. `itemId` is the key of a result of the search
 * (`ItemGroup.key`). The card describes the first copy of this group, like the row of a group in the Items tab, with
 * its buttons, then lists the copies when there are several. It is read again at each revision.
 * Its head pins, moves and closes the window. The page only asks: `pinned` comes from its address, which the window
 * changes. The window is made not to take the keyboard: nothing here may need a key. While the panel is folded, the
 * mouse goes through the window to the game: the card then has no button.
 * The card is never higher than its window. The copies give their height first, then the text of the item: both scroll
 * inside the card, whose head and buttons stay.
 */
const props = defineProps<{ itemId: string; pinned: boolean }>()
const send = (message: PageMessage) => sendToShell(message, props.itemId)

/** copies of the item, null before the first answer, empty when the saves no longer hold any */
const copies = shallowRef<ItemRecord[] | null>(null)
/** why the last reading failed, empty when it did not */
const failure = ref('')
const described = computed(() => (failure.value ? undefined : copies.value?.[0]))

/** number of the last reading: the answer of an older one is out of date */
let lastReading = 0
/** item first read under this key */
let firstRead: ItemRecord | undefined

/**
 * whether the first copy read is still the item of the card. A key `item:<owner>#<number>` holds the number of the item
 * in its file, which the next save can give to another item: only the content tells it, or the code of a stack (runes,
 * gems, materials), whose quantity changes. Eight digits are not a number, but the identifier that the game gave to a
 * duplicated item
 */
function isSameItem([first]: ItemRecord[]) {
  firstRead ??= first
  if (!first || !/#\d{1,7}$/.test(props.itemId)) return true
  const isStack = first.compact && first.item.quantity !== null
  return first.contentHash === firstRead.contentHash || (isStack && first.item.code === firstRead.item.code)
}

async function read() {
  const reading = ++lastReading
  try {
    // without a key, the search would answer every item
    const entries = props.itemId.trim() ? (await api.items({ key: props.itemId })).entries : []
    if (reading !== lastReading) return
    const found = entries.flatMap((group) => group.items)
    copies.value = isSameItem(found) ? found : []
    failure.value = ''
  } catch (e) {
    if (reading === lastReading) failure.value = (e as Error).message
  }
}

watch(
  () => props.itemId,
  () => {
    copies.value = null
    failure.value = ''
    firstRead = undefined
    void read()
  },
  { immediate: true },
)
watch(() => store.revision, read)
// a failed reading is tried again at each status that the backend answers: the revision does not change when it comes
// back with the same saves
watch(
  () => store.status,
  () => {
    if (failure.value) void read()
  },
)

const surface = useTemplateRef('surface')
const text = useTemplateRef('text')
const actions = useTemplateRef('actions')
const list = useTemplateRef<HTMLElement>('list')
/** root element of a component of the card */
const rootOf = (component: Readonly<Ref<{ $el: HTMLElement } | null>>) =>
  computed(() => component.value?.$el)
usePostedHeight(rootOf(surface), [rootOf(text), rootOf(actions), list])
</script>

<template>
  <OverlaySurface
    ref="surface"
    kind="card"
    :title="t('itemCard.label')"
    :bare="panelOpen === false"
    :data-item="itemId"
    @press="moveWindow($event, send)"
  >
    <template v-if="described" #title><OverlayPlace class="described" :copy="described" /></template>
    <template #tools>
      <CardTools
        pinnable
        :pinned="pinned"
        closable
        @pin="send({ type: pinned ? 'unpinCard' : 'pinCard' })"
        @close="send({ type: 'closeCard' })"
      />
    </template>
    <p v-if="failure" class="note error-text">{{ failure }}</p>
    <p v-else-if="!copies" class="note faint">{{ t('loading') }}</p>
    <p v-else-if="!described" class="note">{{ t('overlay.itemGone') }}</p>
    <template v-else>
      <div class="text"><ItemTooltip ref="text" :item="described.item" /></div>
      <OverlayCardActions ref="actions" :key="described.id" :item="described" />
      <section v-if="copies.length > 1" class="copies">
        <h3 class="sub-title">{{ tCount('unique.copies', copies.length, { n: copies.length }) }}</h3>
        <div class="scroll">
          <ul ref="list">
            <li v-for="copy in copies" :key="copy.id" :aria-current="copy === described || undefined">
              <OverlayPlace :copy="copy" />
            </li>
          </ul>
        </div>
      </section>
    </template>
  </OverlaySurface>
</template>

<style scoped>
/* room for the pin and the ✕, in the corner of the head */
.described {
  flex: 1;
  padding-right: 56px;
}
.note {
  margin: 0;
  padding: 14px 16px;
  text-align: center;
}
/* the last part to give its height: the head and the buttons stay in view */
.text {
  min-height: 0;
  overflow: hidden auto;
}
/* the width of the card, with or without a scroll bar: the bar is over the padding, and never cuts the lines elsewhere */
.text > .tooltip {
  width: 100cqw;
}
/* it gives nearly the whole missing height, down to its title and a copy and a half */
.copies {
  display: flex;
  flex-direction: column;
  flex: 0 1000000 auto;
  min-height: 104px;
  border-top: 1px solid var(--gold-deep);
  padding: 8px 0 6px;
}
.copies h3 {
  flex: none;
  padding: 0 14px 4px;
  font-size: 13px;
  color: var(--gold);
}
/* five copies and a half, which tells that the list scrolls: the number of copies never makes the card too high */
.copies .scroll {
  max-height: 240px;
}
.copies ul {
  margin: 0;
  padding: 0 8px;
  list-style: none;
}
.copies li {
  padding: 4px 8px;
}
.copies li + li {
  border-top: 1px solid var(--border);
}
/* the copy described: the gold bar of a selection, no background over the game */
.copies li[aria-current] {
  box-shadow: inset var(--selection-bar) 0 0 var(--gold);
}
.copies li[aria-current] :deep(.owner) {
  color: var(--gold-pale);
}
</style>
