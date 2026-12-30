import type { DescribedItem, ItemRecord, SpareItems } from './api'
import { GRIP } from './favourites.fixture'

// Test data of the spare copies, shared by the tests of their module and of the screens that show them.

/** copy of a Harlequin Crest (no roll, a defense), unless `item` says otherwise */
export const copy = (over: Partial<ItemRecord>, item: Partial<DescribedItem> = {}): ItemRecord => ({
  ...GRIP.copies[0],
  contentHash: `hash of ${over.id}`,
  ...over,
  item: {
    ...GRIP.copies[0].item,
    name: 'Harlequin Crest',
    baseName: 'Shako',
    code: 'uap',
    category: 'helm',
    uniqueId: 248,
    defense: 141,
    invWidth: 2,
    invHeight: 2,
    ...item,
  },
})

/** Nagelring with these values */
const nagel = (over: Partial<ItemRecord>, attack: number, find: number): ItemRecord =>
  copy(over, {
    name: 'Nagelring',
    baseName: 'Ring',
    code: 'rin',
    category: 'ring',
    uniqueId: 122,
    defense: null,
    invWidth: 1,
    invHeight: 1,
    properties: [`+${attack} to Attack Rating`, `${find}% Better Chance of Getting Magic Items`],
    rolls: [
      { place: 'properties', line: 0, value: attack, min: 50, max: 75, inRange: true },
      { place: 'properties', line: 1, value: find, min: 15, max: 30, inRange: true },
    ],
  })

const stash = {
  ownerType: 'stash',
  ownerId: '/Shared.d2i',
  ownerName: 'Shared stash',
  location: 'stash-tab-1',
  locationLabel: 'Tab 1',
} as const

export const WORN = copy(
  { id: 'worn', location: 'equipped', locationLabel: 'Equipped — Head', x: 1, y: 0 },
  { defense: 102 },
)
export const STORED = copy({ id: 'stored', ...stash })
export const LOW_RING = nagel({ id: 'ring-low', ...stash }, 59, 30)
export const BEST_RING = nagel({ id: 'ring-best', ownerId: '/Lydia', ownerName: 'Lydia' }, 75, 30)
/** in an archive folder, as good as the kept one */
export const OLD_CREST = copy({
  id: 'crest-old',
  ownerId: 'Old/MuleOne',
  ownerName: 'MuleOne',
  folder: 'Old',
  archived: true,
})

/** worn by a mule, so stored: it takes no cell of a grid */
export const MULE_CREST = copy({
  id: 'crest-mule',
  ownerId: '/MuleTwo',
  ownerName: 'MuleTwo',
  location: 'equipped',
  locationLabel: 'Equipped — Head',
  x: 1,
  y: 0,
})

/** one stored copy better than a worn one, two spare copies */
export const SPARE: SpareItems = {
  better: [{ worn: WORN, stored: STORED }],
  spare: [
    { copy: OLD_CREST, kept: STORED, cells: 4 },
    { copy: LOW_RING, kept: BEST_RING, cells: 1 },
  ],
  cells: 5,
}

const crests = (id: string) => Array.from({ length: 50 }, (_, i) => copy({ ...stash, id: `${id}-${i}` }))
/** lists too long to be drawn at once: 50 rows each */
export const LONG_SPARE: SpareItems = {
  better: crests('better').map((stored) => ({ worn: WORN, stored })),
  spare: crests('spare').map((spare) => ({ copy: spare, kept: STORED, cells: 4 })),
  cells: 200,
}
