import { reactive } from 'vue'
import type { ItemRecord } from './api'

/**
 * Objets choisis pour un déplacement (ids de l'API, `ItemRecord.id`), gardés d'une fiche à l'autre pour préparer
 * un déplacement depuis plusieurs sources. Chaque id garde son propriétaire, pour que la fiche rechargée de ce
 * propriétaire sache si l'un de ses objets choisis a disparu.
 */
const picks = reactive(new Map<string, string>())

/** emplacements d'où un objet peut partir : pas la ceinture, ni les onglets Runes / Gems / Materials */
const PICKABLE = /^(equipped|mercenary|inventory|stash|cube|stash-tab-\d+)$/

/** vrai si l'objet peut être choisi : inventaire, coffre personnel, cube, équipement, onglets normaux du coffre */
export function isPickable(r: ItemRecord): boolean {
  return PICKABLE.test(r.location)
}

/** vrai si l'objet est choisi */
export function isPicked(id: string): boolean {
  return picks.has(id)
}

/** choisit l'objet, ou le retire s'il l'était */
export function togglePick(r: ItemRecord): void {
  if (!picks.delete(r.id)) picks.set(r.id, r.ownerId)
}

/** vide la sélection */
export function clearPicks(): void {
  picks.clear()
}

/** nombre d'objets choisis */
export function pickCount(): number {
  return picks.size
}

/**
 * Après un rechargement des objets d'un propriétaire : si un objet choisi de ce propriétaire a disparu, toute la
 * sélection est vidée (les ids sont des numéros d'ordre : après une écriture, ils peuvent désigner un autre objet).
 */
export function prunePicks(ownerId: string, items: ItemRecord[]): void {
  const present = new Set(items.map((r) => r.id))
  if ([...picks].some(([id, owner]) => owner === ownerId && !present.has(id))) picks.clear()
}
