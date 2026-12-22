<script setup lang="ts">
import { computed } from 'vue'
import type { CollectionEntry } from '../api'
import { entryTone, nameFit } from '../collectionWall'
import { t } from '../i18n'
import { itemTypeIcon } from '../itemTypeIcons'

/**
 * Tile of an entry of the collection wall: its image (a runeword: its runes side by side, in order), its name below, in
 * the colour of its quality, a little smaller when one of its words would leave the tile.
 * - missing: greyed, a plain image (nothing to open);
 * - found: a button that emits `open` with itself (the wall gives the focus back to it); no longer owned, a discreet
 *   mark;
 * - new find (`find.novelty`): gold border and "New".
 * `shown`: its detail is open (gold mark of the item shown, style.css).
 */
const props = defineProps<{ entry: CollectionEntry; shown?: boolean }>()
const emit = defineEmits<{ open: [tile: HTMLElement] }>()

const found = computed(() => props.entry.state !== 'missing')
const novelty = computed(() => props.entry.find?.novelty === true)
const label = computed(() =>
  t(novelty.value ? 'collection.wall.tileNew' : 'collection.wall.tile', {
    name: props.entry.name,
    state: t(`collection.wall.state.${props.entry.state}`),
  }),
)

const runeword = computed(() => props.entry.runes.length > 0)
/** size of the name: reduced when a word would leave the tile; a runeword widens its tile and keeps it */
const fit = computed(() => (runeword.value ? '' : nameFit(props.entry.name)))

/** images of the tile: the runes of a runeword, otherwise the image (or the pictogram) of the entry */
const pictures = computed(() =>
  runeword.value
    ? props.entry.runes.map((code) => itemTypeIcon(code, 'rune'))
    : [itemTypeIcon(props.entry.code!, props.entry.category!, props.entry)],
)
</script>

<template>
  <component
    :is="found ? 'button' : 'div'"
    class="tile"
    :class="[entry.state, { runeword, novelty, shown }]"
    :type="found ? 'button' : undefined"
    :role="found ? undefined : 'img'"
    :title="label"
    :aria-label="label"
    :aria-current="shown || undefined"
    @click="found && emit('open', $event.currentTarget as HTMLElement)"
  >
    <span class="pic" aria-hidden="true">
      <template v-for="(p, i) in pictures" :key="i">
        <img v-if="p.kind === 'image'" :src="p.src" alt="" />
        <svg v-else class="pic-svg" viewBox="0 0 24 24">
          <path v-for="(d, j) in p.paths" :key="j" :d="d" />
        </svg>
      </template>
    </span>
    <span class="name" :class="[entryTone(entry.key), fit]">{{ entry.name }}</span>
    <span v-if="novelty" class="new" aria-hidden="true">{{ t('collection.wall.new') }}</span>
    <svg v-if="entry.state === 'notOwned'" class="gone" viewBox="0 0 12 12" aria-hidden="true">
      <circle cx="6" cy="6" r="4.5" />
      <path d="M2.8 9.2 9.2 2.8" />
    </svg>
  </component>
</template>

<style scoped>
/* compact tile: image of 44 px, name on two lines at most; a runeword widens for its runes */
.tile {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  width: 86px;
  min-height: 86px;
  padding: 6px 4px 5px;
  border: 1px solid var(--border);
  background: var(--well);
  color: var(--text);
  font: inherit;
  text-align: center;
}
.tile.runeword {
  width: auto;
  min-width: 86px;
}
button.tile:hover {
  background: var(--panel-2);
  border-color: var(--gold-dim);
}
.pic {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 1px;
  height: 44px;
}
.pic img {
  max-width: 64px;
  max-height: 44px;
  object-fit: contain;
}
.runeword .pic img {
  width: 24px;
  height: 24px;
}
.pic-svg {
  width: 28px;
  height: 28px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.name {
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  line-clamp: 2;
  overflow: hidden;
  font-family: var(--body);
  font-size: 11.5px;
  font-weight: 600;
  line-height: 1.2;
}
/* name with a word that would leave the tile (nameFit): one, two or three steps smaller */
.name.smaller {
  font-size: 10.5px;
}
.name.smallest {
  font-size: 10px;
}
.name.tightest {
  font-size: 9.5px;
}
/* missing: grey and faded image, name in the secondary text colour */
.missing .pic {
  filter: grayscale(1);
  opacity: 0.4;
}
.missing .name {
  color: var(--muted);
  font-weight: normal;
}
/* no longer owned: dashed border and small crossed circle in the top right corner */
.notOwned {
  border-style: dashed;
  border-color: var(--border-strong);
}
.gone {
  position: absolute;
  top: 3px;
  right: 3px;
  width: 12px;
  height: 12px;
  fill: none;
  stroke: var(--muted);
  stroke-width: 1.3;
}
/* new find: gold border and "New" label, like the one of the new finds of the tab */
.tile.novelty {
  border-color: var(--gold);
}
.new {
  position: absolute;
  top: -7px;
  left: 50%;
  transform: translateX(-50%);
  padding: 0 5px;
  border: 1px solid var(--gold-dim);
  background: var(--panel-2);
  color: var(--gold);
  font-size: 9.5px;
  line-height: 13px;
  white-space: nowrap;
}
</style>
