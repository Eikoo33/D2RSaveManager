import type { DescribedItem, ItemRecord } from './api'
import { tItem } from './i18n'

/** lines compared between copies, as the card of the item writes them: its defense, then its properties */
const comparedLines = ({ defense, properties }: DescribedItem) =>
  defense === null ? properties : [tItem('tip.defense', { n: defense }), ...properties]

/**
 * Lines of each copy of a group (by the id of the copy) that are not the same on every copy. The texts are compared as
 * the backend serves them, never parsed; the durability and the requirements are left out.
 */
export function copyDifferences(copies: ItemRecord[]): Map<string, string[]> {
  const lines = copies.map((r) => comparedLines(r.item))
  const differs = (line: string) => !lines.every((others) => others.includes(line))
  return new Map(copies.map((r, i) => [r.id, lines[i].filter(differs)]))
}
