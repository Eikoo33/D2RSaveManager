import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { FavouriteList, ItemRecord, Status } from '../api'
import { favourites } from '../favourites'
import { store } from '../store'
import ItemFavouriteLists from './ItemFavouriteLists.vue'

/** list whose items each have a copy with this id */
const list = (name: string, ...ids: string[]): FavouriteList =>
  ({ name, entries: ids.map((id) => ({ id: `g${id}`, copies: [{ id } as ItemRecord] })) }) as FavouriteList

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'fr' } as Status
  favourites.lists = []
  store.openFavourites = null
})

describe('block of the favourite lists of an item, under its description', () => {
  it('names every list that holds the item, one chip each and in their order, after a title with a golden ★', () => {
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'b', 'a'), list('Vide'), list('Trade', 'a')]
    const box = mount(ItemFavouriteLists, { props: { itemId: 'a', name: 'Shako' } }).get('section.item-favourite-lists')
    expect(box.get('.title').text()).toBe('★ Favourite lists')
    expect(box.get('.title .star').text()).toBe('★')
    expect(box.findAll('li').map((li) => li.text())).toEqual(['Runes', 'Sorc', 'Trade'])
  })

  it('opens the favourites on the list clicked, among the lists of the item', async () => {
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'b', 'a')]
    const w = mount(ItemFavouriteLists, { props: { itemId: 'a', name: 'Shako' } })
    await w.findAll('li button.link')[1].trigger('click')
    expect(store.openFavourites).toEqual({ item: { id: 'a', name: 'Shako' }, list: 'Sorc' })
  })

  it.each([
    ['en', '1 list', '2 lists'],
    ['fr', '1 liste', '2 listes'],
  ])('counts the lists in its title band, their chips under it (%s)', async (language, one, two) => {
    store.status = { language, itemLanguage: 'en' } as Status
    favourites.lists = [list('Runes', 'a')]
    const w = mount(ItemFavouriteLists, { props: { itemId: 'a', name: 'Shako' } })
    expect(w.get('.card-band > .faint').text()).toBe(one)
    expect(w.findAll('.card-band + ul > li').map((li) => li.text())).toEqual(['Runes'])
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'a')]
    await w.vm.$nextTick()
    expect(w.get('.card-band > .faint').text()).toBe(two)
  })

  it('gives the whole name of a list on hover, since a long one is shortened', () => {
    favourites.lists = [list('Runes', 'a')]
    expect(mount(ItemFavouriteLists, { props: { itemId: 'a', name: 'Shako' } }).get('li').attributes('title')).toBe('Runes')
  })

  it('follows the lists when they change', async () => {
    favourites.lists = [list('Runes', 'a')]
    const w = mount(ItemFavouriteLists, { props: { itemId: 'a', name: 'Shako' } })
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'a')]
    await w.vm.$nextTick()
    expect(w.findAll('li').map((li) => li.text())).toEqual(['Runes', 'Sorc'])
  })

  it('shows nothing for an item in no list, appears with its first list and disappears with its last one', async () => {
    favourites.lists = [list('Runes', 'a')]
    const w = mount(ItemFavouriteLists, { props: { itemId: 'z', name: 'Shako' } })
    const shown = () => w.find('section.item-favourite-lists').exists()
    expect(shown()).toBe(false)
    expect(w.text()).toBe('')
    favourites.lists = [list('Runes', 'a', 'z')]
    await w.vm.$nextTick()
    expect(shown()).toBe(true)
    expect(w.findAll('li').map((li) => li.text())).toEqual(['Runes'])
    favourites.lists = [list('Runes', 'a')]
    await w.vm.$nextTick()
    expect(shown()).toBe(false)
  })

  it('has its title in the language of the interface', () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    favourites.lists = [list('Runes', 'a')]
    expect(mount(ItemFavouriteLists, { props: { itemId: 'a', name: 'Shako' } }).get('.title').text()).toBe('★ Listes de favoris')
  })
})
