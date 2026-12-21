import { describe, expect, it } from 'vitest'
import type { CollectionCopy, CollectionEntry, CollectionGroup, EntryState } from './api'
import { entryTone, filterGroups, findFound, groupCopies, groupCount, nameFit } from './collectionWall'

/** entrée du mur dans l'état donné */
const entry = (key: string, state: EntryState): CollectionEntry => ({
  key,
  name: key,
  code: 'cap',
  category: 'helm',
  uniqueId: null,
  setItemId: null,
  runes: [],
  state,
  find: state === 'missing' ? null : { foundAt: 1, origin: 'scan', source: null, novelty: false },
  copies: [],
})

const group = (key: string, entries: CollectionEntry[], groups: CollectionGroup[] = []): CollectionGroup => ({
  key,
  label: key,
  found: 1,
  total: 9,
  groups,
  entries,
})

const tree = [
  group('uniques', [], [
    group('weapons', [], [group('normal', [entry('unique:1', 'missing'), entry('unique:2', 'owned')])]),
    group('armour', [], [group('helm', [entry('unique:3', 'notOwned')])]),
  ]),
  group('runes', [entry('rune:r01', 'missing')]),
]

/** clés des groupes et des entrées gardés, à toute profondeur */
const keys = (groups: CollectionGroup[]): string[] =>
  groups.flatMap((g) => [g.key, ...g.entries.map((e) => e.key), ...keys(g.groups)])

describe('filtre du mur de la collection', () => {
  it('garde tout l’arbre avec « tout »', () => {
    expect(filterGroups(tree, 'all')).toBe(tree)
  })

  it('ne garde que les entrées manquantes, et les groupes qui en ont', () => {
    expect(keys(filterGroups(tree, 'missing'))).toEqual([
      'uniques',
      'weapons',
      'normal',
      'unique:1',
      'runes',
      'rune:r01',
    ])
  })

  it('« trouvé » garde les entrées possédées et celles qui ne le sont plus', () => {
    expect(keys(filterGroups(tree, 'found'))).toEqual([
      'uniques',
      'weapons',
      'normal',
      'unique:2',
      'armour',
      'helm',
      'unique:3',
    ])
  })

  it('ne garde que les entrées plus possédées', () => {
    expect(keys(filterGroups(tree, 'notOwned'))).toEqual(['uniques', 'armour', 'helm', 'unique:3'])
  })

  it('garde les nombres de chaque groupe, quel que soit le filtre', () => {
    const [uniques] = filterGroups(tree, 'notOwned')
    expect([uniques.found, uniques.total, uniques.label]).toEqual([1, 9, 'uniques'])
  })
})

describe('couleur du nom d’une entrée', () => {
  it('suit la nature de l’entrée, donnée par le préfixe de sa clé', () => {
    expect(['unique:3', 'set:139', 'rune:r01', 'runeword:spirit'].map(entryTone)).toEqual([
      'q-unique',
      'q-set',
      'q-rune',
      'q-runeword',
    ])
  })
})

describe('entrée trouvée du mur, par sa clé', () => {
  it('cherche à toute profondeur', () => {
    expect(findFound(tree, 'unique:3')?.state).toBe('notOwned')
    expect(findFound(tree, 'unique:2')?.state).toBe('owned')
  })

  it('ne rend rien pour une entrée manquante ou absente du mur', () => {
    expect(findFound(tree, 'unique:1')).toBeNull()
    expect(findFound(tree, 'rune:r01')).toBeNull()
    expect(findFound(tree, 'unique:99')).toBeNull()
  })
})

/** exemplaire de l'objet `itemId` chez `ownerId`, serti dans `socketedIn` s'il est donné */
const copy = (ownerId: string, itemId: string, socketedIn: string | null = null): CollectionCopy => ({
  itemId,
  ownerType: 'character',
  ownerId,
  ownerName: ownerId,
  ownerClass: null,
  folder: '',
  archived: false,
  location: 'equipped',
  locationLabel: 'Equipped',
  socketedIn,
})

/** lignes du détail : propriétaire, objet et nombre d'exemplaires de chacune */
const lines = (copies: CollectionCopy[]) => groupCopies(copies).map((l) => [l.copy.ownerId, l.copy.itemId, l.count])

describe('exemplaires d’une entrée, par ligne du détail', () => {
  it('regroupe les exemplaires sertis dans le même objet, à la place du premier', () => {
    const copies = [
      copy('Eikrud', 'merc#1', 'Infinity'),
      copy('Kara', 'kara#4', 'Infinity'),
      copy('Eikrud', 'merc#1', 'Infinity'),
      copy('Kara', 'kara#4', 'Infinity'),
      copy('Kara', 'kara#4', 'Infinity'),
    ]
    expect(lines(copies)).toEqual([
      ['Eikrud', 'merc#1', 2],
      ['Kara', 'kara#4', 3],
    ])
  })

  it('sépare les objets porteurs distincts, même de même nom, et ceux de deux propriétaires', () => {
    const copies = [
      copy('Eikrud', 'e#1', 'Infinity'),
      copy('Eikrud', 'e#2', 'Infinity'),
      copy('Kara', 'e#1', 'Infinity'),
      { ...copy('Kara', 'e#1', 'Infinity'), ownerType: 'stash' },
    ]
    expect(groupCopies(copies).map((l) => l.count)).toEqual([1, 1, 1, 1])
  })

  it('laisse sur sa ligne chaque exemplaire non serti, même du même objet', () => {
    const copies = [copy('Eikrud', 'e#1'), copy('Eikrud', 'e#1'), copy('Eikrud', 'e#1', 'Spirit')]
    expect(lines(copies)).toEqual([
      ['Eikrud', 'e#1', 1],
      ['Eikrud', 'e#1', 1],
      ['Eikrud', 'e#1', 1],
    ])
  })
})

describe('nombre du titre d’un groupe, selon le filtre', () => {
  const uniques = tree[0]

  it('compte les trouvés avec « tout » et « trouvé »', () => {
    expect(groupCount(uniques, 'all')).toEqual({ kind: 'found', count: 1 })
    expect(groupCount(uniques, 'found')).toEqual({ kind: 'found', count: 1 })
  })

  it('compte les manquants avec « manquant » : le total moins les trouvés', () => {
    expect(groupCount(uniques, 'missing')).toEqual({ kind: 'missing', count: 8 })
  })

  it('compte les entrées plus possédées du groupe et de ses sous-groupes, à toute profondeur', () => {
    const deep = group('all', [entry('set:1', 'notOwned'), entry('set:2', 'owned')], [uniques])
    expect(groupCount(deep, 'notOwned')).toEqual({ kind: 'notOwned', count: 2 })
    expect(groupCount(tree[1], 'notOwned')).toEqual({ kind: 'notOwned', count: 0 })
  })
})

describe('taille du nom d’une tuile, d’après son mot le plus large', () => {
  it('garde la taille normale quand chaque mot tient dans la tuile', () => {
    expect(nameFit('The Gnasher')).toBe('')
    expect(nameFit('Stormshield')).toBe('')
  })

  it('réduit d’un cran le nom dont un mot dépasse de peu', () => {
    expect(nameFit('Executioner’s Justice')).toBe('smaller')
    expect(nameFit('Kaléidoscope de Mara')).toBe('smaller')
  })

  it('réduit de deux crans le nom dont un mot dépasse davantage', () => {
    expect(nameFit('La Désapointeuse')).toBe('smallest')
    expect(nameFit('Ars Dul’Mephistos')).toBe('smallest')
  })

  it('réduit de trois crans le nom dont un mot ne tient pas même au deuxième cran', () => {
    expect(nameFit('Thunderstroke')).toBe('tightest')
    expect(nameFit('Écorcheur de Messerschmidt')).toBe('tightest')
    expect(nameFit('Messerschmidt’s Reaver')).toBe('tightest')
  })

  it('coupe un mot après son trait d’union, comme le navigateur', () => {
    expect(nameFit('Toute-puissance d’Ondal')).toBe('')
  })

  it('compte un caractère hors de la table comme une lettre moyenne', () => {
    expect(nameFit('Ж'.repeat(10))).toBe('')
    expect(nameFit('Ж'.repeat(11))).not.toBe('')
  })
})
