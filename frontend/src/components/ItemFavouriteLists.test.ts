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
})

describe('block of the favourite lists of an item, under its description', () => {
  it('names every list that holds the item, one chip each and in their order, after a title with a golden ★', () => {
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'b', 'a'), list('Vide'), list('Trade', 'a')]
    const box = mount(ItemFavouriteLists, { props: { itemId: 'a' } }).get('section.item-favourite-lists')
    expect(box.get('.title').text()).toBe('★ Favourite lists')
    expect(box.get('.title .star').text()).toBe('★')
    expect(box.findAll('li').map((li) => li.text())).toEqual(['Runes', 'Sorc', 'Trade'])
    expect(box.findAll('button')).toHaveLength(0)
  })

  it('follows the lists when they change', async () => {
    favourites.lists = [list('Runes', 'a')]
    const w = mount(ItemFavouriteLists, { props: { itemId: 'a' } })
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'a')]
    await w.vm.$nextTick()
    expect(w.findAll('li').map((li) => li.text())).toEqual(['Runes', 'Sorc'])
  })

  it('does not appear for an item in no list', () => {
    favourites.lists = [list('Runes', 'a')]
    expect(mount(ItemFavouriteLists, { props: { itemId: 'z' } }).find('section').exists()).toBe(false)
  })

  it('has its title in the language of the interface', () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    favourites.lists = [list('Runes', 'a')]
    expect(mount(ItemFavouriteLists, { props: { itemId: 'a' } }).get('.title').text()).toBe('★ Listes de favoris')
  })
})
