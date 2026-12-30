/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, ApiError, type ItemRecord, type Status } from '../../../api'
import { favourites } from '../../../favourites'
import { store } from '../../../store'
import { clearPicks, pickCount, togglePick } from '../../../selection'
import SelectAllButton from '../SelectAllButton.vue'
import ButtonIcon from '../ButtonIcon.vue'
import ItemMoveDialog from './ItemMoveDialog.vue'
import MoveSelectionBar from './MoveSelectionBar.vue'

const rec = (id: string, ownerId = '/Azula') =>
  ({ id, item: { name: id }, location: 'inventory', ownerId }) as ItemRecord

// the views that follow the favourites close after each test: the next one reads them again when it opens
enableAutoUnmount(afterEach)

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.toasts.splice(0)
  favourites.lists = []
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
  Element.prototype.scrollIntoView = () => {}
  clearPicks()
})

describe('bar of the selection to move', () => {
  it('is absent while no item is picked', () => {
    const w = mount(MoveSelectionBar)
    expect(w.find('.move-selection').exists()).toBe(false)
  })

  it('shows the number of picked items, singular then plural', async () => {
    togglePick(rec('/Azula#1'))
    const w = mount(MoveSelectionBar)
    expect(w.find('.move-selection').exists()).toBe(true)
    expect(w.find('.move-selection .count').text()).toBe('1 item selected')

    togglePick(rec('/Bob#2', '/Bob'))
    await w.vm.$nextTick()
    expect(w.find('.move-selection .count').text()).toBe('2 items selected')
  })

  it('in French', async () => {
    store.status = { language: 'fr' } as Status
    togglePick(rec('/Azula#1'))
    const w = mount(MoveSelectionBar)
    expect(w.find('.move-selection').exists()).toBe(true)
    expect(w.find('.move-selection .count').text()).toBe('1 objet sélectionné')
    expect(w.find('.move-selection button').text()).toBe('Tout décocher')

    togglePick(rec('/Azula#2'))
    await w.vm.$nextTick()
    expect(w.find('.move-selection .count').text()).toBe('2 objets sélectionnés')
  })

  it('has a framed "Unselect all" button that empties the selection and hides the bar', async () => {
    togglePick(rec('/Azula#1'))
    togglePick(rec('/Bob#2', '/Bob'))
    const w = mount(MoveSelectionBar)
    const button = w.find('.move-selection button')
    expect(button.exists()).toBe(true)
    expect(button.text()).toBe('Unselect all')
    expect(button.classes()).not.toContain('ghost')

    await button.trigger('click')

    expect(pickCount()).toBe(0)
    expect(w.find('.move-selection').exists()).toBe(false)
  })
})

describe('"Move to…" of the selection bar', () => {
  beforeEach(() => {
    vi.spyOn(api, 'characters').mockResolvedValue([])
    vi.spyOn(api, 'stashes').mockResolvedValue([])
  })

  /** "Move to…" button of the bar, which must exist */
  function moveTo(w: ReturnType<typeof mount>) {
    const button = w.findAll('.move-selection button').find((b) => b.text() === 'Move to…')
    expect(button, '"Move to…" button').toBeDefined()
    return button!
  }

  it('is a framed button, in French too', async () => {
    togglePick(rec('/Azula#1'))
    expect(moveTo(mount(MoveSelectionBar)).classes()).not.toContain('ghost')
    store.status = { language: 'fr' } as Status
    const w = mount(MoveSelectionBar)
    expect(w.findAll('.move-selection button').map((b) => b.text())).toContain('Déplacer vers…')
  })

  it('opens the move window of the picked items, in their order', async () => {
    const shako = rec('/Bob#2', '/Bob')
    const ring = rec('/Azula#1')
    togglePick(shako)
    togglePick(ring)
    const w = mount(MoveSelectionBar)
    expect(w.findComponent(ItemMoveDialog).exists()).toBe(false)

    await moveTo(w).trigger('click')
    await flushPromises()

    expect(w.findComponent(ItemMoveDialog).props('items')).toEqual([shako, ring])
  })

  it('keeps the window open when the selection empties during the move, then closes it when it asks', async () => {
    togglePick(rec('/Azula#1'))
    const w = mount(MoveSelectionBar)
    await moveTo(w).trigger('click')
    await flushPromises()

    clearPicks()
    await flushPromises()
    expect(w.findComponent(ItemMoveDialog).exists()).toBe(true)

    w.findComponent(ItemMoveDialog).vm.$emit('close')
    await flushPromises()
    expect(w.findComponent(ItemMoveDialog).exists()).toBe(false)
  })
})

describe('"Move to {owner}" of the selection bar', () => {
  const AZULA = { id: '/Azula', name: 'Azula' }
  const BOB = { id: 'Mules/Bob', name: 'Bob (Mules)' }
  beforeEach(() => {
    vi.spyOn(api, 'characters').mockResolvedValue([])
    vi.spyOn(api, 'stashes').mockResolvedValue([])
  })
  const bar = (owners: { id: string; name: string }[]) => mount(MoveSelectionBar, { props: { always: true, owners } })
  /** text of each button that has an icon, with the name of this icon */
  const icons = (w: ReturnType<typeof mount>) =>
    w.findAllComponents(ButtonIcon).map((i) => [i.element.parentElement!.textContent!.trim(), i.props('name')])
  const texts = (w: ReturnType<typeof mount>) => w.findAll('.move-selection button').map((b) => b.text())

  it('follows "Move to…" when a single owner shown holds no picked item, in French too', () => {
    togglePick(rec('/Azula#1'))
    const w = bar([AZULA, BOB])
    expect(texts(w)).toEqual(['Unselect all', 'Move to…', 'Move to Bob (Mules)', 'Add to a list…'])
    const button = w.findAll('.move-selection button')[2]!
    expect(button.classes()).toContain('small')
    expect(button.classes()).not.toContain('ghost')
    expect(button.attributes('title')).toBe('Open “Move to…” on Bob (Mules)')
    expect(icons(w)).toEqual([
      ['Move to…', 'move'],
      ['Move to Bob (Mules)', 'move'],
      ['Add to a list…', 'addToList'],
    ])

    store.status = { language: 'fr' } as Status
    const french = bar([AZULA, BOB]).findAll('.move-selection button')[2]!
    expect(french.text()).toBe('Déplacer vers Bob (Mules)')
    expect(french.attributes('title')).toBe('Ouvrir « Déplacer vers… » sur Bob (Mules)')
  })

  it('is absent without a picked item, and when none or several of the owners shown hold no picked item', () => {
    const none = ['Unselect all', 'Move to…', 'Add to a list…']
    expect(texts(bar([AZULA]))).toEqual(none)
    togglePick(rec('/Azula#1'))
    expect(texts(bar([AZULA]))).toEqual(none)
    expect(texts(bar([]))).toEqual(none)
    expect(texts(bar([BOB, { id: '/Shared.d2i', name: 'Shared stash' }]))).toEqual(none)
    togglePick(rec('Mules/Bob#2', 'Mules/Bob'))
    expect(texts(bar([AZULA, BOB]))).toEqual(none)
  })

  it('opens the move window of the picked items on this owner; "Move to…" opens it without an owner', async () => {
    const shako = rec('/Azula#1')
    togglePick(shako)
    const w = bar([AZULA, BOB])
    const dialog = () => w.findComponent(ItemMoveDialog)

    await w.findAll('.move-selection button')[2]!.trigger('click')
    expect(dialog().props()).toMatchObject({ items: [shako], owner: 'Mules/Bob' })

    dialog().vm.$emit('close')
    await w.vm.$nextTick()
    await w.findAll('.move-selection button')[1]!.trigger('click')
    expect(dialog().props()).toMatchObject({ items: [shako], owner: '' })
  })
})

describe('buttons of the selection bar', () => {
  it('are "Unselect all", "Move to…", "Add to a list…": the buffer is filled from the row of the item', () => {
    togglePick(rec('/Azula#1'))
    expect(mount(MoveSelectionBar).findAll('.move-selection button').map((b) => b.text())).toEqual([
      'Unselect all',
      'Move to…',
      'Add to a list…',
    ])
    store.status = { language: 'fr' } as Status
    expect(mount(MoveSelectionBar).findAll('.move-selection button').map((b) => b.text())).toEqual([
      'Tout décocher',
      'Déplacer vers…',
      'Ajouter à une liste…',
    ])
  })
})

describe('icons of the buttons of the selection bar', () => {
  it('are one per button; the empty box of "Unselect all" is the one of the list of the characters', () => {
    togglePick(rec('/Azula#1'))
    const w = mount(MoveSelectionBar)
    expect(w.findAll('.move-selection button').map((b) => b.findAll('svg').length)).toEqual([1, 1, 1])
    expect(w.getComponent(SelectAllButton).text()).toBe('Unselect all')
  })
})

describe('tooltips of the buttons of the selection bar', () => {
  it('say what each button does, in English then in French', () => {
    togglePick(rec('/Azula#1'))
    const titles = () => mount(MoveSelectionBar).findAll('.move-selection button').map((b) => b.attributes('title'))
    expect(titles()).toEqual([
      'Untick every selected item',
      'Choose where to move the selected items',
      'Add the selected items to a favourite list',
    ])
    store.status = { language: 'fr' } as Status
    expect(titles()).toEqual([
      'Décoche tous les objets sélectionnés',
      'Choisir où déplacer les objets sélectionnés',
      'Ajouter les objets sélectionnés à une liste de favoris',
    ])
  })
})

describe('"Add to a list…" of the selection bar', () => {
  const SHAKO = { ...rec('/Bob#2', '/Bob'), item: { name: 'Shako' }, compact: false } as ItemRecord
  const BER = { ...rec('/Azula#1'), item: { name: 'Rune Ber' }, compact: true } as ItemRecord
  const RING = { ...rec('/Azula#3'), item: { name: 'Anneau' }, compact: false } as ItemRecord
  const LISTS = [
    { name: 'Build', entries: [] },
    { name: 'Runes', entries: [] },
  ]

  /** mounted bar, with the Shako, the Ber (compact) and the ring picked, and the lists read */
  async function mountBar() {
    vi.spyOn(api, 'favourites').mockResolvedValue({ lists: LISTS })
    togglePick(SHAKO)
    togglePick(BER)
    togglePick(RING)
    const w = mount(MoveSelectionBar, { attachTo: document.body })
    await flushPromises()
    return w
  }
  const trigger = (w: ReturnType<typeof mount>) => w.get('button.add-to-list')

  it('is a framed button that opens the menu: one button per list, then the field of a new one', async () => {
    const w = await mountBar()
    const b = trigger(w)
    expect(b.text()).toBe('Add to a list…')
    expect(b.classes()).toContain('small')
    expect(b.classes()).not.toContain('ghost')
    expect(b.attributes('aria-haspopup')).toBe('menu')
    expect(b.attributes('aria-expanded')).toBe('false')
    expect(w.find('[role="menu"]').exists()).toBe(false)

    await b.trigger('click')

    expect(b.attributes('aria-expanded')).toBe('true')
    const items = w.findAll('[role="menu"] [role="menuitem"]')
    expect(items.map((i) => i.text())).toEqual(['Build0 items', 'Runes0 items'])
    expect(w.findAll('[role="menu"] input').map((i) => i.attributes('type'))).toEqual(['text'])
    expect(document.activeElement).toBe(items[0]!.element)
    w.unmount()
  })

  it('adds the picked items to the chosen list, in their order, sums up in a toast and closes the menu', async () => {
    const w = await mountBar()
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue({ lists: LISTS })
    await trigger(w).trigger('click')
    await w.findAll('[role="menu"] [role="menuitem"]')[1]!.trigger('click')
    await flushPromises()

    expect(add.mock.calls).toEqual([
      ['Runes', '/Bob#2'],
      ['Runes', '/Azula#3'],
    ])
    expect(store.toasts.map((t) => t.text)).toEqual([
      'Added to Runes: Shako, Anneau. Cannot be a favourite: Rune Ber.',
    ])
    expect(w.find('[role="menu"]').exists()).toBe(false)
    expect(pickCount()).toBe(3)
    w.unmount()
  })

  it('creates the list under its trimmed name, then adds the picked items to it', async () => {
    const w = await mountBar()
    const create = vi.spyOn(api, 'createFavouriteList').mockResolvedValue({ lists: LISTS })
    const add = vi.spyOn(api, 'addFavourite').mockResolvedValue({ lists: LISTS })
    await trigger(w).trigger('click')
    await w.get('[role="menu"] input[type="text"]').setValue('  Sorc ')
    await w.get('[role="menu"] form').trigger('submit')
    await flushPromises()

    expect(create).toHaveBeenCalledWith('Sorc')
    expect(add.mock.calls).toEqual([
      ['Sorc', '/Bob#2'],
      ['Sorc', '/Azula#3'],
    ])
    expect(w.find('[role="menu"]').exists()).toBe(false)
    w.unmount()
  })

  it('closes the menu on Escape (the focus goes back to the button), a click elsewhere or a second click', async () => {
    const w = await mountBar()
    ;(trigger(w).element as HTMLElement).focus()
    await trigger(w).trigger('click')
    await w.get('[role="menu"]').trigger('keydown', { key: 'Escape' })
    expect(w.find('[role="menu"]').exists()).toBe(false)
    expect(document.activeElement).toBe(trigger(w).element)
    await trigger(w).trigger('click')
    document.body.dispatchEvent(new MouseEvent('mousedown', { bubbles: true }))
    await w.vm.$nextTick()
    expect(w.find('[role="menu"]').exists()).toBe(false)
    await trigger(w).trigger('click')
    await trigger(w).trigger('click')
    expect(w.find('[role="menu"]').exists()).toBe(false)
    w.unmount()
  })

  it('shows a refusal of the backend in an error toast', async () => {
    const w = await mountBar()
    vi.spyOn(api, 'addFavourite').mockRejectedValue(new ApiError(404, 'NOT_FOUND', 'Objet introuvable'))
    await trigger(w).trigger('click')
    await w.findAll('[role="menu"] [role="menuitem"]')[0]!.trigger('click')
    await flushPromises()
    expect(store.toasts.map((t) => [t.kind, t.text])).toEqual([['error', 'Objet introuvable']])
    w.unmount()
  })
})

describe('selection bar that is always in place', () => {
  const bar = () => mount(MoveSelectionBar, { props: { always: true }, attachTo: document.body })
  const disabled = (w: ReturnType<typeof bar>) =>
    w.findAll('.move-selection button').map((b) => [b.text(), b.attributes('disabled') !== undefined])

  it('stays without a picked item, its count at zero and its buttons disabled, then enabled by a pick', async () => {
    const w = bar()
    expect(w.get('.move-selection .count').text()).toBe('0 items selected')
    expect(disabled(w)).toEqual([
      ['Unselect all', true],
      ['Move to…', true],
      ['Add to a list…', true],
    ])

    togglePick(rec('/Azula#1'))
    await w.vm.$nextTick()

    expect(w.get('.move-selection .count').text()).toBe('1 item selected')
    expect(disabled(w)).toEqual([
      ['Unselect all', false],
      ['Move to…', false],
      ['Add to a list…', false],
    ])
  })

  it('closes the menu of the lists when the selection empties', async () => {
    togglePick(rec('/Azula#1'))
    const w = bar()
    await w.get('button.add-to-list').trigger('click')
    expect(w.find('[role="menu"]').exists()).toBe(true)

    clearPicks()
    await w.vm.$nextTick()

    expect(w.find('[role="menu"]').exists()).toBe(false)
    expect(w.get('button.add-to-list').attributes('aria-expanded')).toBe('false')
  })
})
