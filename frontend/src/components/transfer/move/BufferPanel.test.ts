/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  api,
  ApiError,
  type BufferedItem,
  type BufferView,
  type CharacterInfo,
  type DescribedItem,
  type ItemRecord,
  type Status,
  type StashInfo,
} from '../../../api'
import { dialog } from '../../../dialogs'
import { stubIntersectionObserver } from '../../../intersectionObserver.fixture'
import { endItemDrag, itemDrag } from '../../../itemDrag'
import { moveBuffer } from '../../../moveBuffer'
import { store } from '../../../store'
import BufferPanel from './BufferPanel.vue'
import ButtonIcon from '../../common/ButtonIcon.vue'
import EquipmentDoll from '../../common/item-layout/EquipmentDoll.vue'
import { DOLL_COLS, DOLL_ROWS, SLOTS } from '../../../dollSlots'
import ItemGrid from '../../common/item-layout/ItemGrid.vue'
import { itemTypeIcon } from '../../../itemTypeIcons'

/** described item, like `ItemRecord.item` */
const described = (over: Partial<DescribedItem>): DescribedItem => ({
  name: '',
  baseName: '',
  code: '',
  category: 'misc',
  categoryLabel: '',
  quality: 'normal',
  qualityLabel: 'Normal',
  tier: null,
  runeword: false,
  ethereal: false,
  identified: true,
  itemLevel: 1,
  levelReq: null,
  strengthReq: null,
  dexterityReq: null,
  requiredClass: null,
  defense: null,
  durability: null,
  maxDurability: null,
  quantity: null,
  sockets: 0,
  properties: [],
  setBonuses: [],
  socketed: [],
  setKey: null,
  setItemId: null,
  uniqueId: null,
  invWidth: 1,
  invHeight: 1,
  graphic: null,
  equipSlots: [],
  ...over,
})

const CHARM: BufferedItem = {
  reference: '/Eikar.d2s|character|1012-1034|4104371330|e83120aeac99aa76',
  name: 'Ruby Small Charm',
  itemId: '/Eikar#4',
  ownerId: '/Eikar',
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
  item: described({
    name: 'Ruby Small Charm',
    baseName: 'Small Charm',
    code: 'cm1',
    category: 'char',
    categoryLabel: 'Small Charm',
    quality: 'magic',
    qualityLabel: 'Magic',
    graphic: 2,
    properties: ['+5 to Life'],
  }),
}
const GRIP: BufferedItem = {
  reference: 'Archive/Lydia.d2s|character|920-959|2662620430|84aa7b8472e06373',
  name: 'Venom Grip',
  itemId: 'Archive/Lydia#0',
  ownerId: 'Archive/Lydia',
  folder: 'Archive',
  location: 'stash',
  locationLabel: 'Personal stash',
  x: 0,
  y: 4,
  invWidth: 2,
  invHeight: 2,
  equipSlots: [10],
  contentHash: '84aa7b8472e06373',
  duplicateId: false,
  item: described({
    name: 'Venom Grip',
    baseName: 'Demonhide Gloves',
    code: 'xlg',
    category: 'glov',
    categoryLabel: 'Gloves',
    quality: 'unique',
    qualityLabel: 'Unique',
    uniqueId: 291,
    invWidth: 2,
    invHeight: 2,
    equipSlots: [10],
    properties: ['+5% to Maximum Poison Resist'],
  }),
}
const RUNE: BufferedItem = {
  reference: '/Shared.d2i|tab0|300-314|-|0123456789abcdef',
  name: 'Ber Rune',
  itemId: '/Shared.d2i#7',
  ownerId: '/Shared.d2i',
  folder: '',
  location: 'stash-tab-1',
  locationLabel: 'Tab 1',
  x: 3,
  y: 1,
  invWidth: 1,
  invHeight: 1,
  equipSlots: [],
  contentHash: '0123456789abcdef',
  duplicateId: false,
  item: described({ name: 'Ber Rune', baseName: 'Ber Rune', code: 'r30', category: 'rune', categoryLabel: 'Rune' }),
}

const CHARACTERS = [
  { id: '/Eikar', name: 'Eikar', folder: '', archived: false },
  { id: 'Archive/Lydia', name: 'Lydia', folder: 'Archive', archived: true },
] as CharacterInfo[]
const STASHES = [{ id: '/Shared.d2i', name: 'Shared stash' }] as StashInfo[]

const view = (over: Partial<BufferView> = {}): BufferView => ({ entries: [], removed: [], unverified: [], ...over })

let read: ReturnType<typeof vi.spyOn>
let remove: ReturnType<typeof vi.spyOn>
let clear: ReturnType<typeof vi.spyOn>

enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.revision = 0
  dialog.current = null
  moveBuffer.entries = []
  moveBuffer.unverified = []
  moveBuffer.notices = []
  moveBuffer.loadError = null
  read = vi.spyOn(api, 'buffer').mockResolvedValue(view({ entries: [CHARM, GRIP] }))
  remove = vi.spyOn(api, 'removeFromBuffer').mockResolvedValue(view({ entries: [GRIP] }))
  clear = vi.spyOn(api, 'clearBuffer').mockResolvedValue(view())
})

async function open(props = { characters: CHARACTERS, stashes: STASHES }) {
  const w = mount(BufferPanel, { props })
  await flushPromises()
  return w
}

const panel = (w: VueWrapper) => w.get('.buffer-panel')
const entries = (w: VueWrapper) => w.findAll('.buffer-panel .entry')
/** name, owner and place of each item of the buffer, each in its element */
const listed = (w: VueWrapper) =>
  entries(w).map((e) => [e.get('.name').text(), e.get('.owner').text(), e.get('.place').text()])
const clearButton = (w: VueWrapper) => w.find('.buffer-panel button.clear')

describe('buffer panel: reading', () => {
  it('reads the buffer when it opens and shows each item with its owner and its place', async () => {
    const w = await open()
    expect(read).toHaveBeenCalledOnce()
    expect(panel(w).get('.window-title').text()).toBe('Buffer (2)')
    expect(panel(w).get('ul.entries').classes()).toContain('tile-grid')
    expect(listed(w)).toEqual([
      ['Ruby Small Charm', 'Eikar', 'Inventory'],
      ['Venom Grip', 'Lydia (Archive)', 'Personal stash'],
    ])
  })

  it('names a shared stash, and shows the id of an owner not read yet', async () => {
    read.mockResolvedValue(view({ entries: [RUNE, CHARM] }))
    const w = await open({ characters: [], stashes: STASHES })
    expect(listed(w)).toEqual([
      ['Ber Rune', 'Shared stash', 'Tab 1'],
      ['Ruby Small Charm', '/Eikar', 'Inventory'],
    ])
  })

  /** blocks of the panel under its title, in their order */
  const blocks = (w: VueWrapper) => [...panel(w).element.children].slice(1).map((e) => e.classList[0])

  it('says where the items set aside stay, and always invites to drop an item, under its items', async () => {
    const w = await open()
    expect(panel(w).get('.note').text()).toBe(
      'Items set aside. They stay in their save until you drag them onto a grid.',
    )
    expect(panel(w).get('.drop-hint').text()).toBe('Drag an item here to put it in the buffer.')
    // only the items scroll: the invitation and the button stay in view under them
    expect(blocks(w)).toEqual(['note', 'window-body', 'drop-hint', 'clear'])
    expect(panel(w).get('.window-body').find('ul.entries').exists()).toBe(true)
    expect(panel(w).element.lastElementChild).toBe(clearButton(w).element)
    const icon = w.getComponent(ButtonIcon)
    expect(icon.props('name')).toBe('emptyBuffer')
    expect(icon.element.parentElement).toBe(clearButton(w).element)
  })

  it('keeps its note and its invitation when it is empty, without the button that empties it', async () => {
    read.mockResolvedValue(view())
    const w = await open()
    expect(panel(w).get('.window-title').text()).toBe('Buffer (0)')
    expect(blocks(w)).toEqual(['note', 'window-body', 'drop-hint'])
    expect(clearButton(w).exists()).toBe(false)
  })

  it('writes its title, its note and its invitation in French', async () => {
    store.status = { language: 'fr' } as Status
    read.mockResolvedValue(view())
    const w = await open()
    expect(panel(w).get('.window-title').text()).toBe('Tampon (0)')
    expect(panel(w).get('.note').text()).toBe(
      'Objets mis de côté. Ils restent dans leur sauvegarde tant que vous ne les glissez pas sur une grille.',
    )
    expect(panel(w).get('.drop-hint').text()).toBe('Glissez un objet ici pour le mettre dans le tampon.')
  })

  it('reads the buffer again when the saves change', async () => {
    const w = await open()
    read.mockResolvedValue(view({ entries: [GRIP] }))
    store.revision++
    await flushPromises()
    expect(read).toHaveBeenCalledTimes(2)
    expect(listed(w).map(([name]) => name)).toEqual(['Venom Grip'])
  })

  it('says why the buffer cannot be read, then reads it again when the saves change', async () => {
    read.mockRejectedValueOnce(new ApiError(0, 'OFFLINE', 'The backend is not responding'))
    const w = await open()
    const error = panel(w).get('.load-error')
    expect(error.text()).toBe('The backend is not responding')
    expect(error.classes()).toContain('error-text')
    store.revision++
    await flushPromises()
    expect(w.find('.load-error').exists()).toBe(false)
    expect(entries(w)).toHaveLength(2)
  })
})

describe('buffer panel: long buffer', () => {
  const LONG = Array.from({ length: 50 }, (_, n) => ({ ...GRIP, reference: `r${n}`, itemId: `i${n}` }))
  let end: ReturnType<typeof stubIntersectionObserver>
  beforeEach(() => {
    end = stubIntersectionObserver()
    read.mockResolvedValue(view({ entries: LONG }))
  })
  afterEach(() => vi.unstubAllGlobals())
  /** the user comes near the last tile drawn */
  async function goDown() {
    end.seen()
    await flushPromises()
  }

  it('draws its first tiles, then more on the way down; its title counts them all', async () => {
    const w = await open()
    expect(entries(w)).toHaveLength(20)
    expect(panel(w).get('.window-title').text()).toBe('Buffer (50)')
    await goDown()
    expect(entries(w)).toHaveLength(40)
    await goDown()
    expect(entries(w)).toHaveLength(50)
  })

  /** the panel, 40 tiles drawn and scrolled */
  async function openedFarDown() {
    const w = await open()
    await goDown()
    const scrolled = panel(w).get('.window-body').element
    scrolled.scrollTop = 900
    return { w, scrolled }
  }
  const isWhereItWas = (w: VueWrapper, scrolled: Element) => {
    expect(panel(w).get('.window-body').element).toBe(scrolled)
    expect(scrolled.scrollTop).toBe(900)
    expect(entries(w)).toHaveLength(40)
  }

  it('keeps its tiles and its place when the saves change, under the message of an item gone', async () => {
    const { w, scrolled } = await openedFarDown()
    read.mockResolvedValue(view({ entries: LONG.slice(1), removed: [MISSING] }))
    await reread()
    isWhereItWas(w, scrolled)
    expect(notices(w)).toHaveLength(1)
    expect(panel(w).get('.window-title').text()).toBe('Buffer (49)')
  })

  it('keeps its place when a tile is removed, the next one in its room', async () => {
    const { w, scrolled } = await openedFarDown()
    remove.mockResolvedValue(view({ entries: LONG.filter((_, n) => n !== 30) }))
    const next = entries(w)[31].element
    await entries(w)[30].get('button.remove').trigger('click')
    await flushPromises()
    expect(remove).toHaveBeenCalledExactlyOnceWith('r30')
    expect(entries(w)[30].element).toBe(next)
    isWhereItWas(w, scrolled)
  })

  // the list scrolls while an item is held near its edge
  it('draws more tiles during a drag, without letting the item go', async () => {
    const w = await open()
    const held = entries(w)[19]
    await held.trigger('dragstart', { dataTransfer: { setData: vi.fn() } })
    await goDown()
    expect(entries(w)).toHaveLength(40)
    expect(entries(w)[19].element).toBe(held.element)
    expect(itemDrag.item?.id).toBe('i19')
    await held.trigger('dragend')
    expect(itemDrag.item).toBeNull()
  })

  it('drags and marks an item that was not drawn at first', async () => {
    const w = await open()
    await w.setProps({ shownId: 'i30' })
    expect(w.find('.entry.shown').exists()).toBe(false)
    await goDown()
    expect(w.get('.entry.shown').attributes('data-item-id')).toBe('i30')
    await entries(w)[30].trigger('dragstart', { dataTransfer: { setData: vi.fn() } })
    expect(w.emitted('drag')).toEqual([[LONG[30]]])
    await entries(w)[30].trigger('dragend')
  })

  it('empties itself whole, then starts again from its first tiles', async () => {
    const { w } = await openedFarDown()
    await clearButton(w).trigger('click')
    dialog.current!.resolve('')
    await flushPromises()
    expect(clear).toHaveBeenCalledOnce()
    expect(entries(w)).toHaveLength(0)
    await reread()
    expect(entries(w)).toHaveLength(20)
  })
})

const MISSING = { name: 'Shako', reason: 'missing', message: 'The item is no longer in the saves.' } as const
const MODIFIED = { name: 'Ring', reason: 'modified', message: 'The item was modified in its save.' } as const
const UNREADABLE = { reference: GRIP.reference, name: 'Venom Grip', file: 'Archive/Lydia.d2s' }
/** text of each message of the panel */
const notices = (w: VueWrapper) => w.findAll('.buffer-panel .notice .text').map((n) => n.text())
/** reads the buffer again, as after a change of the saves */
async function reread() {
  store.revision++
  await flushPromises()
}

describe('buffer panel: messages of the references removed or not checked', () => {
  it('names each item removed from the buffer by the reading, with the reason of the backend', async () => {
    read.mockResolvedValue(view({ entries: [CHARM], removed: [MISSING, MODIFIED] }))
    const w = await open()
    expect(w.findAll('.buffer-panel .notice.removed .text').map((n) => n.text())).toEqual([
      'Removed from the buffer: Shako. The item is no longer in the saves.',
      'Removed from the buffer: Ring. The item was modified in its save.',
    ])
  })

  it('names each item kept without a check, with the file that cannot be read', async () => {
    read.mockResolvedValue(view({ unverified: [UNREADABLE] }))
    const w = await open()
    expect(w.findAll('.buffer-panel .notice.unverified .text').map((n) => n.text())).toEqual([
      'Not checked: Venom Grip (Archive/Lydia.d2s cannot be read), kept in the buffer.',
    ])
    expect(entries(w)).toHaveLength(0)
    expect(clearButton(w).exists()).toBe(true)
  })

  it('says it in French', async () => {
    store.status = { language: 'fr' } as Status
    read.mockResolvedValue(
      view({
        removed: [{ name: 'Shako', reason: 'missing', message: "L'objet n'est plus dans les sauvegardes." }],
        unverified: [UNREADABLE],
      }),
    )
    const w = await open()
    expect(notices(w)).toEqual([
      "Retiré du tampon : Shako. L'objet n'est plus dans les sauvegardes.",
      'Non vérifié : Venom Grip (Archive/Lydia.d2s ne peut pas être lu), gardé dans le tampon.',
    ])
    expect(panel(w).get('.notice button.close').attributes('title')).toBe('Fermer')
    const removeReference = panel(w).get('.notice.unverified button.remove-reference')
    expect(removeReference.text()).toBe('Retirer du tampon')
    expect(removeReference.getComponent(ButtonIcon).props('name')).toBe('remove')
    expect(removeReference.attributes('title')).toBe(
      'Retire du tampon cet objet non vérifié ; il reste dans sa sauvegarde',
    )
  })

  it('keeps the messages of the former readings, the new ones after them', async () => {
    read.mockResolvedValueOnce(view({ removed: [MISSING] })).mockResolvedValueOnce(view({ removed: [MODIFIED] }))
    const w = await open()
    await reread()
    expect(notices(w)).toEqual([
      'Removed from the buffer: Shako. The item is no longer in the saves.',
      'Removed from the buffer: Ring. The item was modified in its save.',
    ])
  })

  it('does not repeat an open message: same item and same reason, or same unchecked reference', async () => {
    read.mockResolvedValue(view({ removed: [MISSING], unverified: [UNREADABLE] }))
    const w = await open()
    await reread()
    expect(notices(w)).toHaveLength(2)
    read.mockResolvedValue(view({ removed: [{ ...MODIFIED, name: 'Shako' }] }))
    await reread()
    expect(notices(w)).toHaveLength(3)
  })

  it('keeps the messages when the panel is closed then opened again', async () => {
    read.mockResolvedValueOnce(view({ removed: [MISSING] }))
    ;(await open()).unmount()
    const w = await open()
    expect(notices(w)).toEqual(['Removed from the buffer: Shako. The item is no longer in the saves.'])
  })

  it('closes a message by its ✕ button, without asking the backend anything', async () => {
    read.mockResolvedValueOnce(view({ removed: [MISSING, MODIFIED], unverified: [UNREADABLE] }))
    const w = await open()
    const close = panel(w).findAll('.notice button.close')
    expect(close.map((b) => [b.text(), b.attributes('title'), b.classes('ghost')])).toEqual([
      ['✕', 'Close', true],
      ['✕', 'Close', true],
      ['✕', 'Close', true],
    ])
    await close[0].trigger('click')
    await panel(w).findAll('.notice button.close')[1].trigger('click')
    expect(notices(w)).toEqual(['Removed from the buffer: Ring. The item was modified in its save.'])
    expect(remove).not.toHaveBeenCalled()
  })

  it('shows a closed message again when a later reading gives it again', async () => {
    read.mockResolvedValue(view({ unverified: [UNREADABLE] }))
    const w = await open()
    await panel(w).get('.notice button.close').trigger('click')
    expect(notices(w)).toEqual([])
    await reread()
    expect(notices(w)).toHaveLength(1)
  })

  it('removes an unchecked reference from the buffer by a framed button, and closes its message', async () => {
    read.mockResolvedValue(view({ unverified: [UNREADABLE] }))
    remove.mockResolvedValue(view())
    const w = await open()
    const button = panel(w).get('.notice.unverified button.remove-reference')
    expect(button.text()).toBe('Remove from the buffer')
    expect(button.attributes('title')).toBe('Remove this unchecked item from the buffer; it stays in its save')
    expect(button.classes()).not.toContain('ghost')
    await button.trigger('click')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith(GRIP.reference)
    expect(notices(w)).toEqual([])
    expect(clearButton(w).exists()).toBe(false)
  })

  it('shows the messages of the view returned by an action too', async () => {
    remove.mockResolvedValue(view({ entries: [GRIP], removed: [MISSING] }))
    const w = await open()
    await entries(w)[0].get('button.remove').trigger('click')
    await flushPromises()
    expect(notices(w)).toEqual(['Removed from the buffer: Shako. The item is no longer in the saves.'])
  })
})

describe('buffer panel: tiles', () => {
  it('shows each item as a tile: its image, and its name in the colour of its quality', async () => {
    const w = await open()
    const images = entries(w).map((e) => e.get('.type-icon img').attributes('src'))
    expect(images).toEqual(
      [CHARM, GRIP].map((b) => (itemTypeIcon(b.item.code, b.item.category, b.item) as { src: string }).src),
    )
    expect(entries(w).map((e) => e.get('.name').classes())).toEqual([['name', 'q-magic'], ['name', 'q-unique']])
  })

  it('marks with an orange "⧉", in the corner of its image, the item whose game identifier is duplicated, and it alone', async () => {
    read.mockResolvedValue(view({ entries: [CHARM, { ...GRIP, duplicateId: true }] }))
    const w = await open()
    expect(entries(w).map((e) => e.find('.icon-box .duplicate-mark').exists())).toEqual([false, true])
  })

  it('names the item in the present language of the items, the one of its description', async () => {
    read.mockResolvedValue(view({ entries: [{ ...CHARM, item: { ...CHARM.item, name: 'Petit charme de rubis' } }] }))
    const w = await open()
    expect(listed(w)).toEqual([['Petit charme de rubis', 'Eikar', 'Inventory']])
  })

  it('signals the hovering of each tile, with its item', async () => {
    const w = await open()
    await entries(w)[1].trigger('mouseenter')
    await entries(w)[0].trigger('mouseenter')
    expect(w.emitted('hover')).toEqual([[GRIP], [CHARM]])
  })

  it('has no card column, and a click on a tile does not choose it', async () => {
    const w = await open()
    await entries(w)[1].trigger('click')
    expect(w.find('.buffer-panel .card').exists()).toBe(false)
    expect(w.find('.buffer-panel .tooltip').exists()).toBe(false)
    expect(entries(w).filter((e) => e.classes('sel'))).toEqual([])
  })

  it('has no tiles when the buffer is empty', async () => {
    read.mockResolvedValue(view({ unverified: [UNREADABLE] }))
    const w = await open()
    expect(w.find('.buffer-panel .entries').exists()).toBe(false)
  })
})

describe('buffer panel: remove and empty', () => {
  it('removes an item by its ✕ button, with its reference, and shows the buffer returned', async () => {
    const w = await open()
    const button = entries(w)[0].get('button.remove')
    expect(button.text()).toBe('✕')
    expect(button.classes()).toContain('ghost')
    expect(button.attributes('title')).toBe('Remove from the buffer')
    await button.trigger('click')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith(CHARM.reference)
    expect(listed(w).map(([name]) => name)).toEqual(['Venom Grip'])
  })

  it('says why an item could not be removed, by its name', async () => {
    remove.mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'This reference is not in the buffer.'))
    const w = await open()
    await entries(w)[0].get('button.remove').trigger('click')
    await flushPromises()
    const refused = panel(w).get('.refused')
    expect(refused.text()).toBe('Ruby Small Charm: This reference is not in the buffer.')
    expect(refused.classes()).toContain('error-text')
    expect(entries(w)).toHaveLength(2)
  })

  it('empties the buffer by a framed button, after a confirmation', async () => {
    const w = await open()
    const button = clearButton(w)
    expect(button.text()).toBe('Empty the buffer')
    expect(button.attributes('title')).toBe('Remove every item from the buffer; the items stay in their saves')
    expect(button.classes()).not.toContain('ghost')
    await button.trigger('click')
    await flushPromises()
    expect(dialog.current).toMatchObject({
      kind: 'confirm',
      title: 'Empty the buffer?',
      message: 'The items stay in their saves.',
      okLabel: 'Empty',
      danger: false,
    })
    expect(clear).not.toHaveBeenCalled()
    dialog.current!.resolve('')
    await flushPromises()
    expect(clear).toHaveBeenCalledOnce()
    expect(entries(w)).toHaveLength(0)
  })

  it('closes the messages of the unchecked references when it is emptied, not those of the removed items', async () => {
    read.mockResolvedValue(view({ entries: [CHARM], removed: [MISSING], unverified: [UNREADABLE] }))
    const w = await open()
    await clearButton(w).trigger('click')
    await flushPromises()
    dialog.current!.resolve('')
    await flushPromises()
    expect(notices(w)).toEqual(['Removed from the buffer: Shako. The item is no longer in the saves.'])
  })

  it('empties nothing when the confirmation is cancelled', async () => {
    const w = await open()
    await clearButton(w).trigger('click')
    await flushPromises()
    dialog.current!.resolve(null)
    await flushPromises()
    expect(clear).not.toHaveBeenCalled()
    expect(entries(w)).toHaveLength(2)
  })

  it('offers it in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = await open()
    expect(clearButton(w).text()).toBe('Vider le tampon')
    expect(clearButton(w).attributes('title')).toBe(
      'Retire tous les objets du tampon ; ils restent dans leurs sauvegardes',
    )
    expect(entries(w)[0].get('button.remove').attributes('title')).toBe('Retirer du tampon')
    await clearButton(w).trigger('click')
    await flushPromises()
    expect(dialog.current).toMatchObject({
      title: 'Vider le tampon ?',
      message: 'Les objets restent dans leurs sauvegardes.',
      okLabel: 'Vider',
    })
  })

  it('says why the buffer could not be emptied', async () => {
    clear.mockRejectedValue(new ApiError(500, 'IO_ERROR', 'The buffer could not be written.'))
    const w = await open()
    await clearButton(w).trigger('click')
    await flushPromises()
    dialog.current!.resolve('')
    await flushPromises()
    const refused = panel(w).get('.refused')
    expect(refused.text()).toBe('The buffer could not be written.')
    expect(refused.classes()).toContain('error-text')
    expect(entries(w)).toHaveLength(2)
  })

  it('clears the message of an action at the next one', async () => {
    remove.mockRejectedValueOnce(new ApiError(404, 'NOT_FOUND', 'This reference is not in the buffer.'))
    const w = await open()
    await entries(w)[0].get('button.remove').trigger('click')
    await flushPromises()
    expect(panel(w).find('.refused').exists()).toBe(true)
    await entries(w)[0].get('button.remove').trigger('click')
    await flushPromises()
    expect(panel(w).find('.refused').exists()).toBe(false)
  })
})

describe('buffer panel: drag and drop', () => {
  it('lets an item of the buffer be held, with its API id, to be dropped elsewhere', async () => {
    const w = await open()
    const entry = entries(w)[1]
    expect(entry.attributes('draggable')).toBe('true')
    const dataTransfer = new DataTransfer()
    await entry.trigger('dragstart', { dataTransfer })
    expect(dataTransfer.getData('text/plain')).toBe('Archive/Lydia#0')
    expect(dataTransfer.effectAllowed).toBe('move')
    expect(w.emitted('drag')).toEqual([[GRIP]])
  })

  it('accepts a drop on the whole panel, and signals it', async () => {
    const w = await open()
    const over = new Event('dragover', { cancelable: true })
    panel(w).element.dispatchEvent(over)
    expect(over.defaultPrevented).toBe(true)
    await panel(w).trigger('drop')
    expect(w.emitted('drop')).toEqual([[]])
  })
})

describe('buffer panel: footprint of the dragged item', () => {
  afterEach(endItemDrag)

  /** 10 × 4 grid to drop on, with a 1 × 1 item at (3, 1) */
  const target = () =>
    mount(ItemGrid, {
      props: {
        items: [{ id: 'x', x: 3, y: 1, item: { name: 'Objet x', invWidth: 1, invHeight: 1 } } as ItemRecord],
        cols: 10,
        rows: 4,
        movable: true,
      },
    })
  const cell = (grid: VueWrapper, x: number, y: number) => grid.findAll('.drop-cell')[y * 10 + x]
  const footprints = (grid: VueWrapper) =>
    grid.findAll('.footprint').map((f) => [f.attributes('style'), f.classes().includes('bad')])

  it('gives the size of the item of the buffer to its footprint on a grid', async () => {
    const w = await open()
    const grid = target()
    await entries(w)[1].trigger('dragstart', { dataTransfer: new DataTransfer() })
    await cell(grid, 0, 0).trigger('dragenter')
    expect(footprints(grid)).toEqual([['grid-column: 1 / span 2; grid-row: 1 / span 2;', false]])
    await cell(grid, 2, 0).trigger('dragenter')
    expect(footprints(grid)).toEqual([['grid-column: 3 / span 2; grid-row: 1 / span 2;', true]])
  })

  it('clears the footprint when the dragging of the item of the buffer ends', async () => {
    const w = await open()
    const grid = target()
    await entries(w)[0].trigger('dragstart', { dataTransfer: new DataTransfer() })
    await cell(grid, 0, 0).trigger('dragenter')
    expect(footprints(grid)).toEqual([['grid-column: 1 / span 1; grid-row: 1 / span 1;', false]])
    await entries(w)[0].trigger('dragend')
    expect(footprints(grid)).toEqual([])
  })

  it('outlines in red the slot of a doll that refuses the item of the buffer', async () => {
    const w = await open()
    const doll = mount(EquipmentDoll, {
      props: { items: [], slots: SLOTS, cols: DOLL_COLS, rows: DOLL_ROWS, movable: true },
    })
    const slot = (key: string) => doll.findAll('.slot')[SLOTS.findIndex((s) => s.key === key)]
    const outlined = () =>
      doll.findAll('.slot').flatMap((s, i) =>
        s.classes().includes('footprint') ? [[SLOTS[i].key, s.classes().includes('bad')]] : [],
      )
    // the gloves of Lydia only go on the hands (slot 10)
    await entries(w)[1].trigger('dragstart', { dataTransfer: new DataTransfer() })
    await slot('gloves').trigger('dragenter')
    expect(outlined()).toEqual([['gloves', false]])
    await slot('head').trigger('dragenter')
    expect(outlined()).toEqual([['head', true]])
  })
})

describe('buffer panel: outline under a dragged item', () => {
  afterEach(endItemDrag)

  /** grid to drag a 1 × 1 item from */
  const source = () =>
    mount(ItemGrid, {
      props: {
        items: [{ id: 'x', x: 0, y: 0, item: { name: 'Objet x', invWidth: 1, invHeight: 1 } } as ItemRecord],
        cols: 10,
        rows: 4,
        movable: true,
      },
    })
  const outlined = (w: VueWrapper) => panel(w).classes().includes('drop-target')

  it('outlines the panel while a dragged item is over it, without blinking on its tiles', async () => {
    const w = await open()
    const grid = source()
    await grid.get('.tile').trigger('dragstart', { dataTransfer: new DataTransfer() })
    expect(outlined(w)).toBe(false)
    await panel(w).trigger('dragenter')
    expect(outlined(w)).toBe(true)
    // the browser enters the tile before it leaves the panel
    await entries(w)[0].trigger('dragenter')
    await panel(w).trigger('dragleave')
    expect(outlined(w)).toBe(true)
    await entries(w)[0].trigger('dragleave')
    expect(outlined(w)).toBe(false)
  })

  it('clears the outline at the drop on the panel, and at the end of the dragging', async () => {
    const w = await open()
    const grid = source()
    await grid.get('.tile').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await panel(w).trigger('dragenter')
    await panel(w).trigger('drop')
    expect(outlined(w)).toBe(false)
    await grid.get('.tile').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await panel(w).trigger('dragenter')
    await grid.get('.tile').trigger('dragend')
    expect(outlined(w)).toBe(false)
  })

  it('does not outline the panel for an item dragged from the buffer, nor without a dragged item', async () => {
    const w = await open()
    await panel(w).trigger('dragenter')
    expect(outlined(w)).toBe(false)
    await entries(w)[0].trigger('dragstart', { dataTransfer: new DataTransfer() })
    await panel(w).trigger('dragenter')
    expect(outlined(w)).toBe(false)
    await entries(w)[0].trigger('dragend')
    // the next dragging, from a grid, outlines it again
    await source().get('.tile').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await panel(w).trigger('dragenter')
    expect(outlined(w)).toBe(true)
  })

  it('does not offer the drop of a compact item (rune, gem, potion…), which never goes into the buffer', async () => {
    const w = await open()
    const rune = { id: '/Eikar#9', ownerId: '/Eikar', compact: true, x: 0, y: 0, item: { name: 'Ber Rune' } }
    const grid = mount(ItemGrid, { props: { items: [rune as ItemRecord], cols: 10, rows: 4, movable: true } })
    await grid.get('.tile').trigger('dragstart', { dataTransfer: new DataTransfer() })
    await panel(w).trigger('dragenter')
    expect(outlined(w)).toBe(false)
    const over = new Event('dragover', { cancelable: true })
    panel(w).element.dispatchEvent(over)
    expect(over.defaultPrevented).toBe(false)
  })
})
