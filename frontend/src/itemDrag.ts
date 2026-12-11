/**
 * Début du glisser d'un objet (onglet Transfert) : son id dans les données du glisser, que Firefox exige pour lancer
 * le glisser, et un déplacement comme seul effet permis.
 */
export function startItemDrag(e: DragEvent, id: string): void {
  e.dataTransfer!.setData('text/plain', id)
  e.dataTransfer!.effectAllowed = 'move'
}
