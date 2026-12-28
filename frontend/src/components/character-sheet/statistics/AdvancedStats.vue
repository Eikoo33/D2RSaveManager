<script setup lang="ts">
import { computed } from 'vue'
import type { AdvancedStatLine } from '../../../api'
import { t } from '../../../i18n'
import SourcedValue from './SourcedValue.vue'

/**
 * Advanced statistics of a wearer (character or mercenary), in the order received, or a dash without any line. They are
 * the lines of the Advanced Stats screen of the game, plus those of the auras, the chances to cast and the
 * reanimations, which the application adds. A line is the text of the game, in the language of the items. It opens
 * its detail by source like any value of the sheet; the sources of a text without a number are only named.
 * The lines that the passive skills change or add follow, under their title.
 */
const props = withDefaults(
  defineProps<{
    lines: AdvancedStatLine[]
    /** lines that the skills change or add, their values with the items included */
    withSkills?: AdvancedStatLine[]
  }>(),
  { withSkills: () => [] },
)
/** item of a source to show (its `ItemRecord.id`), clicked in the pinned detail of a line */
const emit = defineEmits<{ pick: [itemId: string] }>()

const lists = computed(() => [
  { skilled: false, lines: props.lines },
  ...(props.withSkills.length ? [{ skilled: true, lines: props.withSkills }] : []),
])
</script>

<template>
  <template v-for="list in lists" :key="String(list.skilled)">
    <h5 v-if="list.skilled">{{ t('stats.withSkills') }}</h5>
    <ul v-if="list.lines.length">
      <li v-for="l in list.lines" :key="`${l.stat}:${l.layer}`">
        <SourcedValue tag="span" :lines="l.sources" :total="l.numbered ? l.value : null" @pick="emit('pick', $event)">{{
          l.text
        }}</SourcedValue>
      </li>
    </ul>
    <p v-else class="none faint">—</p>
  </template>
</template>

<style scoped>
/* title of the lines of the skills, like the header of a table of statistics */
h5 {
  margin: 8px 4px 2px;
  font-size: 11px;
  font-weight: normal;
  color: var(--muted);
}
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
