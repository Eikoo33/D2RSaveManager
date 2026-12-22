<script setup lang="ts">
/**
 * Card of a character: portrait, name in the colour of the class, class and level, state badges, date of the save.
 * It can be selected (checkbox on hover) and dragged in the Characters tab; without these options, it is read-only
 * (characters of a backup). The parent decides what the click, the checkbox and the drag do.
 */
import type { CharacterInfo } from '../api'
import { isMule } from '../store'
import { formatDate, t, tCount } from '../i18n'
import { CLASS_COLOR, CLASS_IMAGE, classColor } from '../classIcons'
import HomonymBadge from './HomonymBadge.vue'
import HardcoreBanner from './HardcoreBanner.vue'

defineProps<{
  character: CharacterInfo
  /** selection checkbox */
  selectable?: boolean
  /** the card can be dragged (to a folder) */
  draggable?: boolean
  selected?: boolean
  /** its sheet is open */
  open?: boolean
}>()

defineEmits<{
  click: [event: MouseEvent]
  /** click on the checkbox */
  toggle: [event: MouseEvent]
  dragstart: [event: DragEvent]
}>()
</script>

<template>
  <article
    class="card"
    :class="{ 'hover-check-host': selectable, selected, open, hardcore: character.hardcore }"
    :draggable="draggable"
    @dragstart="$emit('dragstart', $event)"
    @click="$emit('click', $event)"
  >
    <!-- hardcore: the red banner of the game, hanging from the top right corner (it replaces the "HC" badge) -->
    <HardcoreBanner v-if="character.hardcore" />
    <label v-if="selectable" class="check hover-check" @click.stop>
      <input type="checkbox" :checked="selected" @click="$emit('toggle', $event)" />
    </label>
    <img
      v-if="CLASS_IMAGE[character.classId]"
      class="avatar"
      :src="CLASS_IMAGE[character.classId]"
      :alt="character.className"
      :title="character.className"
      :style="{ borderColor: CLASS_COLOR[character.classId] }"
      draggable="false"
    />
    <div v-else class="avatar" aria-hidden="true" :style="{ color: CLASS_COLOR[character.classId] }">
      {{ character.className.slice(0, 2) }}
    </div>
    <div class="info">
      <div class="name" :style="{ color: classColor(character.classId) }">{{ character.name }}</div>
      <div class="muted">{{ character.className }} · {{ t('chars.level', { n: character.level }) }}</div>
      <div class="tags">
        <span v-if="isMule(character.name)" class="badge mule">{{ t('mule.badge') }}</span>
        <!-- badge of the parent (free room of a mule) -->
        <slot />
        <span v-if="character.hardcore && character.dead" class="badge dead">{{ t('dead') }}</span>
        <span v-if="character.ladder" class="badge">{{ t('ladder') }}</span>
        <span v-if="character.gameVersion === 3" class="badge" :title="t('rotwTitle')">{{ t('rotw') }}</span>
        <span v-if="character.error" class="badge warn" :title="character.error">{{ t('partial') }}</span>
        <HomonymBadge v-if="character.homonymFolders.length" :folders="character.homonymFolders" />
        <span class="badge">{{ tCount('count.items', character.itemCount, { n: character.itemCount }) }}</span>
      </div>
      <div class="date faint">{{ formatDate(character.lastModified) }}</div>
    </div>
  </article>
</template>

<style scoped>
.card {
  position: relative;
  display: flex;
  gap: 12px;
  padding: 12px;
  border-radius: var(--radius);
  background: linear-gradient(180deg, var(--panel-2), var(--panel));
  border: 1px solid var(--border);
  cursor: pointer;
  user-select: none;
  transition:
    border-color 0.12s,
    transform 0.12s,
    box-shadow 0.12s;
}
.card:hover {
  border-color: var(--border-strong);
  transform: translateY(-1px);
  box-shadow: 0 6px 18px rgba(0, 0, 0, 0.35);
}
.card.selected {
  border-color: var(--gold);
  background: linear-gradient(180deg, var(--panel-3), var(--panel-2));
}
.card.open {
  box-shadow: 0 0 0 1px var(--gold-dim) inset;
}
.check {
  position: absolute;
  top: 8px;
  right: 8px;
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
  right: 34px;
}
.check input {
  width: 16px;
  height: 16px;
  accent-color: var(--gold);
  cursor: pointer;
}
.avatar {
  width: 44px;
  height: 44px;
  flex: none;
  display: grid;
  place-items: center;
  font-size: 17px;
  font-weight: 700;
  border-radius: var(--radius);
  background: radial-gradient(circle at 30% 30%, var(--panel-3), var(--panel));
  border: 1px solid var(--border-strong);
}
img.avatar {
  object-fit: cover;
  background: var(--bg);
}
.info {
  min-width: 0;
  flex: 1;
}
.name {
  font-size: 15.5px;
  font-weight: 600;
  color: var(--gold);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  padding-right: 18px;
}
/* neither the checkbox nor the banner covers the name */
.card.hardcore .name {
  padding-right: 44px;
}
.tags {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 6px;
}
.date {
  font-size: 11.5px;
  margin-top: 6px;
}
</style>
