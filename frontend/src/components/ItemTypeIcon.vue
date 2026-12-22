<script setup lang="ts">
import { computed } from 'vue'
import type { DescribedItem } from '../api'
import { qualityClass } from '../store'
import type { ImageHints } from '../itemIcons'
import { itemTypeIcon } from '../itemTypeIcons'

/**
 * What the icon reads of an item: a described item, or the snapshot of a favourite (`FavouriteItem`), without category
 * label nor runeword
 */
type IconItem = Pick<
  DescribedItem,
  'code' | 'category' | 'quality' | 'invHeight' | 'graphic' | 'uniqueId' | 'setItemId'
> &
  Partial<Pick<DescribedItem, 'categoryLabel' | 'runeword'>>

/**
 * Icon of the type of an item (real image or pictogram of its category), tinted by its quality.
 * With a described item (`item`), or with its code, its category and its quality (items of a set, for instance), and
 * its image hints (`hints`: variant, unique, set piece; snapshot of a favourite).
 */
const props = defineProps<{
  item?: IconItem
  code?: string
  category?: string
  categoryLabel?: string
  quality?: string
  hints?: ImageHints
  /** compact variant, for the narrow lists */
  small?: boolean
}>()

const code = computed(() => props.item?.code ?? props.code ?? '')
const category = computed(() => props.item?.category ?? props.category ?? 'misc')
const label = computed(() => props.item?.categoryLabel ?? props.categoryLabel ?? '')
const tint = computed(() =>
  qualityClass(props.item?.quality ?? props.quality ?? 'normal', props.item?.runeword ?? false, category.value),
)
const icon = computed(() => itemTypeIcon(code.value, category.value, props.item ?? props.hints))

/** height of an inventory cell in the icon: the image of a tall item (sword, armour…) keeps its proportions */
const CELL_PX = 16
const CELL_PX_SMALL = 13
/** real image of a described item: the height follows its size in the inventory, and the row grows with it */
const boxStyle = computed(() => {
  const rows = props.item?.invHeight ?? 1
  if (icon.value.kind !== 'image' || rows <= 2) return undefined
  return { height: `${rows * (props.small ? CELL_PX_SMALL : CELL_PX)}px` }
})
</script>

<template>
  <span class="type-icon" :class="[tint, { small, tall: !!boxStyle }]" :style="boxStyle" :title="label" role="img" :aria-label="label">
    <img v-if="icon.kind === 'image'" :src="icon.src" alt="" />
    <svg v-else viewBox="0 0 24 24" aria-hidden="true">
      <path v-for="(d, i) in icon.paths" :key="i" :d="d" />
    </svg>
  </span>
</template>

<style scoped>
.type-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex: none;
  width: 32px;
  height: 32px;
  border: 1px solid var(--border);
  background: color-mix(in srgb, var(--bg) 55%, transparent);
}
.type-icon.small {
  width: 26px;
  height: 26px;
}
/* the image fits in the frame (fixed height), without overflowing, and keeps its proportions */
img {
  max-width: 82%;
  max-height: 82%;
  object-fit: contain;
}
.tall img {
  max-height: 92%;
}
svg {
  width: 62%;
  height: 62%;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
