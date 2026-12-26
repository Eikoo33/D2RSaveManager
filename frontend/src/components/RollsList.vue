<script setup lang="ts">
import { computed } from 'vue'
import type { DescribedItem } from '../api'
import { tItem } from '../i18n'
import { rollLines, type RollLine } from '../rolls'

/**
 * Rolls of a unique or set item, the values that the game picked in a range: one line each, with the text of the card,
 * a bar for the place of the value in its range, the value and the two ends. A value out of its range or missing has a
 * word in place of the bar: this is no error, the item was made with older rules. The value is the one of the item
 * without its sockets, so it can be lower than the one of the text. Shared by `RollsPanel` and `OverlayCard`.
 */
const props = defineProps<{ item: DescribedItem }>()

const lines = computed(() => rollLines(props.item))
/** "30–50"; the dash of a negative range stands apart from the minus signs */
const ends = ({ min, max }: RollLine) => (min < 0 ? `${min} – ${max}` : `${min}–${max}`)
/** why a value has no place in its range */
const gap = (line: RollLine) => (line.value === null ? 'missing' : 'outOfRange')
</script>

<template>
  <ul class="rolls">
    <li v-for="(line, i) in lines" :key="i" :class="{ missing: line.value === null }">
      <div class="text">{{ line.text ?? tItem('tip.rolls.sockets') }}</div>
      <div class="figures">
        <span v-if="line.position !== null" class="track" aria-hidden="true"
          ><span class="fill" :style="{ width: `${line.position * 100}%` }"></span
        ></span>
        <span v-else class="mark" :title="tItem(`tip.rolls.${gap(line)}Help`)">{{ tItem(`tip.rolls.${gap(line)}`) }}</span>
        <span v-if="line.value !== null" class="value">{{ line.value }}</span>
        <span class="ends">{{ ends(line) }}</span>
      </div>
    </li>
  </ul>
</template>

<style scoped>
.rolls {
  margin: 0;
  padding: 2px 6px 6px;
  list-style: none;
}
li {
  padding: 5px 6px 6px;
}
li + li {
  border-top: 1px solid var(--border);
}
.text {
  font-size: 13px;
  line-height: 1.35;
  color: var(--q-magic);
  overflow-wrap: anywhere;
}
/* its text gives the lowest value of the range, which the item does not have */
.missing .text {
  color: var(--muted);
}
.figures {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 2px;
  font-size: 13px;
}
.track,
.mark {
  flex: 1;
  min-width: 0;
}
/* the game shows through the track in the overlay */
.track {
  height: 6px;
  border: 1px solid var(--border-strong);
  background: color-mix(in srgb, var(--black) 50%, transparent);
}
.fill {
  display: block;
  height: 100%;
  background: var(--gold);
}
.mark,
.ends {
  color: var(--muted);
}
.mark {
  font-style: italic;
}
/* two columns of figures whatever their length: the bars end at the same place */
.value {
  min-width: 26px;
  font-weight: 600;
  text-align: right;
}
.ends {
  min-width: 60px;
  text-align: right;
  white-space: nowrap;
}
</style>
