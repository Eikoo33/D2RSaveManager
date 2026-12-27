import { enableAutoUnmount, flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest'
import { nextTick } from 'vue'
import {
  api,
  ApiError,
  type DescribedItem,
  type ItemPage,
  type ItemRecord,
  type RolledValue,
  type SetInfo,
  type SetMember,
  type SetOwner,
  type Status,
} from '../api'
import { panelOpen } from '../overlayOrders'
import { stubResizeObserver } from '../resizeObserver.fixture'
import { store } from '../store'
import OverlayCard from './OverlayCard.vue'

enableAutoUnmount(afterEach)

const shako = (over: Partial<DescribedItem> = {}) =>
  ({
    name: 'Harlequin Crest',
    baseName: 'Shako',
    code: 'uap',
    category: 'helm',
    categoryLabel: 'Helms',
    quality: 'unique',
    qualityLabel: 'Unique',
    properties: ['+2 to All Skills'],
    setBonuses: [],
    socketed: [],
    levelReq: 62,
    ...over,
  }) as unknown as DescribedItem

const copy = (over: Partial<ItemRecord> = {}): ItemRecord =>
  ({
    id: '1a2b3c4d',
    item: shako(),
    ownerType: 'character',
    ownerId: '/Eikar',
    ownerName: 'Eikar',
    folder: '',
    archived: false,
    location: 'equipped',
    locationLabel: 'Equipped, Head',
    contentHash: 'aa',
    ...over,
  }) as ItemRecord

const inStash = copy({
  id: '2',
  item: shako({ properties: ['Better copy'] }),
  ownerType: 'stash',
  ownerId: 'SharedStash',
  ownerName: 'MuleStash',
  locationLabel: 'Tab 2',
})
const onMule = copy({
  id: '3',
  ownerId: 'Old/MuleHelms',
  ownerName: 'MuleHelms',
  folder: 'Old',
  archived: true,
  locationLabel: 'Inventory',
})

/** answer of the search for one key: its group, or nothing when no copy is left */
const found = (...items: ItemRecord[]) => ({ entries: items.length ? [{ key: 'k', items }] : [] }) as unknown as ItemPage

let items: MockInstance<typeof api.items>

async function open(itemId = 'unique:248', pinned = false) {
  const w = mount(OverlayCard, { props: { itemId, pinned }, attachTo: document.body })
  await flushPromises()
  return w
}
/** the backend answers its status, which the page reads regularly */
async function answerStatus() {
  store.status = { ...store.status! }
  await flushPromises()
}
/** the saves have changed: the views read their data again */
async function reread() {
  store.revision++
  await flushPromises()
}
const texts = (w: VueWrapper, selector: string) => w.findAll(selector).map((e) => e.text())

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en', muleRegex: '^Mule' } as Status
  store.offline = false
  vi.spyOn(api, 'buffer').mockResolvedValue({ entries: [], removed: [], unverified: [] })
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
  items = vi.spyOn(api, 'items').mockResolvedValue(found(copy(), inStash, onMule))
})
afterEach(() => {
  vi.unstubAllGlobals()
  panelOpen.value = null
})

describe('item of the card', () => {
  it('is asked by the key of its group, and described as on the card of the application', async () => {
    const w = await open('runeword:call to arms:weap')
    expect(items.mock.calls).toEqual([[{ key: 'runeword:call to arms:weap' }]])
    expect(w.get('.tooltip .name').text()).toBe('Harlequin Crest')
    expect(w.get('.tooltip').text()).toContain('+2 to All Skills')
  })

  it('is asked by its key alone, encoded: a "#" would cut the address', async () => {
    items.mockRestore()
    const fetched = vi.fn((_url: string) => new Promise(() => {}))
    vi.stubGlobal('fetch', fetched)
    await open('item:/Eikar#4')
    expect(fetched.mock.calls.map(([url]) => url)).toEqual(['/api/items?key=item%3A%2FEikar%234'])
  })

  it.each(['', ' '])('is never asked with the blank key "%s", which would find every item', async (key) => {
    const w = await open(key)
    expect(items).not.toHaveBeenCalled()
    expect(w.get('.overlay-content').text()).toBe('This item is no longer in the saves.')
  })

  it('is described in the language of the items, its copies in the language of the interface', async () => {
    store.status = { language: 'en', itemLanguage: 'fr' } as Status
    const w = await open()
    expect(w.get('.tooltip').text()).toContain('Niveau requis : 62')
    expect(w.get('.copies h3').text()).toBe('3 copies')
  })

  it('is the first copy, whose owner and place are in the head', async () => {
    const w = await open()
    expect(w.get('.tooltip').text()).not.toContain('Better copy')
    expect(texts(w, '.overlay-head .owner, .overlay-head .place')).toEqual(['Eikar', 'Equipped, Head'])
    expect(w.get('section').attributes('aria-label')).toBe('Item card')
  })

  it('waits for the answer under the title of the card', async () => {
    items.mockReturnValue(new Promise(() => {}))
    const w = await open()
    expect(w.get('h2').text()).toBe('Item card')
    expect(w.get('.overlay-content').text()).toBe('Loading…')
  })
})

describe('copies of the item', () => {
  it('gives the owner and the place of each one, with the badge of a mule and the folder of an archive', async () => {
    const w = await open()
    expect(texts(w, '.copies .owner')).toEqual(['Eikar', 'MuleStash', 'MuleHelms'])
    expect(texts(w, '.copies .place')).toEqual(['Equipped, Head', 'Tab 2', 'Inventory'])
    expect(w.findAll('.copies li').map((li) => li.findAll('.badge').map((b) => b.text()))).toEqual([
      [],
      [],
      ['Mule', 'Old'],
    ])
  })

  it('marks the copy described, and none can be clicked', async () => {
    const w = await open()
    expect(w.findAll('.copies li').map((li) => li.attributes('aria-current'))).toEqual(['true', undefined, undefined])
    expect(w.findAll('.copies button, .copies a, .copies [role=link]')).toHaveLength(0)
  })

  it('has no list for a single copy: the head already gives its owner and its place', async () => {
    items.mockResolvedValue(found(onMule))
    const w = await open('item:3')
    expect(w.find('.copies').exists()).toBe(false)
    expect(w.get('.overlay-head').text()).toContain('MuleHelms')
    expect(texts(w, '.overlay-head .badge')).toEqual(['Mule', 'Old'])
  })
})

describe('card of a chosen copy', () => {
  const GONE = 'This item is no longer in the saves.'
  async function openCopy(copyId: string, itemId = 'unique:248') {
    const w = mount(OverlayCard, { props: { itemId, copyId, pinned: false }, attachTo: document.body })
    await flushPromises()
    return w
  }
  const head = (w: VueWrapper) => texts(w, '.overlay-head .owner, .overlay-head .place')
  const marked = (w: VueWrapper) => w.findAll('.copies li').map((li) => li.attributes('aria-current'))

  it('describes this copy, whose owner and place are in the head, and marks it in the list of them all', async () => {
    const w = await openCopy('2')
    expect(items.mock.calls).toEqual([[{ key: 'unique:248' }]])
    expect(w.get('.tooltip').text()).toContain('Better copy')
    expect(head(w)).toEqual(['MuleStash', 'Tab 2'])
    expect(texts(w, '.copies .owner')).toEqual(['Eikar', 'MuleStash', 'MuleHelms'])
    expect(marked(w)).toEqual([undefined, 'true', undefined])
  })

  it('has the buttons of this copy: the buffer and the favourite lists', async () => {
    vi.mocked(api.favourites).mockResolvedValue({
      lists: [{ name: 'Build', entries: [{ copies: [{ id: '2' }] }] }],
    } as unknown as Awaited<ReturnType<typeof api.favourites>>)
    const add = vi.spyOn(api, 'addToBuffer').mockReturnValue(new Promise(() => {}))
    const w = await openCopy('2')
    expect(w.get('.card-actions .favourite').text()).toBe('★ Favourite')
    await w.get('.card-actions .buffer').trigger('click')
    expect(add.mock.calls).toEqual([['2']])
    await w.setProps({ copyId: '3' })
    await flushPromises()
    expect(w.get('.card-actions .favourite').text()).toBe('☆ Favourite')
  })

  it('keeps this copy when the saves give the copies in another order', async () => {
    const w = await openCopy('2')
    items.mockResolvedValue(found(inStash, copy()))
    await reread()
    expect(head(w)).toEqual(['MuleStash', 'Tab 2'])
    expect(marked(w)).toEqual(['true', undefined])
  })

  it('says that the item is gone when this copy alone has left the saves, and shows no other one', async () => {
    const w = await openCopy('2')
    items.mockResolvedValue(found(copy(), onMule))
    await reread()
    expect(w.get('.overlay-content').text()).toBe(GONE)
    expect(w.get('.overlay-head').text()).not.toContain('Eikar')
  })

  it('says that the item is gone when the first answer does not hold this copy', async () => {
    const w = await openCopy('/Eikar#12')
    expect(w.get('.overlay-content').text()).toBe(GONE)
  })

  const numbered = (contentHash: string, over: Partial<ItemRecord> = {}) =>
    copy({ id: '/Eikar#12', contentHash, ownerName: 'Eikar', ...over })

  it('says that the item is gone when the number of this copy names another one, until it is back', async () => {
    items.mockResolvedValue(found(inStash, numbered('aa')))
    const w = await openCopy('/Eikar#12')
    expect(head(w)).toEqual(['Eikar', 'Equipped, Head'])
    items.mockResolvedValue(found(inStash, numbered('bb')))
    await reread()
    expect(w.get('.overlay-content').text()).toBe(GONE)
    items.mockResolvedValue(found(numbered('aa', { locationLabel: 'Inventory' }), inStash))
    await reread()
    expect(head(w)).toEqual(['Eikar', 'Inventory'])
  })

  it('never takes for this copy the item that gets its number after an answer without it', async () => {
    const w = await openCopy('/Eikar#12')
    items.mockResolvedValue(found(copy(), numbered('bb')))
    await reread()
    expect(w.get('.overlay-content').text()).toBe(GONE)
  })

  // eight digits are the identifier that the game gave to a duplicated item, not its number in the file
  it.each(['1a2b3c4d', '/Eikar#1a2b3c4d', '/Eikar#12345678'])('follows the changed copy %s', async (id) => {
    items.mockResolvedValue(found(inStash, copy({ id })))
    // the key of the row holds a number: only the one of the copy counts
    const w = await openCopy(id, 'item:/Eikar#4')
    items.mockResolvedValue(found(inStash, copy({ id, contentHash: 'bb', item: shako({ name: 'Changed' }) })))
    await reread()
    expect(w.get('.tooltip .name').text()).toBe('Changed')
  })

  it('takes another copy of the same item, which it does not compare with the previous one', async () => {
    items.mockResolvedValue(found(numbered('aa'), numbered('bb', { id: '/Eikar#13', locationLabel: 'Inventory' })))
    const w = await openCopy('/Eikar#12')
    await w.setProps({ copyId: '/Eikar#13' })
    expect(w.find('.tooltip').exists()).toBe(false)
    await flushPromises()
    expect(head(w)).toEqual(['Eikar', 'Inventory'])
    await w.setProps({ copyId: undefined })
    await flushPromises()
    expect(head(w)).toEqual(['Eikar', 'Equipped, Head'])
  })
})

describe('tabs of the card', () => {
  it.each([
    ['with several copies', [copy(), onMule]],
    ['with a single copy', [copy()]],
  ])('are not drawn for an item that has a single one, %s', async (_, held) => {
    items.mockResolvedValue(found(...held))
    const w = await open()
    expect(w.findAll('[role=tablist], [role=tab]')).toHaveLength(0)
  })
})

describe('pieces of the set of the item', () => {
  const setItem = (over: Partial<ItemRecord> = {}) =>
    copy({
      item: shako({ name: "Cathan's Sigil", quality: 'set', setKey: '3', setItemId: 10 }),
      locationLabel: 'Inventory',
      ...over,
    })
  const owner = (itemId: string, ownerName: string, over: Partial<SetOwner> = {}) =>
    ({
      itemId,
      ownerType: 'character',
      ownerId: `/${ownerName}`,
      ownerName,
      folder: '',
      archived: false,
      locationLabel: 'Inventory',
      ...over,
    }) as SetOwner
  const piece = (id: number, name: string, ...owners: SetOwner[]) =>
    ({ id, name, baseName: 'Ring', owners }) as SetMember
  const CATHAN: SetInfo = {
    key: '3',
    name: "Cathan's Traps",
    members: [
      piece(
        10,
        "Cathan's Sigil",
        owner('1a2b3c4d', 'Eikar'),
        owner('2', 'Ilda'),
        owner('3', 'MuleSet', { archived: true, folder: 'Mules' }),
      ),
      piece(11, "Cathan's Seal"),
    ],
  }
  let set: MockInstance<typeof api.set>
  const labels = (w: VueWrapper) => w.findAll('[role=tab]').map((b) => [b.text(), b.attributes('aria-selected')])

  /** opens the card on the tab of the set, once its click has been drawn */
  async function openSet() {
    const w = await open('set:10')
    await w.findAll('[role=tab]')[1].trigger('click')
    return w
  }

  beforeEach(() => {
    items.mockResolvedValue(found(setItem(), setItem({ id: '2', ownerName: 'Ilda' })))
    set = vi.spyOn(api, 'set').mockResolvedValue(CATHAN)
  })

  it('have the second tab, after the copies, which are open first', async () => {
    const w = await open('set:10')
    expect(labels(w)).toEqual([
      ['Copies', 'true'],
      ['Set', 'false'],
    ])
    expect(w.findAll('.copies li')).toHaveLength(2)
  })

  it('take the place of the copies: each one with its owners, or not owned', async () => {
    const w = await openSet()
    expect(set.mock.calls).toEqual([['3']])
    expect(w.find('.copies').exists()).toBe(false)
    expect(w.get('.set h3').text()).toBe("Cathan's Traps 1 of 2 owned")
    expect(w.findAll('.set .piece-name').map((name) => name.text())).toEqual(["Cathan's Sigil", "Cathan's Seal"])
    expect(w.findAll('.set .piece').map((p) => p.findAll('.owners li, .none').map((o) => o.text()))).toEqual([
      ['Eikar · Inventory', 'Ilda · Inventory', 'MuleSet · InventoryMuleMules'],
      ['Not owned'],
    ])
  })

  it('have no bar for a single copy: they are shown at once under the buttons', async () => {
    items.mockResolvedValue(found(setItem()))
    const w = await open('set:10')
    expect(w.find('[role=tab]').exists()).toBe(false)
    expect(w.findAll('.set .piece')).toHaveLength(2)
  })

  it('mark the piece and the copy described', async () => {
    const w = await openSet()
    expect(w.findAll('.set .piece').map((p) => p.attributes('aria-current'))).toEqual(['true', undefined])
    expect(w.findAll('.set .self').map((o) => o.text())).toEqual(['Eikar · Inventory'])
  })

  it('waits for its answer in the tab, whose place is kept', async () => {
    set.mockReturnValue(new Promise(() => {}))
    const w = await openSet()
    expect(w.get('.set').text()).toBe('Loading…')
  })

  it('give the reason in their place when they cannot be read, then come at the next status', async () => {
    set.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    const w = await openSet()
    expect(w.get('.set').text()).toBe('Backend unreachable')
    expect(w.get('.set .error-text').text()).toBe('Backend unreachable')
    expect(store.toasts).toEqual([])
    set.mockResolvedValue(CATHAN)
    await answerStatus()
    expect(w.find('.set .error-text').exists()).toBe(false)
    expect(w.findAll('.set .piece')).toHaveLength(2)
    await answerStatus()
    expect(set).toHaveBeenCalledTimes(2)
  })

  it('have owners that open nothing, unlike the links of the application', async () => {
    store.navigate = null
    const w = await openSet()
    expect(w.findAll('.set button, .set a, .set [role=link]')).toHaveLength(0)
    await w.get('.set .owner').trigger('click')
    expect(store.navigate).toBeNull()
  })

  it('stay open for another item of a set, and give way to the copies for an item outside a set', async () => {
    const w = await openSet()
    await w.setProps({ itemId: 'set:11' })
    await flushPromises()
    expect(w.find('.set').exists()).toBe(true)
    items.mockResolvedValue(found(copy(), onMule))
    await w.setProps({ itemId: 'unique:248' })
    await flushPromises()
    expect(w.find('[role=tab]').exists()).toBe(false)
    expect(w.findAll('.copies li')).toHaveLength(2)
  })

  it('stay in view while the saves are read again, asked once more', async () => {
    const w = await openSet()
    set.mockResolvedValue({ ...CATHAN, members: CATHAN.members.slice(1) })
    store.revision++
    await nextTick()
    expect(w.findAll('.set .piece')).toHaveLength(2)
    await flushPromises()
    expect(w.get('.set h3').text()).toBe("Cathan's Traps 0 of 1 owned")
    expect(set).toHaveBeenCalledTimes(2)
  })

  it('stay in view while the panel is folded, and their tabs keep their place without being drawn', async () => {
    const w = await openSet()
    panelOpen.value = false
    await flushPromises()
    expect(w.get('.overlay-surface').classes()).toContain('bare')
    expect(w.findAll('[role=tab]')).toHaveLength(2)
    expect(w.findAll('.set .piece')).toHaveLength(2)
  })

  it('are the panel of their tab, like the copies; without a bar, there is no panel', async () => {
    const w = await open('set:10')
    expect(w.get('.copies').attributes('role')).toBe('tabpanel')
    await w.findAll('[role=tab]')[1].trigger('click')
    expect(w.get('.set').attributes('role')).toBe('tabpanel')
    items.mockResolvedValue(found(setItem()))
    await reread()
    expect(w.get('.set').attributes('role')).toBeUndefined()
  })

  it('stay in view with the reason when they cannot be read again', async () => {
    const w = await openSet()
    set.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable'))
    await reread()
    expect(w.get('.set .error-text').text()).toBe('Backend unreachable')
    expect(w.findAll('.set .piece')).toHaveLength(2)
  })
})

describe('rolls of the item', () => {
  const rolls: RolledValue[] = [
    { place: 'properties', line: 0, value: 2, min: 1, max: 3, inRange: true },
    { place: 'sockets', value: 1, min: 1, max: 2, inRange: true },
  ]
  const tabs = (w: VueWrapper) => w.findAll('[role=tab]').map((tab) => tab.text())

  it('have their tab between the copies and the set', async () => {
    vi.spyOn(api, 'set').mockReturnValue(new Promise(() => {}))
    items.mockResolvedValue(found(copy({ item: shako({ rolls, setKey: '3' }) }), inStash))
    const w = await open()
    expect(tabs(w)).toEqual(['Copies', 'Rolls', 'Set'])
    await w.findAll('[role=tab]')[1].trigger('click')
    expect(w.get('.card-part').attributes('role')).toBe('tabpanel')
    expect(w.get('.card-part h3').text()).toBe('2 rolls')
    expect(texts(w, '.card-part .text')).toEqual(['+2 to All Skills', 'Sockets'])
  })
})

describe('buttons of the card', () => {
  it('are between the description and the copies, for the copy described', async () => {
    const add = vi.spyOn(api, 'addToBuffer').mockReturnValue(new Promise(() => {}))
    const w = await open()
    const [description, buttons, copies] = w.findAll('.overlay-content > :is(.text, .card-actions, .copies)')
    expect([description.find('.tooltip').exists(), copies.classes('copies')]).toEqual([true, true])
    expect(buttons.findAll('button').map((b) => b.text())).toEqual(['Put in the buffer', '☆ Favourite'])
    await buttons.get('button').trigger('click')
    expect(add.mock.calls).toEqual([['1a2b3c4d']])
  })

  it('forget the refusal of a copy when the card describes another one', async () => {
    vi.spyOn(api, 'addToBuffer').mockRejectedValue(new ApiError(409, 'ITEM_CHANGED', 'The save has changed.'))
    const w = await open()
    await w.get('.card-actions button').trigger('click')
    await flushPromises()
    expect(w.get('.card-actions .error-text').text()).toBe('Harlequin Crest: The save has changed.')
    items.mockResolvedValue(found(inStash, onMule))
    await w.setProps({ itemId: 'unique:249' })
    await flushPromises()
    expect(w.find('.card-actions .error-text').exists()).toBe(false)
  })

  it('close the menu of the lists when a save makes the card describe another copy', async () => {
    Element.prototype.scrollIntoView = vi.fn()
    vi.mocked(api.favourites).mockResolvedValue({ lists: [{ name: 'Build', entries: [] }] })
    const w = await open()
    await w.get('.card-actions .favourite').trigger('click')
    await reread()
    expect(w.find('.menu').exists()).toBe(true)
    items.mockResolvedValue(found(inStash, onMule))
    await reread()
    expect(w.find('.menu').exists()).toBe(false)
  })

  it('leave the card with an item that is gone', async () => {
    const w = await open()
    items.mockResolvedValue(found())
    await reread()
    expect(w.find('.card-actions').exists()).toBe(false)
  })
})

describe('content of the card read again', () => {
  it('shows the new item when the key changes, and forgets the late answer of the previous one', async () => {
    let answerLate!: (page: ItemPage) => void
    items.mockReturnValueOnce(new Promise((resolve) => (answerLate = resolve)))
    const w = await open('item:slow')
    items.mockResolvedValue(found(copy({ item: shako({ name: 'Lore' }) })))
    await w.setProps({ itemId: 'item:fast' })
    await flushPromises()
    answerLate(found(copy()))
    await flushPromises()
    expect(w.get('.tooltip .name').text()).toBe('Lore')
  })

  it('forgets the late failure of the previous key', async () => {
    let failLate!: (e: Error) => void
    items.mockReturnValueOnce(new Promise((_, reject) => (failLate = reject)))
    const w = await open('item:slow')
    await w.setProps({ itemId: 'item:fast' })
    await flushPromises()
    failLate(new ApiError(0, 'OFFLINE', 'stopped'))
    await flushPromises()
    expect(w.find('.error-text').exists()).toBe(false)
  })

  it('leaves the previous item as soon as the key changes', async () => {
    const w = await open()
    items.mockReturnValue(new Promise(() => {}))
    await w.setProps({ itemId: 'item:9' })
    expect(w.find('.tooltip').exists()).toBe(false)
  })

  it('follows the saves, and keeps the item shown while it reads them', async () => {
    const w = await open()
    let answer!: (page: ItemPage) => void
    items.mockReturnValue(new Promise((resolve) => (answer = resolve)))
    await reread()
    expect(texts(w, '.copies .owner')).toEqual(['Eikar', 'MuleStash', 'MuleHelms'])
    answer(found(inStash, onMule))
    await flushPromises()
    expect(texts(w, '.copies .owner')).toEqual(['MuleStash', 'MuleHelms'])
  })

  it('says that the item is gone when no copy is left', async () => {
    const w = await open()
    items.mockResolvedValue(found())
    await reread()
    expect(w.find('.tooltip').exists()).toBe(false)
    expect(w.get('.overlay-content').text()).toBe('This item is no longer in the saves.')
    expect(w.get('h2').text()).toBe('Item card')
  })
})

describe('key that the next save can give to another item', () => {
  it('says that the item is gone when the key names another content, until the item is back', async () => {
    items.mockResolvedValue(found(copy({ id: '/Eikar#4' })))
    const w = await open('item:/Eikar#4')
    items.mockResolvedValue(found(copy({ id: '/Eikar#4', contentHash: 'bb' })))
    await reread()
    expect(w.get('.overlay-content').text()).toBe('This item is no longer in the saves.')
    await reread()
    expect(w.find('.tooltip').exists()).toBe(false)
    items.mockResolvedValue(found(copy({ id: '/Eikar#4' })))
    await reread()
    expect(w.find('.tooltip').exists()).toBe(true)
  })

  const stack = (code: string, quantity: number | null, over: Partial<ItemRecord> = {}) =>
    copy({
      item: shako({ name: `Rune ${code}`, code, category: 'rune', quality: 'normal', quantity }),
      compact: true,
      contentHash: `${code}-${quantity}`,
      ...over,
    })

  it('follows a stack whose quantity changes', async () => {
    items.mockResolvedValue(found(stack('r30', 4)))
    const w = await open('item:/SharedStash#4')
    items.mockResolvedValue(found(stack('r30', 3, { locationLabel: 'Materials' })))
    await reread()
    expect(w.find('.tooltip').exists()).toBe(true)
    expect(w.get('.overlay-head .place').text()).toBe('Materials')
  })

  it.each([
    ['the stack of another item', stack('r30', 4), stack('r31', 4)],
    ['another item that is no stack', stack('ear', null), stack('ear', null, { contentHash: 'other' })],
    [
      'another duplicate of the same base with a quantity',
      stack('jav', 40, { compact: false }),
      stack('jav', 60, { compact: false }),
    ],
  ])('says that the item is gone when the key names %s', async (_, before, after) => {
    items.mockResolvedValue(found(before))
    const w = await open('item:/Eikar#4')
    items.mockResolvedValue(found(after))
    await reread()
    expect(w.get('.overlay-content').text()).toBe('This item is no longer in the saves.')
  })

  it('compares nothing with the item of the previous key', async () => {
    const w = await open('item:/Eikar#4')
    items.mockResolvedValue(found(copy({ contentHash: 'bb' })))
    await w.setProps({ itemId: 'item:/Eikar#5' })
    await flushPromises()
    expect(w.find('.tooltip').exists()).toBe(true)
  })

  // eight digits are the identifier that the game gave to a duplicated item, not its number in the file
  it.each([
    'item:1a2b3c4d',
    'item:/Eikar#1a2b3c4d',
    'item:/Eikar#12345678',
    'unique:248',
  ])('follows a changed item under the lasting key %s', async (key) => {
    const w = await open(key)
    items.mockResolvedValue(found(copy({ contentHash: 'bb', item: shako({ name: 'Changed' }) })))
    await reread()
    expect(w.get('.tooltip .name').text()).toBe('Changed')
  })
})

describe('backend that does not answer', () => {
  beforeEach(() => void items.mockRejectedValue(new ApiError(0, 'OFFLINE', 'Backend unreachable')))

  it('gives the reason in place of the item', async () => {
    const w = await open()
    expect(w.get('.overlay-content .error-text').text()).toBe('Backend unreachable')
    expect(w.get('h2').text()).toBe('Item card')
  })

  it('gives the reason in place of the item already shown, whose owner leaves the head', async () => {
    items.mockResolvedValueOnce(found(copy()))
    const w = await open()
    expect(w.find('.tooltip').exists()).toBe(true)
    await reread()
    expect(w.get('.overlay-content').text()).toBe('Backend unreachable')
    expect(w.get('.overlay-head').text()).not.toContain('Eikar')
  })

  it('leaves the reason as soon as the key changes', async () => {
    const w = await open()
    items.mockReturnValue(new Promise(() => {}))
    await w.setProps({ itemId: 'item:9' })
    expect(w.get('.overlay-content').text()).toBe('Loading…')
  })

  it('does not read an item already shown again at each status', async () => {
    items.mockResolvedValue(found(copy()))
    await open()
    await answerStatus()
    expect(items).toHaveBeenCalledTimes(1)
  })

  // the backend can stop and start again between two readings of the status: nothing then tells that it was away
  it.each([
    ['is back, even when no status told that it was away', new ApiError(0, 'OFFLINE', 'Backend unreachable')],
    ['has refused the reading', new ApiError(500, 'INTERNAL_ERROR', 'Unexpected error')],
  ])('reads the item again at the next status when it %s', async (_, reason) => {
    items.mockRejectedValue(reason)
    const w = await open()
    expect(w.get('.overlay-content').text()).toBe(reason.message)
    items.mockResolvedValue(found(copy()))
    await answerStatus()
    expect(items).toHaveBeenCalledTimes(2)
    expect(w.find('.error-text').exists()).toBe(false)
    expect(w.find('.tooltip').exists()).toBe(true)
  })
})

describe('pin and closing of the card', () => {
  const pin = (w: VueWrapper) => w.get('.overlay-head .pin')

  it.each([
    [false, 'en', 'Pin this card'],
    [true, 'en', 'Unpin this card'],
    [false, 'fr', 'Épingler cette fiche'],
    [true, 'fr', 'Détacher cette fiche'],
  ])('has a pin pressed or not: %s, in the language of the interface: %s', async (pinned, language, label) => {
    store.status = { language, itemLanguage: language === 'en' ? 'fr' : 'en' } as Status
    const w = await open('unique:248', pinned)
    expect(pin(w).attributes()).toMatchObject({ 'aria-pressed': String(pinned), title: label, 'aria-label': label })
  })

  it.each([
    [false, '.pin', 'pinCard'],
    [true, '.pin', 'unpinCard'],
    [false, '.close', 'closeCard'],
    [true, '.close', 'closeCard'],
  ])('asks its window and changes nothing itself: pinned %s, %s', async (pinned, button, type) => {
    const postMessage = vi.fn()
    vi.stubGlobal('ipc', { postMessage })
    const w = await open('unique:248', pinned)
    const before = w.html()
    await w.get(`.overlay-head ${button}`).trigger('click')
    expect(postMessage.mock.calls).toEqual([[`{"type":"${type}"}`]])
    expect(w.html()).toBe(before)
  })

  it('keeps its buttons and its copies once pinned', async () => {
    const w = await open('unique:248', true)
    expect(w.find('.card-actions .buffer').exists()).toBe(true)
    expect(w.find('.card-actions .favourite').exists()).toBe(true)
    expect(w.findAll('.copies li')).toHaveLength(3)
  })

  it('keeps its head buttons without an item to describe', async () => {
    items.mockResolvedValue(found())
    const w = await open('unique:248', true)
    const labels = w.findAll('.overlay-head button').map((b) => b.attributes('aria-label'))
    expect(labels).toEqual(['Unpin this card', 'Close'])
  })
})

// the clicks then go through the card, to the game: a button would do nothing
describe('card while the panel is folded', () => {
  /** the marks of a card that nothing reaches: its buttons are not drawn, its head is no grip */
  const isBare = (w: VueWrapper) => {
    const [surface, head] = [w.get('.overlay-surface'), w.get('.overlay-head')]
    return [surface.classes('bare'), !head.classes('grip')]
  }

  it('has its buttons and its grip until the window says that the panel is folded, then when it opens again', async () => {
    const w = await open('unique:248', true)
    expect(isBare(w)).toEqual([false, false])
    panelOpen.value = false
    await flushPromises()
    expect(isBare(w)).toEqual([true, true])
    panelOpen.value = true
    await flushPromises()
    expect(isBare(w)).toEqual([false, false])
  })

  it('keeps its item, its copies and the message of a refusal', async () => {
    vi.spyOn(api, 'addToBuffer').mockRejectedValue(new ApiError(409, 'ITEM_CHANGED', 'The save has changed.'))
    const w = await open('unique:248', true)
    await w.get('.card-actions .buffer').trigger('click')
    panelOpen.value = false
    await flushPromises()
    expect(w.get('.tooltip .name').text()).toBe('Harlequin Crest')
    expect(w.findAll('.copies li')).toHaveLength(3)
    expect(w.get('.card-actions .error-text').text()).toBe('Harlequin Crest: The save has changed.')
  })

  it('has no menu of the lists any more, not even when the panel opens again', async () => {
    Element.prototype.scrollIntoView = vi.fn()
    vi.mocked(api.favourites).mockResolvedValue({ lists: [{ name: 'Build', entries: [] }] })
    const w = await open('unique:248', true)
    await w.get('.card-actions .favourite').trigger('click')
    await flushPromises()
    expect(w.find('.menu').exists()).toBe(true)
    panelOpen.value = false
    await flushPromises()
    expect(w.find('.menu').exists()).toBe(false)
    panelOpen.value = true
    await flushPromises()
    expect(w.find('.menu').exists()).toBe(false)
  })
})

describe('window of the card', () => {
  it('receives the height of the card', async () => {
    const postMessage = vi.fn()
    vi.stubGlobal('ipc', { postMessage })
    const { resized } = stubResizeObserver()
    const w = await open()
    const surface = w.get('.overlay-surface').element
    vi.spyOn(surface, 'getBoundingClientRect').mockReturnValue({ height: 520 } as DOMRect)
    resized(surface)
    expect(postMessage.mock.calls).toEqual([['{"type":"contentHeight","height":520}']])
  })

  // once the window is too low, the card keeps its size whatever its content does
  it.each([
    ['its description', '.text > .tooltip'],
    ['its buttons, with their menu and their messages', '.card-actions'],
    ['its copies', '.copies .scroll > ul'],
    ['its rolls', '.rolls'],
    ['the pieces of its set', '.set .scroll > ul'],
  ])('receives the height of the card again when the size of %s changes', async (_, content) => {
    const postMessage = vi.fn()
    vi.stubGlobal('ipc', { postMessage })
    const { resized } = stubResizeObserver()
    items.mockResolvedValue(found(copy({ item: shako({ setKey: '3', rolls: [] }) }), inStash))
    vi.spyOn(api, 'set').mockResolvedValue({ key: '3', name: "Cathan's Traps", members: [] })
    const w = await open()
    const tab = ['.rolls', '.set .scroll > ul'].indexOf(content)
    if (tab >= 0) await w.findAll('[role=tab]')[tab + 1].trigger('click')
    vi.spyOn(w.get('.overlay-surface').element, 'getBoundingClientRect').mockReturnValue({ height: 610 } as DOMRect)
    resized(w.get(content).element)
    expect(postMessage.mock.calls).toEqual([['{"type":"contentHeight","height":610}']])
  })
})
