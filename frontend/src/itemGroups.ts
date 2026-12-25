import type { ItemGroup, ItemRecord } from './api'

/** base type of a group of copies, only if all of them share it (a runeword can have different bases) */
export function groupBase(g: ItemGroup): string {
  const first = g.items[0].item
  if (first.baseName === first.name) return ''
  return g.items.every((r) => r.item.baseName === first.baseName) ? first.baseName : ''
}

/** owners of a group, without duplicates, in short: a copy of each of the first 3, then how many `more` */
export function groupOwners(g: ItemGroup) {
  const seen = new Map<string, ItemRecord>()
  for (const r of g.items) if (!seen.has(r.ownerId)) seen.set(r.ownerId, r)
  const owners = [...seen.values()]
  return { shown: owners.slice(0, 3), more: Math.max(0, owners.length - 3) }
}
