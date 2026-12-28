/** @module-tag component */
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type GameMode, type ItemRecord, type Status } from '../../api'
import { VIEW } from '../../favourites.fixture'
import { clearPicks, togglePick } from '../../selection'
import { openFavourites, store } from '../../store'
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

const GRIP = { id: '1a2b3c4d', name: 'Venom Grip' }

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
    expect(tabs(w).map((b) => b.text())).toEqual(['Move', 'Favourites', 'Spare copies'])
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
      'Lists of Venom Grip',
      'Show every list',
    ],
    [
      'fr',
      'Une liste suit ses objets où qu’ils aillent. Cliquez sur un propriétaire pour l’ouvrir sur l’objet.',
      'Listes de Venom Grip',
      'Montrer toutes les listes',
    ],
  ])('explains the favourites, and names the item whose lists are shown until all are asked (%s)', async (...texts) => {
    const [language, help, filter, all] = texts
    store.status = { language } as Status
    const w = view()
    await tabs(w)[1].trigger('click')
    expect(w.get('.strip .help').text()).toBe(help)
    expect(w.find('.strip .item-filter').exists()).toBe(false)
    openFavourites(GRIP)
    await flushPromises()
    expect(w.get('.strip .item-filter span').text()).toBe(filter)
    const button = w.get('.strip .item-filter button')
    expect(button.text()).toBe(all)
    expect(button.classes()).not.toContain('ghost')
    await button.trigger('click')
    expect(w.find('.item-filter').exists()).toBe(false)
    expect(selected(w)).toEqual([tabs(w)[1].text()])
    openFavourites(GRIP)
    await flushPromises()
    await tabs(w)[0].trigger('click')
    expect(w.find('.item-filter').exists()).toBe(false)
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
    expect(tabs(w).map((b) => b.text())).toEqual(['Déplacer', 'Favoris', 'Exemplaires en trop'])
    await tabs(w)[1].trigger('click')
    expect(w.get('.favourites-view h2').text()).toBe('Listes de favoris')
    expect(w.get('.favourites-view .empty').text()).toBe('Aucune liste de favoris pour le moment.')
  })

  it.each([
    [
      'en',
      'Doubles you can give away: you keep the same item, as good or better. The application moves and deletes nothing by itself.',
    ],
    [
      'fr',
      "Des doubles que vous pouvez donner : vous gardez le même objet, en aussi bien ou en mieux. L'application ne déplace et ne supprime rien d'elle-même.",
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
