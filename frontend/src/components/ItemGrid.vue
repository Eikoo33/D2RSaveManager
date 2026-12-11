<script setup lang="ts">
import { computed } from 'vue'
import type { ItemRecord, OccupiedCells } from '../api'
import { qualityClass } from '../store'
import { t } from '../i18n'
import { itemTypeIcon } from '../itemTypeIcons'
import { isPicked } from '../selection'
import { startItemDrag } from '../itemDrag'
import BufferMark from './BufferMark.vue'

/**
 * Grille d'objets telle qu'en jeu (inventaire, coffre personnel, onglet de coffre partagé) : chaque objet occupe sa
 * taille réelle (invWidth × invHeight) à sa position (x, y). Les cases cachées (potions non listées) sont hachurées.
 */
const props = defineProps<{
  items: ItemRecord[]
  cols: number
  rows: number
  hidden?: OccupiedCells[]
  selectedId?: string | null
  /** emplacements libres à montrer en vert (survol d'une taille dans le bandeau de place libre) */
  highlight?: { x: number; y: number; w: number; h: number }[]
  /** glisser-déposer (onglet Transfert) : tuiles déplaçables, une case de dépôt sous chaque case */
  movable?: boolean
  /** ids des objets arrivants (aperçu de « Déplacer vers… ») : entourés de la couleur du tampon */
  arriving?: string[]
}>()
const emit = defineEmits<{
  select: [item: ItemRecord]
  /** objet saisi */
  drag: [item: ItemRecord]
  /** case où l'objet est déposé : son coin haut gauche */
  drop: [cell: { x: number; y: number }]
}>()

const area = (x: number, y: number, w: number, h: number) => ({
  gridColumn: `${x + 1} / span ${w}`,
  gridRow: `${y + 1} / span ${h}`,
})
function dragStart(e: DragEvent, r: ItemRecord) {
  startItemDrag(e, r.id)
  emit('drag', r)
}
/** cases de la grille, ligne par ligne : chacune reçoit un dépôt */
const cells = computed(() =>
  Array.from({ length: props.cols * props.rows }, (_, i) => ({ x: i % props.cols, y: Math.floor(i / props.cols) })),
)
const placed = (r: ItemRecord) => area(r.x, r.y, r.item.invWidth ?? 1, r.item.invHeight ?? 1)
const icon = (r: ItemRecord) => itemTypeIcon(r.item.code, r.item.category, r.item)
</script>

<template>
  <div class="grid cells" :style="{ '--cols': cols, '--rows': rows }">
    <div
      v-for="(c, i) in hidden ?? []"
      :key="`h${i}`"
      class="hidden-cell"
      :style="area(c.x, c.y, c.width, c.height)"
      :title="t('layout.hidden')"
    />
    <template v-if="movable">
      <div
        v-for="c in cells"
        :key="`d${c.x}-${c.y}`"
        class="drop-cell"
        :style="area(c.x, c.y, 1, 1)"
        @dragover.prevent
        @drop.prevent="emit('drop', c)"
      />
    </template>
    <div v-for="(s, i) in highlight ?? []" :key="`s${i}`" class="spot" :style="area(s.x, s.y, s.w, s.h)" />
    <button
      v-for="r in items"
      :key="r.id"
      type="button"
      class="tile"
      :class="[qualityClass(r.item.quality, r.item.runeword), { sel: r.id === selectedId, picked: isPicked(r.id), eth: r.item.ethereal, arriving: arriving?.includes(r.id) }]"
      :style="placed(r)"
      :title="r.item.name"
      :draggable="movable"
      @click="emit('select', r)"
      @dragstart="dragStart($event, r)"
    >
      <img v-if="icon(r).kind === 'image'" :src="(icon(r) as { src: string }).src" alt="" />
      <svg v-else viewBox="0 0 24 24" aria-hidden="true">
        <path v-for="(d, i) in (icon(r) as { paths: string[] }).paths" :key="i" :d="d" />
      </svg>
      <BufferMark class="corner" :item-id="r.id" />
    </button>
  </div>
</template>

<style scoped>
/* grille de cases carrées : la hauteur suit la largeur */
.grid {
  display: grid;
  grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
  grid-template-rows: repeat(var(--rows), minmax(0, 1fr));
  aspect-ratio: var(--cols) / var(--rows);
  gap: 1px;
}
.cells {
  border: 1px solid var(--border);
  border-radius: 4px;
  background-color: rgba(8, 7, 6, 0.6);
  background-image:
    linear-gradient(to right, rgba(58, 47, 35, 0.55) 1px, transparent 1px),
    linear-gradient(to bottom, rgba(58, 47, 35, 0.55) 1px, transparent 1px);
  background-size: calc(100% / var(--cols)) calc(100% / var(--rows));
}
.tile {
  position: relative;
  display: grid;
  place-items: center;
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
  padding: 2px;
  border: 1px solid currentColor;
  border-radius: 3px;
  background: rgba(30, 25, 19, 0.85);
  cursor: pointer;
  overflow: hidden;
}
/* vert foncé, distinct du vert vif des objets de set */
.spot {
  border: 1px dashed #2f7a3a;
  border-radius: 3px;
  background: rgba(24, 92, 38, 0.45);
  pointer-events: none;
}
.hidden-cell {
  border: 1px dashed var(--border);
  border-radius: 3px;
  background: repeating-linear-gradient(45deg, rgba(120, 100, 70, 0.18) 0 3px, transparent 3px 6px);
}
.tile:hover {
  background: rgba(60, 48, 34, 0.9);
}
.tile.sel {
  outline: 2px solid var(--red);
  outline-offset: -1px;
  background: rgba(90, 30, 26, 0.9);
}
/* objet choisi pour un déplacement : bord intérieur doré, distinct de l'objet affiché (sel) */
.tile.picked {
  box-shadow: inset 0 0 0 2px var(--gold);
}
/* objet du tampon : sa marque dans le coin haut droit de l'image */
.tile .corner {
  position: absolute;
  top: 1px;
  right: 1px;
  padding: 1px;
  border-radius: 3px;
  background: rgba(8, 7, 6, 0.8);
}
/* objet arrivant (aperçu de « Déplacer vers… ») : entouré de la couleur du tampon */
.tile.arriving {
  outline: 2px solid var(--buffer);
  outline-offset: -1px;
}
.tile.eth {
  opacity: 0.7;
}
.tile img {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
}
.tile svg {
  width: min(80%, 26px);
  height: min(80%, 26px);
  fill: none;
  stroke: currentColor;
  stroke-width: 1.5;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
