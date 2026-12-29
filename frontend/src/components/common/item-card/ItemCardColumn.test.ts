/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { api, type DescribedItem, type FavouriteList, type ItemRecord, type Status } from '../../../api'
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

/** blocks of the column, top to bottom, by the class that names what they hold */
const blocks = (w: Column) =>
  w.findAll('.card-column > .card-block').map((b) => b.classes().filter((c) => c !== 'card-block'))
/** lines of the top band */
const band = (w: Column) => w.findAll('.where .lines > div').map((d) => d.text())

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'en' } as Status
  store.navigate = null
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

  it('shows the pieces of a set in the third block', () => {
    expect(blocks(column({ item: described({ setKey: '3' }) }))[2]).toEqual(['set-panel'])
  })

  it('shows the copies of a runeword in the third block, with a header like the one of a unique', () => {
    expect(blocks(column({ item: described({ runeword: true }) }))[2]).toEqual(['copies-panel', 'runeword-panel'])
  })

  it('has no third block for an item without copies to list', () => {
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
