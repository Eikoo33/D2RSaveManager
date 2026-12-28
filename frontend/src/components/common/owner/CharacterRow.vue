<script setup lang="ts">
/**
 * Row of a character in a narrow list, in the style of the cards (CharacterCard): small portrait with the bar of the
 * class, name in the colour of the class, then the class and the level under it. Only the alerts (dead, partial read,
 * namesakes) have a mark; the other states are on the card and on the sheet. The parent decides what the click, the
 * checkbox and the drag do, as for the card.
 */
import type { CharacterInfo } from '../../../api'
import { t } from '../../../i18n'
import { nameSize } from '../../../characterName'
import { CLASS_IMAGE, classColor } from '../../../classIcons'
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
      :style="{ borderColor: classColor(character.classId) }"
      draggable="false"
    />
    <span v-else class="portrait" aria-hidden="true" :style="{ borderColor: classColor(character.classId) }">{{
      character.className.slice(0, 2)
    }}</span>
    <div class="texts">
      <div
        class="name character-name"
        :class="nameSize(character.name)"
        :title="character.name"
        :style="{ color: classColor(character.classId) }"
      >
        {{ character.name }}
      </div>
      <div class="second">
        <span class="class muted" :title="character.className"
          >{{ character.className }} · {{ t('chars.level', { n: character.level }) }}</span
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
      </div>
    </div>
    <label class="check hover-check" @click.stop>
      <input type="checkbox" :checked="selected" @click="$emit('toggle', $event)" />
    </label>
  </article>
</template>

<style scoped>
/* worn metal (textures.css), in a dark groove, as on a card. The portrait lies on its left edge */
.character-row {
  position: relative;
  display: flex;
  align-items: center;
  min-height: 46px;
  padding: 3px 0;
  container: character-row / inline-size;
  border: 1px solid var(--border);
  box-shadow: inset 0 0 0 1px var(--black);
  cursor: pointer;
  user-select: none;
}
.character-row:hover {
  border-color: var(--border-strong);
}
.character-row.selected {
  background: var(--chosen-bg);
}
.character-row.open:not(.selected) {
  background: var(--panel-2);
}
/* gold frame of the open sheet, visible on a ticked row too */
.character-row.open {
  border-color: var(--gold);
  box-shadow: inset 0 0 0 1px var(--gold-dim);
}
/* the bar of the class on its left edge; it melts into the metal */
.portrait {
  position: absolute;
  top: 0;
  left: 0;
  width: 65px;
  height: 100%;
  display: grid;
  place-items: center;
  object-fit: cover;
  object-position: center 22%;
  font-size: 15px;
  font-weight: 700;
  border-left: 3px solid;
  mask: linear-gradient(90deg, var(--black) 55%, transparent);
}
/* the variables are the sizes of the name (.character-name of style.css) */
.texts {
  --name: 14px;
  --name-long: 13px;
  --name-longest: 13px;
  flex: 1;
  min-width: 0;
  margin-left: 66px;
}
.name {
  line-height: 17.5px;
}
/* the class and the level, then the marks, on another line when they do not fit */
.second {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 1px 5px;
  font-size: 12px;
  line-height: 1.25;
}
.badge {
  padding: 0 4px;
}
.check {
  display: flex;
  flex: none;
  margin: 0 8px;
}
.check input {
  width: 16px;
  height: 16px;
  margin: 0;
  accent-color: var(--gold);
  cursor: pointer;
}
/* narrow list (236 px): a narrower portrait and tighter gaps leave their room to the longest names */
@container character-row (width < 210px) {
  .portrait {
    width: 56px;
  }
  .texts {
    --name-longest: 12px;
    margin-left: 57px;
  }
  .check {
    margin: 0 5px 0 4px;
  }
}
</style>
