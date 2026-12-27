<script setup lang="ts">
import { computed } from 'vue'
import type { CharacterInfo, StashInfo } from '../../../api'
import { CLASS_IMAGE, classColor } from '../../../classIcons'
import { t } from '../../../i18n'
import { ownerLabel } from '../../../ownerLabel'
import { isMule } from '../../../store'

/**
 * Title strip of the window of an owner of the Transfer tab. A character: its portrait, its name in the colour of its
 * class (followed by its folder when it is archived), its class and its level, and the badge of a mule. A shared stash:
 * its name alone.
 */
const props = defineProps<{ owner: CharacterInfo | StashInfo }>()

const character = computed(() => ('classId' in props.owner ? props.owner : null))
</script>

<template>
  <h2 class="owner-title window-title">
    <template v-if="character">
      <img
        v-if="CLASS_IMAGE[character.classId]"
        class="portrait"
        :src="CLASS_IMAGE[character.classId]"
        alt=""
        :style="{ borderColor: classColor(character.classId) }"
        draggable="false"
      />
      <span v-else class="portrait" aria-hidden="true">{{ character.className.slice(0, 2) }}</span>
      <span class="name" :style="{ color: classColor(character.classId) }">{{ ownerLabel(character) }}</span>
      <span class="level">{{ t('detail.levelLine', { cls: character.className, n: character.level }) }}</span>
      <span v-if="isMule(character.name)" class="badge mule">{{ t('mule.badge') }}</span>
    </template>
    <span v-else class="name">{{ owner.name }}</span>
  </h2>
</template>

<style scoped>
/* on the left of the strip, on one line; a long name wraps. As high as the note of the buffer, next to it */
.owner-title {
  display: flex;
  align-items: center;
  gap: 10px;
  min-height: 48px;
}
.portrait {
  width: 30px;
  height: 30px;
  flex: none;
  display: grid;
  place-items: center;
  object-fit: cover;
  font-size: 12px;
  background: var(--bg);
  border: 1px solid var(--border-strong);
}
.name {
  min-width: 0;
  font-size: 17px;
  letter-spacing: 0.06em;
}
.level,
.badge {
  flex: none;
  font-family: var(--body);
  font-weight: 400;
  letter-spacing: normal;
}
.level {
  font-size: 13.5px;
  color: var(--text);
}
</style>
