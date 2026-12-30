<script setup lang="ts">
import type { LineGap } from '../../../cardPair'
import { tItem } from '../../../i18n'

/**
 * Text of a line of a card. When the other card of its pair has another value there (`gap`), the line has the colour of
 * its card, an arrow and the distance to the other value: one number per value of the line. A screen reader hears
 * "5 less" in place of the arrow. A line that also counts what the socketed items add gives the compared values under
 * it. Without `gap`, the text is alone.
 */
defineProps<{ text: string; gap?: LineGap }>()

const ARROWS = { worse: '▼', better: '▲' }
const spoken = ({ tone, gaps }: LineGap) =>
  gaps.map((n) => (n ? tItem(`tip.gap.${tone}`, { n }) : tItem('tip.gap.same'))).join(', ')
</script>

<template>
  <span v-if="gap" class="compared" :class="gap.tone"
    >{{ text }}{{ ' '
    }}<span class="gap"
      ><span aria-hidden="true">{{ ARROWS[gap.tone] }} {{ gap.gaps.join(' / ') }}</span
      ><span class="spoken">{{ spoken(gap) }}</span></span
    ><span v-if="gap.bare" class="bare">{{ tItem('tip.bare', { n: gap.bare.join(' / ') }) }}</span></span
  >
  <template v-else>{{ text }}</template>
</template>

<style scoped>
.compared {
  display: inline-block;
  max-width: 100%;
  padding: 0 6px;
  border-radius: 4px;
}
.worse {
  color: var(--worse);
  background: var(--worse-bg);
}
.better {
  color: var(--ok);
  background: var(--better-bg);
}
.gap {
  margin-left: 4px;
  font-size: 13px;
  font-weight: 600;
  white-space: nowrap;
}
.bare {
  display: block;
  font-size: 12.5px;
}
/* for a screen reader alone */
.spoken {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
}
</style>
