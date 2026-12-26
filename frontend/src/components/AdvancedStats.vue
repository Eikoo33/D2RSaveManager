<script setup lang="ts">
import type { AdvancedStatLine } from '../api'
import SourcedValue from './SourcedValue.vue'

/**
 * Advanced statistics of a wearer (character or mercenary): the lines of the Advanced Stats screen of the game, in the
 * order received, or a dash without any line. A line is the text of the game, in the language of the items. It opens
 * its detail by source like any value of the sheet; the sources of a text without a number are only named.
 */
defineProps<{ lines: AdvancedStatLine[] }>()
/** item of a source to show (its `ItemRecord.id`), clicked in the pinned detail of a line */
const emit = defineEmits<{ pick: [itemId: string] }>()
</script>

<template>
  <ul v-if="lines.length">
    <li v-for="l in lines" :key="`${l.stat}:${l.layer}`">
      <SourcedValue tag="span" :lines="l.sources" :total="l.numbered ? l.value : null" @pick="emit('pick', $event)">{{
        l.text
      }}</SourcedValue>
    </li>
  </ul>
  <p v-else class="none faint">—</p>
</template>

<style scoped>
ul {
  margin: 0;
  padding: 0;
  list-style: none;
  font-size: 12.5px;
}
/* the whole row opens the detail; a long text goes on under itself, and the sheet never scrolls sideways */
li > * {
  display: block;
  padding: 2px 4px;
}
/* the detail opens under the start of the text, which is on the left */
li :deep(.sources) {
  right: auto;
  left: 0;
}
.none {
  margin: 2px 4px;
}
</style>
