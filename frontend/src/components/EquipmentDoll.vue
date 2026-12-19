<script setup lang="ts">
import { ref } from 'vue'
import type { ItemRecord } from '../api'
import { qualityClass } from '../store'
import { t } from '../i18n'
import { recordIcon } from '../itemTypeIcons'
import { isPicked } from '../selection'
import { endItemDrag, enterDropZone, itemDrag, leaveDropZone, outOfFile, startRecordDrag } from '../itemDrag'
import BufferMark from './BufferMark.vue'
import DuplicateMark from './DuplicateMark.vue'
import FavouriteMark from './FavouriteMark.vue'

/** emplacement de la poupée : position et taille en cases ; numéros du jeu (arme principale, puis secondaire) */
export interface DollSlot {
  key: string
  locations: number[]
  x: number
  y: number
  w: number
  h: number
}

/**
 * Poupée d'équipement (personnage ou mercenaire) : chaque objet équipé dans son emplacement, les emplacements
 * vides restent visibles. {@code items} : objets équipés, {@code x} = numéro d'emplacement.
 */
const props = defineProps<{
  items: ItemRecord[]
  slots: DollSlot[]
  cols: number
  rows: number
  /** jeu d'armes affiché : 0 principal, 1 secondaire */
  weaponSet?: number
  selectedId?: string | null
  /** glisser-déposer (onglet Transfert) : objets déplaçables, emplacements où déposer */
  movable?: boolean
  /** propriétaire des emplacements (onglet Transfert) : un objet compact d'un autre propriétaire n'y tiendrait pas */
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
  /** numéro du jeu de l'emplacement où l'objet est déposé */
  drop: [slot: number]
}>()

/** numéro du jeu de l'emplacement, pour le jeu d'armes affiché */
const slotLocation = (slot: DollSlot) => slot.locations[Math.min(props.weaponSet ?? 0, slot.locations.length - 1)]

function slotItem(slot: DollSlot): ItemRecord | undefined {
  return props.items.find((r) => r.x === slotLocation(slot))
}

/** survol d'un emplacement : accepté seulement avec le glisser-déposer */
function dragOver(e: DragEvent) {
  if (props.movable) e.preventDefault()
}

function dragStart(e: DragEvent, r: ItemRecord) {
  startRecordDrag(e, r)
  emit('drag', r)
}

/** cette poupée, comme zone où l'objet glissé laisse son empreinte ; la clé de l'emplacement survolé */
const zone = Symbol('poupée')
const over = ref('')
function enter(slot: DollSlot) {
  if (props.movable && enterDropZone(zone)) over.value = slot.key
}
function dropAt(slot: DollSlot) {
  endItemDrag()
  emit('drop', slotLocation(slot))
}
/**
 * contour de l'emplacement survolé : rouge s'il est pris par un autre objet que l'objet glissé, ou s'il n'accepte pas
 * l'objet glissé (son numéro, dans le jeu d'armes affiché, absent de ses emplacements d'équipement), ou si c'est un
 * objet compact d'un autre propriétaire
 */
function outline(slot: DollSlot) {
  if (itemDrag.zone !== zone || over.value !== slot.key) return null
  const { id, equipSlots } = itemDrag.item!
  const r = slotItem(slot)
  const taken = r !== undefined && r.id !== id
  return { footprint: true, bad: taken || !equipSlots.includes(slotLocation(slot)) || outOfFile(props.owner) }
}

const gridArea = (s: DollSlot) => ({ gridColumn: `${s.x + 1} / span ${s.w}`, gridRow: `${s.y + 1} / span ${s.h}` })
/** écart entre deux cases, en px (le même que celui de la grille) */
const GAP = 3
/**
 * Taille de l'objet dans son emplacement : sa taille d'inventaire (une arme 1 × 3 dans un emplacement de mains 2 × 4),
 * jamais plus grande que l'emplacement ; la tuile est centrée. Taille inconnue : tout l'emplacement.
 */
function tileSize(slot: DollSlot, r: ItemRecord) {
  const size = (n: number | null, max: number) =>
    n == null || n >= max ? '100%' : `calc((100% - ${(max - 1) * GAP}px) / ${max} * ${n} + ${(n - 1) * GAP}px)`
  return { width: size(r.item.invWidth, slot.w), height: size(r.item.invHeight, slot.h) }
}
</script>

<template>
  <div class="grid doll" :style="{ '--cols': cols, '--rows': rows }">
    <div
      v-for="slot in slots"
      :key="slot.key"
      class="slot"
      :class="outline(slot)"
      :style="gridArea(slot)"
      :title="slotItem(slot) ? undefined : t(`layout.slot.${slot.key}` as Parameters<typeof t>[0])"
      @dragover="dragOver"
      @dragenter="enter(slot)"
      @dragleave="leaveDropZone(zone)"
      @drop.prevent="dropAt(slot)"
    >
      <button
        v-if="slotItem(slot)"
        type="button"
        class="tile"
        :class="[qualityClass(slotItem(slot)!.item.quality, slotItem(slot)!.item.runeword, slotItem(slot)!.item.category), { sel: slotItem(slot)!.id === selectedId, picked: isPicked(slotItem(slot)!.id), eth: slotItem(slot)!.item.ethereal, arriving: arriving?.includes(slotItem(slot)!.id), unusable: unusable?.includes(slotItem(slot)!.id) }]"
        :title="slotItem(slot)!.item.name"
        :style="tileSize(slot, slotItem(slot)!)"
        :draggable="movable"
        @click="emit('select', slotItem(slot)!)"
        @mouseenter="emit('hover', slotItem(slot)!)"
        @dragstart="dragStart($event, slotItem(slot)!)"
        @dragend="endItemDrag"
      >
        <img v-if="recordIcon(slotItem(slot)!).kind === 'image'" :src="(recordIcon(slotItem(slot)!) as { src: string }).src" alt="" />
        <svg v-else viewBox="0 0 24 24" aria-hidden="true">
          <path v-for="(d, i) in (recordIcon(slotItem(slot)!) as { paths: string[] }).paths" :key="i" :d="d" />
        </svg>
        <template v-if="!readOnly">
          <BufferMark class="corner" :item-id="slotItem(slot)!.id" />
          <FavouriteMark class="corner corner-bottom" :item-id="slotItem(slot)!.id" />
        </template>
        <DuplicateMark v-if="slotItem(slot)!.duplicateId" class="corner corner-left" />
      </button>
    </div>
  </div>
</template>

<style scoped>
/* grille de cases carrées : la hauteur suit la largeur */
.grid {
  display: grid;
  grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
  grid-template-rows: repeat(var(--rows), minmax(0, 1fr));
  aspect-ratio: var(--cols) / var(--rows);
  gap: 3px;
}
.slot {
  display: flex;
  /* objet plus petit que l'emplacement : centré */
  align-items: center;
  justify-content: center;
  border: 1px solid var(--border);
  border-radius: 4px;
  background: rgba(8, 7, 6, 0.6);
}
/* empreinte de l'objet glissé : emplacement blanc s'il est libre et accepte l'objet, rouge sinon */
.slot.footprint {
  border-color: var(--footprint);
  box-shadow: inset 0 0 0 1px var(--footprint);
}
.slot.footprint.bad {
  border-color: var(--red);
  box-shadow: inset 0 0 0 1px var(--red);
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
