<script setup lang="ts">
import { computed } from 'vue'
import type { DescribedItem } from '../api'
import { itemBadges } from '../itemBadges'

/** Status icons of an item (ethereal, sockets…), defined in itemBadges.ts. */
const props = defineProps<{ item: DescribedItem }>()
const badges = computed(() => itemBadges(props.item))
</script>

<template>
  <span class="item-badges">
    <span
      v-for="b in badges"
      :key="b.key"
      class="item-badge"
      :class="[`badge-${b.key}`, { tinted: b.color && !b.image }]"
      :title="b.title"
      :style="b.color && !b.image ? { color: b.color } : undefined"
      role="img"
      :aria-label="b.title"
    >
      <img v-if="b.image" class="class-icon" :src="b.image" alt="" :style="{ borderColor: b.color }" />
      <svg v-else-if="b.paths.length" viewBox="0 0 16 16" aria-hidden="true">
        <path v-for="(d, i) in b.paths" :key="i" :d="d" :style="b.fills?.[i] ? { fill: b.fills[i], stroke: 'none' } : undefined" />
      </svg>
      <span v-if="b.text" class="text">{{ b.text }}</span>
    </span>
  </span>
</template>

<style scoped>
.item-badges {
  /* the icons wrap when they do not fit (rings and amulets often have many) */
  display: inline-flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 6px;
  max-width: 100%;
  min-width: 0;
}
.item-badge {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  padding: 2px 6px;
  border: 1px solid var(--border);
  color: var(--muted);
  font-size: 11.5px;
  line-height: 1;
}
.class-icon {
  width: 16px;
  height: 16px;
  flex: none;
  border-radius: 50%;
  border: 1px solid currentColor;
  object-fit: cover;
}
svg {
  width: 14px;
  height: 14px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.4;
  stroke-linecap: round;
  stroke-linejoin: round;
}
/* --badge-color: given by the row of the item shown (style.css), for the value alone; the pictogram and the border keep
   the colour of the statistic */
.text {
  color: var(--badge-color, currentColor);
  font-variant-numeric: tabular-nums;
  font-weight: 600;
}
/* border in the colour of the text, softened: works with any colour, a variable included */
.tinted,
.badge-ethereal,
.badge-skilltab {
  border-color: color-mix(in srgb, currentColor 40%, transparent);
}
.badge-ethereal {
  color: #9fc4d6;
}
.badge-skilltab {
  color: var(--q-magic);
  min-width: 0;
}
.badge-skilltab .text {
  font-weight: normal;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.badge-sockets {
  color: var(--text);
}
</style>
