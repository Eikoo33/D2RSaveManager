import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type ItemRecord, type Status } from '../api'
import { clearPicks, togglePick } from '../selection'
import { openFavourites, store } from '../store'
import MoveView from './MoveView.vue'
import TransferView from './TransferView.vue'

enableAutoUnmount(afterEach)

beforeEach(() => {
  localStorage.clear()
  store.status = { language: 'en' } as Status
  store.openFavourites = null
  clearPicks()
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
})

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
    expect(tabs(w).map((b) => b.text())).toEqual(['Move', 'Favourites'])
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
    expect(w.get('.subtabs').classes()).not.toContain('centred-page')
    expect(w.get('.help').text()).toBe(
      'Drag an item onto a cell or a slot to move it; click an item to pick it for “Move to…”.',
    )
    await tabs(w)[1].trigger('click')
    expect(strip()).toEqual(['subtabs'])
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
    expect(tabs(w).map((b) => b.text())).toEqual(['Déplacer', 'Favoris'])
    await tabs(w)[1].trigger('click')
    expect(w.get('.favourites-view h2').text()).toBe('Listes de favoris')
    expect(w.get('.favourites-view .empty').text()).toBe('Aucune liste de favoris pour le moment.')
  })

  it('goes to Favourites when another view asks for it, and remembers it', async () => {
    const w = view()
    openFavourites('1a2b3c4d')
    await flushPromises()
    expect(selected(w)).toEqual(['Favourites'])
    expect(localStorage.getItem('transferTab')).toBe('favourites')
    await tabs(w)[0].trigger('click')
    openFavourites()
    await flushPromises()
    expect(selected(w)).toEqual(['Favourites'])
  })

  it('opens on Favourites when the request comes before its opening', () => {
    localStorage.setItem('transferTab', 'move')
    openFavourites('1a2b3c4d')
    expect(selected(view())).toEqual(['Favourites'])
  })
})
