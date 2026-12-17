import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { api, type Status } from '../api'
import { openFavourites, store } from '../store'
import TransferView from './TransferView.vue'

enableAutoUnmount(afterEach)

beforeEach(() => {
  localStorage.clear()
  store.status = { language: 'en' } as Status
  store.openFavourites = null
  vi.spyOn(api, 'favourites').mockResolvedValue({ lists: [] })
})

/** l'onglet Transfert, le sous-onglet Déplacer (testé à part) remplacé par un bouchon */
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
  it('ouvre le sous-onglet Move par défaut, avant Favourites', () => {
    const w = view()
    expect(w.find('[role="tablist"]').exists()).toBe(true)
    expect(tabs(w).map((b) => b.text())).toEqual(['Move', 'Favourites'])
    expect(selected(w)).toEqual(['Move'])
    expect(shown(w)).toEqual({ move: true, favourites: false })
  })

  it('passe au sous-onglet Favourites, qui dit ne pas avoir encore de liste, et le mémorise', async () => {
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

  it('centre la barre sur la largeur du sous-onglet affiché : large pour Move, celle des pages pour Favourites', async () => {
    const w = view()
    const bar = () => w.get('[role="tablist"]').classes()
    expect(bar()).toEqual(expect.arrayContaining(['centred-page', 'wide']))
    await tabs(w)[1].trigger('click')
    expect(bar()).toContain('centred-page')
    expect(bar()).not.toContain('wide')
    expect(w.get('.favourites-view').classes()).toContain('centred-page')
    expect(w.get('.favourites-view').classes()).not.toContain('wide')
  })

  it('rouvre le dernier sous-onglet choisi', () => {
    localStorage.setItem('transferTab', 'favourites')
    expect(selected(view())).toEqual(['Favourites'])
  })

  it('ignore un sous-onglet mémorisé inconnu', () => {
    localStorage.setItem('transferTab', 'bidon')
    expect(selected(view())).toEqual(['Move'])
  })

  it('affiche les libellés en français', async () => {
    store.status = { language: 'fr' } as Status
    const w = view()
    expect(tabs(w).map((b) => b.text())).toEqual(['Déplacer', 'Favoris'])
    await tabs(w)[1].trigger('click')
    expect(w.get('.favourites-view h2').text()).toBe('Listes de favoris')
    expect(w.get('.favourites-view .empty').text()).toBe('Aucune liste de favoris pour le moment.')
  })

  it('passe à Favourites quand une autre vue le demande, et le mémorise', async () => {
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

  it("s'ouvre sur Favourites quand la demande précède son ouverture", () => {
    localStorage.setItem('transferTab', 'move')
    openFavourites('1a2b3c4d')
    expect(selected(view())).toEqual(['Favourites'])
  })
})
