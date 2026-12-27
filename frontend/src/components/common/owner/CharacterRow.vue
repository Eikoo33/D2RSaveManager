<script setup lang="ts">
/**
 * Row of a character in the narrow list beside an open sheet: small portrait, name in the colour of the class, class,
 * level. Only the alerts (dead, partial read, namesakes) have a mark; the other states are on the card (CharacterCard)
 * and on the sheet. The parent decides what the click, the checkbox and the drag do, as for the card.
 */
import type { CharacterInfo } from '../../../api'
import { t } from '../../../i18n'
import { CLASS_COLOR, CLASS_IMAGE, classColor } from '../../../classIcons'
import HomonymBadge from './HomonymBadge.vue'

defineProps<{
  character: CharacterInfo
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
    class="character-row hover-check-host"
    :class="{ selected, open }"
    draggable="true"
    @dragstart="$emit('dragstart', $event)"
    @click="$emit('click', $event)"
  >
    <img
      v-if="CLASS_IMAGE[character.classId]"
      class="portrait"
      :src="CLASS_IMAGE[character.classId]"
      alt=""
      :title="character.className"
      :style="{ borderColor: CLASS_COLOR[character.classId] }"
      draggable="false"
    />
    <span v-else class="portrait" aria-hidden="true">{{ character.className.slice(0, 2) }}</span>
    <span class="name" :title="character.name" :style="{ color: classColor(character.classId) }"
      >{{ character.name }}</span
    >
    <span class="class faint" :title="character.className"
      ><span class="class-name">{{ character.className }}</span></span
    >
    <span
      v-if="character.hardcore && character.dead"
      class="badge dead"
      role="img"
      :title="t('dead')"
      :aria-label="t('dead')"
      >☠</span
    >
    <span
      v-if="character.error"
      class="badge warn"
      role="img"
      :title="t('detail.partial', { error: character.error })"
      :aria-label="t('detail.partial', { error: character.error })"
      >⚠</span
    >
    <HomonymBadge v-if="character.homonymFolders.length" :folders="character.homonymFolders" compact />
    <!-- free room of a mule -->
    <slot />
    <span class="level muted">{{ t('chars.level', { n: character.level }) }}</span>
    <label class="check hover-check" @click.stop>
      <input type="checkbox" :checked="selected" @click="$emit('toggle', $event)" />
    </label>
  </article>
</template>

<style scoped>
.character-row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 4px 6px;
  border-bottom: 1px solid var(--border);
  cursor: pointer;
  user-select: none;
}
.character-row:hover {
  background: var(--panel-2);
}
.character-row.selected {
  background: var(--chosen-bg);
}
/* gold line of the open sheet, visible on a ticked row too */
.character-row.open {
  box-shadow: inset var(--selection-bar) 0 0 var(--gold);
}
.character-row.open:not(.selected) {
  background: var(--panel-2);
}
.portrait {
  width: 24px;
  height: 24px;
  flex: none;
  display: grid;
  place-items: center;
  object-fit: cover;
  font-size: 11px;
  font-weight: 700;
  background: var(--bg);
  border: 1px solid var(--border-strong);
}
.name,
.class-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.name {
  min-width: 0;
  font-size: 14.5px;
  font-weight: 600;
}
/* the class only takes the room left by the name: it is cut first. The gap before it is its own, so that the name takes
   this gap too when no room is left for the class */
.class {
  flex: 1 1 0;
  min-width: 0;
  margin-left: -8px;
  font-size: 12px;
  container: row-class / inline-size;
}
.class-name {
  display: block;
  padding-left: 8px;
}
/* under 4 letters and their ellipsis, nothing is shown; a screen reader still reads the class, and the portrait has it
   in its tooltip */
@container row-class (width < 42px) {
  .class-name {
    opacity: 0;
  }
}
.badge {
  flex: none;
  padding: 0 4px;
}
.level {
  flex: none;
  font-size: 13px;
}
.check {
  display: flex;
  flex: none;
}
.check input {
  width: 16px;
  height: 16px;
  margin: 0;
  accent-color: var(--gold);
  cursor: pointer;
}
</style>
