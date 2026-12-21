<script setup lang="ts">
import { computed, ref } from 'vue'
import type { ItemRecord, OccupiedCells } from '../api'
import { qualityClass } from '../store'
import { t } from '../i18n'
import { recordIcon } from '../itemTypeIcons'
import { isPicked } from '../selection'
import { endItemDrag, enterDropZone, itemDrag, leaveDropZone, outOfFile, startRecordDrag } from '../itemDrag'
import BufferMark from './BufferMark.vue'
import DuplicateMark from './DuplicateMark.vue'
import FavouriteMark from './FavouriteMark.vue'

/**
 * Grille d'objets telle qu'en jeu (inventaire, coffre personnel, onglet de coffre partagé) : chaque objet occupe sa
 * taille réelle (invWidth × invHeight) à sa position (x, y). Les cases cachées (objets divers non servis comme objets)
 * sont hachurées.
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
  /** propriétaire des cases (onglet Transfert) : un objet compact d'un autre propriétaire n'y tiendrait pas */
  owner?: string
  /** ids des objets arrivants (aperçu de « Déplacer vers… ») : entourés de la couleur du tampon */
  arriving?: string[]
  /** ids des objets inutilisables (conditions non remplies) : fond rouge, comme dans le jeu */
  unusable?: string[]
  /** copie de sauvegarde (lecture seule) : ni marque du tampon ni marque des favoris, comme sur ses lignes */
  readOnly?: boolean
}>()
const emit = defineEmits<{
  select: [item: ItemRecord]
  /** objet saisi */
  drag: [item: ItemRecord]
  /** objet survolé */
  hover: [item: ItemRecord]
  /** case où l'objet est déposé : son coin haut gauche */
  drop: [cell: { x: number; y: number }]
}>()

const area = (x: number, y: number, w: number, h: number) => ({
  gridColumn: `${x + 1} / span ${w}`,
  gridRow: `${y + 1} / span ${h}`,
})
function dragStart(e: DragEvent, r: ItemRecord) {
  startRecordDrag(e, r)
  emit('drag', r)
}
/** cases de la grille, ligne par ligne : chacune reçoit un dépôt */
const cells = computed(() =>
  Array.from({ length: props.cols * props.rows }, (_, i) => ({ x: i % props.cols, y: Math.floor(i / props.cols) })),
)
/** teinte de la bordure d'une case : celle de la qualité, sans l'orange des runes (réservé à leur nom) */
const tileTone = (r: ItemRecord) => qualityClass(r.item.quality, r.item.runeword, '')
/** place de l'objet : taille inconnue, une case */
const rect = (r: ItemRecord) => ({ x: r.x, y: r.y, w: r.item.invWidth ?? 1, h: r.item.invHeight ?? 1 })
const placed = (r: ItemRecord) => {
  const { x, y, w, h } = rect(r)
  return area(x, y, w, h)
}

/** cette grille, comme zone où l'objet glissé laisse son empreinte ; la case survolée, coin haut gauche de l'objet */
const zone = Symbol('grille')
const over = ref({ x: 0, y: 0 })
function enter(c: { x: number; y: number }) {
  if (enterDropZone(zone)) over.value = c
}
function dropAt(c: { x: number; y: number }) {
  endItemDrag()
  emit('drop', c)
}
/**
 * Empreinte de l'objet glissé sur la case survolée : réduite à sa partie dans la grille ; mauvaise (rouge) si
 * l'objet sortirait de la grille ou couvrirait un autre objet ou une case cachée, ou si c'est un objet compact d'un
 * autre propriétaire. L'objet glissé quitte ses cases.
 */
const footprint = computed(() => {
  if (itemDrag.zone !== zone) return null
  const { id, width, height } = itemDrag.item!
  const { x, y } = over.value
  const taken = [
    ...props.items.filter((r) => r.id !== id).map(rect),
    ...(props.hidden ?? []).map((c) => ({ x: c.x, y: c.y, w: c.width, h: c.height })),
  ]
  const outside = x + width > props.cols || y + height > props.rows
  const covers = taken.some((t) => t.x < x + width && x < t.x + t.w && t.y < y + height && y < t.y + t.h)
  return {
    style: area(x, y, Math.min(width, props.cols - x), Math.min(height, props.rows - y)),
    bad: outside || covers || outOfFile(props.owner),
  }
})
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
        @dragenter="enter(c)"
        @dragleave="leaveDropZone(zone)"
        @drop.prevent="dropAt(c)"
      />
    </template>
    <div v-if="footprint" class="footprint" :class="{ bad: footprint.bad }" :style="footprint.style" />
    <div v-for="(s, i) in highlight ?? []" :key="`s${i}`" class="spot" :style="area(s.x, s.y, s.w, s.h)" />
    <button
      v-for="r in items"
      :key="r.id"
      type="button"
      class="tile"
      :class="[tileTone(r), { sel: r.id === selectedId, picked: isPicked(r.id), eth: r.item.ethereal, arriving: arriving?.includes(r.id), unusable: unusable?.includes(r.id) }]"
      :style="placed(r)"
      :title="r.item.name"
      :draggable="movable"
      @click="emit('select', r)"
      @mouseenter="emit('hover', r)"
      @dragstart="dragStart($event, r)"
      @dragend="endItemDrag"
    >
      <img v-if="recordIcon(r).kind === 'image'" :src="(recordIcon(r) as { src: string }).src" alt="" />
      <svg v-else viewBox="0 0 24 24" aria-hidden="true">
        <path v-for="(d, i) in (recordIcon(r) as { paths: string[] }).paths" :key="i" :d="d" />
      </svg>
      <template v-if="!readOnly">
        <BufferMark class="corner" :item-id="r.id" />
        <FavouriteMark class="corner corner-bottom" :item-id="r.id" />
      </template>
      <DuplicateMark v-if="r.duplicateId" class="corner corner-left" />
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
  border: 2px dashed #2f7a3a;
  border-radius: 3px;
  background: rgba(24, 92, 38, 0.45);
  pointer-events: none;
}
/* empreinte de l'objet glissé : blanche s'il tiendrait, rouge sinon ; laisse le dépôt aux cases dessous */
.footprint {
  border: 2px solid var(--footprint);
  border-radius: 3px;
  pointer-events: none;
  z-index: 1;
}
.footprint.bad {
  border-color: var(--red);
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
  outline: 2px solid var(--selected);
  outline-offset: -1px;
  background: rgba(24, 40, 78, 0.9);
}
/* objet inutilisable : fond rouge du jeu, gardé au survol ; affiché, il garde ce fond sous le contour bleu de .sel
   (règle placée après .sel) */
.tile.unusable {
  background: var(--unusable-bg);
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
/* identifiant du jeu en double : sa marque dans le coin haut gauche */
.tile .corner-left {
  right: auto;
  left: 1px;
}
/* objet d'une liste de favoris : sa marque dans le coin bas droit */
.tile .corner-bottom {
  top: auto;
  bottom: 1px;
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
