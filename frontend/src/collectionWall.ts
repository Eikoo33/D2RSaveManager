import type { CollectionCopy, CollectionEntry, CollectionGroup } from './api'

/** filtre du mur de la collection : tout, manquantes, trouvées (possédées ou non), plus possédées */
export type WallFilter = 'all' | 'missing' | 'found' | 'notOwned'

const KEEPS: Record<Exclude<WallFilter, 'all'>, (e: CollectionEntry) => boolean> = {
  missing: (e) => e.state === 'missing',
  found: (e) => e.state !== 'missing',
  notOwned: (e) => e.state === 'notOwned',
}

/**
 * Arbre du mur réduit aux entrées que garde le filtre, à toute profondeur ; un groupe qui n'en garde aucune disparaît.
 * Les nombres d'un groupe (`found`, `total`) restent ceux de la collection.
 */
export function filterGroups(groups: CollectionGroup[], filter: WallFilter): CollectionGroup[] {
  if (filter === 'all') return groups
  const keep = KEEPS[filter]
  const prune = (list: CollectionGroup[]): CollectionGroup[] =>
    list
      .map((g) => ({ ...g, groups: prune(g.groups), entries: g.entries.filter(keep) }))
      .filter((g) => g.groups.length > 0 || g.entries.length > 0)
  return prune(groups)
}

/** couleur du nom d'une entrée, d'après sa nature (préfixe de sa clé de regroupement : `unique:`, `set:`…) */
const TONES: Record<string, string> = { unique: 'q-unique', set: 'q-set', rune: 'q-rune', runeword: 'q-runeword' }
export const entryTone = (key: string): string => TONES[key.slice(0, key.indexOf(':'))]

/** entrée trouvée (possédée ou non) de clé `key`, à toute profondeur ; null si elle manque ou n'est pas au mur */
export function findFound(groups: CollectionGroup[], key: string): CollectionEntry | null {
  for (const g of groups) {
    const e = g.entries.find((x) => x.key === key && x.state !== 'missing') ?? findFound(g.groups, key)
    if (e) return e
  }
  return null
}

/** ligne du détail d'une entrée : un exemplaire, ou les `count` exemplaires sertis dans un même objet */
export interface CopyLine {
  copy: CollectionCopy
  count: number
}

/**
 * Exemplaires d'une entrée par ligne, dans l'ordre reçu : ceux sertis dans le même objet (même propriétaire, même
 * `itemId`, qui est alors l'objet porteur) partagent la ligne du premier ; un exemplaire non serti a toujours la sienne.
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

/** ce que compte le titre d'un groupe : les trouvés (« tout » et « trouvé »), les manquants ou les plus possédés */
export type CountKind = 'found' | 'missing' | 'notOwned'

/** entrées plus possédées d'un groupe et de ses sous-groupes, à toute profondeur */
const notOwned = (g: CollectionGroup): number =>
  g.entries.filter((e) => e.state === 'notOwned').length + g.groups.reduce((n, sub) => n + notOwned(sub), 0)

/** nombre du titre d'un groupe sous ce filtre, sur le total du groupe ; les manquants sont `total - found` */
export function groupCount(g: CollectionGroup, filter: WallFilter): { kind: CountKind; count: number } {
  if (filter === 'missing') return { kind: 'missing', count: g.total - g.found }
  if (filter === 'notOwned') return { kind: 'notOwned', count: notOwned(g) }
  return { kind: 'found', count: g.found }
}
