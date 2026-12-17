import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { FavouriteList, ItemRecord, Status } from '../api'
import { favourites } from '../favourites'
import { store } from '../store'
import FavouriteMark from './FavouriteMark.vue'

/** liste dont chaque objet a un exemplaire de cet id */
const list = (name: string, ...ids: string[]): FavouriteList =>
  ({ name, entries: ids.map((id) => ({ id: `g${id}`, copies: [{ id } as ItemRecord] })) }) as FavouriteList

beforeEach(() => {
  store.status = { language: 'en' } as Status
  favourites.lists = []
})

describe("marque d'un objet d'une liste de favoris", () => {
  it("n'apparaît pas pour un objet d'aucune liste", () => {
    favourites.lists = [list('Runes', '/Azula#4')]
    expect(mount(FavouriteMark, { props: { itemId: '/Azula#5' } }).find('.favourite-mark').exists()).toBe(false)
  })

  it('est une petite ★ qui nomme ses listes en infobulle et pour les lecteurs d’écran', () => {
    favourites.lists = [list('Runes', '/Azula#4'), list('Sorc', '/Bob#1', '/Azula#4'), list('Vide')]
    const mark = mount(FavouriteMark, { props: { itemId: '/Azula#4' } }).get('.favourite-mark')
    expect(mark.text()).toBe('★')
    expect(mark.attributes('title')).toBe('In: Runes, Sorc')
    expect(mark.attributes('aria-label')).toBe('In: Runes, Sorc')
    expect(mark.attributes('role')).toBe('img')
  })

  it('« Dans : … » en français', () => {
    store.status = { language: 'fr' } as Status
    favourites.lists = [list('Runes', '/Azula#4')]
    expect(mount(FavouriteMark, { props: { itemId: '/Azula#4' } }).get('.favourite-mark').attributes('title')).toBe(
      'Dans : Runes',
    )
  })

  it("suit les listes : apparaît quand l'objet entre dans une liste, disparaît quand il en sort", async () => {
    const w = mount(FavouriteMark, { props: { itemId: '/Azula#4' } })
    expect(w.find('.favourite-mark').exists()).toBe(false)
    favourites.lists = [list('Runes', '/Azula#4')]
    await w.vm.$nextTick()
    expect(w.find('.favourite-mark').exists()).toBe(true)
    favourites.lists = [list('Runes')]
    await w.vm.$nextTick()
    expect(w.find('.favourite-mark').exists()).toBe(false)
  })

  it('pour des exemplaires regroupés, compte ceux qui sont dans une liste et nomme une fois chaque liste', async () => {
    const copies = ['/Azula#4', '/Azula#5', '/Bob#1']
    const w = mount(FavouriteMark, { props: { itemId: copies } })
    expect(w.find('.favourite-mark').exists()).toBe(false)
    favourites.lists = [list('Runes', '/Azula#4', '/Bob#1'), list('Sorc', '/Bob#1'), list('Trade', '/Carl#2')]
    await w.vm.$nextTick()
    const mark = w.get('.favourite-mark')
    expect(mark.text()).toBe('★×2')
    expect(mark.attributes('title')).toBe('In: Runes, Sorc')
  })
})
