import type { ItemGroup, ItemRecord } from './api'
import { plainText } from './searchText'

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

/**
 * Key of the row of the search that holds an item (`ItemGroup.key`): the rule of `group_key` of the backend
 * (`item_search.rs` of `d2r-app`), for an item that another route gives without its row.
 */
export function groupKey({ id, item }: Pick<ItemRecord, 'id' | 'item'>): string {
  if (item.uniqueId !== null) return `unique:${item.uniqueId}`
  if (item.setItemId !== null) return `set:${item.setItemId}`
  return item.runeword ? `runeword:${plainText(item.name)}:${item.category}` : `item:${id}`
}
