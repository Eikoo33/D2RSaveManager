import { inject, provide, type InjectionKey, type Ref } from 'vue'
import type { DescribedItem, ItemRecord } from './api'

/**
 * Colour of the charm sources in the breakdowns (detail of a statistic, level of a skill, skill bonuses): a charm
 * (small, large or grand, of any quality) in dark blue, the Hellfire Torch in orange, Annihilus in yellow. The sheet of
 * a character provides its items (`provideSourceTones`). Each breakdown reads the class of a source by the identifier
 * of its item (`useSourceTone`).
 */
export type CharmTone = 'charm' | 'torch' | 'annihilus'

/** unique charms with their own tone, by identifier of uniqueitems.txt (*ID): Annihilus, Hellfire Torch */
const OWN_TONES: Record<number, CharmTone> = { 381: 'annihilus', 400: 'torch' }

/** tone of an item: null if it is not a charm */
export function charmTone(item: Pick<DescribedItem, 'category' | 'uniqueId'>): CharmTone | null {
  if (item.category !== 'char') return null
  return OWN_TONES[item.uniqueId ?? -1] ?? 'charm'
}

/** class of a source by the identifier of its item (`ItemRecord.id`): `tone-<tone>`, null if not a charm */
type SourceTone = (itemId: string | null | undefined) => string | null

const SOURCE_TONE: InjectionKey<SourceTone> = Symbol('sourceTone')

/** provides the class of the sources to the descendant breakdowns, from the items of the sheet */
export function provideSourceTones(items: Ref<ItemRecord[]>): void {
  provide(SOURCE_TONE, (itemId) => {
    const r = items.value.find((x) => x.id === itemId)
    const tone = r && charmTone(r.item)
    return tone ? `tone-${tone}` : null
  })
}

/** class of a source; without a provider (no character sheet), none */
export function useSourceTone(): SourceTone {
  return inject(SOURCE_TONE, () => null)
}
