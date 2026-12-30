/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type DescribedItem, type GameMode, type ItemRecord, type Status } from '../../api'
import { VIEW } from '../../favourites.fixture'
import { clearPicks, togglePick } from '../../selection'
import { openFavourites, store } from '../../store'
import FavouritesPanel from './move/FavouritesPanel.vue'
import MoveView from './move/MoveView.vue'
import TransferView from './TransferView.vue'

enableAutoUnmount(afterEach)

beforeEach(() => {
  localStorage.clear()
  store.status = { language: 'en' } as Status
  store.openFavourites = null
  clearPicks()
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
  vi.spyOn(api, 'spare').mockResolvedValue({ better: [], spare: [], cells: 0 })
  vi.spyOn(api, 'buffer').mockResolvedValue({ entries: [], removed: [], unverified: [] })
})

const GRIP = { id: '1a2b3c4d', item: { name: 'Venom Grip' } as DescribedItem }

/** the Transfer tab, its Move sub-tab (tested apart) replaced by a stub */
const view = () => mount(TransferView, { global: { stubs: { MoveView: true } } })

const tabs = (w: ReturnType<typeof view>) => w.findAll('[role="tab"]')
const selected = (w: ReturnType<typeof view>) =>
  tabs(w)
    .filter((b) => b.attributes('aria-selected') === 'true')
    .map((b) => b.text())
const shown = (w: ReturnType<typeof view>) => ({
  move: w.find('[role="tabpanel"]').findComponent({ name: 'MoveView' }).exists(),
  favourites: w.find('[role="tabpanel"] .favourites-view').exists(),
})

describe('TransferView', () => {
  it('opens the Move sub-tab by default, before Favourites', () => {
    const w = view()
    expect(w.find('[role="tablist"]').exists()).toBe(true)
    expect(tabs(w).map((b) => b.text())).toEqual(['Move', 'Favourites', 'Sort out'])
    expect(selected(w)).toEqual(['Move'])
    expect(shown(w)).toEqual({ move: true, favourites: false })
  })

  it('goes to the Favourites sub-tab, which says it has no list yet, and remembers it', async () => {
    const w = view()
    await tabs(w)[1].trigger('click')
    expect(selected(w)).toEqual(['Favourites'])
    expect(shown(w)).toEqual({ move: false, favourites: true })
    expect(w.get('.favourites-view h2').text()).toBe('Favourite lists')
    expect(w.get('.favourites-view .empty').text()).toBe('No favourite list yet.')
    expect(localStorage.getItem('transferTab')).toBe('favourites')
    await tabs(w)[0].trigger('click')
    expect(selected(w)).toEqual(['Move'])
    expect(shown(w)).toEqual({ move: true, favourites: false })
    expect(localStorage.getItem('transferTab')).toBe('move')
  })

  it('holds in one strip the sub-tabs, on the left, then the help and the bar of the selection of Move', async () => {
    const w = view()
    const strip = () => [...w.get('.strip').element.children].map((e) => e.classList[0])
    expect(w.get('.transfer-view').element.firstElementChild).toBe(w.get('.strip').element)
    expect(strip()).toEqual(['subtabs', 'help', 'move-selection'])
    expect(w.get('.help').text()).toBe(
      'Drag an item onto a cell or a slot to move it; click an item to pick it for “Move to…”.',
    )
    await tabs(w)[1].trigger('click')
    expect(strip()).toEqual(['subtabs', 'help'])
  })

  it.each([
    [
      'en',
      'A list follows its items wherever they move. Click an owner to open it on the item.',
    ],
    [
      'fr',
      'Une liste suit ses objets où qu’ils aillent. Cliquez sur un propriétaire pour l’ouvrir sur l’objet.',
    ],
  ])('explains the favourites in its strip, the same for the lists of an item (%s)', async (language, help) => {
    store.status = { language } as Status
    const w = view()
    await tabs(w)[1].trigger('click')
    expect(w.get('.strip .help').text()).toBe(help)
    const strip = () => [...w.get('.strip').element.children].map((e) => e.classList[0])
    expect(strip()).toEqual(['subtabs', 'help'])
    openFavourites(GRIP)
    await flushPromises()
    expect(strip()).toEqual(['subtabs', 'help'])
    expect(w.find('.lists-column .item-filter').exists()).toBe(true)
  })

  it('stays on Favourites when every list is asked again', async () => {
    const w = view()
    openFavourites(GRIP)
    await flushPromises()
    await w.get('button.show-all').trigger('click')
    expect(w.find('.item-filter').exists()).toBe(false)
    expect(selected(w)).toEqual(['Favourites'])
  })

  it('explains in French how to move and to pick an item', () => {
    store.status = { language: 'fr' } as Status
    expect(view().get('.help').text()).toBe(
      'Glissez un objet sur une case ou un emplacement pour le déplacer ; ' +
        'cliquez sur un objet pour le choisir pour « Déplacer vers… ».',
    )
  })

  it('keeps the bar of the selection in place, its buttons disabled until an item is picked', async () => {
    const w = view()
    const buttons = () =>
      w.findAll('.move-selection button').map((b) => [b.text(), b.attributes('disabled') !== undefined])
    expect(buttons()).toEqual([
      ['Unselect all', true],
      ['Move to…', true],
      ['Add to a list…', true],
    ])
    togglePick({ id: '/Azula#1', item: { name: 'Shako' }, ownerId: '/Azula' } as ItemRecord)
    await w.vm.$nextTick()
    expect(buttons()).toEqual([
      ['Unselect all', false],
      ['Move to…', false],
      ['Add to a list…', false],
    ])
  })

  it('gives the bar the owners shown by Move', async () => {
    const w = view()
    togglePick({ id: '/Azula#1', item: { name: 'Shako' }, ownerId: '/Azula' } as ItemRecord)
    w.findComponent(MoveView).vm.$emit('owners', [
      { id: '/Azula', name: 'Azula' },
      { id: '/Bob', name: 'Bob' },
    ])
    await w.vm.$nextTick()
    expect(w.findAll('.move-selection button').map((b) => b.text())).toContain('Move to Bob')
  })

  it('opens the last chosen sub-tab again', () => {
    localStorage.setItem('transferTab', 'favourites')
    expect(selected(view())).toEqual(['Favourites'])
  })

  it('ignores an unknown remembered sub-tab', () => {
    localStorage.setItem('transferTab', 'unknown')
    expect(selected(view())).toEqual(['Move'])
  })

  it('shows the labels in French', async () => {
    store.status = { language: 'fr' } as Status
    const w = view()
    expect(tabs(w).map((b) => b.text())).toEqual(['Déplacer', 'Favoris', 'Faire le tri'])
    await tabs(w)[1].trigger('click')
    expect(w.get('.favourites-view h2').text()).toBe('Listes de favoris')
    expect(w.get('.favourites-view .empty').text()).toBe('Aucune liste de favoris pour le moment.')
  })

  it.each([
    [
      'en',
      'These copies take up room: you keep one that is as good or better. The application moves and deletes nothing by itself.',
    ],
    [
      'fr',
      "Ces exemplaires prennent de la place : vous en gardez un aussi bon ou meilleur. L'application ne déplace et ne supprime rien d'elle-même.",
    ],
  ])('goes to the spare copies, explained in the strip, and remembers them (%s)', async (language, help) => {
    const gameMode: GameMode = { gameKind: 'rotw', hardcore: false }
    store.status = { language, gameMode, gameModes: [gameMode] } as Status
    const w = view()
    await tabs(w)[2].trigger('click')
    expect(selected(w)).toEqual([tabs(w)[2].text()])
    expect(w.findAll('.strip .help').map((p) => p.text())).toEqual([help])
    expect(w.find('.strip .move-selection').exists()).toBe(false)
    expect(shown(w)).toEqual({ move: false, favourites: false })
    expect(w.find('[role="tabpanel"] .spare-view').exists()).toBe(true)
    w.unmount()
    expect(view().find('.spare-view').exists()).toBe(true)
  })

  it('goes to Favourites when another view asks for it, and remembers it', async () => {
    const w = view()
    openFavourites(GRIP)
    await flushPromises()
    expect(selected(w)).toEqual(['Favourites'])
    expect(localStorage.getItem('transferTab')).toBe('favourites')
    await tabs(w)[0].trigger('click')
    openFavourites()
    await flushPromises()
    expect(selected(w)).toEqual(['Favourites'])
  })

  it('opens the asked list of the favourites, left for Move', async () => {
    vi.spyOn(api, 'favourites').mockResolvedValue(VIEW)
    const w = view()
    await tabs(w)[1].trigger('click')
    await flushPromises()
    await tabs(w)[0].trigger('click')
    openFavourites(undefined, 'runes')
    await flushPromises()
    expect(w.get('.entries-column .window-title').text()).toBe('runes')
  })

  it('keeps the ticks of each sub-tab for its return, apart from the items picked for a move', async () => {
    localStorage.setItem('favouritesPanel', 'open')
    vi.spyOn(api, 'favourites').mockResolvedValue(VIEW)
    // the panel of the favourites stands for the whole Move sub-tab
    const w = mount(TransferView, { global: { stubs: { MoveView: FavouritesPanel } } })
    await flushPromises()
    await w.get('.favourites-panel button.pick').trigger('click')
    expect(w.get('.move-selection .count').text()).toBe('0 items selected')
    await tabs(w)[1].trigger('click')
    await flushPromises()
    expect(w.findAll('.entries li.picked')).toHaveLength(0)
    await w.findAll('.entries button.pick')[1].trigger('click')
    await tabs(w)[0].trigger('click')
    expect(w.findAll('.favourites-panel li.picked .name').map((n) => n.text())).toEqual(['Venom Grip'])
    await tabs(w)[1].trigger('click')
    expect(w.findAll('.entries li.picked .item-name').map((n) => n.text())).toEqual(['Harlequin Crest'])
  })

  it('goes to Move from the result of a list put in the buffer', async () => {
    vi.spyOn(api, 'favourites').mockResolvedValue(VIEW)
    vi.spyOn(api, 'favouritesToBuffer').mockResolvedValue({
      favourites: VIEW,
      buffer: { entries: [], removed: [], unverified: [] },
      added: ['Venom Grip'],
      alreadyInBuffer: [],
      notFound: [],
      firstCopyOnly: [],
    })
    const w = view()
    await tabs(w)[1].trigger('click')
    await flushPromises()
    await w.get('.entries button.pick').trigger('click')
    await w.get('button.to-buffer').trigger('click')
    await flushPromises()
    await w.get('button.open-move').trigger('click')
    expect(selected(w)).toEqual(['Move'])
    expect(localStorage.getItem('transferTab')).toBe('move')
  })

  it('opens on Favourites when the request comes before its opening', () => {
    localStorage.setItem('transferTab', 'move')
    openFavourites(GRIP)
    expect(selected(view())).toEqual(['Favourites'])
  })
})
