import type { ItemRecord } from './api'
import { normalizeSearchText } from './searchText'

/**
 * Filter of the items of a sheet (character or shared stash): tells whether an item matches the text typed. Every word
 * of the text must be in its name, its base or its properties, without regard to the case nor the accents, a ligature
 * being the same as its two letters. An empty text keeps every item.
 */
export function itemFilter(text: string): (r: ItemRecord) => boolean {
  const words = normalizeSearchText(text).split(/\s+/)
  return ({ item }) => {
    const searched = normalizeSearchText([item.name, item.baseName, ...item.properties].join(' '))
    return words.every((word) => searched.includes(word))
  }
}

/** ids of the items that the text of a filter leaves out: the grids dim them. None with an empty text */
export function leftOut(text: string, items: ItemRecord[]): string[] {
  if (!text.trim()) return []
  const matches = itemFilter(text)
  return items.filter((r) => !matches(r)).map((r) => r.id)
}
