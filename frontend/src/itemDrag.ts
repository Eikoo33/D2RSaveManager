import { reactive } from 'vue'
import type { ItemRecord } from './api'

/**
 * Glisser en cours d'un objet (onglet Transfert, aperçu de « Déplacer vers… »), partagé par toutes les grilles et
 * poupées : l'objet saisi, sa taille et les emplacements d'équipement qui l'acceptent, et la zone survolée (une
 * grille ou une poupée), où s'affiche son empreinte. Une seule zone à la fois : une seule empreinte. Le navigateur
 * entre dans la case suivante avant de quitter la précédente, et un emplacement reçoit aussi les entrées de l'objet
 * qu'il contient : un compteur d'entrées et de sorties dit quand la zone est vraiment quittée.
 */
export const itemDrag = reactive({
  /** `stayIn` : propriétaire d'un objet compact, qui ne quitte pas son fichier ; null pour un autre objet */
  item: null as { id: string; width: number; height: number; equipSlots: number[]; stayIn: string | null } | null,
  /** zone survolée, et son nombre d'entrées non suivies d'une sortie */
  zone: null as symbol | null,
  depth: 0,
})

/**
 * Début du glisser d'un objet : son id dans les données du glisser, que Firefox exige pour lancer le glisser, et un
 * déplacement comme seul effet permis. Sa taille d'inventaire donne son empreinte ; inconnue, une case. Ses
 * emplacements d'équipement (`equipSlots`) disent ceux d'une poupée qui l'acceptent. `stayIn` : le propriétaire d'un
 * objet compact, seul à pouvoir le recevoir.
 */
export function startItemDrag(
  e: DragEvent,
  id: string,
  width: number | null,
  height: number | null,
  equipSlots: number[],
  stayIn: string | null = null,
): void {
  e.dataTransfer!.setData('text/plain', id)
  e.dataTransfer!.effectAllowed = 'move'
  itemDrag.item = { id, width: width ?? 1, height: height ?? 1, equipSlots, stayIn }
}

/**
 * début du glisser d'un objet lu (grille ou poupée) : son id, sa taille d'inventaire, ses emplacements, et son
 * propriétaire s'il est compact
 */
export function startRecordDrag(e: DragEvent, r: ItemRecord): void {
  startItemDrag(e, r.id, r.item.invWidth, r.item.invHeight, r.item.equipSlots, r.compact ? r.ownerId : null)
}

/** vrai si l'objet glissé est un objet compact d'un autre propriétaire que `owner` : il n'y tiendrait pas */
export function outOfFile(owner?: string): boolean {
  const { stayIn } = itemDrag.item!
  return stayIn !== null && stayIn !== owner
}

/** fin du glisser (dépôt ou abandon) : plus d'objet saisi ni d'empreinte */
export function endItemDrag(): void {
  itemDrag.item = null
  itemDrag.zone = null
  itemDrag.depth = 0
}

/** entrée dans une partie d'une zone ; vrai si elle compte (un objet est saisi) : la zone montre alors l'empreinte */
export function enterDropZone(zone: symbol): boolean {
  if (!itemDrag.item) return false
  if (itemDrag.zone !== zone) {
    itemDrag.zone = zone
    itemDrag.depth = 0
  }
  itemDrag.depth++
  return true
}

/** sortie d'une partie d'une zone : la dernière efface l'empreinte */
export function leaveDropZone(zone: symbol): void {
  if (itemDrag.zone !== zone) return
  itemDrag.depth--
  if (itemDrag.depth === 0) itemDrag.zone = null
}

/**
 * La cible d'un dépôt (une case, ou un emplacement d'équipement) est la place actuelle `at` de l'objet : sa case
 * (x, y), ou son emplacement (x est le numéro d'emplacement d'un objet équipé). Le dépôt n'y change alors rien.
 */
export const isOwnSpot = (target: { cell?: { x: number; y: number }; slot?: number }, at: { x: number; y: number }) =>
  target.slot === at.x || (target.cell?.x === at.x && target.cell.y === at.y)
