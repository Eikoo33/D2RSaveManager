import type { CollectionCopy, CollectionEntry, CollectionGroup } from './api'
import { nameFilter } from './searchText'

/** filter of the collection wall: all, missing, found (owned or not), no longer owned */
export type WallFilter = 'all' | 'missing' | 'found' | 'notOwned'

const KEEPS: Record<Exclude<WallFilter, 'all'>, (e: CollectionEntry) => boolean> = {
  missing: (e) => e.state === 'missing',
  found: (e) => e.state !== 'missing',
  notOwned: (e) => e.state === 'notOwned',
}

/**
 * Tree of the wall reduced to the entries `keep` accepts, at any depth; a group that keeps none disappears. The numbers
 * of a group (`found`, `total`) stay those of the collection.
 */
const keepEntries = (groups: CollectionGroup[], keep: (e: CollectionEntry) => boolean): CollectionGroup[] =>
  groups
    .map((g) => ({ ...g, groups: keepEntries(g.groups, keep), entries: g.entries.filter(keep) }))
    .filter((g) => g.groups.length > 0 || g.entries.length > 0)

/** the entries of the wall that the filter shows, under their headings */
export const filterGroups = (groups: CollectionGroup[], filter: WallFilter): CollectionGroup[] =>
  filter === 'all' ? groups : keepEntries(groups, KEEPS[filter])

/**
 * The entries of the wall whose name holds `text` (`nameFilter`), under their headings. A blank text returns the tree
 * itself.
 */
export function filterByName(groups: CollectionGroup[], text: string): CollectionGroup[] {
  const matches = nameFilter(text)
  return text.trim() ? keepEntries(groups, (e) => matches(e.name)) : groups
}

/** colour of the name of an entry, from its nature (prefix of its grouping key: `unique:`, `set:`…) */
const TONES: Record<string, string> = { unique: 'q-unique', set: 'q-set', rune: 'q-rune', runeword: 'q-runeword' }
export const entryTone = (key: string): string => TONES[key.slice(0, key.indexOf(':'))]

/**
 * Width of the characters in the name of a tile (Source Sans 3 semi-bold), in em: the advance widths of the font file
 * at weight 600. The kerning of the browser makes a word slightly narrower than their sum. An accented letter takes the
 * width of its base letter.
 */
const GLYPHS: Record<string, number> = {
  a: 0.516, b: 0.563, c: 0.462, d: 0.564, e: 0.507, f: 0.317, g: 0.52, h: 0.558, i: 0.262, j: 0.263, k: 0.522,
  l: 0.271, m: 0.843, n: 0.56, o: 0.549, p: 0.564, q: 0.564, r: 0.373, s: 0.431, t: 0.361, u: 0.556, v: 0.495,
  w: 0.748, x: 0.481, y: 0.495, z: 0.443, A: 0.558, B: 0.597, C: 0.576, D: 0.625, E: 0.538, F: 0.51, G: 0.628,
  H: 0.663, I: 0.282, J: 0.494, K: 0.597, L: 0.502, M: 0.745, N: 0.657, O: 0.674, P: 0.582, Q: 0.674, R: 0.592,
  S: 0.545, T: 0.546, U: 0.655, V: 0.536, W: 0.8, X: 0.541, Y: 0.501, Z: 0.54, "'": 0.275, '’': 0.275, '-': 0.322,
  'œ': 0.83, 'Œ': 0.859,
}
/** width of a character missing from the table: an average letter */
const OTHER_GLYPH = 0.54
/** room of the name in a tile of 86 px: without its padding (2 × 4 px) nor its border (2 × 1 px) */
const NAME_ROOM = 76

/** width in em of a word of the name */
const emWidth = (word: string): number => [...word].reduce((sum, c) => sum + (GLYPHS[c] ?? OTHER_GLYPH), 0)

/** normal size of the name of a tile, in px */
const NAME_SIZE = 11.5

/**
 * Size of the name of a tile, from its widest word (the browser wraps at the spaces and after a hyphen): '' keeps the
 * normal size when this word fits in the tile, 'smaller' (10.5 px) otherwise.
 */
export function nameFit(name: string): '' | 'smaller' {
  const words = name.normalize('NFD').replace(/\p{M}/gu, '').split(/\s+|(?<=-)/)
  const em = Math.max(...words.map(emWidth))
  return em * NAME_SIZE <= NAME_ROOM ? '' : 'smaller'
}

/** entry that `filter` keeps with the key `key`, at any depth; null when there is none */
function findEntry(groups: CollectionGroup[], key: string, filter: 'found' | 'missing'): CollectionEntry | null {
  for (const g of groups) {
    const e = g.entries.find((x) => x.key === key && KEEPS[filter](x)) ?? findEntry(g.groups, key, filter)
    if (e) return e
  }
  return null
}
/** found entry (owned or not) with the key `key`, at any depth; null if it is missing or not on the wall */
export const findFound = (groups: CollectionGroup[], key: string) => findEntry(groups, key, 'found')
/** missing entry with the key `key`, at any depth; null if it is found or not on the wall */
export const findMissing = (groups: CollectionGroup[], key: string) => findEntry(groups, key, 'missing')

/** the game tables describe the entry even when it is missing: a unique or a set item */
export const hasReference = ({ key }: CollectionEntry): boolean => /^(unique|set):/.test(key)

/**
 * paths of keys (`uniques/weapons/elite`) of the groups that hold the entry with the key `key`, the outer one first:
 * what to unfold to show its tile; none if it is not on the wall
 */
export function parentPaths(groups: CollectionGroup[], key: string): string[] {
  for (const g of groups) {
    if (g.entries.some((e) => e.key === key)) return [g.key]
    const inner = parentPaths(g.groups, key)
    if (inner.length > 0) return [g.key, ...inner.map((path) => `${g.key}/${path}`)]
  }
  return []
}

/** line of the detail of an entry: a copy, or the `count` copies socketed in the same item */
export interface CopyLine {
  copy: CollectionCopy
  count: number
}

/**
 * Copies of an entry by line, in the order received: those socketed in the same item (same owner, same `itemId`, which
 * is then the carrier item) share the line of the first one; a copy not socketed always has its own.
 */
export function groupCopies(copies: CollectionCopy[]): CopyLine[] {
  const lines: CopyLine[] = []
  const carriers = new Map<string, CopyLine>()
  for (const copy of copies) {
    const carrier = copy.socketedIn === null ? '' : JSON.stringify([copy.ownerType, copy.ownerId, copy.itemId])
    const line = carriers.get(carrier)
    if (line) {
      line.count++
    } else {
      const added = { copy, count: 1 }
      lines.push(added)
      if (carrier) carriers.set(carrier, added)
    }
  }
  return lines
}

/** what the title of a group counts: the found ones ("all" and "found"), the missing ones or those no longer owned */
export type CountKind = 'found' | 'missing' | 'notOwned'

/** entries no longer owned of a group and of its subgroups, at any depth */
const notOwned = (g: CollectionGroup): number =>
  g.entries.filter((e) => e.state === 'notOwned').length + g.groups.reduce((n, sub) => n + notOwned(sub), 0)

/** number in the title of a group under this filter, out of the total of the group; the missing are `total - found` */
export function groupCount(g: CollectionGroup, filter: WallFilter): { kind: CountKind; count: number } {
  if (filter === 'missing') return { kind: 'missing', count: g.total - g.found }
  if (filter === 'notOwned') return { kind: 'notOwned', count: notOwned(g) }
  return { kind: 'found', count: g.found }
}
