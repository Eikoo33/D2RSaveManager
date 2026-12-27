<script setup lang="ts">
import { computed, ref, shallowRef, useTemplateRef, watch } from 'vue'
import { api, type ReferenceItem } from '../../api'
import { t } from '../../i18n'
import { usePostedHeight } from '../../overlayHeight'
import { useItemCopies } from '../../overlayItemCopies'
import { moveWindow } from '../../overlayMove'
import { panelOpen } from '../../overlayOrders'
import { sendToShell, type PageMessage } from '../../overlayShell'
import { catalogueKeyOf } from '../../overlayViews'
import { qualityClass, store } from '../../store'
import CardTools from '../common/item-card/CardTools.vue'
import OverlaySurface from './OverlaySurface.vue'
import ReferenceItemText from '../common/item-card/ReferenceItemText.vue'

/**
 * Card of a unique or set item whose line in the panel has no copy to show, described from the game tables. `itemId`
 * is the key of this line (`referenceId`). Its window is the one of any card: it is pinned, moved, closed and folded
 * like OverlayCard. It describes no copy: it has no owner, no button for a copy and no tab. The item is read again at
 * each revision: its text follows the language of the items.
 */
const props = defineProps<{ itemId: string; pinned: boolean }>()
const send = (message: PageMessage) => sendToShell(message, { itemId: props.itemId })
const key = computed(() => catalogueKeyOf(props.itemId))

const item = shallowRef<ReferenceItem | null>(null)
const failure = ref('')
/** whether another item holds a copy in a socket: the search of the items never finds it. Null before it is known */
const isSocketed = ref<boolean | null>(null)
/** number of the last reading: the answer of an older one is out of date */
let lastReading = 0
async function read() {
  const reading = ++lastReading
  try {
    const answer = await api.reference(key.value)
    if (reading !== lastReading) return
    item.value = answer
    failure.value = ''
    // no route gives these copies by the key: the name finds the entry
    const matches = await api.catalogue(`"${answer.name}"`)
    if (reading !== lastReading) return
    isSocketed.value = matches.some((match) => match.key === key.value && match.socketedCount > 0)
  } catch (e) {
    if (reading === lastReading) failure.value = (e as Error).message
  }
}
watch(
  key,
  () => {
    item.value = null
    isSocketed.value = null
    failure.value = ''
    void read()
  },
  { immediate: true },
)
watch(() => store.revision, read)
// a failed reading is tried again at each status that the backend answers, like the one of a copy (useItemCopies)
watch(
  () => store.status,
  () => {
    if (failure.value) void read()
  },
)

/** the copies are only read to know whether there is one: a pinned card stays while the player finds the item */
const { copies } = useItemCopies(() => key.value)
const hasNoCopy = computed(() => copies.value?.length === 0 && isSocketed.value !== null)

const surface = useTemplateRef('surface')
const text = useTemplateRef('text')
usePostedHeight(
  computed(() => surface.value?.$el as HTMLElement | undefined),
  [computed(() => text.value?.$el as HTMLElement | undefined)],
)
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
    <template v-if="item" #title>
      <span class="item-name name" :class="qualityClass(item.quality, false, item.category)">{{ item.name }}</span>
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
    <p v-else-if="!item" class="note faint">{{ t('loading') }}</p>
    <template v-else>
      <div class="text"><ReferenceItemText ref="text" :item="item" /></div>
      <p v-if="hasNoCopy" class="no-copy">{{ t(isSocketed ? 'overlay.onlySocketed' : 'overlay.noCopy') }}</p>
    </template>
  </OverlaySurface>
</template>

<style scoped src="./overlayCardPart.css"></style>
<style scoped>
/* room for the pin and the ✕, in the corner of the head */
.name {
  flex: 1;
  min-width: 0;
  padding-right: 56px;
  overflow-wrap: anywhere;
}
/* at the place of the buttons of a copy: it stays in view when the text scrolls */
.no-copy {
  flex: none;
  margin: 0;
  padding: 8px 14px;
  border-top: 1px solid var(--gold-deep);
  text-align: center;
  font-size: 13px;
  color: var(--muted);
}
</style>
