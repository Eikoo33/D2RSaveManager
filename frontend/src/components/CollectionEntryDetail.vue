<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import type { CollectionCopy, CollectionEntry, FindOrigin } from '../api'
import { entryTone, groupCopies } from '../collectionWall'
import { formatDate, t, tCount } from '../i18n'
import { useDraggableCard } from '../draggableCard'
import CollectionPicture from './CollectionPicture.vue'
import FolderBadge from './FolderBadge.vue'
import OwnerLink from './OwnerLink.vue'

/**
 * Detail of a found entry of the collection wall: its picture and its name, its find (date, origin, source), then where
 * its copies are according to the last scan, one short line each, those socketed in the same item on one line followed
 * by "×n" (`groupCopies`). A place too long for its line is shortened: the tip of the line gives it whole. Each line
 * opens the sheet of its owner on the item (`OwnerLink`); an entry no longer owned says that none is left. The panel
 * takes the focus (`tabindex="-1"`); ✕ emits `close`. It is docked in its page, square; with `floating`, it is rounded
 * and moves by its head.
 */
const props = defineProps<{ entry: CollectionEntry; originLabels: Record<FindOrigin, string>; floating?: boolean }>()
const emit = defineEmits<{ close: [] }>()

const titleId = useId()
const card = ref<HTMLElement | null>(null)
const { dragging, style, startDrag } = useDraggableCard(card, () => props.floating)
const find = computed(() => props.entry.find!)
const lines = computed(() => groupCopies(props.entry.copies))

/** location of a copy; the one of a socketed item names the item that holds it */
const place = (c: CollectionCopy) =>
  c.socketedIn ? `${c.locationLabel} · ${t('collection.detail.socketedIn', { item: c.socketedIn })}` : c.locationLabel
</script>

<template>
  <section
    ref="card"
    class="entry-detail"
    :class="{ floats: floating, dragging }"
    :style="style"
    tabindex="-1"
    :aria-labelledby="titleId"
  >
    <header class="head" :class="{ grip: floating }" @pointerdown="startDrag">
      <div class="heading">
        <CollectionPicture class="picture" :entry="entry" />
        <h3 :id="titleId" :class="entryTone(entry.key)">{{ entry.name }}</h3>
      </div>
      <button class="ghost close" type="button" :title="t('close')" :aria-label="t('close')" @click="emit('close')">
        ✕
      </button>
    </header>
    <dl class="facts">
      <div>
        <dt>{{ t('collection.detail.foundAt') }}</dt>
        <dd>{{ formatDate(find.foundAt) }}</dd>
      </div>
      <div>
        <dt>{{ t('collection.detail.origin') }}</dt>
        <dd>{{ originLabels[find.origin] }}</dd>
      </div>
      <div v-if="find.source">
        <dt>{{ t('collection.detail.source') }}</dt>
        <dd>{{ find.source }}</dd>
      </div>
    </dl>
    <template v-if="entry.copies.length > 0">
      <h4 class="copies-title">{{
        tCount('collection.detail.copies', entry.copies.length, { n: entry.copies.length })
      }}</h4>
      <ul class="copies">
        <li v-for="{ copy: c, count } in lines" :key="c.itemId">
          <OwnerLink
            class="owner"
            :title="`${c.ownerName} · ${place(c)}`"
            :owner-type="c.ownerType"
            :owner-id="c.ownerId"
            :name="c.ownerName"
            :item-id="c.itemId"
            :detail="place(c)"
          />
          <span v-if="count > 1" class="times faint">{{ ' ' }}×{{ count }}</span>
          <span v-if="c.ownerClass" class="class faint">{{ ' ' }}({{ c.ownerClass }})</span>
          <FolderBadge v-if="c.archived">{{ c.folder }}</FolderBadge>
        </li>
      </ul>
      <p class="help field-hint">{{ t('collection.detail.help') }}</p>
    </template>
    <p v-else class="no-copy muted">{{ t('collection.detail.noCopy') }}</p>
  </section>
</template>

<style scoped>
.entry-detail {
  padding: 12px 16px 14px;
  font-size: 13.5px;
}
/* docked in its page: the square frame of the panels; floating, the look of .floats (style.css) */
.entry-detail:not(.floats) {
  border: 1px solid var(--gold-deep);
  background: var(--well);
}
/* the mark of the grip is in the padding of the card */
.head.grip::before {
  top: -4px;
  left: -10px;
}
.entry-detail:focus-visible {
  outline: 2px solid var(--gold);
  outline-offset: 1px;
}
.head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 8px;
}
/* the picture before the name; the runes of a long runeword push the name under them */
.heading {
  display: flex;
  flex: 1;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 10px;
  min-width: 0;
}
.picture {
  --pic-width: 40px;
  --pic-height: 40px;
  min-width: 40px;
}
h3 {
  flex: 1 1 110px;
  margin: 0;
  font-size: 17px;
  line-height: 1.2;
}
.facts {
  margin: 10px 0 0;
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  gap: 3px 10px;
}
.facts > div {
  display: contents;
}
dt {
  color: var(--muted);
}
dd {
  margin: 0;
}
.copies-title {
  margin: 12px 0 4px;
  padding-top: 10px;
  border-top: 1px solid var(--border);
  font-size: 12.5px;
  letter-spacing: 0.08em;
  color: var(--gold);
}
.copies {
  list-style: none;
  margin: 0;
  padding: 0 0 0 8px;
  border-left: 2px solid var(--gold-deep);
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 4px;
  font-size: 12.5px;
}
/* never more than one line per copy: a long place is shortened, before what follows it */
.copies li {
  display: flex;
  align-items: baseline;
  gap: 4px;
}
.copies li > :not(.owner) {
  flex: none;
}
.owner {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.owner :deep(.name) {
  color: var(--gold-pale);
}
.owner :deep(.detail) {
  color: var(--muted);
}
.help {
  margin-top: 8px;
}
.no-copy {
  margin: 14px 0 0;
}
</style>
