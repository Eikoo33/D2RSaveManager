<script setup lang="ts">
import { computed } from 'vue'
import type { DescribedItem } from '../../../api'
import { itemBadges } from '../../../itemBadges'

/**
 * Status icons of an item (ethereal, sockets…), defined in itemBadges.ts. Their words are hidden, unless a parent, or
 * the class given to this component, allows them with `container: badge-words / inline-size;`: they then show when
 * that element is wide enough.
 */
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
      <span v-if="b.words" class="words">{{ b.words }}</span>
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
/* --badge-color: given by the row of the item shown (style.css), for the value and its words; the pictogram and the
   border keep the colour of the statistic */
.text {
  color: var(--badge-color, currentColor);
  font-variant-numeric: tabular-nums;
  font-weight: 600;
}
.words {
  display: none;
  color: var(--badge-color, currentColor);
  white-space: nowrap;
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
/* the words need a container of this name around them. The longest mark is under 200 px; from three marks on, they
   wait for a wider parent, so that they do not pile up on many lines */
@container badge-words (width >= 200px) {
  .item-badges:not(:has(> :nth-child(3))) .words {
    display: inline;
  }
}
@container badge-words (width >= 360px) {
  .words {
    display: inline;
  }
}
</style>
