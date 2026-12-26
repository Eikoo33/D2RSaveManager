<script setup lang="ts">
import { computed, ref, shallowRef, useTemplateRef, watch, type Ref } from 'vue'
import { api, type ItemRecord } from '../api'
import { t, tCount } from '../i18n'
import { usePostedHeight } from '../overlayHeight'
import { moveWindow } from '../overlayMove'
import { panelOpen } from '../overlayOrders'
import { sendToShell, type PageMessage } from '../overlayShell'
import { useSetInfo } from '../setInfo'
import { store } from '../store'
import CardTools from './CardTools.vue'
import ItemTooltip from './ItemTooltip.vue'
import OverlayCardActions from './OverlayCardActions.vue'
import OverlayCardSet from './OverlayCardSet.vue'
import OverlayCardTabs, { type CardTab } from './OverlayCardTabs.vue'
import OverlayPlace from './OverlayPlace.vue'
import OverlaySurface from './OverlaySurface.vue'
import RollsList from './RollsList.vue'

/**
 * Card of an item, in its own window beside the panel. `itemId` is the key of a result of the search
 * (`ItemGroup.key`). The card describes the first copy of this group, like the row of a group in the Items tab, with
 * its buttons, then the part of the open tab: the copies when there are several, its rolls, the pieces of its
 * set. There is no tab bar for a single part. The card is read again at each revision.
 * Its head pins, moves and closes the window. The page only asks: `pinned` comes from its address, which the window
 * changes. The window is made not to take the keyboard: nothing here may need a key. While the panel is folded, the
 * mouse goes through the window to the game: the card then has no button.
 * The card is never higher than its window. The open tab gives its height first, then the text of the item: both scroll
 * inside the card, whose head, buttons and tabs stay.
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

/** the same set while its item is read again */
const setKey = computed(() => described.value?.item.setKey)
const { info: set, failure: setFailure, load: readSet } = useSetInfo(() => setKey.value)

// a failed reading is tried again at each status that the backend answers: the revision does not change when it comes
// back with the same saves
watch(
  () => store.status,
  () => {
    if (failure.value) void read()
    if (setFailure.value) void readSet()
  },
)

/** tabs that have something to show: a single copy has no list, the head already tells where it is */
const tabs = computed(() => {
  const shown: CardTab[] = []
  if (copies.value && copies.value.length > 1) shown.push('copies')
  if (described.value?.item.rolls) shown.push('rolls')
  if (described.value?.item.setKey) shown.push('set')
  return shown
})
/** tab chosen last. It stays chosen when the card takes another item, or for the time that its tab is gone */
const chosen = ref<CardTab>('copies')
const tab = computed(() => (tabs.value.includes(chosen.value) ? chosen.value : tabs.value[0]))
const rollCount = computed(() => described.value!.item.rolls!.length)
/** what a tab shows is a panel for the screen readers; without a bar, it is a part of the card like the others */
const panelRole = computed(() => (tabs.value.length > 1 ? 'tabpanel' : undefined))

const surface = useTemplateRef('surface')
const text = useTemplateRef('text')
const actions = useTemplateRef('actions')
const list = useTemplateRef<HTMLElement>('list')
const rolls = useTemplateRef('rolls')
const setPart = useTemplateRef('setPart')
/** root element of a component of the card */
const rootOf = (component: Readonly<Ref<{ $el: HTMLElement } | null>>) =>
  computed(() => component.value?.$el)
usePostedHeight(rootOf(surface), [
  rootOf(text),
  rootOf(actions),
  list,
  rootOf(rolls),
  computed(() => setPart.value?.pieces),
])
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
      <OverlayCardTabs :model-value="tab" :tabs="tabs" @update:model-value="chosen = $event!" />
      <section v-if="tab === 'copies'" :role="panelRole" class="card-part copies">
        <h3 class="sub-title">{{ tCount('unique.copies', copies.length, { n: copies.length }) }}</h3>
        <div class="scroll">
          <ul ref="list">
            <li v-for="copy in copies" :key="copy.id" :aria-current="copy === described || undefined">
              <OverlayPlace :copy="copy" />
            </li>
          </ul>
        </div>
      </section>
      <section v-else-if="tab === 'rolls'" :role="panelRole" class="card-part">
        <h3 class="sub-title">{{ tCount('rolls.count', rollCount, { n: rollCount }) }}</h3>
        <div class="scroll"><RollsList ref="rolls" :item="described.item" /></div>
      </section>
      <OverlayCardSet
        v-else-if="tab === 'set'"
        ref="setPart"
        :role="panelRole"
        :item="described"
        :info="set"
        :failure="setFailure"
      />
    </template>
  </OverlaySurface>
</template>

<style scoped src="./overlayCardPart.css"></style>
<style scoped>
/* room for the pin and the ✕, in the corner of the head */
.described {
  flex: 1;
  padding-right: 56px;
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
/* the copy described */
.copies li[aria-current] :deep(.owner) {
  color: var(--gold-pale);
}
</style>
