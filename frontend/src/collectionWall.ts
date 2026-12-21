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

/**
 * Largeur des caractères dans le nom d'une tuile (Georgia demi-gras), en em, mesurée dans le navigateur. Les lettres
 * accentuées prennent la largeur de leur lettre de base.
 */
const GLYPHS: Record<string, number> = {
  a: 0.596, b: 0.646, c: 0.531, d: 0.663, e: 0.572, f: 0.393, g: 0.577, h: 0.68, i: 0.354, j: 0.346, k: 0.632,
  l: 0.344, m: 1.016, n: 0.69, o: 0.636, p: 0.658, q: 0.648, r: 0.52, s: 0.513, t: 0.397, u: 0.677, v: 0.567,
  w: 0.863, x: 0.588, y: 0.562, z: 0.525, A: 0.758, B: 0.757, C: 0.715, D: 0.834, E: 0.721, F: 0.671, G: 0.807,
  H: 0.913, I: 0.446, J: 0.595, K: 0.817, L: 0.686, M: 1.023, N: 0.839, O: 0.82, P: 0.701, Q: 0.82, R: 0.797,
  S: 0.649, T: 0.684, U: 0.834, V: 0.762, W: 1.126, X: 0.809, Y: 0.732, Z: 0.689, "'": 0.269, '’': 0.269, '-': 0.379,
  'œ': 0.938, 'Œ': 1.101,
}
/** largeur d'un caractère hors de la table : une lettre moyenne */
const OTHER_GLYPH = 0.65
/** place du nom dans une tuile de 86 px : sans ses marges (2 × 4 px) ni sa bordure (2 × 1 px) */
const NAME_ROOM = 76

/** largeur en em d'un mot du nom */
const emWidth = (word: string): number => [...word].reduce((sum, c) => sum + (GLYPHS[c] ?? OTHER_GLYPH), 0)

/** crans du nom d'une tuile, du plus grand au plus petit : sa taille en px et sa classe */
const NAME_STEPS = [
  [11.5, ''],
  [10.5, 'smaller'],
  [10, 'smallest'],
] as const

/**
 * Taille du nom d'une tuile, d'après son mot le plus large (le navigateur passe à la ligne aux espaces et après un
 * trait d'union) : le premier cran où ce mot tient dans la tuile ; '' garde 11,5 px, 'smaller' 10,5 px, 'smallest'
 * 10 px, et 'tightest' (9,5 px) quand il ne tient pas même à 10 px.
 */
export function nameFit(name: string): '' | 'smaller' | 'smallest' | 'tightest' {
  const words = name.normalize('NFD').replace(/\p{M}/gu, '').split(/\s+|(?<=-)/)
  const em = Math.max(...words.map(emWidth))
  return NAME_STEPS.find(([size]) => em * size <= NAME_ROOM)?.[1] ?? 'tightest'
}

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
