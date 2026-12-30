import type { DescribedItem, FavouriteItem, FavouriteList, FavouritesView, ItemPage, ItemRecord } from './api'

// Test data of the favourites, shared by the tests of the Favourites sub-tab and of its windows.

/** described item, like `ItemRecord.item` */
const described = (over: Partial<DescribedItem>): DescribedItem =>
  ({
    name: '',
    baseName: '',
    code: '',
    category: 'misc',
    categoryLabel: '',
    quality: 'normal',
    qualityLabel: 'Normal',
    runeword: false,
    properties: [],
    setBonuses: [],
    socketed: [],
    invWidth: 1,
    invHeight: 1,
    graphic: null,
    uniqueId: null,
    setItemId: null,
    ...over,
  }) as DescribedItem

/** item read: a copy of a favourite */
const record = (over: Partial<ItemRecord>): ItemRecord =>
  ({
    id: '1a2b3c4d',
    item: described({ name: 'Venom Grip', code: 'xlg', category: 'glov', quality: 'unique', uniqueId: 291 }),
    ownerType: 'character',
    ownerId: '/Eikar',
    ownerName: 'Eikar',
    ownerClass: 'Sorceress',
    ownerClassId: 1,
    folder: '',
    archived: false,
    location: 'stash',
    locationLabel: 'Personal stash',
    x: 0,
    y: 4,
    contentHash: '84aa7b8472e06373',
    compact: false,
    duplicateId: false,
    ...over,
  }) as ItemRecord

/** favourite: the snapshot of the item and its copies */
export const entry = (over: Partial<FavouriteItem>): FavouriteItem => ({
  id: '1a2b3c4d',
  name: 'Venom Grip',
  baseName: 'Demonhide Gloves',
  quality: 'unique',
  code: 'xlg',
  category: 'glov',
  graphic: null,
  uniqueId: 291,
  setItemId: null,
  invWidth: 2,
  invHeight: 2,
  copies: [],
  lastSeen: null,
  ...over,
})

const CREST = described({ name: 'Harlequin Crest', code: 'uap', category: 'helm', quality: 'unique', uniqueId: 254 })
/** favourite with one copy */
export const GRIP = entry({ copies: [record({})] })
/** favourite with two copies, one of them archived */
export const SHAKO = entry({
  id: '0badc0de',
  name: 'Harlequin Crest',
  baseName: 'Shako',
  code: 'uap',
  category: 'helm',
  uniqueId: 254,
  copies: [
    record({ id: '/Eikar#0badc0de', item: CREST, ownerName: 'Eikar', location: 'inventory', duplicateId: true }),
    record({
      id: 'Archive/Lydia#0badc0de',
      item: CREST,
      ownerId: 'Archive/Lydia',
      ownerName: 'Lydia',
      folder: 'Archive',
      archived: true,
      location: 'equipped',
      x: 1,
      duplicateId: true,
    }),
  ],
})
/** favourite not found in the saves */
export const RING = entry({
  id: 'deadbeef',
  name: 'Bul-Kathos Wedding Band',
  quality: 'unique',
  code: 'rin',
  category: 'ring',
})

/** list with these items */
export const list = (name: string, entries: FavouriteItem[] = []): FavouriteList => ({ name, entries })
/** view of the API: a list of three items (one copy, two copies, not found), then an empty list */
export const VIEW: FavouritesView = { lists: [list('Build', [GRIP, SHAKO, RING]), list('runes')] }

/** page of results of the search */
export const page = (items: ItemRecord[]): ItemPage => ({
  total: items.length,
  entryTotal: items.length,
  page: 0,
  size: 20,
  entries: [{ key: 'k', catalogueKey: null, items }],
  categories: [],
  qualities: [],
  owners: [],
})
/** compact item, which cannot be a favourite */
export const RUNE = record({ id: '/Eikar#r1', item: described({ name: 'Ber Rune', code: 'r30' }), compact: true })
/** item in no list */
export const OTHER = record({ id: '/Eikar#cafebabe', item: described({ name: 'Arachnid Mesh' }) })
