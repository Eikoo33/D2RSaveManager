<script setup lang="ts">
import { ref, shallowRef, watch, type Ref } from 'vue'
import { api, type CollectionEntry, type ReferenceItem } from '../../api'
import { entryTone } from '../../collectionWall'
import { useDraggableCard, type Offset } from '../../draggableCard'
import { t } from '../../i18n'
import { store } from '../../store'
import CardTools from '../common/item-card/CardTools.vue'
import ReferenceItemText from '../common/item-card/ReferenceItemText.vue'

/**
 * Card of a missing unique or set item of the collection wall: the item described from the game tables
 * (`ReferenceItemText`), under a band that says that it is missing. It reads the item by the key of the entry, and
 * again at each revision; the text shown stays until the next one. Before the first answer or after a failure, the name
 * of the entry with "Loading…" or the message. A floating dialog like `CollectionEntryDetail`: it moves by its band,
 * takes the focus, ✕ emits `close`, and it has a pin when the page listens to `pin`.
 */
const props = defineProps<{
  entry: CollectionEntry
  /** pinned card, which stays when another entry is chosen */
  pinned?: boolean
  /** listener of `pin`, declared as a prop to know whether the page can pin the card */
  onPin?: () => void
  /** move of the card, kept by its page */
  offset?: Ref<Offset>
}>()
const emit = defineEmits<{ close: []; pin: [] }>()

const card = ref<HTMLElement | null>(null)
const { dragging, style, startDrag } = useDraggableCard(card, () => true, props.offset)

const item = shallowRef<ReferenceItem>()
const error = ref('')
/** number of the last request: the answer and the failure of an older one are dropped */
let lastRequest = 0
async function load() {
  const request = ++lastRequest
  try {
    const answer = await api.reference(props.entry.key)
    if (request !== lastRequest) return
    item.value = answer
    error.value = ''
  } catch (e) {
    if (request === lastRequest) error.value = (e as Error).message
  }
}
watch(() => store.revision, load, { immediate: true })
</script>

<template>
  <section
    ref="card"
    class="entry-detail floats"
    :class="{ dragging }"
    :style="style"
    tabindex="-1"
    role="dialog"
    :aria-label="entry.name"
  >
    <header class="head grip" @pointerdown="startDrag">
      <span class="state">{{ t('collection.wall.legend.missing') }}</span>
      <CardTools :pinnable="!!onPin" :pinned="pinned" closable @pin="emit('pin')" @close="emit('close')" />
    </header>
    <ReferenceItemText v-if="item && !error" :item="item" />
    <div v-else class="unread">
      <div class="name" :class="entryTone(entry.key)">{{ entry.name }}</div>
      <p v-if="error" class="error-text">{{ error }}</p>
      <p v-else class="loading muted">{{ t('loading') }}</p>
    </div>
  </section>
</template>

<style scoped>
.entry-detail:focus-visible {
  outline: 2px solid var(--gold);
  outline-offset: 1px;
}
/* room for the mark of the grip on the left, for the buttons on the right */
.head {
  position: relative;
  padding: 9px 68px 8px 20px;
  border-bottom: 1px solid var(--border);
  color: var(--muted);
  font-size: 13.5px;
}
/* the name at the place and at the size that it has in the text of the item */
.unread {
  padding: 10px 14px 12px;
  text-align: center;
  font-size: 13.5px;
}
.name {
  font-size: 17px;
  font-weight: 600;
}
.unread p {
  margin: 6px 0 0;
}
</style>
