<script setup lang="ts">
import { computed } from 'vue'
import type { DescribedItem } from '../api'
import { qualityClass } from '../store'
import type { ImageHints } from '../itemIcons'
import { itemTypeIcon } from '../itemTypeIcons'

/**
 * Ce que l'icône lit d'un objet : un objet décrit, ou l'instantané d'un favori (`FavouriteItem`), sans libellé de
 * catégorie ni mot runique
 */
type IconItem = Pick<
  DescribedItem,
  'code' | 'category' | 'quality' | 'invHeight' | 'graphic' | 'uniqueId' | 'setItemId'
> &
  Partial<Pick<DescribedItem, 'categoryLabel' | 'runeword'>>

/**
 * Icône du type d'objet (image réelle ou pictogramme de catégorie), teintée selon la qualité.
 * Avec un objet décrit (`item`), ou avec son code, sa catégorie et sa qualité (objets d'un set, par exemple), et ses
 * indices d'image (`hints` : variante, unique, pièce de set ; instantané d'un favori).
 */
const props = defineProps<{
  item?: IconItem
  code?: string
  category?: string
  categoryLabel?: string
  quality?: string
  hints?: ImageHints
  /** variante compacte, pour les listes étroites */
  small?: boolean
}>()

const code = computed(() => props.item?.code ?? props.code ?? '')
const category = computed(() => props.item?.category ?? props.category ?? 'misc')
const label = computed(() => props.item?.categoryLabel ?? props.categoryLabel ?? '')
const tint = computed(() =>
  qualityClass(props.item?.quality ?? props.quality ?? 'normal', props.item?.runeword ?? false, category.value),
)
const icon = computed(() => itemTypeIcon(code.value, category.value, props.item ?? props.hints))

/** hauteur d'une case de l'inventaire dans l'icône : l'image d'un objet haut (épée, armure…) garde ses proportions */
const CELL_PX = 16
const CELL_PX_SMALL = 13
/** image réelle d'un objet décrit : la hauteur suit sa taille dans l'inventaire, et la ligne grandit avec elle */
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
  border-radius: 6px;
  border: 1px solid var(--border);
  background: rgba(8, 7, 6, 0.55);
}
.type-icon.small {
  width: 26px;
  height: 26px;
  border-radius: 5px;
}
/* l'image tient dans le cadre (hauteur fixée), sans déborder, en gardant ses proportions */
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
