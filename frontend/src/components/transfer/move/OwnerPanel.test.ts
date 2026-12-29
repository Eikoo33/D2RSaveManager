/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type CarryConflict,
  type CharacterInfo,
  type ItemRecord,
  type Status,
  type StashInfo,
} from '../../../api'
import { clearPicks, isPicked, pickCount, togglePick } from '../../../selection'
import { store } from '../../../store'
import { endItemDrag } from '../../../itemDrag'
import { SLOTS } from '../../../dollSlots'
import OwnerPanel from './OwnerPanel.vue'

/** item `id` of its owner, in the place `location`, at (x, y); `code`: type (`box`: Horadric Cube) */
const rec = (ownerId: string, n: number, location: string, x = 0, y = 0, code = 'hax') =>
  ({
    id: `${ownerId}#${n}`,
    item: {
      name: `Objet ${n}`,
      code,
      category: 'weap',
      quality: 'magic',
      invWidth: 1,
      invHeight: 1,
      equipSlots: [4, 5, 11, 12],
    },
    contentHash: `hash-${n}`,
    compact: false,
    duplicateId: false,
    ownerType: ownerId.endsWith('.d2i') ? 'stash' : 'character',
    ownerId,
    ownerName: 'Azula',
    folder: '',
    location,
    x,
    y,
  }) as ItemRecord

const CHARACTERS = [
  {
    id: '/Azula',
    name: 'Azula',
    folder: '',
    archived: false,
    classId: 1,
    className: 'Sorceress',
    level: 80,
    hasMercenary: true,
    hasCube: true,
  },
  {
    id: 'Mules/Bob',
    name: 'Bob',
    folder: 'Mules',
    archived: true,
    classId: 4,
    className: 'Barbarian',
    level: 1,
    hasMercenary: false,
    hasCube: false,
  },
] as CharacterInfo[]
const STASHES = [{ id: '/Shared.d2i', name: 'Shared stash', normalTabs: 3 }] as StashInfo[]

// Azula owns a Horadric Cube, kept in her personal stash
const AZULA = [
  rec('/Azula', 1, 'equipped', 1),
  rec('/Azula', 2, 'inventory', 3, 1),
  rec('/Azula', 3, 'cube', 0, 0),
  rec('/Azula', 4, 'stash', 0, 0, 'box'),
]
const SHARED = [rec('/Shared.d2i', 1, 'stash-tab-1', 0, 0), rec('/Shared.d2i', 2, 'stash-tab-3', 9, 9)]

/** sheet of a character as the API returns it */
const sheet = (
  character: CharacterInfo,
  items: ItemRecord[],
  inventoryCarryConflicts: CarryConflict[] = [],
  hiddenItems: ItemRecord[] = [],
) =>
  ({
    character,
    items,
    hiddenCells: [{ location: 'cube', x: 2, y: 3, width: 1, height: 1 }, ...hiddenItems.map(cellOf)],
    hiddenItems,
    inventoryCarryConflicts,
    weaponSetInHand: 1,
  }) as Awaited<ReturnType<typeof api.character>>
/** detail of a shared stash as the API returns it: its hidden items, and one more hidden cell */
const stashDetail = (items: ItemRecord[], hiddenItems: ItemRecord[] = []) => ({
  items,
  hiddenCells: hiddenItems.map(cellOf),
  hiddenItems,
})
/** hidden cells of a hidden item, as the API returns them too */
const cellOf = (r: ItemRecord) => ({ location: r.location, x: r.x, y: r.y, width: 1, height: 1 })
/** potion of Azula in her inventory */
const POTION = {
  ...rec('/Azula', 5, 'inventory', 5, 2, 'hp5'),
  item: { ...rec('/Azula', 5, 'inventory', 5, 2, 'hp5').item, name: 'Super Healing Potion', category: 'poti' },
} as ItemRecord

let characterSheet: ReturnType<typeof vi.spyOn>
let stashItems: ReturnType<typeof vi.spyOn>

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.revision = 0
  clearPicks()
  characterSheet = vi.spyOn(api, 'character').mockImplementation(async (_folder, name) =>
    sheet(CHARACTERS.find((c) => c.name === name)!, name === 'Azula' ? AZULA : []),
  )
  stashItems = vi.spyOn(api, 'stash').mockResolvedValue(stashDetail(SHARED))
})

function open() {
  return mount(OwnerPanel, { props: { characters: CHARACTERS, stashes: STASHES } })
}

/** lists of owners shown */
const lists = (w: VueWrapper) => w.findAll<HTMLSelectElement>('select.owner')

/** buttons of the shared stashes */
const stashButtons = (w: VueWrapper) => w.findAll('button.stash-owner')

/**
 * chooses `owner`: a shared stash by its button, a character in the list that offers it; '' puts back on its prompt the
 * list where an owner is chosen
 */
async function choose(w: VueWrapper, owner: string) {
  const stash = STASHES.find((s) => s.id === owner)
  if (stash) await stashButtons(w).find((b) => b.text() === stash.name)!.trigger('click')
  else {
    const list = lists(w).find((l) =>
      owner === '' ? l.element.value !== '' : [...l.element.options].some((o) => o.value === owner),
    )!
    await list.setValue(owner)
  }
  await flushPromises()
}

/** titles of the grids and of the dolls, without the free cells of the tabs of a stash nor the buttons I and II */
const titles = (w: VueWrapper) =>
  w.findAll('.panel-title').map((p) => p.text().replace(/ \d+ (free|libres?)$|III$/, ''))
const dispatch = (el: Element, type: string) => el.dispatchEvent(new Event(type, { bubbles: true, cancelable: true }))

describe('panel of an owner: choice', () => {
  it('keeps the choice in a single list: the others go back to their prompt', async () => {
    store.status = { language: 'en', muleRegex: '^Azu' } as Status
    const w = open()
    await choose(w, '/Azula')
    expect(lists(w).map((l) => [l.element.value, l.classes('unset')])).toEqual([
      ['', true],
      ['/Azula', false],
    ])
    expect(characterSheet).toHaveBeenLastCalledWith('', 'Azula')
    expect(stashButtons(w)[0].attributes('aria-pressed')).toBe('false')
    await choose(w, '/Shared.d2i')
    expect(lists(w).map((l) => l.element.value)).toEqual(['', ''])
    expect(stashButtons(w)[0].attributes('aria-pressed')).toBe('true')
    expect(stashButtons(w)[0].classes()).toContain('on')
    expect(stashItems).toHaveBeenCalledWith('/Shared.d2i')
    await choose(w, '/Azula')
    expect(stashButtons(w)[0].attributes('aria-pressed')).toBe('false')
  })

  it('shows the equipment, the mercenary, the inventory, the personal stash and the cube of a character', async () => {
    const w = open()
    await choose(w, '/Azula')
    expect(characterSheet).toHaveBeenCalledWith('', 'Azula')
    expect(titles(w)).toEqual([
      'Equipment (1)',
      'Mercenary (0)',
      'Inventory (1)',
      'Personal stash (1)',
      'Horadric Cube (1)',
    ])
    expect(w.findAll('.tile').map((b) => [b.attributes('title'), b.attributes('draggable')])).toEqual([
      ['Objet 1', 'true'],
      ['Objet 2', 'true'],
      ['Objet 4', 'true'],
      ['Objet 3', 'true'],
    ])
    // hidden cell without a served item: hatched
    expect(w.findAll('.hidden-cell')).toHaveLength(1)
  })

  it('reads an archived character in its folder, without a mercenary when it has none', async () => {
    const w = open()
    await choose(w, 'Mules/Bob')
    expect(characterSheet).toHaveBeenCalledWith('Mules', 'Bob')
    // Bob owns no cube: no grid of the cube
    expect(titles(w)).toEqual(['Equipment (0)', 'Inventory (0)', 'Personal stash (0)'])
  })

  it('shows neither the cube nor the equipment of a mule, but its mercenary', async () => {
    store.status = { language: 'en', muleRegex: '^Azu' } as Status
    const w = open()
    await choose(w, '/Azula')
    expect(titles(w)).toEqual(['Mercenary (0)', 'Inventory (1)', 'Personal stash (1)'])
  })

  it('shows each normal tab of a shared stash, empty ones included', async () => {
    const w = open()
    await choose(w, '/Shared.d2i')
    expect(stashItems).toHaveBeenCalledWith('/Shared.d2i')
    expect(titles(w)).toEqual(['Tab 1 (1)', 'Tab 2 (0)', 'Tab 3 (1)'])
    const grids = w.findAll('.grid.cells')
    expect(grids.map((g) => g.attributes('style'))).toEqual(Array(3).fill('--cols: 10; --rows: 10;'))
    expect(grids[2].findAll('.tile').map((b) => [b.attributes('title'), b.attributes('draggable')])).toEqual([
      ['Objet 2', 'true'],
    ])
  })

  it('opens a stash on all its tabs together, with their free cells once it is read', async () => {
    let answer!: (detail: ReturnType<typeof stashDetail>) => void
    stashItems.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    const w = open()
    await choose(w, '/Shared.d2i')
    expect(w.findAll('[role="tab"]').map((b) => b.text())).toEqual(['Overview', 'Tab 1', 'Tab 2', 'Tab 3'])
    expect(w.find('.free-line').exists()).toBe(false)
    answer(stashDetail(SHARED))
    await flushPromises()
    expect(w.get('.free-line').text()).toBe('298 free cells out of 300')
    await w.findAll('[role="tab"]')[2].trigger('click')
    store.revision++
    await flushPromises()
    // the open tab stays open when the stash is read again
    expect(w.findAll('[role="tab"]').map((b) => b.attributes('aria-selected'))).toEqual([
      'false',
      'false',
      'true',
      'false',
    ])
  })

  it('opens a stash on all its tabs together again after a reading that failed', async () => {
    const w = open()
    await choose(w, '/Shared.d2i')
    await w.findAll('[role="tab"]')[2].trigger('click')
    stashItems.mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'Cannot read Shared.d2i'))
    store.revision++
    await flushPromises()
    expect(w.find('[role="tablist"]').exists()).toBe(false)
    store.revision++
    await flushPromises()
    expect(w.findAll('[role="tab"]').map((b) => b.attributes('aria-selected'))).toEqual([
      'true',
      'false',
      'false',
      'false',
    ])
  })

  it('opens another stash on all its tabs together', async () => {
    const other = { id: '/Other.d2i', name: 'Other stash', normalTabs: 1 } as StashInfo
    const w = mount(OwnerPanel, { props: { characters: [], stashes: [...STASHES, other] } })
    await stashButtons(w)[0].trigger('click')
    await flushPromises()
    await w.findAll('[role="tab"]')[2].trigger('click')
    await stashButtons(w)[1].trigger('click')
    await flushPromises()
    expect(w.findAll('[role="tab"]').map((b) => b.attributes('aria-selected'))).toEqual(['true', 'false'])
  })

  it('names the tabs of the stash in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = open()
    await choose(w, '/Shared.d2i')
    expect(titles(w)).toEqual(['Onglet 1 (1)', 'Onglet 2 (0)', 'Onglet 3 (1)'])
  })

  it('goes from one owner to the other, and shows nothing more when none is chosen', async () => {
    const w = open()
    await choose(w, '/Shared.d2i')
    await choose(w, '/Azula')
    expect(titles(w)[0]).toBe('Equipment (1)')
    await choose(w, '')
    expect(w.find('.grid-block').exists()).toBe(false)
  })
})

describe('panel of an owner: duplicated items of an "only one per inventory" group', () => {
  const conflicts = (w: VueWrapper) => w.findAll('p.carry-conflict').map((p) => p.text())

  beforeEach(() => {
    characterSheet.mockImplementation(async (_folder: string, name: string) =>
      name === 'Azula'
        ? sheet(CHARACTERS[0], AZULA, [{ itemIds: ['/Azula#2', '/Azula#3'] }, { itemIds: ['/Azula#1', '/Azula#4'] }])
        : sheet(CHARACTERS[1], []),
    )
  })

  it('warns above the grids of a character, one line per group, with the name of the items', async () => {
    const w = open()
    await choose(w, '/Azula')
    expect(conflicts(w)).toEqual([
      'Inventory: the game allows only one of these, this character holds several: Objet 2, Objet 3.',
      'Inventory: the game allows only one of these, this character holds several: Objet 1, Objet 4.',
    ])
    const warning = w.get('p.carry-conflict').element
    const grids = w.get('.layout-panels').element
    expect(warning.compareDocumentPosition(grids) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
  })

  it('warns in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = open()
    await choose(w, '/Azula')
    expect(conflicts(w)[0]).toBe(
      'Inventaire : un seul de ce type est permis par le jeu, ce personnage en a plusieurs : Objet 2, Objet 3.',
    )
  })

  it('shows nothing for a character without a conflict, a shared stash or no owner', async () => {
    const w = open()
    await choose(w, '/Azula')
    await choose(w, 'Mules/Bob')
    expect(conflicts(w)).toEqual([])
    await choose(w, '/Azula')
    await choose(w, '/Shared.d2i')
    expect(conflicts(w)).toEqual([])
    await choose(w, '/Azula')
    await choose(w, '')
    expect(conflicts(w)).toEqual([])
  })
})

describe('panel of an owner: reading again', () => {
  it('sends the items read at each reading, none without an owner or when the reading fails', async () => {
    stashItems.mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'Cannot read Shared.d2i'))
    const w = open()
    await choose(w, '/Azula')
    store.revision++
    await flushPromises()
    await choose(w, '/Shared.d2i')
    await choose(w, '/Azula')
    await choose(w, '')
    expect(w.emitted('items')).toEqual([[AZULA], [AZULA], [[]], [AZULA], [[]]])
  })

  it('reads the chosen owner again when the saves change', async () => {
    const w = open()
    await choose(w, '/Azula')
    characterSheet.mockResolvedValue(sheet(CHARACTERS[0], [rec('/Azula', 1, 'inventory', 5, 2)]))
    store.revision++
    await flushPromises()
    expect(characterSheet).toHaveBeenCalledTimes(2)
    // the cube is gone with the other items
    expect(titles(w)).toEqual(['Equipment (0)', 'Mercenary (0)', 'Inventory (1)', 'Personal stash (0)'])
  })

  it('keeps the grids shown while the same owner is read again, until the answer', async () => {
    const w = open()
    await choose(w, '/Azula')
    let answer!: (s: Awaited<ReturnType<typeof api.character>>) => void
    characterSheet.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    store.revision++
    await flushPromises()
    expect(titles(w)).toEqual([
      'Equipment (1)',
      'Mercenary (0)',
      'Inventory (1)',
      'Personal stash (1)',
      'Horadric Cube (1)',
    ])
    expect(w.findAll('.hidden-cell')).toHaveLength(1)
    expect(w.emitted('items')).toEqual([[AZULA]])
    answer(sheet(CHARACTERS[0], [rec('/Azula', 1, 'inventory', 5, 2)]))
    await flushPromises()
    expect(titles(w)).toEqual(['Equipment (0)', 'Mercenary (0)', 'Inventory (1)', 'Personal stash (0)'])
    expect(w.emitted('items')).toHaveLength(2)
  })

  it('keeps the tabs of the stash while it is read again, until the answer', async () => {
    const w = open()
    await choose(w, '/Shared.d2i')
    let answer!: (detail: ReturnType<typeof stashDetail>) => void
    stashItems.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    store.revision++
    await flushPromises()
    expect(titles(w)).toEqual(['Tab 1 (1)', 'Tab 2 (0)', 'Tab 3 (1)'])
    answer(stashDetail([]))
    await flushPromises()
    expect(titles(w)).toEqual(['Tab 1 (0)', 'Tab 2 (0)', 'Tab 3 (0)'])
  })

  describe('weapon set shown', () => {
    /** weapon in the slot 4 (set I) or 11 (set II) of the owner, named after its slot */
    const weapon = (slot: number, ownerId = '/Azula') => rec(ownerId, slot, 'equipped', slot)
    /** sheet of the character with these weapons, saved with this set in hand */
    const saved = (weaponSetInHand: number, items: ItemRecord[], hiddenItems: ItemRecord[] = []) => ({
      ...sheet(CHARACTERS[0], items, [], hiddenItems),
      weaponSetInHand,
    })
    /** pressed button of the choice I / II, null when it is not offered; then the weapons drawn */
    const shown = (w: VueWrapper) => {
      const pressed = w.find('.swap button[aria-pressed="true"]')
      return [pressed.exists() ? pressed.text() : null, ...w.findAll('.doll .tile').map((b) => b.attributes('title'))]
    }
    const readAgain = async () => {
      store.revision++
      await flushPromises()
    }

    it('opens each character on the set in hand at the last save', async () => {
      const w = open()
      characterSheet.mockResolvedValue(saved(2, [weapon(4), weapon(11)]))
      await choose(w, '/Azula')
      expect(shown(w)).toEqual(['II', 'Objet 11'])
      characterSheet.mockResolvedValue(saved(1, [weapon(4, 'Mules/Bob'), weapon(11, 'Mules/Bob')]))
      await choose(w, 'Mules/Bob')
      expect(shown(w)).toEqual(['I', 'Objet 4'])
    })

    it('opens on the set in hand even when it is empty and the other one is not', async () => {
      const w = open()
      characterSheet.mockResolvedValue(saved(1, [weapon(11)]))
      await choose(w, '/Azula')
      expect(shown(w)).toEqual(['I'])
      await w.findAll('.swap button')[1].trigger('click')
      expect(shown(w)).toEqual(['II', 'Objet 11'])
    })

    it('opens on the set II in hand that holds only a hidden item', async () => {
      const w = open()
      characterSheet.mockResolvedValue(saved(2, [weapon(4)], [weapon(12)]))
      await choose(w, '/Azula')
      expect(shown(w)).toEqual(['II', 'Objet 12'])
    })

    it('sends the slots of the set shown when it opens', async () => {
      const w = open()
      characterSheet.mockResolvedValue(saved(2, [weapon(4), weapon(11)]))
      await choose(w, '/Azula')
      await w.findAll('.doll .slot')[SLOTS.findIndex((s) => s.key === 'lhand')].trigger('drop')
      expect(w.emitted('drop')).toEqual([[{ owner: '/Azula', place: 'equipped', slot: 12 }]])
    })

    it('stays on the set chosen when the character is read again, whatever set is in hand', async () => {
      const w = open()
      characterSheet.mockResolvedValue(saved(2, [weapon(4), weapon(11)]))
      await choose(w, '/Azula')
      await w.findAll('.swap button')[0].trigger('click')
      await readAgain()
      expect(shown(w)).toEqual(['I', 'Objet 4'])
    })

    it('offers the empty set II, where a first weapon can be dropped', async () => {
      const w = open()
      characterSheet.mockResolvedValue(saved(1, [weapon(4)]))
      await choose(w, '/Azula')
      expect(shown(w)).toEqual(['I', 'Objet 4'])
      await w.findAll('.swap button')[1].trigger('click')
      expect(shown(w)).toEqual(['II'])
      for (const key of ['rhand', 'lhand'])
        await w.findAll('.doll .slot')[SLOTS.findIndex((s) => s.key === key)].trigger('drop')
      expect(w.emitted('drop')).toEqual([
        [{ owner: '/Azula', place: 'equipped', slot: 11 }],
        [{ owner: '/Azula', place: 'equipped', slot: 12 }],
      ])
      // the weapon arrives in the set shown, then leaves it
      characterSheet.mockResolvedValue(saved(1, [weapon(4), weapon(11)]))
      await readAgain()
      expect(shown(w)).toEqual(['II', 'Objet 11'])
      characterSheet.mockResolvedValue(saved(1, [weapon(4)]))
      await readAgain()
      expect(shown(w)).toEqual(['II'])
    })

    it('opens on the set II in hand even when it is empty', async () => {
      const w = open()
      characterSheet.mockResolvedValue(saved(2, [weapon(4)]))
      await choose(w, '/Azula')
      expect(shown(w)).toEqual(['II'])
    })

    it('offers no choice until the character is read', async () => {
      const w = open()
      characterSheet.mockReturnValue(new Promise(() => {}))
      await choose(w, '/Azula')
      expect(titles(w)[0]).toBe('Equipment (0)')
      expect(shown(w)).toEqual([null])
    })

    it('offers no choice for a save that could not be read, nor for a mule and its mercenary', async () => {
      const unread = { ...CHARACTERS[0], classId: -1 }
      const w = mount(OwnerPanel, { props: { characters: [unread, CHARACTERS[1]], stashes: STASHES } })
      await choose(w, '/Azula')
      expect(shown(w)[0]).toBeNull()
      store.status = { language: 'en', muleRegex: '^Azula' } as Status
      await w.setProps({ characters: CHARACTERS })
      expect(titles(w)[0]).toBe('Mercenary (0)')
      expect(shown(w)[0]).toBeNull()
    })

    it('opens on the set in hand once a character that could not be read is read', async () => {
      const w = open()
      characterSheet.mockRejectedValue(new ApiError(500, 'IO_ERROR', 'Cannot read Azula.d2s'))
      await choose(w, '/Azula')
      characterSheet.mockResolvedValue(saved(2, [weapon(4), weapon(11)]))
      await readAgain()
      expect(shown(w)).toEqual(['II', 'Objet 11'])
    })
  })

  it('empties the grids at once when the owner changes, before it is read', async () => {
    const w = open()
    await choose(w, '/Azula')
    let answer!: (s: Awaited<ReturnType<typeof api.character>>) => void
    characterSheet.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    await choose(w, 'Mules/Bob')
    expect(titles(w)).toEqual(['Equipment (0)', 'Inventory (0)', 'Personal stash (0)'])
    expect(w.findAll('.tile')).toHaveLength(0)
    expect(w.findAll('.hidden-cell')).toHaveLength(0)
    answer(sheet(CHARACTERS[1], [rec('Mules/Bob', 1, 'inventory')]))
    await flushPromises()
    expect(titles(w)).toEqual(['Equipment (0)', 'Inventory (1)', 'Personal stash (0)'])
  })

  it('ignores the late answer of a former owner, or of an outdated reading', async () => {
    const answers: ((s: Awaited<ReturnType<typeof api.character>>) => void)[] = []
    const failures: ((e: Error) => void)[] = []
    const w = open()
    characterSheet.mockImplementationOnce(() => new Promise((resolve) => answers.push(resolve)))
    await choose(w, '/Azula')
    // Azula is still being read when the stash is chosen
    await choose(w, '/Shared.d2i')
    answers[0](sheet(CHARACTERS[0], AZULA))
    await flushPromises()
    expect(titles(w)).toEqual(['Tab 1 (1)', 'Tab 2 (0)', 'Tab 3 (1)'])
    expect(w.emitted('items')).toEqual([[SHARED]])
    // two readings of the stash: the first one, which fails, answers after the second one
    stashItems.mockImplementationOnce(() => new Promise((_, reject) => failures.push(reject)))
    stashItems.mockResolvedValueOnce(stashDetail([SHARED[0]]))
    store.revision++
    await flushPromises()
    store.revision++
    await flushPromises()
    failures[0](new ApiError(500, 'IO_ERROR', 'Cannot read Shared.d2i'))
    await flushPromises()
    expect(w.find('.load-error').exists()).toBe(false)
    expect(titles(w)).toEqual(['Tab 1 (1)', 'Tab 2 (0)', 'Tab 3 (0)'])
    expect(w.emitted('items')).toEqual([[SHARED], [[SHARED[0]]]])
  })

  it('does not remove from the selection the items of an owner whose answer is ignored', async () => {
    let answer!: (s: Awaited<ReturnType<typeof api.character>>) => void
    characterSheet.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    togglePick(rec('/Azula', 9, 'inventory'))
    const w = open()
    await choose(w, '/Azula')
    await choose(w, '')
    answer(sheet(CHARACTERS[0], AZULA))
    await flushPromises()
    expect(pickCount()).toBe(1)
    expect(w.emitted('items')).toEqual([[[]]])
  })

  it('reads nothing when the saves change without a chosen owner', async () => {
    open()
    store.revision++
    await flushPromises()
    expect(characterSheet).not.toHaveBeenCalled()
    expect(stashItems).not.toHaveBeenCalled()
  })

  it('says why the owner cannot be read, then clears the message at the next reading', async () => {
    stashItems.mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'Cannot read Shared.d2i'))
    const w = open()
    await choose(w, '/Shared.d2i')
    const error = w.get('.load-error')
    expect(error.text()).toBe('Cannot read Shared.d2i')
    expect(error.classes()).toContain('error-text')
    expect(w.find('.grid-block').exists()).toBe(false)
    store.revision++
    await flushPromises()
    expect(w.find('.load-error').exists()).toBe(false)
    expect(titles(w)).toEqual(['Tab 1 (1)', 'Tab 2 (0)', 'Tab 3 (1)'])
  })

  it('empties the selection when a picked item of this owner is gone', async () => {
    togglePick(rec('/Azula', 9, 'inventory'))
    const w = open()
    await choose(w, '/Azula')
    expect(pickCount()).toBe(0)
    togglePick(AZULA[1])
    await choose(w, '/Shared.d2i')
    expect(pickCount()).toBe(1)
  })
})

describe('panel of an owner: selection and drag and drop', () => {
  it('draws the potions of a character, picks them, drags them and sends them with the items read', async () => {
    characterSheet.mockResolvedValue(sheet(CHARACTERS[0], AZULA, [], [POTION]))
    const w = open()
    await choose(w, '/Azula')
    expect(titles(w)[2]).toBe('Inventory (1)')
    const tile = w.findAll('.tile').find((b) => b.attributes('title') === 'Super Healing Potion')!
    expect(tile.get('img').attributes('src')).toMatch(/\/bases\/superhealing\.png$/)
    // only the hidden cell without a served potion (in the cube) stays hatched
    expect(w.findAll('.hidden-cell')).toHaveLength(1)
    expect(w.emitted('items')).toEqual([[[...AZULA, POTION]]])
    await tile.trigger('click')
    await tile.trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(w.emitted('drag')).toEqual([[POTION]])
    // the picked potion stays picked when the owner is read again
    store.revision++
    await flushPromises()
    expect(isPicked(POTION.id)).toBe(true)
  })

  it('draws the hidden items of a stash in their tab, picks them, drags them and sends them', async () => {
    const base = rec('/Shared.d2i', 3, 'stash-tab-2', 4, 4, 'tbk')
    const tome = { ...base, item: { ...base.item, name: 'Tome of Town Portal', category: 'misc' } } as ItemRecord
    // a hidden cell without a served item stays hatched
    const unserved = { location: 'stash-tab-3', x: 0, y: 0, width: 1, height: 1 }
    stashItems.mockResolvedValue({ ...stashDetail(SHARED, [tome]), hiddenCells: [cellOf(tome), unserved] })
    const w = open()
    await choose(w, '/Shared.d2i')
    expect(titles(w)).toEqual(['Tab 1 (1)', 'Tab 2 (0)', 'Tab 3 (1)'])
    const tabs = w.findAll('.tabs section.grid-block')
    expect(tabs[1].findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Tome of Town Portal'])
    expect(tabs.map((t) => t.findAll('.hidden-cell').length)).toEqual([0, 0, 1])
    expect(w.emitted('items')).toEqual([[[...SHARED, tome]]])
    const tile = tabs[1].get('.tile')
    await tile.trigger('click')
    expect(isPicked(tome.id)).toBe(true)
    await tile.trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(w.emitted('drag')).toEqual([[tome]])
    // the picked hidden item stays picked when the owner is read again
    store.revision++
    await flushPromises()
    expect(isPicked(tome.id)).toBe(true)
  })

  it('picks the clicked item or removes it from the selection, for a character as for a stash', async () => {
    const w = open()
    await choose(w, '/Azula')
    await w.findAll('.tile')[1].trigger('click')
    expect(isPicked('/Azula#2')).toBe(true)
    expect(w.findAll('.tile.picked').map((b) => b.attributes('title'))).toEqual(['Objet 2'])
    await w.findAll('.tile')[1].trigger('click')
    expect(isPicked('/Azula#2')).toBe(false)
    await choose(w, '/Shared.d2i')
    await w.findAll('.tile')[0].trigger('click')
    expect(isPicked('/Shared.d2i#1')).toBe(true)
  })

  it('sends the dragged item, for a character as for a stash', async () => {
    const w = open()
    await choose(w, '/Azula')
    await w.findAll('.tile')[2].trigger('dragstart', { dataTransfer: new DataTransfer() })
    await choose(w, '/Shared.d2i')
    await w.findAll('.tile')[1].trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(w.emitted('drag')).toEqual([[AZULA[3]], [SHARED[1]]])
  })

  it('sends the hovered item, for a character as for a stash', async () => {
    const w = open()
    await choose(w, '/Azula')
    await w.findAll('.tile')[2].trigger('mouseenter')
    await choose(w, '/Shared.d2i')
    await w.findAll('.tile')[1].trigger('mouseenter')
    expect(w.emitted('hover')).toEqual([[AZULA[3]], [SHARED[1]]])
  })

  it('sends the destination of the drop on a character: owner, place, cell or slot', async () => {
    const w = open()
    await choose(w, '/Azula')
    const panels = w.findAll('section.grid-block')
    dispatch(panels[0].findAll('.slot')[1].element, 'drop')
    dispatch(panels[1].findAll('.slot')[0].element, 'drop')
    dispatch(panels[4].findAll('.drop-cell')[5].element, 'drop')
    expect(w.emitted('drop')).toEqual([
      [{ owner: '/Azula', place: 'equipped', slot: 1 }],
      [{ owner: '/Azula', place: 'mercenary', slot: 4 }],
      [{ owner: '/Azula', place: 'cube', cell: { x: 2, y: 1 } }],
    ])
  })

  it('sends the destination of the drop in a tab of the stash: owner, tab, cell', async () => {
    const w = open()
    await choose(w, '/Shared.d2i')
    const tab2 = w.findAll('section.grid-block')[1]
    const cell = tab2.findAll('.drop-cell')[34].element
    expect(dispatch(cell, 'dragover')).toBe(false)
    dispatch(cell, 'drop')
    expect(w.emitted('drop')).toEqual([[{ owner: '/Shared.d2i', place: 'stash-tab-2', cell: { x: 4, y: 3 } }]])
  })

  describe('compact item (rune, gem, potion…), which does not leave its file', () => {
    afterEach(endItemDrag)
    const isBad = (el: { classes: () => string[] }) => el.classes().includes('bad')
    /** drags the tile of the item of this name */
    const grab = (w: VueWrapper, title: string) =>
      w.findAll('.tile').find((b) => b.attributes('title') === title)!.trigger('dragstart', {
        dataTransfer: new DataTransfer(),
      })

    it('outlines in red the cells of another owner, not those nor the slots of its own', async () => {
      const rune = { ...rec('/Azula', 6, 'inventory', 0, 0), compact: true }
      characterSheet.mockResolvedValue(sheet(CHARACTERS[0], [...AZULA, rune]))
      const left = open()
      const right = open()
      await choose(left, '/Azula')
      await choose(right, '/Shared.d2i')
      await grab(left, 'Objet 6')
      await left.findAll('section.grid-block')[3].findAll('.drop-cell')[55].trigger('dragenter')
      expect(isBad(left.get('.footprint'))).toBe(false)
      const rhand = SLOTS.findIndex((s) => s.key === 'rhand')
      await left.findAll('section.grid-block')[0].findAll('.slot')[rhand].trigger('dragenter')
      expect(isBad(left.get('.slot.footprint'))).toBe(false)
      await right.findAll('.drop-cell')[55].trigger('dragenter')
      expect(isBad(right.get('.footprint'))).toBe(true)
    })

    it('does not outline in red the other tabs of its shared stash', async () => {
      const gem = { ...rec('/Shared.d2i', 3, 'stash-tab-1', 5, 5), compact: true }
      stashItems.mockResolvedValue(stashDetail([...SHARED, gem]))
      const w = open()
      await choose(w, '/Shared.d2i')
      await grab(w, 'Objet 3')
      await w.findAll('section.grid-block')[1].findAll('.drop-cell')[55].trigger('dragenter')
      expect(isBad(w.get('.footprint'))).toBe(false)
    })
  })
})

describe('panel of an owner: free space of a character', () => {
  it('shows under the title of a character, mule or not, its free cells, hidden items counted as taken', async () => {
    characterSheet.mockResolvedValue(sheet(CHARACTERS[0], AZULA, [], [POTION]))
    const w = open()
    await choose(w, '/Azula')
    // 40 cells of inventory without the item 2 and the potion, 100 of personal stash without the cube
    expect(w.get('.free-space strong').text()).toBe('137 free cells out of 140')
    store.status = { language: 'en', muleRegex: '^Azu' } as Status
    await flushPromises()
    expect(w.get('.free-space strong').text()).toBe('137 free cells out of 140')
    const strip = w.get('.free-space').element
    const grids = w.get('.layout-panels').element
    expect(strip.compareDocumentPosition(grids) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy()
  })

  it('shows nothing until the character is read, nor for a shared stash or no owner', async () => {
    let answer!: (s: Awaited<ReturnType<typeof api.character>>) => void
    characterSheet.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    const w = open()
    expect(w.find('.free-space').exists()).toBe(false)
    await choose(w, '/Azula')
    expect(w.find('.free-space').exists()).toBe(false)
    answer(sheet(CHARACTERS[0], AZULA))
    await flushPromises()
    expect(w.find('.free-space').exists()).toBe(true)
    await choose(w, '/Shared.d2i')
    expect(w.find('.free-space').exists()).toBe(false)
  })

  it('writes the free room without a frame, with its help only when asked for', async () => {
    const w = open()
    await choose(w, '/Azula')
    expect(w.get('.free-space').classes()).toContain('plain')
    expect(w.find('.fits-help').exists()).toBe(false)
    await w.setProps({ spaceHelp: true })
    expect(w.find('.fits-help').exists()).toBe(true)
  })

  it('shows in green the free spots of the hovered size, forgotten with the owner', async () => {
    const w = open()
    await choose(w, '/Azula')
    expect(w.findAll('.spot')).toHaveLength(0)
    await w.findAll('.free-space .fit').at(-1)!.trigger('mouseenter')
    expect(w.findAll('.spot').length).toBeGreaterThan(0)
    await w.findAll('.free-space .fit').at(-1)!.trigger('mouseleave')
    expect(w.findAll('.spot')).toHaveLength(0)
    await w.findAll('.free-space .fit').at(-1)!.trigger('mouseenter')
    await choose(w, 'Mules/Bob')
    expect(w.findAll('.free-space')).toHaveLength(1)
    expect(w.findAll('.spot')).toHaveLength(0)
  })
})

describe('panel of an owner: title', () => {
  /** strips of the window, in their order: the choice, then the title */
  const strips = (w: VueWrapper) => [...w.get('.owner-panel').element.children].map((e) => e.classList[0])

  it('names the owner shown in a title strip between its choice and its grids, none without an owner', async () => {
    const w = open()
    expect(strips(w)).toEqual(['owners', 'window-body'])
    await choose(w, 'Mules/Bob')
    expect(strips(w)).toEqual(['owners', 'owner-title', 'window-body'])
    expect(w.get('.window-title .name').text()).toBe('Bob (Mules)')
    await choose(w, '/Shared.d2i')
    expect(w.get('.window-title').text()).toBe('Shared stash')
    await choose(w, '/Azula')
    expect(w.get('.window-title .name').text()).toBe('Azula')
    await choose(w, '')
    expect(strips(w)).toEqual(['owners', 'window-body'])
  })
})
