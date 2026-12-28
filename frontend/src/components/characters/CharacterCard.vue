<script setup lang="ts">
/**
 * Card of a character: portrait over the whole height with the level on it, name in the colour of the class, class and
 * state badges, number of items, date of the save. It can be selected (checkbox on hover) and dragged to a folder.
 * The parent decides what the click, the checkbox and the drag do.
 */
import { computed } from 'vue'
import type { CharacterInfo } from '../../api'
import { isMule } from '../../store'
import { formatDate, t, tCount } from '../../i18n'
import { nameSize } from '../../characterName'
import { CLASS_IMAGE, classColor } from '../../classIcons'
import HomonymBadge from '../common/owner/HomonymBadge.vue'
import HardcoreBanner from '../common/owner/HardcoreBanner.vue'

defineProps<{
  character: CharacterInfo
  selected?: boolean
}>()

defineEmits<{
  click: [event: MouseEvent]
  /** click on the checkbox */
  toggle: [event: MouseEvent]
  dragstart: [event: DragEvent]
}>()

/** text of the level around its number, which is written larger: its place depends on the language */
const levelText = computed(() => t('chars.level', { n: '|' }).split('|'))
</script>

<template>
  <article
    class="card character-card hover-check-host"
    :class="{ selected, hardcore: character.hardcore }"
    draggable="true"
    @dragstart="$emit('dragstart', $event)"
    @click="$emit('click', $event)"
  >
    <!-- hardcore: the red banner of the game, hanging from the top right corner (it replaces the "HC" badge) -->
    <HardcoreBanner v-if="character.hardcore" />
    <label class="check hover-check" @click.stop>
      <input type="checkbox" :checked="selected" @click="$emit('toggle', $event)" />
    </label>
    <!-- the bar of its left edge is in the colour of the class -->
    <div class="portrait" :style="{ borderColor: classColor(character.classId) }">
      <img
        v-if="CLASS_IMAGE[character.classId]"
        class="avatar"
        :src="CLASS_IMAGE[character.classId]"
        :alt="character.className"
        :title="character.className"
        draggable="false"
      />
      <div v-else class="avatar" aria-hidden="true" :style="{ color: classColor(character.classId) }">
        {{ character.className.slice(0, 2) }}
      </div>
    </div>
    <div class="info">
      <div
        class="name character-name"
        :class="nameSize(character.name)"
        :style="{ color: classColor(character.classId) }"
      >
        {{ character.name }}
      </div>
      <div class="tags">
        <span class="class muted">{{ character.className }}</span>
        <!-- drawn on the portrait, read after the class -->
        <span class="level"
          >{{ levelText[0] }}<span class="number">{{ character.level }}</span
          >{{ levelText[1] }}</span
        >
        <span v-if="isMule(character.name)" class="badge mule">{{ t('mule.badge') }}</span>
        <!-- badge of the parent (free room of a mule) -->
        <slot />
        <span v-if="character.hardcore && character.dead" class="badge dead">{{ t('dead') }}</span>
        <span v-if="character.ladder" class="badge">{{ t('ladder') }}</span>
        <span v-if="character.error" class="badge warn" :title="character.error">{{ t('partial') }}</span>
        <HomonymBadge v-if="character.homonymFolders.length" :folders="character.homonymFolders" />
      </div>
      <div class="items faint">{{ tCount('count.items', character.itemCount, { n: character.itemCount }) }}</div>
      <div class="date faint">{{ formatDate(character.lastModified) }}</div>
    </div>
  </article>
</template>

<style scoped>
/* worn metal (textures.css), in a dark groove. Its content gives its height. The variables are the sizes of the name
   (.character-name of style.css) */
.card {
  --name: 15.5px;
  --name-long: 14px;
  --name-longest: 13px;
  position: relative;
  display: flex;
  min-height: 104px;
  border-radius: var(--radius);
  border: 1px solid var(--border-strong);
  box-shadow: inset 0 0 0 1px var(--black);
  cursor: pointer;
  user-select: none;
  transition:
    border-color 0.12s,
    transform 0.12s,
    box-shadow 0.12s;
}
.card:hover {
  border-color: var(--gold-dim);
  transform: translateY(-1px);
  box-shadow:
    inset 0 0 0 1px var(--black),
    0 6px 18px rgba(0, 0, 0, 0.35);
}
.card.selected {
  border-color: var(--gold);
  background: linear-gradient(180deg, var(--panel-3), var(--panel-2));
  box-shadow: inset 0 0 0 1px var(--gold-dim);
}
.check {
  display: flex;
  position: absolute;
  top: 10px;
  right: 10px;
}
/* hardcore banner: against the top edge, 8 px from the right edge; the checkbox moves to its left */
.hc-banner {
  position: absolute;
  top: -1px;
  right: 8px;
  width: 20px;
  height: 28px;
}
.card.hardcore .check {
  right: 35px;
}
.check input {
  width: 16px;
  height: 16px;
  margin: 0;
  accent-color: var(--gold);
  cursor: pointer;
}
/* portrait over the whole height, melting into the metal; the bar of the class on its left edge */
.portrait {
  position: relative;
  flex: none;
  width: 100px;
  margin: 2px 0 2px 2px;
  border-left: 3px solid;
  overflow: hidden;
}
/* the file is 100 px high: in a taller card, the portrait keeps this height and its top edge fades too */
.avatar {
  position: absolute;
  bottom: 0;
  left: 0;
  width: 100%;
  height: 100px;
  display: grid;
  place-items: center;
  font-size: 28px;
  font-weight: 700;
  object-fit: cover;
  mask:
    linear-gradient(90deg, var(--black) 55%, transparent),
    linear-gradient(transparent, var(--black) 8px);
  mask-composite: intersect;
}
/* dark veil under the level: at full strength over its whole height */
.portrait::after {
  content: '';
  position: absolute;
  inset: auto 0 0;
  height: 40px;
  background: linear-gradient(transparent, color-mix(in srgb, var(--black) 70%, transparent) 14px);
  mask: linear-gradient(90deg, var(--black) 55%, transparent);
}
.level {
  position: absolute;
  left: 10px;
  bottom: 4px;
  font-size: 11px;
  line-height: 20px;
}
.level .number {
  margin-left: 2px;
  font-size: 20px;
  font-weight: 700;
  color: #fff;
}
.info {
  min-width: 0;
  flex: 1;
  display: flex;
  flex-direction: column;
  padding: 8px 10px 8px 0;
}
/* neither the checkbox nor the banner covers the name */
.name {
  line-height: 21px;
  padding-right: 20px;
}
/* the banner takes room: a long name is smaller still */
.card.hardcore {
  --name-long: 13px;
  --name-longest: 12px;
}
.card.hardcore .name {
  padding-right: 44px;
}
.tags {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 2px 6px;
}
.items {
  margin-top: auto;
  padding-top: 5px;
}
.items,
.date {
  font-size: 12px;
}
</style>
