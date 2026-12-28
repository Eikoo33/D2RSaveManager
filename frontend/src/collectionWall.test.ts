/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import type { CollectionCopy, CollectionEntry, CollectionGroup, EntryState } from './api'
import {
  entryTone,
  filterByName,
  filterGroups,
  findFound,
  findMissing,
  groupCopies,
  groupCount,
  nameFit,
  parentPaths,
} from './collectionWall'

/** entry of the wall in the given state */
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

/** keys of the groups and entries kept, at any depth */
const keys = (groups: CollectionGroup[]): string[] =>
  groups.flatMap((g) => [g.key, ...g.entries.map((e) => e.key), ...keys(g.groups)])

describe('filter of the collection wall', () => {
  it('keeps the whole tree with "all"', () => {
    expect(filterGroups(tree, 'all')).toBe(tree)
  })

  it('keeps only the missing entries, and the groups that have some', () => {
    expect(keys(filterGroups(tree, 'missing'))).toEqual([
      'uniques',
      'weapons',
      'normal',
      'unique:1',
      'runes',
      'rune:r01',
    ])
  })

  it('"found" keeps the entries owned and those no longer owned', () => {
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

  it('keeps only the entries no longer owned', () => {
    expect(keys(filterGroups(tree, 'notOwned'))).toEqual(['uniques', 'armour', 'helm', 'unique:3'])
  })

  it('keeps the numbers of each group, whatever the filter', () => {
    const [uniques] = filterGroups(tree, 'notOwned')
    expect([uniques.found, uniques.total, uniques.label]).toEqual([1, 9, 'uniques'])
  })
})

describe('search of a name on the collection wall', () => {
  /** the same tree, its entries with real names */
  const named = [
    group('uniques', [], [
      group('weapons', [], [
        group('normal', [
          { ...entry('unique:1', 'missing'), name: 'The Gnasher' },
          { ...entry('unique:2', 'owned'), name: 'Écorcheur de Messerschmidt' },
        ]),
      ]),
      group('armour', [], [group('helm', [{ ...entry('unique:3', 'notOwned'), name: 'Harlequin Crest' }])]),
    ]),
    group('runes', [{ ...entry('rune:r01', 'missing'), name: 'El Rune' }]),
  ]

  it('keeps only the entries whose name holds the text, under all their headings', () => {
    expect(keys(filterByName(named, 'quin'))).toEqual(['uniques', 'armour', 'helm', 'unique:3'])
  })

  it('ignores the case, the accents and the spaces around the text', () => {
    expect(keys(filterByName(named, '  ecorCHEUR de '))).toEqual(['uniques', 'weapons', 'normal', 'unique:2'])
  })

  it('finds a ligature by its two letters, and the two letters by the ligature', () => {
    const eyes = [
      group('sets', [
        { ...entry('set:1', 'missing'), name: 'Œil sans paupière de Tal Rasha' },
        { ...entry('set:2', 'missing'), name: 'Naegelring' },
      ]),
    ]
    const found = (text: string) => keys(filterByName(eyes, text))
    expect(['oeil', 'œil', 'OEIL', 'nægel', 'sans'].map(found)).toEqual([
      ['sets', 'set:1'],
      ['sets', 'set:1'],
      ['sets', 'set:1'],
      ['sets', 'set:2'],
      ['sets', 'set:1'],
    ])
  })

  it('finds a name with an apostrophe by a space in its place, and by each kind of apostrophe', () => {
    const eyes = [
      group('sets', [
        { ...entry('set:1', 'missing'), name: 'L’Œil d’Etlich' },
        { ...entry('set:2', 'missing'), name: 'Oeuvre' },
      ]),
    ]
    const found = (text: string) => keys(filterByName(eyes, text))
    expect(['l oeil', "l'oeil", 'l’œil', 'l\u00A0oeil', 'etlich oeil'].map(found)).toEqual(
      Array(5).fill(['sets', 'set:1']),
    )
  })

  it('searches the names of the entries, not the headings', () => {
    expect(filterByName(named, 'weapons')).toEqual([])
  })

  it('keeps the whole tree without a text, or with spaces only', () => {
    expect(filterByName(named, '')).toBe(named)
    expect(filterByName(named, '  ')).toBe(named)
  })

  it('keeps the numbers of each group', () => {
    const [uniques] = filterByName(named, 'quin')
    expect([uniques.found, uniques.total, uniques.label]).toEqual([1, 9, 'uniques'])
  })

  it('adds to the filter of the states', () => {
    expect(keys(filterByName(filterGroups(named, 'missing'), 'el'))).toEqual(['runes', 'rune:r01'])
  })
})

describe('colour of the name of an entry', () => {
  it('follows the nature of the entry, given by the prefix of its key', () => {
    expect(['unique:3', 'set:139', 'rune:r01', 'runeword:spirit'].map(entryTone)).toEqual([
      'q-unique',
      'q-set',
      'q-rune',
      'q-runeword',
    ])
  })
})

describe('found entry of the wall, by its key', () => {
  it('searches at any depth', () => {
    expect(findFound(tree, 'unique:3')?.state).toBe('notOwned')
    expect(findFound(tree, 'unique:2')?.state).toBe('owned')
  })

  it('returns nothing for an entry missing or not on the wall', () => {
    expect(findFound(tree, 'unique:1')).toBeNull()
    expect(findFound(tree, 'rune:r01')).toBeNull()
    expect(findFound(tree, 'unique:99')).toBeNull()
  })

  it('finds a missing entry by its key, at any depth, not a found one', () => {
    expect(findMissing(tree, 'unique:1')?.state).toBe('missing')
    expect(findMissing(tree, 'rune:r01')?.state).toBe('missing')
    expect(findMissing(tree, 'unique:3')).toBeNull()
    expect(findMissing(tree, 'unique:99')).toBeNull()
  })
})

describe('groups that hold an entry of the wall', () => {
  it('gives the path of keys of each one, from the category down to the group of its tile', () => {
    expect(parentPaths(tree, 'unique:3')).toEqual(['uniques', 'uniques/armour', 'uniques/armour/helm'])
    expect(parentPaths(tree, 'rune:r01')).toEqual(['runes'])
  })

  it('gives none for an entry that is not on the wall', () => {
    expect(parentPaths(tree, 'unique:99')).toEqual([])
  })
})

/** copy of the item `itemId` owned by `ownerId`, socketed in `socketedIn` when given */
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

/** lines of the detail: owner, item and number of copies of each */
const lines = (copies: CollectionCopy[]) => groupCopies(copies).map((l) => [l.copy.ownerId, l.copy.itemId, l.count])

describe('copies of an entry, by line of the detail', () => {
  it('groups the copies socketed in the same item, at the place of the first one', () => {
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

  it('separates the distinct carrier items, even with the same name, and those of two owners', () => {
    const copies = [
      copy('Eikrud', 'e#1', 'Infinity'),
      copy('Eikrud', 'e#2', 'Infinity'),
      copy('Kara', 'e#1', 'Infinity'),
      { ...copy('Kara', 'e#1', 'Infinity'), ownerType: 'stash' },
    ]
    expect(groupCopies(copies).map((l) => l.count)).toEqual([1, 1, 1, 1])
  })

  it('leaves each copy not socketed on its own line, even of the same item', () => {
    const copies = [copy('Eikrud', 'e#1'), copy('Eikrud', 'e#1'), copy('Eikrud', 'e#1', 'Spirit')]
    expect(lines(copies)).toEqual([
      ['Eikrud', 'e#1', 1],
      ['Eikrud', 'e#1', 1],
      ['Eikrud', 'e#1', 1],
    ])
  })
})

describe('number in the title of a group, according to the filter', () => {
  const uniques = tree[0]

  it('counts the found ones with "all" and "found"', () => {
    expect(groupCount(uniques, 'all')).toEqual({ kind: 'found', count: 1 })
    expect(groupCount(uniques, 'found')).toEqual({ kind: 'found', count: 1 })
  })

  it('counts the missing ones with "missing": the total minus the found ones', () => {
    expect(groupCount(uniques, 'missing')).toEqual({ kind: 'missing', count: 8 })
  })

  it('counts the entries no longer owned of the group and of its subgroups, at any depth', () => {
    const deep = group('all', [entry('set:1', 'notOwned'), entry('set:2', 'owned')], [uniques])
    expect(groupCount(deep, 'notOwned')).toEqual({ kind: 'notOwned', count: 2 })
    expect(groupCount(tree[1], 'notOwned')).toEqual({ kind: 'notOwned', count: 0 })
  })
})

describe('size of the name of a tile, from its widest word', () => {
  it('keeps the normal size when every word fits in the tile', () => {
    expect(nameFit('Stormshield')).toBe('')
    expect(nameFit('Thunderstroke')).toBe('')
    expect(nameFit('Écorcheur de Messerschmidt')).toBe('')
  })

  it('makes the only name of the game that is too wide one step smaller', () => {
    expect(nameFit('Messerschmidt’s Reaver')).toBe('smaller')
  })

  it('has a single smaller size, however wide the widest word is', () => {
    expect([8, 9, 10, 11].map((n) => nameFit('M'.repeat(n)))).toEqual(['', 'smaller', 'smaller', 'smaller'])
  })

  it('gives an accented letter the width of its base letter', () => {
    expect(nameFit('í'.repeat(25))).toBe('')
  })

  it('breaks a word after its hyphen, like the browser', () => {
    expect(nameFit('Toute-puissance d’Ondal')).toBe('')
    expect(nameFit('Toutepuissance d’Ondal')).toBe('smaller')
  })

  it('counts a character missing from the table as an average letter', () => {
    expect(nameFit('Ж'.repeat(12))).toBe('')
    expect(nameFit('Ж'.repeat(13))).not.toBe('')
  })
})
