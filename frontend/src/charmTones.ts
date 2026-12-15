import { inject, provide, type InjectionKey, type Ref } from 'vue'
import type { DescribedItem, ItemRecord } from './api'

/**
 * Couleur des sources charmes dans les compositions (détail d'une statistique, niveau d'une compétence, bonus de
 * compétences) : un charme (petit, grand ou géant, de toute qualité) en bleu foncé, la Torche de l'Enfer en orange,
 * Annihilus en jaune. La fiche d'un personnage fournit ses objets (`provideSourceTones`) ; chaque composition lit la
 * classe d'une source par l'identifiant de son objet (`useSourceTone`).
 */
export type CharmTone = 'charm' | 'torch' | 'annihilus'

/** charmes uniques au ton propre, par identifiant de uniqueitems.txt (*ID) : Annihilus, Torche de l'Enfer */
const OWN_TONES: Record<number, CharmTone> = { 381: 'annihilus', 400: 'torch' }

/** ton d'un objet : null s'il n'est pas un charme */
export function charmTone(item: Pick<DescribedItem, 'category' | 'uniqueId'>): CharmTone | null {
  if (item.category !== 'char') return null
  return OWN_TONES[item.uniqueId ?? -1] ?? 'charm'
}

/** classe d'une source par l'identifiant de son objet (`ItemRecord.id`) : `tone-<ton>`, null hors charme */
type SourceTone = (itemId: string | null | undefined) => string | null

const SOURCE_TONE: InjectionKey<SourceTone> = Symbol('sourceTone')

/** fournit aux compositions descendantes la classe des sources, d'après les objets de la fiche */
export function provideSourceTones(items: Ref<ItemRecord[]>): void {
  provide(SOURCE_TONE, (itemId) => {
    const r = items.value.find((x) => x.id === itemId)
    const tone = r && charmTone(r.item)
    return tone ? `tone-${tone}` : null
  })
}

/** classe d'une source ; sans fournisseur (aucune fiche de personnage), aucune */
export function useSourceTone(): SourceTone {
  return inject(SOURCE_TONE, () => null)
}
