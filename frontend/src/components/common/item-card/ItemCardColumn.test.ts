/** @module-tag component */
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { h, ref } from 'vue'
import {
  api,
  type DescribedItem,
  type FavouriteList,
  type ItemRecord,
  type RolledValue,
  type SetInfo,
  type Status,
} from '../../../api'
import { lastCardTab } from '../../../cardTabs'
import { favourites } from '../../../favourites'
import { store } from '../../../store'
import FolderBadge from '../owner/FolderBadge.vue'
import OwnerPortrait from '../owner/OwnerPortrait.vue'
import ItemCardColumn from './ItemCardColumn.vue'

const described = (over: Partial<DescribedItem> = {}) =>
  ({
    name: 'Harlequin Crest',
    baseName: 'Shako',
    code: 'uap',
    category: 'helm',
    categoryLabel: 'Helm',
    quality: 'unique',
    qualityLabel: 'Unique',
    properties: [],
    setBonuses: [],
    socketed: [],
    identified: true,
    defense: null,
    quantity: null,
    strengthReq: 50,
    invWidth: 2,
    invHeight: 2,
    uniqueId: null,
    ...over,
  }) as DescribedItem

const record = (over: Partial<ItemRecord> = {}) =>
  ({
    id: 'i1',
    ownerType: 'character',
    ownerId: 'Lydia',
    ownerName: 'Lydia',
    ownerClass: 'Sorceress',
    ownerClassId: 1,
    locationLabel: 'Personal stash',
    archived: false,
    folder: '',
    ...over,
  }) as ItemRecord

type Props = Partial<InstanceType<typeof ItemCardColumn>['$props']>
const column = (props: Props = {}) =>
  mount(ItemCardColumn, { props: { item: described(), itemId: 'i1', ...props } })
type Column = ReturnType<typeof column>

/** blocks drawn in the column, top to bottom, by the class that names what they hold */
const blocks = (w: Column) =>
  w.findAll('.card-column > .card-block:not([hidden])').map((b) => b.classes().filter((c) => c !== 'card-block'))
/** lines of the top band */
const band = (w: Column) => w.findAll('.where .lines > div').map((d) => d.text())

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  store.navigate = null
  lastCardTab.value = undefined
  favourites.lists = [{ name: 'Build', entries: [{ id: 'g', copies: [{ id: 'i1' }] }] }] as unknown as FavouriteList[]
  for (const name of ['set', 'unique', 'runeword'] as const) {
    vi.spyOn(api, name).mockReturnValue(new Promise<never>(() => {}))
  }
})

describe('card of an item, a column of blocks', () => {
  it('shows the description, then the favourite lists, then the copies of the item', () => {
    const w = column({ item: described({ uniqueId: 248 }) })
    expect(blocks(w)).toEqual([['description'], ['item-favourite-lists'], ['copies-panel', 'unique-panel']])
    expect(w.get('.description .name').text()).toBe('Harlequin Crest')
    expect(api.unique).toHaveBeenCalledWith(248)
  })

  it('shows the pieces of a set in the last block', () => {
    expect(blocks(column({ item: described({ setKey: '3' }) }))[2]).toEqual(['set-panel'])
  })

  it('shows the copies of a runeword in the last block, with a header like the one of a unique', () => {
    expect(blocks(column({ item: described({ runeword: true }) }))[2]).toEqual(['copies-panel', 'runeword-panel'])
  })

  it('keeps the rolls without the copies, but not once folded', async () => {
    const rolls: RolledValue[] = [{ place: 'sockets', value: 1, min: 1, max: 2, inRange: true }]
    const w = column({ item: described({ rolls }), copies: false, readOnly: true })
    expect(blocks(w)).toEqual([['description'], ['rolls-panel']])
    await w.setProps({ folded: true })
    expect(blocks(w)).toEqual([['description']])
  })

  it('has no last block for an item without copies to list', () => {
    expect(blocks(column())).toEqual([['description'], ['item-favourite-lists']])
  })

  it('leaves the copies out, and does not ask for them, when its page does not want them', () => {
    const w = column({ item: described({ uniqueId: 248 }), copies: false })
    expect(blocks(w)).toEqual([['description'], ['item-favourite-lists']])
    expect(api.unique).not.toHaveBeenCalled()
  })

  it('gives the favourite lists the item to look for: its id, and the item to name and to draw', async () => {
    store.openFavourites = null
    const item = described({ uniqueId: 248 })
    await column({ item }).get('.item-favourite-lists button').trigger('click')
    expect(store.openFavourites).toEqual({ item: { id: 'i1', item }, list: 'Build' })
  })

  it('leaves the favourite lists out on a read-only sheet, whose copies open nothing', () => {
    const w = column({ item: described({ uniqueId: 248 }), readOnly: true })
    expect(blocks(w)).toEqual([['description'], ['copies-panel', 'unique-panel']])
    expect(w.getComponent({ name: 'UniquePanel' }).props('readOnly')).toBe(true)
  })

  it.each([
    ['docked', {}],
    ['floating', { floating: true }],
  ])('leaves no trace of the favourite lists for an item in no list, when it is %s', (_, props) => {
    favourites.lists = []
    const w = column({ item: described({ uniqueId: 248 }), ...props })
    expect(blocks(w)).toEqual([['description'], ['copies-panel', 'unique-panel']])
    expect(w.get('.card-column').element.children).toHaveLength(2)
  })

  it('marks the requirements that the wearer does not meet', () => {
    const w = column({ wearer: { level: 1, strength: 10, dexterity: 10 } })
    expect(w.get('.line.unmet').text()).toBe('Required Strength: 50')
  })
})

describe('tabs of the card of an item', () => {
  const rolls: RolledValue[] = [{ place: 'sockets', value: 1, min: 1, max: 2, inRange: true }]
  const tabs = (w: Column) => w.findAll('[role=tab]').map((b) => [b.text(), b.attributes('aria-selected')])
  const click = (w: Column, i: number) => w.findAll('[role=tab]')[i].trigger('click')
  /** what the open tab shows: its block, the last one */
  const open = (w: Column) => blocks(w).at(-1)![0]
  /** the set of the piece 10, with these owners */
  const setOwnedBy = (...owners: string[]) =>
    vi.mocked(api.set).mockResolvedValue({
      key: '3',
      name: "Cathan's Traps",
      members: [
        {
          id: 10,
          name: "Cathan's Sigil",
          owners: owners.map((n) => ({ itemId: n, ownerName: n, ownerType: 'character' })),
        },
        { id: 11, name: "Cathan's Seal", owners: ['x', 'y', 'z'].map((n) => ({ itemId: n, ownerName: n })) },
      ],
    } as unknown as SetInfo)
  const piece = (over: Partial<DescribedItem> = {}) =>
    described({ name: "Cathan's Sigil", quality: 'set', setKey: '3', setItemId: 10, ...over })

  it('separate the copies from the rolls, the copies first, under the favourite lists', async () => {
    const w = column({ item: described({ uniqueId: 248, rolls }) })
    expect(tabs(w)).toEqual([
      ['Copies', 'true'],
      ['Rolls', 'false'],
    ])
    expect(blocks(w)).toEqual([
      ['description'],
      ['item-favourite-lists'],
      ['card-tabs'],
      ['copies-panel', 'unique-panel'],
    ])
    await click(w, 1)
    expect(tabs(w).map(([, selected]) => selected)).toEqual(['false', 'true'])
    expect(blocks(w).slice(2)).toEqual([['card-tabs'], ['rolls-panel']])
    expect(w.get('.rolls-panel .card-band').findAll('h4, .faint').map((e) => e.text())).toEqual(['Rolls', '11 roll'])
    expect(w.findAll('.rolls-panel > .rolls > li')).toHaveLength(1)
    expect(api.unique).toHaveBeenCalledOnce()
  })

  it('show the rolls of a runeword beside its copies, with the figures of the backend', async () => {
    // the line can hold more than the roll: here, the sockets give the same property
    const line: RolledValue = { place: 'properties', line: 0, value: 35, min: 25, max: 40, inRange: true }
    const w = column({ item: described({ runeword: true, properties: ['+45% Attack Speed'], rolls: [line] }) })
    await flushPromises()
    expect(w.findAll('[role=tab]').map((tab) => tab.text())).toEqual(['Copies', 'Rolls'])
    await w.findAll('[role=tab]')[1].trigger('click')
    expect(w.get('.rolls-panel li').text()).toMatch(/^\+45% Attack Speed.*35.*25–40$/)
  })

  it('are three for a piece of a set that has several copies: its copies, its rolls, its set', async () => {
    setOwnedBy('Eikar', 'Ilda')
    const w = column({ item: piece({ rolls }), itemId: 'Ilda' })
    await flushPromises()
    expect(tabs(w).map(([name]) => name)).toEqual(['Copies', 'Rolls', 'Set'])
    expect(open(w)).toBe('copies-panel')
    expect(w.get('.copies-panel .card-band').text()).toBe('Copies22 copies')
    expect(w.findAll('.copies-panel li').map((li) => li.text())).toEqual(['Eikar', 'Ilda'])
    expect(w.get('.copies-panel li.self').text()).toBe('Ilda')
    await click(w, 2)
    expect(open(w)).toBe('set-panel')
    expect(api.set).toHaveBeenCalledOnce()
  })

  it('leave out the copies of a piece of a set that has a single one: its band tells where it is', async () => {
    setOwnedBy('Eikar')
    const w = column({ item: piece({ rolls }) })
    await flushPromises()
    expect(tabs(w).map(([name]) => name)).toEqual(['Rolls', 'Set'])
    expect(open(w)).toBe('rolls-panel')
  })

  it('have no bar for a single part, shown at once', () => {
    const w = column({ item: described({ uniqueId: 248 }) })
    expect(w.find('[role=tablist]').exists()).toBe(false)
    expect(open(w)).toBe('copies-panel')
    expect(w.get('.copies-panel').attributes('role')).toBeUndefined()
  })

  it('make a panel of what they show, for the screen readers', async () => {
    const w = column({ item: described({ uniqueId: 248, rolls }) })
    expect(w.get('.copies-panel').attributes('role')).toBe('tabpanel')
    await click(w, 1)
    expect(w.get('.rolls-panel').attributes('role')).toBe('tabpanel')
  })

  it('keep the one chosen for another item that has it, and through an item without it', async () => {
    const w = column({ item: described({ uniqueId: 248, rolls }) })
    await click(w, 1)
    await w.setProps({ item: described({ uniqueId: 249, rolls }) })
    expect(open(w)).toBe('rolls-panel')
    await w.setProps({ item: described({ uniqueId: 250 }) })
    expect(open(w)).toBe('copies-panel')
    await w.setProps({ item: described({ uniqueId: 249, rolls }) })
    expect(open(w)).toBe('rolls-panel')
  })

  /** two cards of a page, one per item: like the floating cards, another item is another card */
  const cards = (...uniqueIds: number[]) =>
    mount((p: { ids: number[] }) => p.ids.map((id) => h(ItemCardColumn, { key: id, ...cardOf(id) })), {
      props: { ids: uniqueIds },
    })
  const cardOf = (uniqueId: number) => ({ item: described({ uniqueId, rolls }), itemId: `i${uniqueId}` })
  /** what the open tab of each card shows */
  const openTabs = (w: ReturnType<typeof cards>) => w.findAll('[role=tab][aria-selected=true]').map((tab) => tab.text())

  it('keep the one chosen for the next card, which is another one', async () => {
    const w = cards(248)
    await w.findAll('[role=tab]')[1].trigger('click')
    await w.setProps({ ids: [249] })
    expect(openTabs(w)).toEqual(['Rolls'])
  })

  it('stay as they are on a card already open beside the one that is clicked', async () => {
    const w = cards(248, 249)
    await w.findAll('[role=tab]')[1].trigger('click')
    expect(openTabs(w)).toEqual(['Rolls', 'Copies'])
  })

  it('leave a folded card, which opens again on the same one', async () => {
    const w = column({ item: described({ uniqueId: 248, rolls }) })
    await click(w, 1)
    await w.setProps({ folded: true })
    expect(blocks(w)).toEqual([['description']])
    await w.setProps({ folded: false })
    expect(open(w)).toBe('rolls-panel')
  })
})

describe('top band of the card of an item', () => {
  it('names the item in the colour of its quality, its owner, its place and its size, above its description', () => {
    const w = column({ place: record() })
    expect(band(w)).toEqual([
      'Item: Harlequin Crest',
      'Owner: Lydia (Sorceress)',
      'Location: Personal stash',
      'Inventory size: 2 × 2 cells',
    ])
    expect(w.get('.where .item-name').classes()).toContain('q-unique')
    expect(w.get('.description').element.firstElementChild).toBe(w.get('.where').element)
  })

  it.each([
    ['of the class of its owner', {}, { stash: false, classId: 1, className: 'Sorceress' }],
    [
      'of a shared stash',
      { ownerType: 'stash' as const, ownerClass: null, ownerClassId: null },
      { stash: true, classId: null, className: null },
    ],
  ])('starts with the portrait %s, beside the lines', (_, owner, props) => {
    const w = column({ place: record(owner) })
    const portrait = w.getComponent(OwnerPortrait)
    expect(portrait.props()).toEqual(props)
    expect(portrait.element.nextElementSibling).toBe(w.get('.lines').element)
  })

  it('has no portrait when its page does not want it, all its lines staying', () => {
    const w = column({ place: record(), portrait: false })
    expect(w.findComponent(OwnerPortrait).exists()).toBe(false)
    expect(band(w)).toHaveLength(4)
  })

  it('opens the sheet of the owner on the item', async () => {
    const w = column({ place: record() })
    await w.get('.where .owner-link').trigger('click')
    expect(store.navigate).toEqual({ kind: 'character', id: 'Lydia', itemId: 'i1' })
  })

  it('names the owner without a link on a read-only sheet', () => {
    const w = column({ place: record(), readOnly: true })
    expect(band(w)[1]).toBe('Owner: Lydia (Sorceress)')
    expect(w.find('.where .owner-link').exists()).toBe(false)
  })

  it('names the folder of an archived owner alone, its sentence on hover and for a screen reader', () => {
    const w = column({ place: record({ ownerClass: null, archived: true, folder: 'old' }) })
    expect(band(w)[1]).toBe('Owner: Lydia')
    const badge = w.get('.where').getComponent(FolderBadge)
    expect(badge.get('[aria-hidden="true"]:not(svg)').text()).toBe('old')
    expect(badge.get('.sr-only').text()).toBe('Archived in “old”')
    expect(badge.attributes('title')).toBe('Archived in “old”')
  })

  it.each([
    ['its page asks for nothing', {}],
    ['a floating card has no place to name', { floating: true }],
  ])('is absent when %s', (_, props) => {
    expect(column(props).find('.where').exists()).toBe(false)
  })
})

describe('card of an item, docked or floating', () => {
  it('is docked in its page unless told otherwise', () => {
    expect(column().get('.card-column').classes()).toEqual(['card-column'])
  })

  it('is closed by the button of its band when it is docked in a page that listens to the closing', async () => {
    const onClose = vi.fn()
    const w = column({ place: record(), onClose })
    expect(w.get('.where').classes()).toEqual(['where', 'closable'])
    await w.get('.where button.close').trigger('click')
    expect(onClose).toHaveBeenCalledOnce()
  })

  it('floats when its page says so', () => {
    expect(column({ floating: true }).get('.card-column').classes()).toEqual(['card-column', 'floating'])
  })
})

describe('floating card of an item, a dialog', () => {
  it('is named to assistive technology when it floats', () => {
    const card = column({ place: record(), floating: true }).get('.card-column')
    expect(card.attributes('role')).toBe('dialog')
    expect(card.attributes('aria-label')).toBe('Item card')
  })

  it('is closed by the button of its band, which does not start a move', async () => {
    const onClose = vi.fn()
    const w = column({ place: record(), floating: true, onClose })
    const close = w.get('.where button.ghost.close')
    expect(close.text()).toBe('✕')
    expect(close.attributes()).toMatchObject({ type: 'button', title: 'Close', 'aria-label': 'Close' })
    await close.trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
    expect(w.get('.card-column').classes()).not.toContain('dragging')
    await close.trigger('click')
    expect(onClose).toHaveBeenCalledOnce()
  })

  it.each([
    ['floating', { floating: true }],
    ['docked', {}],
  ])('has no close button when it is %s and its page does not listen to the closing', (_, props) => {
    expect(column({ place: record(), ...props }).find('button.close').exists()).toBe(false)
  })

  it('is pinned by the button beside the cross, which does not start a move', async () => {
    const onPin = vi.fn()
    const w = column({ place: record(), floating: true, onClose: () => {}, onPin })
    const [pin, close] = w.findAll('.where button.ghost')
    expect(close.classes()).toContain('close')
    expect(pin.attributes()).toMatchObject({
      type: 'button',
      title: 'Pin this card',
      'aria-label': 'Pin this card',
      'aria-pressed': 'false',
    })
    expect(pin.find('svg[aria-hidden="true"]').exists()).toBe(true)
    await pin.trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
    expect(w.get('.card-column').classes()).not.toContain('dragging')
    await pin.trigger('click')
    expect(onPin).toHaveBeenCalledOnce()
  })

  it('offers to unpin a pinned card, whose button is pressed', () => {
    const pin = column({ place: record(), floating: true, pinned: true, onPin: () => {} }).get('button.pin')
    expect(pin.attributes()).toMatchObject({
      title: 'Unpin this card',
      'aria-label': 'Unpin this card',
      'aria-pressed': 'true',
    })
  })

  it('names the pin in French', () => {
    store.status = { language: 'fr', itemLanguage: 'fr' } as Status
    const label = (pinned: boolean) =>
      column({ place: record(), floating: true, pinned, onPin: () => {} }).get('button.pin').attributes('aria-label')
    expect([label(false), label(true)]).toEqual(['Épingler cette fiche', 'Détacher cette fiche'])
  })

  it.each([
    ['its page does not listen to the pin', { floating: true, onClose: () => {} }],
    ['it is docked', { onPin: () => {} }],
  ])('has no pin when %s', (_, props) => {
    expect(column({ place: record(), ...props }).find('button.pin').exists()).toBe(false)
  })

  it('is a plain part of its page when it is docked', () => {
    const card = column({ place: record() }).get('.card-column')
    expect(card.attributes('role')).toBeUndefined()
    expect(card.attributes('aria-label')).toBeUndefined()
  })
})

describe('floating card of an item moved by its band', () => {
  const drag = async (w: Column) => {
    const band = w.get('.where')
    await band.trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
    await band.trigger('pointermove', { clientX: 30, clientY: 25 })
  }

  it('follows the pointer when it floats, by the band that carries the grip', async () => {
    const w = column({ place: record(), floating: true })
    expect(w.get('.where').classes()).toContain('grip')
    await drag(w)
    expect(w.get('.card-column').classes()).toContain('dragging')
    expect(w.get<HTMLElement>('.card-column').element.style.transform).toBe('translate(20px, 15px)')
  })

  it('takes again the move that its page has kept, brought back inside a window made smaller meanwhile', () => {
    const offset = ref<{ x: number; y: number } | null>({ x: 20, y: 15 })
    const w = column({ place: record(), floating: true, offset })
    expect(w.get<HTMLElement>('.card-column').element.style.transform).toBe('translate(20px, 15px)')
    w.unmount()
    vi.spyOn(Element.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(innerWidth - 290, 0, 300, 200))
    column({ place: record(), floating: true, offset })
    expect(offset.value).toEqual({ x: 10, y: 15 })
    vi.mocked(Element.prototype.getBoundingClientRect).mockRestore()
  })

  it('comes back inside the window when the next item makes it higher', async () => {
    vi.stubGlobal('innerHeight', 700)
    const w = column({ place: record(), floating: true })
    const el = w.get<HTMLElement>('.card-column').element
    let height = 200
    el.getBoundingClientRect = () => {
      const y = Number(/, (.+)px/.exec(el.style.transform)?.[1] ?? 0)
      return new DOMRect(0, 100 + y, 300, height)
    }
    await w.get('.where').trigger('pointerdown', { button: 0, clientX: 10, clientY: 110 })
    await w.get('.where').trigger('pointermove', { clientX: 10, clientY: 510 })
    expect(el.style.transform).toBe('translate(0px, 400px)')
    height = 500
    await w.setProps({ item: described({ name: 'Arachnid Mesh' }) })
    expect(el.style.transform).toBe('translate(0px, 100px)')
    vi.unstubAllGlobals()
  })

  it('follows the pointer from the portrait too, whose image is not dragged by itself', async () => {
    const w = column({ place: record(), floating: true })
    const img = w.get('.where img')
    expect(img.attributes('draggable')).toBe('false')
    await img.trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
    await w.get('.where').trigger('pointermove', { clientX: 30, clientY: 25 })
    expect(w.get<HTMLElement>('.card-column').element.style.transform).toBe('translate(20px, 15px)')
  })

  it('stays in its place, without a grip, when it is docked', async () => {
    const w = column({ place: record() })
    expect(w.get('.where').classes()).not.toContain('grip')
    await drag(w)
    expect(w.get<HTMLElement>('.card-column').element.style.transform).toBe('')
  })
})

describe('floating card of an item folded to a compact card', () => {
  /** floating card of a unique in a list, with every button; `props` changes it */
  const foldable = (props: Props = {}) =>
    column({
      item: described({ uniqueId: 248, defense: 141 }),
      place: record({ archived: true, folder: 'old' }),
      floating: true,
      onClose: () => {},
      onPin: () => {},
      onFold: () => {},
      ...props,
    })
  const states = (w: Column) => {
    const { title, 'aria-label': label, 'aria-expanded': expanded } = w.get('button.fold-card').attributes()
    return [title, label, expanded]
  }

  it('is folded by the first button of its band, which does not start a move', async () => {
    const onFold = vi.fn()
    const w = foldable({ onFold })
    const buttons = w.findAll('.where button.ghost')
    expect(buttons.map((b) => b.classes().at(-1))).toEqual(['fold-card', 'pin', 'close'])
    expect(buttons[0].attributes('type')).toBe('button')
    expect(buttons[0].find('svg[aria-hidden="true"]').exists()).toBe(true)
    await buttons[0].trigger('pointerdown', { button: 0, clientX: 10, clientY: 10 })
    expect(w.get('.card-column').classes()).not.toContain('dragging')
    await buttons[0].trigger('click')
    expect(onFold).toHaveBeenCalledOnce()
  })

  it.each([
    ['en', ['Fold the card', 'Unfold the card']],
    ['fr', ['Replier la fiche', 'Déplier la fiche']],
  ])('says what its button will do, in %s', (language, [fold, unfold]) => {
    store.status = { language, itemLanguage: 'en' } as Status
    expect(states(foldable())).toEqual([fold, fold, 'true'])
    expect(states(foldable({ folded: true }))).toEqual([unfold, unfold, 'false'])
  })

  it('turns its chevron over when it is folded', () => {
    const chevron = (folded: boolean) => foldable({ folded }).get('button.fold-card path').attributes('d')
    expect(chevron(true)).not.toBe(chevron(false))
  })

  it('shows only the description, reduced, and the buttons of its band when it is folded', async () => {
    const w = foldable()
    expect(blocks(w)).toHaveLength(3)
    expect(band(w)).toHaveLength(5)
    await w.setProps({ folded: true })
    expect(blocks(w)).toEqual([['description']])
    expect(band(w)).toEqual([])
    expect(w.get('.where').text()).toBe('✕')
    expect(w.findComponent(OwnerPortrait).exists()).toBe(false)
    expect(w.get('.where').classes()).toContain('grip')
    expect(w.findAll('.where button')).toHaveLength(3)
    expect(w.get('.tooltip').text()).toBe('Harlequin CrestShakoUnique · Helm')
    await w.setProps({ folded: false })
    expect(blocks(w)).toHaveLength(3)
    expect(band(w)).toHaveLength(5)
  })

  it('keeps its button, with the focus, from one state to the other', async () => {
    const w = mount(ItemCardColumn, {
      props: { item: described(), itemId: 'i1', place: record(), floating: true, onFold: () => {} },
      attachTo: document.body,
    })
    const button = w.get<HTMLElement>('button.fold-card').element
    button.focus()
    await w.setProps({ folded: true })
    expect(document.activeElement).toBe(button)
    expect(w.get('button.fold-card').element).toBe(button)
    w.unmount()
  })

  it.each([
    ['its page does not listen to the fold', { onFold: undefined }],
    ['it is docked', { floating: false }],
  ])('has no fold button when %s', (_, props) => {
    expect(foldable(props).find('button.fold-card').exists()).toBe(false)
  })
})

describe('card without comparison', () => {
  // written before the comparison of two copies came: nothing of it may show here
  it('keeps the page it has always had', () => {
    const rolls: RolledValue[] = [{ place: 'properties', line: 0, value: 44, min: 40, max: 50, inRange: true }]
    const w = column({
      item: described({ defense: 42, properties: ['Fire Resist +44%'], rolls }),
      place: record({ archived: true, folder: 'Old' }),
      copies: false,
      floating: true,
      onClose: () => {},
      onPin: () => {},
      onFold: () => {},
    })
    expect(w.html().replace(/ data-v-\w+(="")?/g, '')).toMatchInlineSnapshot(`
      "<div class="card-column floating" role="dialog" aria-label="Item card">
        <div class="card-block description">
          <div class="where grip closable pinnable foldable"><span class="tools"><button type="button" class="ghost drawn fold-card" title="Fold the card" aria-label="Fold the card" aria-expanded="true"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 10.5L8 5.5L12.5 10.5"></path></svg></button><button type="button" class="ghost drawn pin" title="Pin this card" aria-label="Pin this card" aria-pressed="false"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 2h6M6 2v4L4 9.5h8L10 6V2M8 9.5V14.5"></path></svg></button><button type="button" class="ghost close" title="Close" aria-label="Close"> ✕ </button></span><img class="owner-portrait" src="/src/assets/classes/sorceress.webp" alt="" draggable="false" style="border-color: #6fa8ff;">
            <div class="lines">
              <div><span class="muted">Item:</span> <span class="item-name q-unique">Harlequin Crest</span></div>
              <div><span class="muted">Owner:</span> <span class="owner-link owner" role="link" tabindex="0" title="Open the character sheet"><span class="name">Lydia</span>
                <!--v-if--></span><span class="muted"> (Sorceress)</span>
              </div>
              <div><span class="muted">Location:</span> <span class="place">Personal stash</span></div>
              <div class="item-size"><span class="muted">Inventory size:</span> <span class="size">2 × 2 cells</span></div>
              <div><span class="badge archived folder" title="Archived in “Old”"><svg viewBox="0 0 20 20" aria-hidden="true" class="folder-icon"><path d="M2.5 5.5 h5 l1.5 1.8 h8.5 v8.2 h-15 z"></path></svg><span class="folder-name" aria-hidden="true">Old</span><span class="sr-only">Archived in “Old”</span></span></div>
            </div>
          </div>
          <div class="tooltip">
            <div class="picture q-unique" style="width: 56px; height: 56px;" aria-hidden="true"><img src="/src/assets/bases/cap.png" alt=""></div>
            <div class="name q-unique">Harlequin Crest</div>
            <!--v-if-->
            <div class="base q-unique">Shako</div>
            <div class="meta">Unique · Helm</div>
            <div class="line">Defense: 42</div>
            <!--v-if-->
            <!--v-if-->
            <!--v-if-->
            <!--v-if-->
            <div class="line">Required Strength: 50</div>
            <!--v-if-->
            <!--v-if-->
            <div class="props">
              <div>Fire Resist +44%</div>
            </div>
            <!--v-if-->
            <!--v-if-->
            <!--v-if-->
          </div>
        </div>
        <section class="card-block item-favourite-lists">
          <div class="card-band">
            <h4 class="title">Favourite lists</h4><span class="faint"><span aria-hidden="true"><!--v-if-->1</span><span class="sr-only">1 list</span></span>
          </div>
          <ul class="lists">
            <li title="Build"><span class="star" aria-hidden="true">★</span><button type="button" class="link">Build</button><span class="size">1 item</span></li>
          </ul>
        </section>
        <!--v-if-->
        <!-- the panels that read their data stay there while another tab is open: they do not read it again -->
        <!--v-if-->
        <section class="card-block rolls-panel">
          <div class="card-band">
            <h4 class="title">Rolls</h4><span class="faint"><span aria-hidden="true"><!--v-if-->1</span><span class="sr-only">1 roll</span></span>
          </div>
          <ul class="rolls">
            <li class="">
              <div class="text">Fire Resist +44%</div>
              <div class="figures"><span class="track" aria-hidden="true"><span class="fill" style="width: 40%;"></span></span><span class="value">44</span><span class="ends">40–50</span></div>
            </li>
          </ul>
        </section>
        <!--v-if-->
      </div>"
    `)
  })
})

describe('short band, where there is little height', () => {
  it('leaves the buttons and the grip, without the portrait nor the lines; the blocks stay', () => {
    const item = described({ rolls: [{ place: 'sockets', value: 98, min: 98, max: 141, inRange: true }] })
    const nothing = () => {}
    const buttons = { onClose: nothing, onFold: nothing }
    const w = mount(ItemCardColumn, {
      props: { item, itemId: 'i', place: record(), floating: true, short: true, ...buttons },
    })
    const band = w.get('.where.grip.short')
    expect(band.find('.owner-portrait, .lines').exists()).toBe(false)
    expect(band.findAll('.tools button').map((b) => b.attributes('aria-label'))).toEqual(['Fold the card', 'Close'])
    expect(band.get('.fold-card').attributes('aria-expanded')).toBe('true')
    expect(w.get('.tooltip .name').text()).toBe(item.name)
    expect(w.find('.rolls-panel').exists()).toBe(true)
  })
})
