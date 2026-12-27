<script setup lang="ts">
import { computed, useTemplateRef, watch, type Ref } from 'vue'
import type { DescribedItem } from '../../api'
import { type CardTab, useCardTabs } from '../../cardTabs'
import { t, tCount } from '../../i18n'
import { usePostedHeight } from '../../overlayHeight'
import { useItemCopies } from '../../overlayItemCopies'
import { moveWindow } from '../../overlayMove'
import { panelOpen } from '../../overlayOrders'
import { sendToShell, type PageMessage } from '../../overlayShell'
import { useSetInfo } from '../../setInfo'
import { qualityClass, store } from '../../store'
import CardTabs from '../common/item-card/CardTabs.vue'
import CardTools from '../common/item-card/CardTools.vue'
import ItemTooltip from '../common/item-card/ItemTooltip.vue'
import OverlayCardActions from './OverlayCardActions.vue'
import OverlayCardSet from './OverlayCardSet.vue'
import OverlayPlace from './OverlayPlace.vue'
import OverlaySurface from './OverlaySurface.vue'
import RollsList from '../common/item-card/RollsList.vue'

/**
 * Card of an item, in its own window beside the panel. `itemId` is the key of a result of the search
 * (`ItemGroup.key`). The card describes the copy `copyId` of this group (`ItemRecord.id`), and never another one in its
 * place. Under it are the buttons of this copy, then the part of the open tab: its rolls or the pieces of its set. The
 * other copies are in the list beside the panel (OverlayCopiesList). There is no tab bar for a single part. The card is
 * read again at each revision.
 * Its head names the item, then tells where the copy is. It pins, moves and closes the window. The page only asks:
 * `pinned` comes from its address, which the window changes. The window is made not to take the keyboard: nothing here
 * may need a key. While the panel is folded, the mouse goes through the window to the game: the card then has no
 * button.
 * The card is never higher than its window. The open tab gives its height first, then the text of the item: both scroll
 * inside the card, whose head, buttons and tabs stay.
 */
const props = defineProps<{ itemId: string; copyId: string; pinned: boolean }>()
const send = (message: PageMessage) => sendToShell(message, { itemId: props.itemId, copy: props.copyId })

const { copies, described, failure } = useItemCopies(() => props.itemId, { copyId: () => props.copyId })

const toneOf = ({ quality, runeword, category }: DescribedItem) => qualityClass(quality, runeword, category)

/** the same set while its item is read again */
const setKey = computed(() => described.value?.item.setKey)
const { info: set, failure: setFailure, load: readSet } = useSetInfo(() => setKey.value)

// a failed reading is tried again at each status that the backend answers, like the one of the item (useItemCopies)
watch(
  () => store.status,
  () => {
    if (setFailure.value) void readSet()
  },
)

/** tabs that have something to show */
const tabs = computed(() => {
  const shown: CardTab[] = []
  if (described.value?.item.rolls) shown.push('rolls')
  if (described.value?.item.setKey) shown.push('set')
  return shown
})
const { open: tab, role: panelRole } = useCardTabs(() => tabs.value)
/** the mouse is for the game: the part of the open tab stays, without the bar, which keeps no room */
const folded = computed(() => panelOpen.value === false)
const partRole = computed(() => (folded.value ? undefined : panelRole.value))
const rollCount = computed(() => described.value!.item.rolls!.length)

const surface = useTemplateRef('surface')
const text = useTemplateRef('text')
const actions = useTemplateRef('actions')
const rolls = useTemplateRef('rolls')
const setPart = useTemplateRef('setPart')
/** root element of a component of the card */
const rootOf = (component: Readonly<Ref<{ $el: HTMLElement } | null>>) =>
  computed(() => component.value?.$el)
usePostedHeight(rootOf(surface), [
  rootOf(text),
  rootOf(actions),
  rootOf(rolls),
  computed(() => setPart.value?.pieces),
])
</script>

<template>
  <OverlaySurface
    ref="surface"
    kind="card"
    :title="t('itemCard.label')"
    :bare="folded"
    :data-item="itemId"
    @press="moveWindow($event, send)"
  >
    <template v-if="described" #title>
      <div class="described">
        <div class="item-name" :class="toneOf(described.item)">{{ described.item.name }}</div>
        <OverlayPlace :copy="described" />
      </div>
    </template>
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
      <OverlayCardActions ref="actions" :item="described" />
      <CardTabs v-if="!folded" v-model="tab" :tabs="tabs" />
      <section v-if="tab === 'rolls'" :role="partRole" class="card-part">
        <h3 class="sub-title">{{ tCount('rolls.count', rollCount, { n: rollCount }) }}</h3>
        <div class="scroll"><RollsList ref="rolls" :item="described.item" /></div>
      </section>
      <OverlayCardSet
        v-else-if="tab === 'set'"
        ref="setPart"
        :role="partRole"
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
  min-width: 0;
  padding-right: 56px;
  overflow-wrap: anywhere;
}
</style>
