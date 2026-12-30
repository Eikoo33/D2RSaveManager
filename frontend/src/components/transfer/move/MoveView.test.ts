/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type DOMWrapper, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, KeepAlive, ref } from 'vue'
import {
  api,
  ApiError,
  type BufferedItem,
  type BufferView,
  type CharacterInfo,
  type DescribedItem,
  type FavouritesView,
  type GameMode,
  type ItemRecord,
  type MoveDestination,
  type MovePreview,
  type Settings,
  type Status,
  type StashInfo,
} from '../../../api'
import { config } from '../../../config'
import { dialog } from '../../../dialogs'
import { justMoved } from '../../../hoverCards'
import { endItemDrag } from '../../../itemDrag'
import { moveBuffer } from '../../../moveBuffer'
import { stubResizeObserver } from '../../../resizeObserver.fixture'
import { clearPicks, isPicked, togglePick } from '../../../selection'
import { closeToast, store } from '../../../store'
import ItemMoveDialog from '../../common/item-move/ItemMoveDialog.vue'
import MoveView from './MoveView.vue'
import { characterStats } from '../../../statValues.fixture'

/** item of Azula: its API id, its name, its fingerprint, in the place `location`; described for its card */
const rec = (n: number, name: string, location: string, x = 0, y = 0) =>
  ({
    id: `/Azula#${n}`,
    item: {
      name,
      code: 'hax',
      category: 'weap',
      quality: 'unique',
      invWidth: 1,
      invHeight: 1,
      equipSlots: [4, 5, 11, 12],
      identified: true,
      properties: [],
      setBonuses: [],
      socketed: [],
    } as unknown as DescribedItem,
    contentHash: `hash-${n}`,
    compact: false,
    duplicateId: false,
    ownerType: 'character',
    ownerId: '/Azula',
    ownerName: 'Azula',
    ownerClass: 'Sorceress',
    folder: '',
    location,
    locationLabel: { inventory: 'Inventory', stash: 'Personal stash' }[location],
    x,
    y,
  }) as ItemRecord

const SHAKO = rec(1, 'Shako', 'inventory', 0, 0)
const RING = rec(2, 'Ring', 'stash', 4, 4)

const CHARACTERS = [
  {
    id: '/Azula',
    name: 'Azula',
    className: 'Sorceress',
    folder: '',
    archived: false,
    hasMercenary: false,
    hasCube: false,
  },
] as CharacterInfo[]
const STASHES = [{ id: '/Shared.d2i', name: 'Shared stash', normalTabs: 2 }] as StashInfo[]

/** accepted preview, without a warning */
const preview = (over: Partial<MovePreview> = {}): MovePreview => ({
  location: 'stash-tab-1',
  locationLabel: 'Tab 1',
  x: 4,
  y: 2,
  contentHash: 'hash-1',
  warnings: [],
  ...over,
})

const WARNING: MovePreview['warnings'][number] = {
  kind: 'class',
  message: 'Paladin only',
  required: 3,
  actual: 1,
  base: null,
}

let characters: ReturnType<typeof vi.spyOn>
let stashes: ReturnType<typeof vi.spyOn>
let characterSheet: ReturnType<typeof vi.spyOn>
let stashItems: ReturnType<typeof vi.spyOn>
let previewMove: ReturnType<typeof vi.spyOn>
let moveItem: ReturnType<typeof vi.spyOn>
let bufferRead: ReturnType<typeof vi.spyOn>
let bufferAdd: ReturnType<typeof vi.spyOn>
let bufferRemove: ReturnType<typeof vi.spyOn>
let favouritesRead: ReturnType<typeof vi.spyOn>

/** item of the buffer: the charm of Azula, in her inventory */
const CHARM: BufferedItem = {
  reference: '/Azula.d2s|character|1012-1034|4104371330|e83120aeac99aa76',
  name: 'Ruby Small Charm',
  itemId: '/Azula#5',
  ownerId: '/Azula',
  folder: '',
  location: 'inventory',
  locationLabel: 'Inventory',
  x: 2,
  y: 0,
  invWidth: 1,
  invHeight: 1,
  equipSlots: [],
  contentHash: 'e83120aeac99aa76',
  duplicateId: false,
  item: {
    name: 'Ruby Small Charm',
    code: 'cm1',
    category: 'char',
    quality: 'magic',
    invWidth: 1,
    invHeight: 1,
    equipSlots: [] as number[],
    identified: true,
    properties: [],
    setBonuses: [],
    socketed: [],
  } as unknown as DescribedItem,
}
const bufferView = (over: Partial<BufferView> = {}): BufferView => ({
  entries: [],
  removed: [],
  unverified: [],
  ...over,
})

enableAutoUnmount(afterEach)

const ROTW: GameMode = { gameKind: 'rotw', hardcore: false }

beforeEach(() => {
  // mode shown that has saves (an empty mode is tested apart)
  store.status = { language: 'en', gameMode: ROTW, gameModes: [ROTW] } as Status
  store.revision = 0
  store.toasts.splice(0)
  dialog.current = null
  moveBuffer.entries = []
  moveBuffer.unverified = []
  moveBuffer.notices = []
  moveBuffer.loadError = null
  clearPicks()
  justMoved([])
  vi.spyOn(api, 'status').mockResolvedValue({ language: 'en', gameMode: ROTW, gameModes: [ROTW] } as Status)
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
  characters = vi.spyOn(api, 'characters').mockResolvedValue(CHARACTERS)
  stashes = vi.spyOn(api, 'stashes').mockResolvedValue(STASHES)
  characterSheet = vi
    .spyOn(api, 'character')
    .mockResolvedValue({
      character: CHARACTERS[0],
      items: [SHAKO, RING],
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      weaponSetInHand: 1,
      stats: characterStats(),
      mercenaryStats: null,
      mercenary: null,
      experience: null,
      quests: [],
      skills: { trees: [], itemSkills: [], bonuses: [[], []] },
      auras: [],
    })
  stashItems = vi.spyOn(api, 'stash').mockResolvedValue({ items: [], hiddenCells: [], hiddenItems: [] })
  previewMove = vi.spyOn(api, 'previewItemMove').mockResolvedValue(preview())
  moveItem = vi.spyOn(api, 'moveItem').mockResolvedValue(preview())
  bufferRead = vi.spyOn(api, 'buffer').mockResolvedValue(bufferView())
  bufferAdd = vi.spyOn(api, 'addToBuffer').mockResolvedValue(bufferView())
  bufferRemove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(bufferView())
  favouritesRead = vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
  localStorage.clear()
})

/** Transfer tab: Azula on the left, the shared stash on the right */
async function open() {
  const w = mount(MoveView)
  await flushPromises()
  const [left, right] = w.findAll('.owner-panel')
  await left.findAll('select.owner')[0].setValue('/Azula')
  await right.get('button.stash-owner').trigger('click')
  await flushPromises()
  return w
}

const panels = (w: VueWrapper) => w.findAll('.owner-panel')
/** tile of an item of Azula, by its name */
const tile = (w: VueWrapper, name: string) => panels(w)[0].findAll('.tile').find((b) => b.attributes('title') === name)!
/** cell (x, y) of the tab `tab` of the shared stash, on the right */
const stashCell = (w: VueWrapper, tab: number, x: number, y: number) =>
  panels(w)[1].findAll('section.grid-block')[tab - 1].findAll('.drop-cell')[y * 10 + x]

/** drags the item onto the target (cell or slot) and waits for the preview and the move */
async function dragTo(from: DOMWrapper<Element>, to: DOMWrapper<Element>) {
  await from.trigger('dragstart', { dataTransfer: new DataTransfer() })
  await to.trigger('drop')
  await flushPromises()
}

describe('Transfer tab: owners', () => {
  it('shows two panels side by side, each with the list of the active characters and the button of the stash', async () => {
    const w = mount(MoveView)
    await flushPromises()
    expect(panels(w)).toHaveLength(2)
    for (const p of panels(w)) {
      expect(p.findAll('select.owner').map((l) => l.findAll('option').map((o) => o.text()))).toEqual([
        ['Active character…', 'Azula'],
      ])
      expect(p.findAll('button.stash-owner').map((b) => b.text())).toEqual(['Shared stash'])
    }
    expect(w.find('.load-error').exists()).toBe(false)
    expect(w.find('.no-save').exists()).toBe(false)
  })

  it('mode shown without any save: says so and names the mode, instead of empty panels', async () => {
    store.status = { ...store.status!, gameMode: { gameKind: 'rotw', hardcore: true }, gameModes: [] }
    characters.mockResolvedValue([])
    stashes.mockResolvedValue([])
    const w = mount(MoveView)
    await flushPromises()
    expect(w.get('.no-save').text()).toBe('No save in Reign of the Warlock, Hardcore.')
  })

  it('shows each chosen owner in its panel', async () => {
    const w = await open()
    expect(panels(w)[0].findAll('.tile').map((b) => b.attributes('title'))).toEqual(['Shako', 'Ring'])
    expect(panels(w)[1].findAll('.panel-title').map((t) => t.text())).toEqual([
      'Tab 1 (0) 100 free',
      'Tab 2 (0) 100 free',
    ])
  })

  it('says why the owners cannot be read, then reads them again when the saves change', async () => {
    characters.mockRejectedValueOnce(new ApiError(0, 'OFFLINE', 'The backend is not responding'))
    const w = mount(MoveView)
    await flushPromises()
    const error = w.get('.load-error')
    expect(error.text()).toBe('The backend is not responding')
    expect(error.classes()).toContain('error-text')
    expect(panels(w)[0].findAll('select.owner')).toHaveLength(0)
    expect(panels(w)[0].findAll('button.stash-owner')).toHaveLength(0)
    store.revision++
    await flushPromises()
    expect(w.find('.load-error').exists()).toBe(false)
    expect(panels(w)[0].findAll('select.owner')).toHaveLength(1)
    expect(panels(w)[0].findAll('button.stash-owner')).toHaveLength(1)
    expect(stashes).toHaveBeenCalledTimes(2)
  })
})

describe('Transfer tab: help of the free room', () => {
  /** for each side, left then right: its free room is explained */
  const explained = (w: VueWrapper) => panels(w).map((p) => p.find('.fits-help').exists())

  it('explains the free room once: on the right, or on the left when the right shows no character', async () => {
    const w = await open()
    expect(explained(w)).toEqual([true, false])
    await panels(w)[1].findAll('select.owner')[0].setValue('/Azula')
    await flushPromises()
    expect(panels(w).map((p) => p.find('.free-space').exists())).toEqual([true, true])
    expect(explained(w)).toEqual([false, true])
  })
})

describe('Transfer tab: owners remembered', () => {
  const HARDCORE: GameMode = { gameKind: 'rotw', hardcore: true }
  const BOB = { ...CHARACTERS[0], id: '/Bob', name: 'Bob' }
  const HARDCORE_STASH = { id: '/Hardcore.d2i', name: 'Hardcore stash', normalTabs: 1 } as StashInfo
  /** owner shown by each side: the value of its list, or the name of its pressed button, '' for none */
  const shown = (w: VueWrapper) =>
    panels(w).map((p) => {
      const pressed = p.findAll('button.stash-owner').find((b) => b.attributes('aria-pressed') === 'true')
      return pressed?.text() ?? p.find<HTMLSelectElement>('select.owner').element?.value
    })
  /** the mode shown becomes `mode`, whose owners are these */
  const switchTo = (mode: GameMode, chars: CharacterInfo[], itsStashes: StashInfo[]) => {
    characters.mockResolvedValue(chars)
    stashes.mockResolvedValue(itsStashes)
    store.status = { ...store.status!, gameMode: mode, gameModes: [ROTW, HARDCORE] }
    store.revision++
  }
  const mountView = async () => {
    const w = mount(MoveView)
    await flushPromises()
    return w
  }

  it('shows again, at the next opening, the owners chosen on each side', async () => {
    const first = await open()
    first.unmount()
    characterSheet.mockClear()
    stashItems.mockClear()
    const w = await mountView()
    expect(shown(w)).toEqual(['/Azula', 'Shared stash'])
    expect(characterSheet).toHaveBeenCalledTimes(1)
    expect(stashItems).toHaveBeenCalledTimes(1)
  })

  it('leaves empty the side put back on its prompt', async () => {
    const first = await open()
    await panels(first)[0].get('select.owner').setValue('')
    first.unmount()
    expect(shown(await mountView())).toEqual(['', 'Shared stash'])
  })

  it('ignores a remembered owner that is gone, and shows it again when it is back', async () => {
    ;(await open()).unmount()
    characters.mockResolvedValue([BOB])
    const w = await mountView()
    expect(shown(w)).toEqual(['', 'Shared stash'])
    characters.mockResolvedValue([BOB, ...CHARACTERS])
    store.revision++
    await flushPromises()
    expect(shown(w)).toEqual(['/Azula', 'Shared stash'])
  })

  it('empties the side whose owner is gone, without reading it again', async () => {
    const w = await open()
    characters.mockResolvedValue([BOB])
    store.revision++
    await flushPromises()
    expect(shown(w)).toEqual(['', 'Shared stash'])
    store.revision++
    await flushPromises()
    expect(stashItems.mock.calls.map(([id]: string[]) => id)).not.toContain('/Azula')
  })

  it('takes the owners remembered for the mode when the mode changes, none at the first time', async () => {
    const w = await open()
    switchTo(HARDCORE, [BOB], [HARDCORE_STASH])
    await flushPromises()
    expect(shown(w)).toEqual(['', ''])
    await panels(w)[0].get('button.stash-owner').trigger('click')
    await panels(w)[1].get('select.owner').setValue('/Bob')
    switchTo(ROTW, CHARACTERS, STASHES)
    await flushPromises()
    expect(shown(w)).toEqual(['/Azula', 'Shared stash'])
    switchTo(HARDCORE, [BOB], [HARDCORE_STASH])
    await flushPromises()
    expect(shown(w)).toEqual(['Hardcore stash', '/Bob'])
  })

  it('reads nothing again when the status is read again in the same mode, even in another language', async () => {
    const w = await open()
    store.status = { ...store.status!, gameMode: { ...ROTW }, language: 'fr' }
    await flushPromises()
    expect(shown(w)).toEqual(['/Azula', 'Shared stash'])
    expect(characters).toHaveBeenCalledTimes(1)
    expect(characterSheet).toHaveBeenCalledTimes(1)
  })

  it('reads no owner of the former mode while the owners of the new one are awaited', async () => {
    const w = await open()
    characterSheet.mockClear()
    stashItems.mockClear()
    let answer!: (list: CharacterInfo[]) => void
    switchTo(HARDCORE, [], [HARDCORE_STASH])
    characters.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    await flushPromises()
    expect(w.findAll('.owner-title')).toHaveLength(0)
    answer([BOB])
    await flushPromises()
    expect(characterSheet).not.toHaveBeenCalled()
    expect(stashItems).not.toHaveBeenCalled()
  })

  it('ignores the late answer of a former reading of the owners', async () => {
    const w = await open()
    let answer!: (list: CharacterInfo[]) => void
    let fail!: (e: Error) => void
    characters.mockImplementationOnce(() => new Promise((resolve) => (answer = resolve)))
    store.revision++
    await flushPromises()
    characters.mockImplementationOnce(() => new Promise((_, reject) => (fail = reject)))
    store.revision++
    await flushPromises()
    store.revision++
    await flushPromises()
    answer([BOB])
    fail(new ApiError(0, 'OFFLINE', 'The backend is not responding'))
    await flushPromises()
    expect(shown(w)).toEqual(['/Azula', 'Shared stash'])
    expect(w.find('.load-error').exists()).toBe(false)
  })

  it('waits for the mode when the tab opens before the status is read, then shows its owners', async () => {
    ;(await open()).unmount()
    const status = store.status
    store.status = null
    const w = await mountView()
    expect(shown(w)).toEqual(['', ''])
    await panels(w)[0].get('button.stash-owner').trigger('click')
    expect(shown(w)).toEqual(['Shared stash', ''])
    store.status = status
    await flushPromises()
    expect(shown(w)).toEqual(['/Azula', 'Shared stash'])
  })
})

describe('Transfer tab: owners sent to the bar of the selection', () => {
  const sent = (w: VueWrapper) => (w.emitted('owners') as { id: string; name: string }[][][]).at(-1)![0]

  it('sends the owners shown, an archived one named with its folder', async () => {
    const bob = { ...CHARACTERS[0], id: 'Mules/Bob', name: 'Bob', folder: 'Mules', archived: true }
    characters.mockResolvedValue([...CHARACTERS, bob])
    const w = await open()
    expect(sent(w)).toEqual([
      { id: '/Azula', name: 'Azula' },
      { id: '/Shared.d2i', name: 'Shared stash' },
    ])
    await panels(w)[1].get('select.owner').setValue('Mules/Bob')
    expect(sent(w)).toEqual([
      { id: '/Azula', name: 'Azula' },
      { id: 'Mules/Bob', name: 'Bob (Mules)' },
    ])
  })

  it('sends once the owner shown on both sides', async () => {
    const w = await open()
    await panels(w)[1].get('select.owner').setValue('/Azula')
    expect(sent(w)).toEqual([{ id: '/Azula', name: 'Azula' }])
  })

  it('leaves the help and the bar of the selection to the strip of the tab', async () => {
    const w = await open()
    await tile(w, 'Shako').trigger('click')
    expect(w.find('.help').exists()).toBe(false)
    expect(w.find('.move-selection').exists()).toBe(false)
  })
})

describe('Transfer tab: drag and drop', () => {
  it('checks the drop with the preview, then moves the item with its fingerprint to the chosen cell', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    const dest = { owner: '/Shared.d2i', place: 'stash-tab-1', cell: { x: 4, y: 2 } }
    expect(previewMove).toHaveBeenCalledWith('/Azula#1', dest)
    expect(moveItem).toHaveBeenCalledWith('/Azula#1', 'hash-1', dest)
    expect(previewMove.mock.invocationCallOrder[0]).toBeLessThan(moveItem.mock.invocationCallOrder[0])
  })

  it('after the move, reads both panels again, refreshes the views and confirms it', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(store.revision).toBe(1)
    expect(characterSheet).toHaveBeenCalledTimes(2)
    expect(stashItems).toHaveBeenCalledTimes(2)
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['ok', 'Shako moved to Shared stash']])
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it('moves to any tab of a stash from its overview, from the other panel or from another tab', async () => {
    stashes.mockResolvedValue([{ ...STASHES[0], normalTabs: 5 }])
    const amulet = { ...rec(1, 'Amulet', 'stash-tab-1'), id: '/Shared.d2i#1', ownerId: '/Shared.d2i' }
    stashItems.mockResolvedValue({ items: [amulet], hiddenCells: [], hiddenItems: [] })
    const w = await open()
    const grids = panels(w)[1].findAll('section.grid-block')
    expect(grids.map((g) => g.attributes('style'))).toEqual(Array(5).fill(undefined))
    await dragTo(tile(w, 'Shako'), stashCell(w, 3, 4, 2))
    expect(moveItem).toHaveBeenLastCalledWith('/Azula#1', 'hash-1', {
      owner: '/Shared.d2i',
      place: 'stash-tab-3',
      cell: { x: 4, y: 2 },
    })
    await dragTo(panels(w)[1].find('.tile'), stashCell(w, 5, 9, 0))
    expect(moveItem).toHaveBeenLastCalledWith('/Shared.d2i#1', amulet.contentHash, {
      owner: '/Shared.d2i',
      place: 'stash-tab-5',
      cell: { x: 9, y: 0 },
    })
  })

  it('also moves inside a panel, to a slot of the equipment', async () => {
    const w = await open()
    await dragTo(tile(w, 'Ring'), panels(w)[0].findAll('.slot')[1])
    const dest = { owner: '/Azula', place: 'equipped', slot: 1 }
    expect(moveItem).toHaveBeenCalledWith('/Azula#2', 'hash-2', dest)
    expect(store.toasts.map((t) => t.text)).toEqual(['Ring moved to Azula'])
  })

  it('removes the moved item from the selection', async () => {
    togglePick(SHAKO)
    togglePick(RING)
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 2, 0, 0))
    expect(isPicked('/Azula#1')).toBe(false)
    expect(isPicked('/Azula#2')).toBe(true)
  })

  it('does not move an item whose preview has warnings, and shows them with the name of the item', async () => {
    previewMove.mockResolvedValue(
      preview({
        warnings: [
          { kind: 'level', message: 'Requires level 60 (is 42)', required: 60, actual: 42, base: null },
          { kind: 'strength', message: 'Requires 50 strength (has 30)', required: 50, actual: 30, base: 30 },
        ],
      }),
    )
    const w = await open()
    await dragTo(tile(w, 'Shako'), panels(w)[0].findAll('.slot')[1])
    expect(moveItem).not.toHaveBeenCalled()
    expect(store.revision).toBe(0)
    const result = w.get('.drop-result')
    expect(result.get('.not-moved').text()).toBe('Shako not moved:')
    expect(result.findAll('.warnings li').map((li) => li.text())).toEqual([
      'Requires level 60 (is 42)',
      'Requires 50 strength (has 30)',
    ])
  })

  it('says so in French', async () => {
    store.status = { ...store.status!, language: 'fr' }
    previewMove.mockResolvedValue(
      preview({ warnings: [{ kind: 'class', message: 'Réservé au Paladin', required: 3, actual: 1, base: null }] }),
    )
    const w = await open()
    await dragTo(tile(w, 'Shako'), panels(w)[0].findAll('.slot')[1])
    expect(w.get('.drop-result .not-moved').text()).toBe('Objet non déplacé : Shako')
  })

  it('does not move an item refused by the preview, and gives the reason with the name of the item', async () => {
    previewMove.mockRejectedValue(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 9, 9))
    expect(moveItem).not.toHaveBeenCalled()
    const refused = w.get('.drop-result .refused')
    expect(refused.text()).toBe('Shako: No room for this item')
    expect(refused.classes()).toContain('error-text')
  })

  it('shows the refusal of the move itself, without refreshing anything', async () => {
    moveItem.mockRejectedValue(new ApiError(409, 'ITEM_CHANGED', 'The item changed'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(w.get('.drop-result .refused').text()).toBe('Shako: The item changed')
    expect(store.revision).toBe(0)
    expect(store.toasts).toEqual([])
  })

  it('clears the message of the previous drop at the next drop', async () => {
    previewMove.mockRejectedValueOnce(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 9, 9))
    expect(w.find('.drop-result').exists()).toBe(true)
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it('shows the refusal at the top of the window of the target owner, its grid marked', async () => {
    previewMove.mockRejectedValue(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 2, 9, 9))
    expect(w.findAll('.drop-result')).toHaveLength(1)
    expect(panels(w)[1].get('.window-body').element.firstElementChild!.classList).toContain('drop-result')
    expect(panels(w)[1].findAll('.panel-title').map((p) => p.text())).toEqual([
      'Tab 1 (0) 100 free',
      'Tab 2 (0) 100 free refused here',
    ])
    expect(panels(w)[0].find('.refused-here').exists()).toBe(false)
  })

  it('shows the warnings in the window that received the drop, even with the same owner on both sides', async () => {
    previewMove.mockResolvedValue(
      preview({ warnings: [{ kind: 'level', message: 'Requires level 60', required: 60, actual: 42, base: null }] }),
    )
    const w = await open()
    await panels(w)[1].get('select.owner').setValue('/Azula')
    await flushPromises()
    await dragTo(tile(w, 'Shako'), panels(w)[1].findAll('.slot')[1])
    expect(panels(w).map((p) => p.find('.drop-result').exists())).toEqual([false, true])
    expect(panels(w)[1].get('.panel-title').text()).toContain('refused here')
    expect(panels(w)[0].find('.refused-here').exists()).toBe(false)
  })

  it('closes the message of a refused drop by its cross, or when its side shows another owner', async () => {
    previewMove.mockRejectedValue(new ApiError(409, 'NO_ROOM', 'No room for this item'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 9, 9))
    const close = w.get('.drop-result button.ghost')
    expect(close.attributes('title')).toBe('Close the message')
    expect(close.attributes('aria-label')).toBe('Close the message')
    await close.trigger('click')
    expect(w.find('.drop-result').exists()).toBe(false)
    expect(w.find('.refused-here').exists()).toBe(false)

    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 9, 9))
    // the other side changes: the message stays
    await panels(w)[0].get('select.owner').setValue('')
    expect(w.find('.drop-result').exists()).toBe(true)
    await panels(w)[1].get('select.owner').setValue('/Azula')
    await panels(w)[1].get('button.stash-owner').trigger('click')
    await flushPromises()
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it('warns in a window that the game is running, at the preview, without moving anything nor offering to force', async () => {
    previewMove.mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(dialog.current).toMatchObject({ kind: 'alert', title: 'Diablo II: Resurrected is running' })
    expect(dialog.current!.message).toBe(
      'Quit the game before moving items: the move cannot be forced while the game is running.',
    )
    expect(moveItem).not.toHaveBeenCalled()
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it('warns the same way when the game was started between the preview and the move', async () => {
    moveItem.mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(dialog.current).toMatchObject({ kind: 'alert', title: 'Diablo II: Resurrected is running' })
    expect(store.revision).toBe(0)
  })

  it('ignores a drop that does not come from a dragged item, or after an abandoned drag', async () => {
    const w = await open()
    await stashCell(w, 1, 4, 2).trigger('drop')
    await tile(w, 'Shako').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await tile(w, 'Shako').trigger('dragend')
    await stashCell(w, 1, 4, 2).trigger('drop')
    await flushPromises()
    expect(previewMove).not.toHaveBeenCalled()
  })

  it('lets the drop through under the items while an item is dragged, and only then', async () => {
    const w = await open()
    const root = () => w.get('.move-view')
    expect(root().classes()).not.toContain('dragging')
    await tile(w, 'Shako').trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(root().classes()).toContain('dragging')
    await stashCell(w, 1, 4, 2).trigger('drop')
    expect(root().classes()).not.toContain('dragging')
  })
})

/** panel of the buffer of the tab */
const bufferPanel = (w: VueWrapper) => w.find('.buffer-panel')
/** item of the buffer, by its name */
const bufferEntry = (w: VueWrapper, name: string) =>
  w.findAll('.buffer-panel .entry').find((e) => e.get('.name').text() === name)!
/** names of the items of the buffer */
const buffered = (w: VueWrapper) => w.findAll('.buffer-panel .entry .name').map((e) => e.text())

describe('Transfer tab: buffer', () => {
  it('shows the panel of the buffer, read when the tab opens, with the name of the owners', async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    expect(bufferRead).toHaveBeenCalledOnce()
    expect(bufferPanel(w).get('.entry .owner').text()).toBe('Azula')
    expect(bufferPanel(w).get('.entry .place').text()).toBe('Inventory')
  })

  it('puts in the buffer the item dragged onto the panel, without moving anything', async () => {
    bufferAdd.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    expect(bufferAdd).toHaveBeenCalledWith('/Azula#1')
    expect(buffered(w)).toEqual(['Ruby Small Charm'])
    expect(store.toasts).toEqual([])
    expect(previewMove).not.toHaveBeenCalled()
    expect(store.revision).toBe(0)
    expect(dialog.current).toBeNull()
  })

  it('keeps ticked the item dragged into the buffer: the buffer and the selection are independent', async () => {
    bufferAdd.mockResolvedValue(bufferView({ entries: [{ ...CHARM, itemId: '/Azula#1' }] }))
    togglePick(SHAKO)
    const w = await open()
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    expect(bufferAdd).toHaveBeenCalledWith('/Azula#1')
    expect(isPicked('/Azula#1')).toBe(true)
  })

  it('says why the dragged item does not enter the buffer, with its name, like a refused drop', async () => {
    bufferAdd.mockRejectedValue(new ApiError(409, 'ALREADY_IN_BUFFER', 'The item is already in the buffer.'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    const refused = w.get('.drop-result .refused')
    expect(refused.text()).toBe('Shako: The item is already in the buffer.')
    expect(refused.classes()).toContain('error-text')
    expect(store.toasts).toEqual([])
  })

  it('clears the refusal of a previous addition at the next drop', async () => {
    bufferAdd.mockRejectedValueOnce(new ApiError(409, 'ALREADY_IN_BUFFER', 'The item is already in the buffer.'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    expect(w.find('.drop-result').exists()).toBe(true)
    await dragTo(tile(w, 'Ring'), bufferPanel(w))
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it('closes the refusal of an addition by its cross', async () => {
    bufferAdd.mockRejectedValueOnce(new ApiError(409, 'ALREADY_IN_BUFFER', 'The item is already in the buffer.'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    await w.get('.drop-result button.ghost').trigger('click')
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it('marks with a small icon the tile of an item of the buffer, as soon as it enters it', async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [{ ...CHARM, itemId: '/Azula#2' }] }))
    bufferAdd.mockResolvedValue(bufferView({ entries: [{ ...CHARM, itemId: '/Azula#2' }, { ...CHARM, itemId: '/Azula#1' }] }))
    const w = await open()
    expect(tile(w, 'Ring').find('.buffer-mark').exists()).toBe(true)
    expect(tile(w, 'Shako').find('.buffer-mark').exists()).toBe(false)
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    expect(tile(w, 'Shako').get('.buffer-mark').attributes('title')).toBe('In the buffer')
  })

  it('ignores an item of the buffer dropped back on the buffer, and a drop that does not come from a dragged item', async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await bufferPanel(w).trigger('drop')
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), bufferPanel(w))
    expect(bufferAdd).not.toHaveBeenCalled()
  })
})

describe('Transfer tab: drop from the buffer', () => {
  beforeEach(() => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
  })

  it('moves the item of the buffer to the chosen cell: the preview, then the move with its fingerprint', async () => {
    const w = await open()
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), stashCell(w, 1, 4, 2))
    const dest = { owner: '/Shared.d2i', place: 'stash-tab-1', cell: { x: 4, y: 2 } }
    expect(previewMove).toHaveBeenCalledWith('/Azula#5', dest)
    expect(moveItem).toHaveBeenCalledWith('/Azula#5', 'e83120aeac99aa76', dest)
  })

  it('then removes it from the buffer by its reference, refreshes the views and confirms it', async () => {
    const w = await open()
    bufferRead.mockResolvedValue(bufferView())
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), stashCell(w, 1, 4, 2))
    expect(bufferRemove).toHaveBeenCalledWith(CHARM.reference)
    expect(moveItem.mock.invocationCallOrder[0]).toBeLessThan(bufferRemove.mock.invocationCallOrder[0])
    expect(store.revision).toBe(1)
    expect(store.toasts.map((t) => t.text)).toEqual(['Ruby Small Charm moved to Shared stash'])
    expect(buffered(w)).toEqual([])
  })

  it('refreshes and confirms the move even when the removal from the buffer fails, and says why', async () => {
    bufferRemove.mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'This reference is not in the buffer.'))
    const w = await open()
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), stashCell(w, 1, 4, 2))
    expect(store.revision).toBe(1)
    expect(store.toasts.map((t) => t.text)).toEqual(['Ruby Small Charm moved to Shared stash'])
    // the item is moved: the message is about the buffer, no window of an owner refused it
    expect(w.get('.drop-result .refused').text()).toBe('Ruby Small Charm: This reference is not in the buffer.')
    expect(panels(w)[1].find('.drop-result').exists()).toBe(false)
    expect(w.find('.refused-here').exists()).toBe(false)
  })

  it('neither moves nor removes from the buffer an item whose preview has warnings', async () => {
    previewMove.mockResolvedValue(
      preview({
        warnings: [{ kind: 'level', message: 'Requires level 60 (is 42)', required: 60, actual: 42, base: null }],
      }),
    )
    const w = await open()
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), panels(w)[0].findAll('.slot')[1])
    expect(moveItem).not.toHaveBeenCalled()
    expect(bufferRemove).not.toHaveBeenCalled()
    expect(w.get('.drop-result .not-moved').text()).toBe('Ruby Small Charm not moved:')
    expect(buffered(w)).toEqual(['Ruby Small Charm'])
  })

  it('names a refused item of the buffer, without removing it from the buffer', async () => {
    moveItem.mockRejectedValue(new ApiError(409, 'ITEM_CHANGED', 'The item changed'))
    const w = await open()
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), stashCell(w, 1, 4, 2))
    expect(w.get('.drop-result .refused').text()).toBe('Ruby Small Charm: The item changed')
    expect(bufferRemove).not.toHaveBeenCalled()
  })

  it('warns in a window that the game is running, without moving anything nor removing it from the buffer', async () => {
    previewMove.mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    const w = await open()
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), stashCell(w, 1, 4, 2))
    expect(dialog.current).toMatchObject({ kind: 'alert', title: 'Diablo II: Resurrected is running' })
    expect(moveItem).not.toHaveBeenCalled()
    expect(bufferRemove).not.toHaveBeenCalled()
  })

  it('lets the drop through under the items while an item of the buffer is dragged', async () => {
    const w = await open()
    await bufferEntry(w, 'Ruby Small Charm').trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(w.get('.move-view').classes()).toContain('dragging')
  })
})

/** cell (x, y) of the grid `title` ("Inventory", "Personal stash"…) of Azula, on the left */
const azulaCell = (w: VueWrapper, title: string, x: number, y: number) =>
  panels(w)[0]
    .findAll('section.grid-block')
    .find((s) => s.find('.panel-title').text().startsWith(title))!
    .findAll('.drop-cell')[y * 10 + x]
/** helm of Azula, in the slot of the head */
const HELM = rec(3, 'Helm', 'equipped', 1, 0)

/** nothing was asked to the server, nothing refreshed nor announced */
function nothingHappened(w: VueWrapper) {
  expect(previewMove).not.toHaveBeenCalled()
  expect(moveItem).not.toHaveBeenCalled()
  expect(store.revision).toBe(0)
  expect(store.toasts).toEqual([])
  expect(w.find('.drop-result').exists()).toBe(false)
}

describe('Transfer tab: drop on its own place', () => {
  it('does nothing for an item dropped on its own cell: no preview, no move, selection kept', async () => {
    togglePick(SHAKO)
    const w = await open()
    await dragTo(tile(w, 'Shako'), azulaCell(w, 'Inventory', 0, 0))
    nothingHappened(w)
    expect(isPicked(SHAKO.id)).toBe(true)
    expect(w.get('.move-view').classes()).not.toContain('dragging')
  })

  it('keeps the refusal or the warnings of the previous drop', async () => {
    moveItem.mockRejectedValueOnce(new ApiError(409, 'ITEM_CHANGED', 'The item changed'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    await dragTo(tile(w, 'Shako'), azulaCell(w, 'Inventory', 0, 0))
    expect(w.get('.drop-result .refused').text()).toBe('Shako: The item changed')

    const warnings = [{ kind: 'level', message: 'Requires level 62', required: 62, actual: 1, base: null }] as const
    previewMove.mockResolvedValueOnce(preview({ warnings: [...warnings] }))
    await dragTo(tile(w, 'Ring'), stashCell(w, 1, 4, 2))
    await dragTo(tile(w, 'Ring'), azulaCell(w, 'Personal stash', 4, 4))
    expect(w.get('.drop-result .not-moved').text()).toBe('Ring not moved:')
    expect(previewMove).toHaveBeenCalledTimes(2)
  })

  it('does nothing for an equipped item dropped on its own slot', async () => {
    characterSheet.mockResolvedValue({
      character: CHARACTERS[0],
      items: [SHAKO, RING, HELM],
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      weaponSetInHand: 1,
    })
    const w = await open()
    // slots of the doll: right hand, then head
    await dragTo(tile(w, 'Helm'), panels(w)[0].findAll('.slot')[1])
    nothingHappened(w)
  })

  it('does nothing for an item of the buffer dropped on its own cell: it stays in the buffer', async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), azulaCell(w, 'Inventory', 2, 0))
    nothingHappened(w)
    expect(bufferRemove).not.toHaveBeenCalled()
    expect(buffered(w)).toEqual(['Ruby Small Charm'])
  })

  it('moves an item dropped on a neighbouring cell, even when it overlaps its own place', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), azulaCell(w, 'Inventory', 1, 0))
    expect(previewMove).toHaveBeenCalledWith('/Azula#1', { owner: '/Azula', place: 'inventory', cell: { x: 1, y: 0 } })
    expect(moveItem).toHaveBeenCalledOnce()
  })

  it('moves an item dropped on another line of its column', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), azulaCell(w, 'Inventory', 0, 1))
    expect(previewMove).toHaveBeenCalledWith('/Azula#1', { owner: '/Azula', place: 'inventory', cell: { x: 0, y: 1 } })
  })

  it('moves an item dropped on the same cell of another place, or on another owner', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), azulaCell(w, 'Personal stash', 0, 0))
    expect(previewMove).toHaveBeenLastCalledWith('/Azula#1', { owner: '/Azula', place: 'stash', cell: { x: 0, y: 0 } })
    await dragTo(tile(w, 'Ring'), stashCell(w, 1, 4, 4))
    expect(previewMove).toHaveBeenLastCalledWith('/Azula#2', {
      owner: '/Shared.d2i',
      place: 'stash-tab-1',
      cell: { x: 4, y: 4 },
    })
  })

  it('moves an equipped item dropped on another slot', async () => {
    characterSheet.mockResolvedValue({
      character: CHARACTERS[0],
      items: [SHAKO, RING, HELM],
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      weaponSetInHand: 1,
    })
    const w = await open()
    await dragTo(tile(w, 'Helm'), panels(w)[0].findAll('.slot')[0])
    expect(previewMove).toHaveBeenCalledWith('/Azula#3', { owner: '/Azula', place: 'equipped', slot: 4 })
  })
})

/** floating card of the hovered item, above the windows of the tab */
const itemCard = (w: VueWrapper) => w.get('.move-view > .item-cards > .item-card')
const cardName = (w: VueWrapper) => itemCard(w).find('.tooltip .name')

/** lines of the band at the top of the card, after the name of the item */
const bandLines = (w: VueWrapper) => itemCard(w).findAll('.where.grip .lines > div + div').map((d) => d.text())
/** translation of the card */
const cardMove = (w: VueWrapper) => (itemCard(w).element as HTMLElement).style.transform
/** moves the card by its band, 20 px to the right and 15 px down: it follows */
async function dragCard(w: VueWrapper) {
  const band = itemCard(w).get('.grip')
  await band.trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
  await band.trigger('pointermove', { clientX: 30, clientY: 25 })
  await band.trigger('pointerup')
  expect(cardMove(w)).toBe('translate(20px, 15px)')
}

describe('Transfer tab: card of the hovered items', () => {
  beforeEach(endItemDrag)

  it('puts the buffer between the two owners, the favourites under them, without a column for the card', async () => {
    const w = await open()
    const windows = w.findAll('.transfer > *').map((e) => e.classes()[0])
    expect(windows).toEqual(['owner-panel', 'buffer-panel', 'owner-panel'])
    expect(w.get('.transfer').element.nextElementSibling).toBe(w.get('.favourites-panel').element)
    expect(w.find('.item-card').exists()).toBe(false)
    expect(w.find('.hover-hint').exists()).toBe(false)
    moveBuffer.entries = [CHARM]
    await flushPromises()
    expect(w.findAll('.tooltip')).toHaveLength(0)
  })

  it('floats the card over the windows, and closes it by its cross', async () => {
    const w = await open()
    await tile(w, 'Shako').trigger('mouseenter')
    expect(itemCard(w).classes()).toContain('floating')
    await itemCard(w).get('.where button.close').trigger('click')
    expect(w.find('.item-card').exists()).toBe(false)
    await tile(w, 'Shako').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Shako')
  })

  it('shows the card of a hovered tile of the buffer, then the one of a grid, and keeps the last one', async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Ruby Small Charm')
    expect(w.getComponent({ name: 'ItemFavouriteLists' }).props('itemId')).toBe(CHARM.itemId)
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseleave')
    expect(cardName(w).text()).toBe('Ruby Small Charm')
    await tile(w, 'Shako').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Shako')
    expect(w.getComponent({ name: 'ItemFavouriteLists' }).props('itemId')).toBe(SHAKO.id)
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Ruby Small Charm')
    expect(w.findAll('.tooltip')).toHaveLength(1)
  })

  it('names the owner and the place of the hovered item in the band that moves its card', async () => {
    const w = await open()
    await tile(w, 'Shako').trigger('mouseenter')
    expect(bandLines(w)).toEqual(['Owner: Azula (Sorceress)', 'Location: Inventory', 'Inventory size: 1 × 1 cells'])
    await dragCard(w)
    // still there when the same item is hovered again; the card of the next item opens beside it
    await tile(w, 'Shako').trigger('mouseenter')
    expect(cardMove(w)).toBe('translate(20px, 15px)')
    await tile(w, 'Ring').trigger('mouseenter')
    expect(bandLines(w)[1]).toBe('Location: Personal stash')
    expect(cardMove(w)).toBe('')
  })

  it('names the owner, the place and the size of an item of the buffer in the band that moves its card', async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    expect(bandLines(w)).toEqual(['Owner: Azula (Sorceress)', 'Location: Inventory', 'Inventory size: 1 × 1 cells'])
    await dragCard(w)
    await itemCard(w).get('.owner-link').trigger('click')
    expect(store.navigate).toEqual({ kind: 'character', id: '/Azula', itemId: CHARM.itemId })
  })

  it('names in the band of an item of the buffer the archive folder of its owner', async () => {
    characters.mockResolvedValue([
      ...CHARACTERS,
      { id: 'Old/Lydia', name: 'Lydia', className: 'Amazon', folder: 'Old', archived: true },
    ] as CharacterInfo[])
    bufferRead.mockResolvedValue(bufferView({ entries: [{ ...CHARM, ownerId: 'Old/Lydia', folder: 'Old' }] }))
    const w = await open()
    expect(bufferEntry(w, 'Ruby Small Charm').get('.owner').text()).toBe('Lydia (Old)')
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    expect(bandLines(w)[0]).toBe('Owner: Lydia (Amazon)')
    expect(itemCard(w).get('.where .badge.archived').attributes('title')).toBe('Archived in “Old”')
  })

  it('names the shared stash of an item of the buffer in the band, and opens it', async () => {
    const inStash = { ownerId: '/Shared.d2i', location: 'stash-tab-1', locationLabel: 'Tab 1', itemId: '/Shared.d2i#1' }
    bufferRead.mockResolvedValue(bufferView({ entries: [{ ...CHARM, ...inStash }] }))
    const w = await open()
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    expect(bandLines(w).slice(0, 2)).toEqual(['Owner: Shared stash', 'Location: Tab 1'])
    await itemCard(w).get('.owner-link').trigger('click')
    expect(store.navigate).toEqual({ kind: 'stash', id: '/Shared.d2i', itemId: '/Shared.d2i#1' })
  })

  it('gives in the band the id of an owner that could not be read, like the tile of the buffer', async () => {
    characters.mockRejectedValue(new ApiError(0, 'OFFLINE', 'The backend is not responding'))
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = mount(MoveView)
    await flushPromises()
    expect(bufferEntry(w, 'Ruby Small Charm').get('.owner').text()).toBe('/Azula')
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    expect(bandLines(w).slice(0, 2)).toEqual(['Owner: /Azula', 'Location: Inventory'])
  })

  it('keeps the card of an item of the buffer when it is read again, clears it when it leaves the buffer', async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    moveBuffer.entries = [{ ...CHARM, item: { ...CHARM.item, name: 'Petit charme de rubis' } }]
    await flushPromises()
    expect(cardName(w).text()).toBe('Petit charme de rubis')
    moveBuffer.entries = []
    await flushPromises()
    expect(w.find('.item-card').exists()).toBe(false)
    // back later, it does not open it again
    moveBuffer.entries = [CHARM]
    await flushPromises()
    expect(w.find('.item-card').exists()).toBe(false)
  })

  it('changes nothing when a tile of the buffer is hovered during a drag', async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    await tile(w, 'Shako').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    expect(w.find('.item-card').exists()).toBe(false)
  })

  it('shows the card of the hovered item, still there just after the leave, until the next one', async () => {
    stashItems.mockResolvedValue({
      items: [{ ...rec(1, 'Amulet', 'stash-tab-1'), id: '/Shared.d2i#1' }],
      hiddenCells: [],
      hiddenItems: [],
    })
    const w = await open()
    await tile(w, 'Shako').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Shako')
    expect(w.find('.item-card').exists()).toBe(true)
    await tile(w, 'Shako').trigger('mouseleave')
    expect(cardName(w).text()).toBe('Shako')
    await panels(w)[1].get('.tile').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Amulet')
  })

  it('shows the card of a hidden item hovered in the layout of a character', async () => {
    const potion = rec(7, 'Super Healing Potion', 'inventory', 5, 2)
    characterSheet.mockResolvedValue({
      character: CHARACTERS[0],
      items: [SHAKO],
      hiddenCells: [],
      hiddenItems: [potion],
      inventoryCarryConflicts: [],
      weaponSetInHand: 1,
    })
    const w = await open()
    await tile(w, 'Super Healing Potion').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Super Healing Potion')
  })

  it('marks in gold the item of the card wherever it is drawn: grid, doll, buffer, favourites', async () => {
    const helm = { ...rec(3, 'Helm', 'equipped', 1), id: '/Azula#3' }
    const items = [SHAKO, helm]
    characterSheet.mockResolvedValue({
      character: CHARACTERS[0],
      items,
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      weaponSetInHand: 1,
    })
    const entries = [{ ...CHARM, itemId: SHAKO.id }, { ...CHARM, reference: 'x' }]
    bufferRead.mockResolvedValue(bufferView({ entries }))
    const entry = { id: '0000beef', name: 'Shako', quality: 'unique', code: 'uap', category: 'helm', copies: [SHAKO] }
    favouritesRead.mockResolvedValue({
      lists: [{ name: 'Build', entries: [entry, { ...entry, id: '0000cafe', copies: [helm] }] }],
    } as unknown as FavouritesView)
    localStorage.setItem('favouritesPanel', 'open')
    const w = await open()
    const current = (selector: string) =>
      w.findAll(selector).map((e) => [/\b(sel|shown)\b/.test(e.classes().join(' ')), e.attributes('aria-current')])
    const [yes, no] = [
      [true, 'true'],
      [false, undefined],
    ]
    expect(current('.owner-panel .tile, .entry')).toEqual([no, no, no, no, no, no])
    await tile(w, 'Shako').trigger('mouseenter')
    expect(current('.owner-panel .doll .tile')).toEqual([no])
    expect(current('.owner-panel .cells .tile')).toEqual([yes])
    expect(current('.buffer-panel .entry')).toEqual([yes, no])
    expect(current('.favourites-panel .entry')).toEqual([yes, no])
    await tile(w, 'Helm').trigger('mouseenter')
    expect(current('.owner-panel .doll .tile')).toEqual([yes])
    expect(current('.owner-panel .cells .tile')).toEqual([no])
    expect(current('.favourites-panel .entry')).toEqual([no, yes])
  })

  it('marks in gold the item of the card in the tab of a shared stash', async () => {
    const amulet = { ...rec(1, 'Amulet', 'stash-tab-1'), id: '/Shared.d2i#1', ownerId: '/Shared.d2i' }
    stashItems.mockResolvedValue({ items: [amulet], hiddenCells: [], hiddenItems: [] })
    const w = await open()
    await panels(w)[1].get('.tile').trigger('mouseenter')
    expect(panels(w)[1].get('.tile').classes()).toContain('sel')
  })

  it('closes the card when a drag starts, from a grid or from the buffer; it does not come back after it', async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    for (const source of [tile(w, 'Shako'), bufferEntry(w, 'Ruby Small Charm')]) {
      await source.trigger('mouseenter')
      expect(w.find('.item-card').exists()).toBe(true)
      await source.trigger('dragstart', { dataTransfer: new DataTransfer() })
      expect(w.find('.item-card').exists()).toBe(false)
      await source.trigger('dragend')
      expect(w.find('.item-card').exists()).toBe(false)
    }
  })

  it('keeps the click to pick the hovered tile', async () => {
    const w = await open()
    await tile(w, 'Ring').trigger('mouseenter')
    await tile(w, 'Ring').trigger('click')
    expect(isPicked('/Azula#2')).toBe(true)
    expect(cardName(w).text()).toBe('Ring')
  })

  it('changes nothing on hovering during a drag, and starts again after it', async () => {
    const w = await open()
    await tile(w, 'Shako').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await tile(w, 'Ring').trigger('mouseenter')
    expect(w.find('.item-card').exists()).toBe(false)
    await tile(w, 'Shako').trigger('dragend')
    await tile(w, 'Ring').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Ring')
  })

  it('keeps the card on a new reading while the item stays in its place, clears it when it leaves', async () => {
    const w = await open()
    await tile(w, 'Ring').trigger('mouseenter')
    store.revision++
    await flushPromises()
    expect(cardName(w).text()).toBe('Ring')
    characterSheet.mockResolvedValue({
      character: CHARACTERS[0],
      items: [SHAKO],
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      weaponSetInHand: 1,
    })
    store.revision++
    await flushPromises()
    expect(w.find('.item-card').exists()).toBe(false)
    // back later, it does not open it again
    characterSheet.mockResolvedValue({
      character: CHARACTERS[0],
      items: [SHAKO, RING],
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      weaponSetInHand: 1,
    })
    store.revision++
    await flushPromises()
    expect(w.find('.item-card').exists()).toBe(false)
  })

  it('shows the card of the first copy of a hovered favourite, clears it when it has none left', async () => {
    const favourite = (copies: ItemRecord[]): FavouritesView => ({
      lists: [
        {
          name: 'Build',
          entries: [
            {
              id: '0000beef',
              name: 'Harlequin Crest',
              baseName: 'Shako',
              quality: 'unique',
              code: 'uap',
              category: 'helm',
              graphic: null,
              uniqueId: 254,
              setItemId: null,
              invWidth: 2,
              invHeight: 2,
              copies,
              lastSeen: null,
            },
          ],
        },
      ],
    })
    favouritesRead.mockResolvedValue(favourite([rec(8, 'Harlequin Crest', 'stash'), rec(9, 'Other copy', 'stash')]))
    localStorage.setItem('favouritesPanel', 'open')
    const w = await open()
    await w.get('.favourites-panel .entry').trigger('mouseenter')
    expect(cardName(w).text()).toBe('Harlequin Crest')
    expect(bandLines(w).slice(0, 2)).toEqual(['Owner: Azula (Sorceress)', 'Location: Personal stash'])
    const lists = itemCard(w).get('.item-favourite-lists')
    expect(lists.findAll('li button').map((b) => b.text())).toEqual(['Build'])
    expect(itemCard(w).get('.description').element.nextElementSibling).toBe(lists.element)
    favouritesRead.mockResolvedValue(favourite([]))
    store.revision++
    await flushPromises()
    expect(w.find('.item-card').exists()).toBe(false)
  })

  it('clears the card when the panel of the item goes to another owner', async () => {
    const w = await open()
    await tile(w, 'Shako').trigger('mouseenter')
    await panels(w)[0].get('button.stash-owner').trigger('click')
    await flushPromises()
    expect(w.find('.item-card').exists()).toBe(false)
  })
})

describe('Transfer tab: hover of an item that has just been moved', () => {
  beforeEach(endItemDrag)

  /** the Shako in the first tab of the shared stash, under its new id, where the answer of the move puts it */
  const ARRIVED = { ...SHAKO, id: '/Shared.d2i#7', ownerId: '/Shared.d2i', location: 'stash-tab-1', x: 4, y: 2 }
  const read = (items: ItemRecord[]) => ({ items, hiddenCells: [], hiddenItems: [] })
  const sheet = (items: ItemRecord[]) => ({
    character: CHARACTERS[0],
    ...read(items),
    inventoryCarryConflicts: [],
    weaponSetInHand: 1,
  })
  /** the next readings give the Shako in the shared stash */
  const arrivesInStash = () => {
    characterSheet.mockResolvedValue(sheet([RING]))
    stashItems.mockResolvedValue(read([ARRIVED]))
  }
  const arrivedTile = (w: VueWrapper) => panels(w)[1].get('.tile[title="Shako"]')
  const cardNames = (w: VueWrapper) => w.findAll('.item-card .tooltip .name').map((n) => n.text())
  /** the item under the pointer opens no card, until the pointer leaves it and comes back */
  async function opensOnlyAfterLeaving(w: VueWrapper, moved: () => Pick<DOMWrapper<Element>, 'trigger' | 'get'>, name: string) {
    await moved().trigger('mouseenter')
    // the mouse is over the picture of the item, inside its tile
    await moved().get('img, svg').trigger('mousemove')
    await moved().trigger('mouseenter')
    expect(cardNames(w)).toEqual([])
    await w.get('.transfer').trigger('mousemove')
    await moved().trigger('mouseenter')
    expect(cardNames(w)).toEqual([name])
  }

  it('opens no card on an item dropped on a grid, until the pointer comes back on it', async () => {
    const w = await open()
    arrivesInStash()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    await opensOnlyAfterLeaving(w, () => arrivedTile(w), 'Shako')
  })

  /** a way to move the Shako: where it is taken and dropped, then what the owners hold */
  interface Way {
    /** owner on each side */
    sides?: [string, string]
    /** the Shako is at first in the shared stash, or in the buffer */
    inStash?: boolean
    inBuffer?: boolean
    from: (w: VueWrapper) => DOMWrapper<Element>
    to: (w: VueWrapper) => DOMWrapper<Element>
    arrival: Partial<MovePreview>
    /** items of Azula and of the shared stash after the move */
    after: [ItemRecord[], ItemRecord[]]
    /** side where it is dropped */
    side: number
  }
  // an identifier of the game follows the item: the two panels can draw it under the same id for a moment
  const HAT = { ...SHAKO, id: 'aabbccdd' }
  const HAT_STORED = { ...HAT, ownerId: '/Shared.d2i', location: 'stash-tab-1', x: 4, y: 2 }
  const HAT_ASIDE = { ...HAT, x: 6, y: 1 }
  const IN_STASH = { location: 'stash-tab-1', x: 4, y: 2 }
  const ASIDE = { location: 'inventory', x: 6, y: 1 }
  const hat = (side: number) => (w: VueWrapper) => panels(w)[side].findAll('.tile[title="Shako"]')[0]
  const hatInBuffer = (w: VueWrapper) => w.findAll('.buffer-panel .entry')[0]
  /** cell (6, 1) of the inventory of Azula, shown by this side */
  const inventoryCell = (side: number) => (w: VueWrapper) =>
    panels(w)[side]
      .findAll('section.grid-block')
      .find((s) => s.find('.panel-title').text().startsWith('Inventory'))!
      .findAll('.drop-cell')[16]
  const WAYS: Record<string, Way> = {
    'left to right': {
      from: hat(0),
      to: (w) => stashCell(w, 1, 4, 2),
      arrival: IN_STASH,
      after: [[RING], [HAT_STORED]],
      side: 1,
    },
    'right to left': {
      inStash: true,
      from: hat(1),
      to: inventoryCell(0),
      arrival: ASIDE,
      after: [[HAT_ASIDE, RING], []],
      side: 0,
    },
    'inside one panel': {
      from: hat(0),
      to: inventoryCell(0),
      arrival: ASIDE,
      after: [[HAT_ASIDE, RING], []],
      side: 0,
    },
    'onto the equipment': {
      from: hat(0),
      to: (w) => panels(w)[0].findAll('.slot')[1],
      arrival: { location: 'equipped', x: 1, y: 0 },
      after: [[{ ...HAT, location: 'equipped', x: 1, y: 0 }, RING], []],
      side: 0,
    },
    'left to right, same owner': {
      sides: ['/Azula', '/Azula'],
      from: hat(0),
      to: inventoryCell(1),
      arrival: ASIDE,
      after: [[HAT_ASIDE, RING], []],
      side: 1,
    },
    'right to left, same owner': {
      sides: ['/Azula', '/Azula'],
      from: hat(1),
      to: inventoryCell(0),
      arrival: ASIDE,
      after: [[HAT_ASIDE, RING], []],
      side: 0,
    },
    'out of the buffer': {
      inBuffer: true,
      from: hatInBuffer,
      to: (w) => stashCell(w, 1, 4, 2),
      arrival: IN_STASH,
      after: [[RING], [HAT_STORED]],
      side: 1,
    },
  }
  const HAT_BUFFERED = { ...CHARM, itemId: HAT.id, contentHash: HAT.contentHash, x: 0, y: 0, item: HAT.item }

  it.each(
    Object.entries(WAYS).flatMap(([name, way]) => [
      { name, way, order: [0, 1], first: 'left' },
      { name, way, order: [1, 0], first: 'right' },
    ]),
  )('opens no card at the arrival: $name, the $first panel read first', async ({ way, order }) => {
    const { sides = ['/Azula', '/Shared.d2i'], arrival, after } = way
    characterSheet.mockResolvedValue(sheet(way.inStash ? [RING] : [HAT, RING]))
    stashItems.mockResolvedValue(read(way.inStash ? [HAT_STORED] : []))
    if (way.inBuffer) bufferRead.mockResolvedValue(bufferView({ entries: [HAT_BUFFERED] }))
    const w = await open()
    await panels(w)[0].get('select.owner').setValue(sides[0])
    if (sides[1] === '/Azula') await panels(w)[1].get('select.owner').setValue(sides[1])
    await flushPromises()
    // after the move, each panel waits for its reading: the left one asks first
    const readings: (() => void)[] = []
    const later = <T,>(value: T) => () => new Promise<T>((resolve) => readings.push(() => resolve(value)))
    characterSheet.mockImplementation(later(sheet(after[0])))
    stashItems.mockImplementation(later(read(after[1])))
    // the drop reads the stash that the item leaves, to know whether it is a hidden one
    if (way.inStash) stashItems.mockResolvedValueOnce(read([HAT_STORED]))
    bufferRead.mockResolvedValue(bufferView())
    moveItem.mockResolvedValue(preview(arrival))
    const source = way.from(w)
    const cell = way.to(w)
    await dragTo(source, cell)
    await source.trigger('dragend')
    expect(readings).toHaveLength(2)
    // the mouse is never quite still: it moves over the cell, then over the item once it is drawn there
    await cell.trigger('mousemove')
    for (const side of order) {
      readings[side]()
      await flushPromises()
      if (side === way.side) await hat(side)(w).trigger('mouseenter')
      const drawn = order.indexOf(side) >= order.indexOf(way.side)
      await (drawn ? hat(way.side)(w).get('img, svg') : cell).trigger('mousemove')
    }
    await opensOnlyAfterLeaving(w, () => hat(way.side)(w), 'Shako')
  })

  it('opens no card on an item drawn in the buffer away from the pointer, the first time it goes there', async () => {
    characterSheet.mockResolvedValue(sheet([HAT, RING]))
    bufferAdd.mockResolvedValue(bufferView({ entries: [HAT_BUFFERED] }))
    const w = await open()
    const source = hat(0)(w)
    await dragTo(source, bufferPanel(w))
    await source.trigger('dragend')
    await w.get('.buffer-panel .drop-hint').trigger('mousemove')
    await opensOnlyAfterLeaving(w, () => hatInBuffer(w), 'Shako')
  })

  it('opens the card of another item hovered right after the move', async () => {
    const w = await open()
    arrivesInStash()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    await arrivedTile(w).trigger('mouseenter')
    await tile(w, 'Ring').trigger('mouseenter')
    expect(cardNames(w)).toEqual(['Ring'])
  })

  it('opens no card on an item still drawn under the pointer while its move is awaited', async () => {
    let answer = (_: MovePreview) => {}
    previewMove.mockReturnValue(new Promise<MovePreview>((resolve) => (answer = resolve)))
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    await tile(w, 'Shako').trigger('mouseenter')
    expect(cardNames(w)).toEqual([])
    // moved, but the panels have not read it at its new place yet
    answer(preview())
    await flushPromises()
    expect(moveItem).toHaveBeenCalledOnce()
    await tile(w, 'Shako').trigger('mouseenter')
    expect(cardNames(w)).toEqual([])
    arrivesInStash()
    store.revision++
    await flushPromises()
    await arrivedTile(w).trigger('mouseenter')
    expect(cardNames(w)).toEqual([])
  })

  it.each([
    ['the preview has a warning', () => previewMove.mockResolvedValue(preview({ warnings: [WARNING] }))],
    ['the move is refused', () => moveItem.mockRejectedValue(new ApiError(409, 'NO_ROOM', 'No room'))],
  ])('opens the card of an item that has not moved: %s', async (_, refuse) => {
    refuse()
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    await tile(w, 'Shako').trigger('mouseenter')
    expect(cardNames(w)).toEqual(['Shako'])
  })

  it('opens no card on an item dropped into the buffer, until the pointer comes back on it', async () => {
    bufferAdd.mockResolvedValue(bufferView({ entries: [{ ...CHARM, itemId: SHAKO.id }] }))
    const w = await open()
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    await opensOnlyAfterLeaving(w, () => bufferEntry(w, 'Ruby Small Charm'), 'Ruby Small Charm')
  })

  it('opens the card of an item that the buffer has refused', async () => {
    bufferAdd.mockRejectedValue(new ApiError(409, 'BUFFER_FULL', 'The buffer is full'))
    const w = await open()
    await dragTo(tile(w, 'Shako'), bufferPanel(w))
    await tile(w, 'Shako').trigger('mouseenter')
    expect(cardNames(w)).toEqual(['Shako'])
  })

  it('opens no card on an item dropped out of the buffer, until the pointer comes back on it', async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    const w = await open()
    bufferRead.mockResolvedValue(bufferView())
    moveItem.mockResolvedValue(preview({ contentHash: CHARM.contentHash }))
    stashItems.mockResolvedValue(read([{ ...ARRIVED, contentHash: CHARM.contentHash }]))
    await dragTo(bufferEntry(w, 'Ruby Small Charm'), stashCell(w, 1, 4, 2))
    await opensOnlyAfterLeaving(w, () => arrivedTile(w), 'Shako')
  })

  it('keeps the pinned card of the moved item open', async () => {
    // an id without "#" follows the item wherever it goes
    const shako = { ...SHAKO, id: 'aabbccdd' }
    characterSheet.mockResolvedValue(sheet([shako, RING]))
    const w = await open()
    await tile(w, 'Shako').trigger('mouseenter')
    await itemCard(w).get('button.pin').trigger('click')
    characterSheet.mockResolvedValue(sheet([{ ...shako, x: 6, y: 1 }, RING]))
    moveItem.mockResolvedValue(preview({ location: 'inventory', x: 6, y: 1 }))
    await dragTo(tile(w, 'Shako'), azulaCell(w, 'Inventory', 6, 1))
    await tile(w, 'Shako').trigger('mouseenter')
    expect(moveItem).toHaveBeenCalledOnce()
    expect(cardNames(w)).toEqual(['Shako'])
  })

  it('opens no card on an item moved by "Move to…", until the pointer comes back on it', async () => {
    const w = await open()
    vi.spyOn(api, 'previewItemMoveSeries').mockResolvedValue({
      items: [{ itemId: SHAKO.id, preview: preview(), error: null }],
    })
    const dialogWindow = mount(ItemMoveDialog, { props: { items: [SHAKO], owner: '/Shared.d2i' } })
    await flushPromises()
    await dialogWindow.get('select.place').setValue('stash-tab-1')
    await flushPromises()
    arrivesInStash()
    await dialogWindow.get('button.primary').trigger('click')
    await flushPromises()
    expect(dialogWindow.emitted('close')).toHaveLength(1)
    await opensOnlyAfterLeaving(w, () => arrivedTile(w), 'Shako')
  })
})

describe('Transfer tab: several floating cards', () => {
  /** favourite of the panel, whose copy is in a stash */
  const FAVOURITE = {
    id: '0000beef',
    name: 'Shako',
    quality: 'unique',
    code: 'uap',
    category: 'helm',
    copies: [rec(8, 'Harlequin Crest', 'stash')],
  }
  /** boxes of the page: the tab, then on the left the inventory and the buffer, on the right the stash */
  function rect(this: Element): DOMRect {
    if (this.matches('.card-column')) return new DOMRect(0, 0, 300, cardHeight)
    if (this.matches('.move-view')) return new DOMRect(0, 100, 1440, 800)
    if (this.matches('.favourites-panel')) return new DOMRect(12, 760 + down, 1416, 128)
    if (this.matches('.favourites-panel .entry')) return new DOMRect(tileLeft, 820 + down, 220, 60)
    if (this.matches('.buffer-panel .entry')) return new DOMRect(610, 250 + down, 220, 64)
    if (this.matches('.owner-panel:first-child .cells')) return new DOMRect(20 + across, 300 + down, 300, 120)
    if (this.matches('.owner-panel:last-child .cells')) return new DOMRect(1000, 700 + down, 340, 340)
    return new DOMRect()
  }
  let cardHeight = 200
  /** left side of the tile of the favourites panel */
  let tileLeft = 0
  /** move of the grids and of the buffer tiles since the opening of the tab */
  let across = 0
  let down = 0
  let resize: ReturnType<typeof stubResizeObserver>

  beforeEach(() => {
    endItemDrag()
    cardHeight = 200
    tileLeft = 480
    across = 0
    down = 0
    resize = stubResizeObserver()
    vi.stubGlobal('innerWidth', 1440)
    vi.stubGlobal('innerHeight', 900)
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(rect)
    bufferRead.mockResolvedValue(bufferView({ entries: [CHARM] }))
    stashItems.mockResolvedValue({
      items: [{ ...rec(1, 'Amulet', 'stash-tab-1'), id: '/Shared.d2i#1', ownerId: '/Shared.d2i' }],
      hiddenCells: [],
      hiddenItems: [],
    })
  })
  afterEach(() => {
    vi.unstubAllGlobals()
    config.settings = null
    document.body.replaceChildren()
  })

  /** the tab in the page, in a `KeepAlive` like the one of the application; `shown` false: another tab is shown */
  async function page() {
    const w = mount(
      defineComponent({
        components: { MoveView },
        props: { shown: { type: Boolean, default: true } },
        template: '<KeepAlive><MoveView v-if="shown" /></KeepAlive>',
      }),
      { attachTo: document.body },
    )
    await flushPromises()
    await panels(w)[0].get('select.owner').setValue('/Azula')
    await panels(w)[1].get('button.stash-owner').trigger('click')
    await flushPromises()
    return w
  }
  type Page = Awaited<ReturnType<typeof page>>
  const cards = (w: Page) => w.findAll<HTMLElement>('.item-cards > .item-card')
  const names = (w: Page) => cards(w).map((c) => c.get('.tooltip .name').text())
  const places = (w: Page) => cards(w).map((c) => [c.element.style.left, c.element.style.top])
  const hoverTile = async (w: Page, name: string) => {
    await w.get(`.tile[title="${name}"]`).trigger('mouseenter')
    await flushPromises()
  }
  const pin = (w: Page, i: number) => cards(w)[i]!.get('button.pin').trigger('click')
  const marked = (w: Page) => w.findAll('.tile.sel').map((b) => b.attributes('title'))
  async function press(key: string) {
    document.activeElement!.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }))
    await flushPromises()
  }
  async function click(el: Element) {
    for (const type of ['mousedown', 'click']) el.dispatchEvent(new MouseEvent(type, { bubbles: true }))
    await flushPromises()
  }

  it('opens the card beside the grid of the item, or beside its tile in the buffer, inside the window', async () => {
    const w = await page()
    await hoverTile(w, 'Shako')
    expect(places(w)).toEqual([['330px', '200px']])
    await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
    await flushPromises()
    expect(places(w)).toEqual([['840px', '150px']])
    // no room on the right of the stash, nor under its top
    await hoverTile(w, 'Amulet')
    expect(places(w)).toEqual([['690px', '600px']])
  })

  describe('card of a favourite', () => {
    /** the tab with the favourites panel open, whose tile is hovered */
    async function hovered() {
      favouritesRead.mockResolvedValue({ lists: [{ name: 'Build', entries: [FAVOURITE] }] })
      localStorage.setItem('favouritesPanel', 'open')
      const w = await page()
      await w.get('.favourites-panel .entry').trigger('mouseenter')
      await flushPromises()
      return w
    }

    // the panel starts at 660 px in the tab: 10 px above it, a card of 200 px starts at 450 px
    it('opens above the panel, level with its tile', async () => {
      const w = await hovered()
      expect(places(w)).toEqual([['480px', '450px']])
      expect(cards(w)[0]!.element.style.maxHeight).toBe('650px')
    })

    it('stays in the window above the last tile on the right', async () => {
      tileLeft = 1200
      expect(places(await hovered())).toEqual([['1140px', '450px']])
    })

    it('goes up when it grows, and never covers the panel, whose top it follows', async () => {
      const w = await hovered()
      cardHeight = 500
      resize.resized(cards(w)[0]!.element)
      await flushPromises()
      expect(places(w)).toEqual([['480px', '150px']])
      down = 30
      resize.resized(w.get('.transfer').element)
      await flushPromises()
      expect(places(w)).toEqual([['480px', '180px']])
    })
  })

  it('raises a card that grows, so that it stays in the window', async () => {
    const w = await page()
    await hoverTile(w, 'Amulet')
    cardHeight = 500
    resize.resized(cards(w)[0]!.element)
    await flushPromises()
    expect(places(w)).toEqual([['690px', '300px']])
  })

  describe('when what opens the cards moves', () => {
    it('keeps the card beside the grid of its item when the windows change their size', async () => {
      const w = await page()
      await hoverTile(w, 'Shako')
      across = 40
      down = 30
      const windows = w.get('.transfer').element
      resize.resized(windows)
      await flushPromises()
      expect(places(w)).toEqual([['370px', '230px']])
      w.unmount()
      expect(resize.isObserved(windows)).toBe(false)
    })

    it('keeps the card in the window when the window gets lower', async () => {
      const w = await page()
      await hoverTile(w, 'Amulet')
      expect(places(w)).toEqual([['690px', '600px']])
      vi.stubGlobal('innerHeight', 800)
      resize.resized(w.get('.transfer').element)
      await flushPromises()
      expect(places(w)).toEqual([['690px', '500px']])
    })

    it('keeps in the window the card of an item whose stash tab is closed when the window gets lower', async () => {
      const w = await page()
      await hoverTile(w, 'Amulet')
      await panels(w)[1].findAll('[role="tab"]')[2]!.trigger('click')
      vi.stubGlobal('innerHeight', 800)
      resize.resized(w.get('.transfer').element)
      await flushPromises()
      expect(places(w)).toEqual([['690px', '500px']])
    })

    it('leaves where it is a card moved by the user', async () => {
      const w = await page()
      await hoverTile(w, 'Shako')
      const band = cards(w)[0]!.get('.grip')
      await band.trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
      await band.trigger('pointermove', { clientX: 30, clientY: 25 })
      await band.trigger('pointerup')
      down = 30
      resize.resized(w.get('.transfer').element)
      await flushPromises()
      expect(places(w)).toEqual([['330px', '200px']])
    })

    it('leaves the card of an item whose stash tab closes, and puts it beside its grid when the tab opens', async () => {
      const w = await page()
      await hoverTile(w, 'Amulet')
      const stashTabs = panels(w)[1].findAll('[role="tab"]')
      down = -100
      await stashTabs[2]!.trigger('click')
      await flushPromises()
      expect(places(w)).toEqual([['690px', '600px']])
      await stashTabs[1]!.trigger('click')
      await flushPromises()
      expect(places(w)).toEqual([['690px', '500px']])
    })

    it('follows the grid that the message of a refused drop pushes down', async () => {
      previewMove.mockRejectedValue(new ApiError(409, 'OCCUPIED', 'No room here'))
      const w = await page()
      await hoverTile(w, 'Shako')
      await pin(w, 0)
      down = 50
      await dragTo(tile(w, 'Ring'), azulaCell(w, 'Inventory', 5, 0))
      expect(places(w)).toEqual([['330px', '250px']])
      down = 0
      await w.get('.drop-result .close').trigger('click')
      await flushPromises()
      expect(places(w)).toEqual([['330px', '200px']])
    })

    it('follows the grid that the help of the free room pushes down', async () => {
      const w = await page()
      await hoverTile(w, 'Shako')
      down = -20
      await panels(w)[1].get('select.owner').setValue('/Azula')
      await flushPromises()
      expect(places(w)).toEqual([['330px', '180px']])
    })

    it('follows the grid that a new carry-limit warning pushes down', async () => {
      const w = await page()
      await hoverTile(w, 'Shako')
      characterSheet.mockResolvedValue({
        character: CHARACTERS[0],
        items: [SHAKO, RING],
        hiddenCells: [],
        hiddenItems: [],
        inventoryCarryConflicts: [{ itemIds: [SHAKO.id, RING.id] }],
        weaponSetInHand: 1,
      })
      down = 40
      store.revision++
      await flushPromises()
      expect(places(w)).toEqual([['330px', '240px']])
    })

    it('follows the tile of the buffer when another one leaves it', async () => {
      const first = { ...CHARM, reference: 'first', itemId: '/Azula#6', item: { ...CHARM.item, name: 'First' } }
      bufferRead.mockResolvedValue(bufferView({ entries: [first, CHARM] }))
      const w = await page()
      await bufferEntry(w, 'Ruby Small Charm').trigger('mouseenter')
      await flushPromises()
      down = -70
      moveBuffer.entries = [CHARM]
      await flushPromises()
      expect(places(w)).toEqual([['840px', '80px']])
    })
  })

  it('keeps the pinned card when another item is hovered, and marks the item of the card in front', async () => {
    const w = await page()
    await hoverTile(w, 'Shako')
    await pin(w, 0)
    await hoverTile(w, 'Ring')
    expect(names(w)).toEqual(['Shako', 'Ring'])
    expect(marked(w)).toEqual(['Ring'])
    await hoverTile(w, 'Amulet')
    expect(names(w)).toEqual(['Shako', 'Amulet'])
  })

  it('brings the card of an open item to the front when it is hovered again, without taking the focus', async () => {
    const w = await page()
    await hoverTile(w, 'Shako')
    await pin(w, 0)
    await hoverTile(w, 'Ring')
    const list = panels(w)[0].get<HTMLElement>('select.owner').element
    list.focus()
    await hoverTile(w, 'Shako')
    expect(names(w)).toEqual(['Shako', 'Ring'])
    expect(marked(w)).toEqual(['Shako'])
    expect(document.activeElement).toBe(list)
  })

  it('closes the oldest card beyond the number of the settings', async () => {
    config.settings = { maxFloatingCards: 1 } as Settings
    const w = await page()
    await hoverTile(w, 'Shako')
    await pin(w, 0)
    await hoverTile(w, 'Ring')
    expect(names(w)).toEqual(['Ring'])
  })

  it('closes the card in front with Escape, and the card that is not pinned with a click elsewhere', async () => {
    const w = await page()
    await hoverTile(w, 'Shako')
    await pin(w, 0)
    await hoverTile(w, 'Ring')
    await press('Escape')
    expect(names(w)).toEqual(['Shako'])
    await hoverTile(w, 'Ring')
    // a click that picks an item, or on an entry of the buffer, closes nothing
    await click(w.get('.tile[title="Ring"]').element)
    await click(bufferEntry(w, 'Ruby Small Charm').element)
    expect(names(w)).toEqual(['Shako', 'Ring'])
    await click(w.get('.favourites-panel').element)
    expect(names(w)).toEqual(['Shako'])
  })

  it('closes at the start of a drag the card that is not pinned only', async () => {
    const w = await page()
    await hoverTile(w, 'Shako')
    await pin(w, 0)
    await hoverTile(w, 'Ring')
    await w.get('.tile[title="Ring"]').trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(names(w)).toEqual(['Shako'])
  })

  it('keeps at its place, on a new reading, the card of the item still there, even under another id', async () => {
    const w = await page()
    await hoverTile(w, 'Shako')
    await pin(w, 0)
    await hoverTile(w, 'Ring')
    // the cards were side by side: the second one keeps its shift
    expect(places(w)[1]).toEqual(['354px', '224px'])
    characterSheet.mockResolvedValue({
      character: CHARACTERS[0],
      items: [{ ...RING, id: '/Azula#1' }],
      hiddenCells: [],
      hiddenItems: [],
      inventoryCarryConflicts: [],
      weaponSetInHand: 1,
    })
    store.revision++
    await flushPromises()
    expect(names(w)).toEqual(['Ring'])
    expect(marked(w)).toEqual(['Ring'])
    expect(places(w)).toEqual([['354px', '224px']])
  })

  describe('when the pointer leaves an item and its card', () => {
    beforeEach(() => vi.useFakeTimers())
    afterEach(() => vi.useRealTimers())

    /** the pointer goes on this element: the browser fires `mouseover` before `mouseenter` */
    async function pointAt(el: Pick<DOMWrapper<Element>, 'trigger'>) {
      await el.trigger('mouseover')
      await el.trigger('mouseenter')
      await flushPromises()
    }
    async function wait(ms: number) {
      vi.advanceTimersByTime(ms)
      await flushPromises()
    }

    it('closes the card after 0.5 second with the mark of its item, which stays picked, opens it on return', async () => {
      const w = await page()
      const shako = () => w.get('.tile[title="Shako"]')
      await pointAt(shako())
      await shako().trigger('click')
      await pointAt(cards(w)[0].get('.tooltip'))
      await wait(5000)
      expect(names(w)).toEqual(['Shako'])
      await pointAt(w.get('.transfer'))
      await wait(499)
      expect(names(w)).toEqual(['Shako'])
      await wait(1)
      expect(names(w)).toEqual([])
      expect(isPicked(SHAKO.id)).toBe(true)
      expect(marked(w)).toEqual([])
      await pointAt(shako())
      expect(names(w)).toEqual(['Shako'])
    })

    it('does the same for an item of the buffer', async () => {
      const w = await page()
      const entry = () => w.get('.buffer-panel .entry')
      await pointAt(entry())
      await pointAt(w.get('.transfer'))
      await wait(250)
      await pointAt(entry())
      await click(entry().element)
      await wait(5000)
      expect(entry().attributes('aria-current')).toBe('true')
      expect(names(w)).toEqual(['Ruby Small Charm'])
      await pointAt(w.get('.transfer'))
      await wait(500)
      expect(names(w)).toEqual([])
      expect(entry().classes()).not.toContain('shown')
      expect(entry().attributes('aria-current')).toBeUndefined()
      expect(moveBuffer.entries).toHaveLength(1)
      await pointAt(entry())
      expect(names(w)).toEqual(['Ruby Small Charm'])
    })

    it('does the same for an item of the Favourites panel', async () => {
      const entry = { id: '0000beef', name: 'Shako', quality: 'unique', code: 'uap', category: 'helm' }
      const copies = [rec(8, 'Harlequin Crest', 'stash')]
      favouritesRead.mockResolvedValue({ lists: [{ name: 'Build', entries: [{ ...entry, copies }] }] })
      localStorage.setItem('favouritesPanel', 'open')
      const w = await page()
      const row = () => w.get('.favourites-panel .entry')
      await pointAt(row())
      await wait(5000)
      expect(names(w)).toEqual(['Harlequin Crest'])
      await pointAt(w.get('.transfer'))
      await wait(500)
      expect(names(w)).toEqual([])
      expect(row().classes()).not.toContain('shown')
      expect(row().attributes('aria-current')).toBeUndefined()
    })

    it('closes a tall card kept inside a lower window, after 0.5 second or with Escape', async () => {
      cardHeight = 700
      const w = await page()
      const amulet = () => w.get('.tile[title="Amulet"]')
      await pointAt(amulet())
      expect(places(w)).toEqual([['690px', '100px']])
      vi.stubGlobal('innerHeight', 800)
      resize.resized(w.get('.transfer').element)
      await flushPromises()
      expect(places(w)).toEqual([['690px', '0px']])
      await pointAt(w.get('.transfer'))
      await wait(499)
      expect(names(w)).toEqual(['Amulet'])
      await wait(1)
      expect(names(w)).toEqual([])
      expect(marked(w)).toEqual([])
      await pointAt(amulet())
      expect(places(w)).toEqual([['690px', '0px']])
      await press('Escape')
      expect(names(w)).toEqual([])
      expect(marked(w)).toEqual([])
    })

    it('keeps a pinned card and the mark of its item, which it gets back when the card in front closes', async () => {
      const w = await page()
      await pointAt(w.get('.tile[title="Shako"]'))
      await pin(w, 0)
      await pointAt(w.get('.transfer'))
      await wait(5000)
      expect(names(w)).toEqual(['Shako'])
      expect(marked(w)).toEqual(['Shako'])
      await pointAt(w.get('.tile[title="Ring"]'))
      expect(marked(w)).toEqual(['Ring'])
      await pointAt(w.get('.transfer'))
      await wait(500)
      expect(marked(w)).toEqual(['Shako'])
    })
  })

  it('takes its cards away with the tab, where Escape no longer closes them, and finds them again', async () => {
    favouritesRead.mockResolvedValue({ lists: [{ name: 'Build', entries: [FAVOURITE] }] })
    localStorage.setItem('favouritesPanel', 'open')
    const w = await page()
    await hoverTile(w, 'Shako')
    await pin(w, 0)
    await w.get('.favourites-panel .entry').trigger('mouseenter')
    await flushPromises()
    expect(names(w)).toEqual(['Shako', 'Harlequin Crest'])
    // folded: the favourite is no longer drawn, its card opens again above the panel, at the left of the tab
    await w.get('.favourites-panel .fold').trigger('click')
    await w.setProps({ shown: false })
    await flushPromises()
    await press('Escape')
    await w.setProps({ shown: true })
    await flushPromises()
    expect(names(w)).toEqual(['Shako', 'Harlequin Crest'])
    expect(places(w)).toEqual([
      ['330px', '200px'],
      ['0px', '450px'],
    ])
  })
})

describe('Transfer tab: undo of a drop', () => {
  // an identifier of the game follows the item; an id with "#" is a number in its save, given again after each write
  const HAT = { ...SHAKO, id: 'aabbccdd' }
  const RUNE = { ...rec(4, 'Ist Rune', 'inventory', 5, 0), compact: true }
  const { id: itemId, contentHash, item } = HAT
  const HAT_ENTRY: BufferedItem = { ...CHARM, itemId, contentHash, x: 0, y: 0, name: 'Shako', item }
  const AZULA = '/Azula'
  const STASH = '/Shared.d2i'
  /** items of each save, as the server holds them */
  let saves: Record<string, ItemRecord[]>
  /** the server reads these hidden items apart from the others */
  let hidden: string[]

  /** the save with the numbers of its items given again */
  const numbered = (owner: string) =>
    saves[owner].map((r, i) => (r.id.includes('#') ? { ...r, id: `${owner}#${i + 1}` } : r))
  const readSave = (owner: string) => {
    const items = numbered(owner)
    const isHidden = (r: ItemRecord) => hidden.includes(r.item.name)
    return { items: items.filter((r) => !isHidden(r)), hiddenCells: [], hiddenItems: items.filter(isHidden) }
  }
  const whereIs = (name: string) =>
    Object.values(saves)
      .flat()
      .filter((r) => r.item.name === name)
      .map((r) => [r.ownerId, r.location, r.x, r.y])

  beforeEach(() => {
    saves = { [AZULA]: [HAT, RING, RUNE, HELM], [STASH]: [] }
    hidden = []
    characterSheet.mockImplementation(async () => ({
      character: CHARACTERS[0],
      ...readSave(AZULA),
      inventoryCarryConflicts: [],
      weaponSetInHand: 1,
    }))
    stashItems.mockImplementation(async () => readSave(STASH))
    moveItem.mockImplementation(async (id: string, contentHash: string, dest: MoveDestination) => {
      const item = Object.keys(saves)
        .flatMap(numbered)
        .find((r) => r.id === id)
      if (item?.contentHash !== contentHash) throw new ApiError(409, 'ITEM_CHANGED', 'The item changed')
      const at = { ownerId: dest.owner, location: dest.place, x: dest.slot ?? dest.cell!.x, y: dest.cell?.y ?? 0 }
      if (saves[dest.owner].some((r) => r.location === at.location && r.x === at.x && r.y === at.y))
        throw dest.slot
          ? new ApiError(409, 'EQUIP_REFUSED', 'This slot already holds an item.')
          : new ApiError(409, 'CELL_REFUSED', 'The item would cover a taken cell.')
      for (const owner of Object.keys(saves))
        saves[owner] = numbered(owner).filter((r) => r.id !== id)
      saves[dest.owner].push({ ...item, ...at })
      return preview({ ...at, contentHash })
    })
  })

  const stashTile = (w: VueWrapper, name: string) => panels(w)[1].findAll(`.tile[title="${name}"]`)[0]
  const undoButton = () => store.toasts.at(-1)!.action
  /** the click on the button of the message, as the application handles it */
  async function clickUndo() {
    const { id, action } = store.toasts.at(-1)!
    closeToast(id)
    action!.run()
    await flushPromises()
  }
  const said = () => store.toasts.map((message) => message.text)

  it.each([
    ['en', 'Shako moved to Shared stash', 'Undo', 'Move undone: Shako'],
    ['fr', 'Objet déplacé vers Shared stash : Shako', 'Annuler', 'Déplacement annulé : Shako'],
  ])('moves the item back to its cell, reads the panels again and says so (%s)', async (language, text, label, end) => {
    const w = await open()
    store.status = { ...store.status!, language } as Status
    vi.spyOn(api, 'status').mockResolvedValue(store.status)
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(store.toasts.at(-1)).toMatchObject({ kind: 'ok', text, action: { label } })
    expect(tile(w, 'Shako')).toBeUndefined()
    previewMove.mockClear()
    togglePick({ ...HAT, ownerId: STASH })
    await clickUndo()
    expect(moveItem).toHaveBeenLastCalledWith('aabbccdd', 'hash-1', {
      owner: AZULA,
      place: 'inventory',
      cell: { x: 0, y: 0 },
    })
    expect(previewMove).not.toHaveBeenCalled()
    expect(tile(w, 'Shako').exists()).toBe(true)
    expect(panels(w)[1].findAll('.tile')).toHaveLength(0)
    expect(store.revision).toBe(2)
    expect(said()).toEqual([end])
    expect(undoButton()).toBeUndefined()
    expect(isPicked('aabbccdd')).toBe(false)
  })

  it('stays ten seconds', async () => {
    const w = await open()
    vi.useFakeTimers()
    try {
      await tile(w, 'Shako').trigger('dragstart', { dataTransfer: new DataTransfer() })
      await stashCell(w, 1, 4, 2).trigger('drop')
      await vi.advanceTimersByTimeAsync(9999)
      expect(said()).toEqual(['Shako moved to Shared stash'])
      await vi.advanceTimersByTimeAsync(1)
      expect(said()).toEqual([])
    } finally {
      vi.useRealTimers()
    }
  })

  it.each([
    ['equipped', HELM, 1],
    ['mercenary', { ...HELM, location: 'mercenary', x: 3 }, 3],
  ])('puts the item back in its slot, without a preview of its warnings: %s', async (place, helm, slot) => {
    saves[AZULA] = [helm]
    characters.mockResolvedValue([{ ...CHARACTERS[0], hasMercenary: true }])
    const w = await open()
    await dragTo(tile(w, 'Helm'), stashCell(w, 1, 4, 2))
    previewMove.mockResolvedValue(preview({ warnings: [WARNING] }))
    previewMove.mockClear()
    await clickUndo()
    expect(moveItem.mock.lastCall![2]).toEqual({ owner: AZULA, place, slot })
    expect(previewMove).not.toHaveBeenCalled()
    expect(whereIs('Helm')).toEqual([[AZULA, place, slot, 0]])
    expect(said()).toEqual(['Move undone: Helm'])
  })

  it('finds an item without an identifier again by its place, even when its panel shows no owner', async () => {
    saves[AZULA] = [RUNE, { ...RUNE, x: 6 }, { ...RUNE, x: 7 }]
    const w = await open()
    await dragTo(panels(w)[0].findAll('.tile[title="Ist Rune"]')[0], azulaCell(w, 'Personal stash', 8, 8))
    // the first of the three is now the last one of its save
    await panels(w)[0].get('select.owner').setValue('')
    await flushPromises()
    await clickUndo()
    expect(moveItem.mock.calls.map(([id]: [string]) => id)).toEqual(['/Azula#1', '/Azula#3'])
    expect(whereIs('Ist Rune').sort()).toEqual([
      [AZULA, 'inventory', 5, 0],
      [AZULA, 'inventory', 6, 0],
      [AZULA, 'inventory', 7, 0],
    ])
  })

  it('finds a duplicated item again in the shared stash, where its id is another one', async () => {
    saves[AZULA] = [RING, SHAKO]
    saves[STASH] = [{ ...RUNE, ownerId: STASH, location: 'stash-tab-1', x: 0 }]
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    await clickUndo()
    expect(moveItem.mock.lastCall!.slice(0, 2)).toEqual(['/Shared.d2i#2', 'hash-1'])
    expect(whereIs('Shako')).toEqual([[AZULA, 'inventory', 0, 0]])
  })

  it('puts an item of the buffer back to its place, not in the buffer', async () => {
    bufferRead.mockResolvedValue(bufferView({ entries: [HAT_ENTRY] }))
    const w = await open()
    bufferRead.mockResolvedValue(bufferView())
    await dragTo(bufferEntry(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(bufferRemove).toHaveBeenCalledOnce()
    await clickUndo()
    expect(whereIs('Shako')).toEqual([[AZULA, 'inventory', 0, 0]])
    expect(bufferAdd).not.toHaveBeenCalled()
    expect(buffered(w)).toEqual([])
  })

  it('opens no card on the item put back, until the pointer comes back on it', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    endItemDrag()
    await clickUndo()
    await tile(w, 'Shako').trigger('mouseenter')
    await tile(w, 'Shako').trigger('mousemove')
    await tile(w, 'Shako').trigger('mouseenter')
    expect(w.findAll('.item-card')).toHaveLength(0)
    await w.get('.transfer').trigger('mousemove')
    await tile(w, 'Shako').trigger('mouseenter')
    expect(w.findAll('.item-card')).toHaveLength(1)
  })

  /** the Shako has moved to the shared stash; its place of origin is taken meanwhile by this item */
  async function movedThenTaken(item: ItemRecord) {
    const w = await open()
    await dragTo(tile(w, item === HELM ? 'Helm' : 'Shako'), stashCell(w, 1, 4, 2))
    saves[AZULA].push({ ...item, id: 'eeeeeeee', contentHash: 'other', item: { ...item.item, name: 'Intruder' } })
    return w
  }

  it.each([
    ['en', 'Shako: its place of origin is taken'],
    ['fr', "Shako : sa place d'origine est prise"],
  ])('moves nothing and says so when the cell of origin is taken (%s)', async (language, text) => {
    const w = await movedThenTaken(HAT)
    store.status = { ...store.status!, language } as Status
    await clickUndo()
    expect(panels(w)[0].get('.drop-result .refused').text()).toBe(text)
    expect(panels(w)[0].findAll('.refused-here')).toHaveLength(1)
    expect(whereIs('Shako')).toEqual([[STASH, 'stash-tab-1', 4, 2]])
    expect(store.revision).toBe(1)
    expect(said()).toEqual([])
  })

  it('says it too when the slot of origin is taken', async () => {
    const w = await movedThenTaken(HELM)
    store.revision++
    await flushPromises()
    await clickUndo()
    expect(panels(w)[0].get('.drop-result .refused').text()).toBe('Helm: its place of origin is taken')
  })

  it('gives the reason of the server when the slot of origin is refused but not taken', async () => {
    const w = await open()
    await dragTo(tile(w, 'Helm'), stashCell(w, 1, 4, 2))
    moveItem.mockRejectedValue(new ApiError(409, 'EQUIP_REFUSED', 'Both hands are needed.'))
    await clickUndo()
    expect(panels(w)[0].get('.drop-result .refused').text()).toBe('Helm: Both hands are needed.')
  })

  it('shows any other refusal as the one of a drop, and the next drop clears it', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    saves[STASH][0].contentHash = 'played'
    await clickUndo()
    expect(panels(w)[0].get('.drop-result .refused').text()).toBe('Shako: The item changed')
    await dragTo(tile(w, 'Ring'), stashCell(w, 1, 5, 5))
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it('clears the message of a former refusal', async () => {
    const w = await open()
    bufferRead.mockResolvedValue(bufferView({ entries: [HAT_ENTRY] }))
    store.revision++
    await flushPromises()
    bufferRemove.mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'This reference is not in the buffer.'))
    await dragTo(bufferEntry(w, 'Shako'), stashCell(w, 1, 4, 2))
    expect(w.find('.drop-result').exists()).toBe(true)
    await clickUndo()
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it('warns in a window that the game is running, without moving anything', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    moveItem.mockRejectedValue(new ApiError(409, 'GAME_RUNNING', 'D2R is running'))
    await clickUndo()
    expect(dialog.current).toMatchObject({ kind: 'alert', title: 'Diablo II: Resurrected is running' })
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it('says that an item without an identifier is no longer where the drop put it', async () => {
    const w = await open()
    await dragTo(tile(w, 'Ist Rune'), azulaCell(w, 'Personal stash', 8, 8))
    saves[AZULA] = [RING]
    moveItem.mockClear()
    await clickUndo()
    expect(moveItem).not.toHaveBeenCalled()
    expect(panels(w)[0].get('.drop-result .refused').text()).toBe('Ist Rune: the item is no longer in Azula')
  })

  it('writes the refusal above the windows when no side shows the owner of origin', async () => {
    const w = await movedThenTaken(HAT)
    await panels(w)[0].get('select.owner').setValue('')
    await flushPromises()
    await clickUndo()
    expect(w.get('.move-view > .drop-result .refused').text()).toBe('Shako: its place of origin is taken')
  })

  it('tells the refusal in a message when the sub-tab is no longer shown', async () => {
    const shown = ref(true)
    const w = mount(() => h(KeepAlive, () => (shown.value ? h(MoveView) : h('p'))))
    await flushPromises()
    await panels(w)[0].get('select.owner').setValue(AZULA)
    await panels(w)[1].get('button.stash-owner').trigger('click')
    await flushPromises()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    shown.value = false
    await flushPromises()
    moveItem.mockRejectedValue(new ApiError(409, 'CELL_REFUSED', 'The item would cover a taken cell.'))
    await clickUndo()
    expect(store.toasts).toMatchObject([{ kind: 'error', text: 'Shako: its place of origin is taken' }])
    shown.value = true
    await flushPromises()
    expect(w.find('.drop-result').exists()).toBe(false)
  })

  it('is not offered for a hidden item taken out of a shared stash, from its panel or from the buffer', async () => {
    const potion = { ...HAT, ownerId: STASH, location: 'stash-tab-1' }
    saves = { [AZULA]: [RING], [STASH]: [potion] }
    hidden = ['Shako']
    const w = await open()
    await dragTo(stashTile(w, 'Shako'), azulaCell(w, 'Inventory', 3, 3))
    expect(store.toasts).toMatchObject([{ text: 'Shako moved to Azula', action: undefined }])

    saves = { [AZULA]: [RING], [STASH]: [potion] }
    store.toasts.splice(0)
    bufferRead.mockResolvedValue(
      bufferView({ entries: [{ ...CHARM, ...potion, itemId: HAT.id, name: 'Shako', reference: 'potion' }] }),
    )
    store.revision++
    await flushPromises()
    await panels(w)[1].get('select.owner').setValue(AZULA)
    await flushPromises()
    await dragTo(bufferEntry(w, 'Shako'), azulaCell(w, 'Inventory', 3, 3))
    expect(store.toasts).toMatchObject([{ text: 'Shako moved to Azula', action: undefined }])
  })

  it('is offered for a hidden item of a character, and for an item that a shared stash lists', async () => {
    saves[STASH] = [{ ...SHAKO, id: 'bbbbbbbb', ownerId: STASH, location: 'stash-tab-1', x: 9, y: 9 }]
    hidden = ['Ring']
    const w = await open()
    await dragTo(tile(w, 'Ring'), azulaCell(w, 'Inventory', 9, 3))
    expect(undoButton()?.label).toBe('Undo')
    await clickUndo()
    expect(whereIs('Ring')).toEqual([[AZULA, 'stash', 4, 4]])
    await dragTo(stashTile(w, 'Shako'), azulaCell(w, 'Inventory', 9, 3))
    await clickUndo()
    expect(moveItem).toHaveBeenLastCalledWith('bbbbbbbb', 'hash-1', {
      owner: STASH,
      place: 'stash-tab-1',
      cell: { x: 9, y: 9 },
    })
  })

  it('refuses the drop, with its reason, when the stash that the item leaves cannot be read', async () => {
    saves[STASH] = [{ ...HAT, ownerId: STASH, location: 'stash-tab-1' }]
    const w = await open()
    stashItems.mockRejectedValueOnce(new ApiError(500, 'IO_ERROR', 'The saves could not be read'))
    await dragTo(stashTile(w, 'Shako'), azulaCell(w, 'Inventory', 9, 3))
    expect(moveItem).not.toHaveBeenCalled()
    expect(panels(w)[0].get('.drop-result .refused').text()).toBe('Shako: The saves could not be read')
    expect(said()).toEqual([])
  })

  it('undoes the last move only: the button of the former one does nothing', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    const former = undoButton()!
    await dragTo(tile(w, 'Ring'), stashCell(w, 1, 5, 5))
    expect(said()).toEqual(['Ring moved to Shared stash'])
    moveItem.mockClear()
    former.run()
    await flushPromises()
    expect(moveItem).not.toHaveBeenCalled()
    await clickUndo()
    expect(whereIs('Ring')).toEqual([[AZULA, 'stash', 4, 4]])
    expect(whereIs('Shako')).toEqual([[STASH, 'stash-tab-1', 4, 2]])
  })

  it('goes once another drop is sent, even a refused one; a drop on its own place keeps it', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    await dragTo(tile(w, 'Ring'), azulaCell(w, 'Personal stash', 4, 4))
    expect(said()).toEqual(['Shako moved to Shared stash'])
    previewMove.mockRejectedValue(new ApiError(409, 'NO_ROOM', 'No room'))
    await dragTo(tile(w, 'Ring'), stashCell(w, 1, 5, 5))
    expect(said()).toEqual([])
  })

  it('is no longer offered when the mode shown changes', async () => {
    const w = await open()
    await dragTo(tile(w, 'Shako'), stashCell(w, 1, 4, 2))
    store.status = { ...store.status!, gameMode: { gameKind: 'rotw', hardcore: true } }
    await flushPromises()
    expect(said()).toEqual([])
  })
})
