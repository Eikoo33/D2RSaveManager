import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { FavouriteList, ItemRecord, Status } from '../api'
import { favourites } from '../favourites'
import { store } from '../store'
import ItemFavouriteLists from './ItemFavouriteLists.vue'

/** liste dont chaque objet a un exemplaire de cet id */
const list = (name: string, ...ids: string[]): FavouriteList =>
  ({ name, entries: ids.map((id) => ({ id: `g${id}`, copies: [{ id } as ItemRecord] })) }) as FavouriteList

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'fr' } as Status
  favourites.lists = []
})

describe("cadre des listes de favoris d'un objet, sous sa fiche", () => {
  it('nomme, une par ligne et dans leur ordre, toutes les listes où est l’objet, sous un titre à ★ dorée', () => {
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'b', 'a'), list('Vide'), list('Trade', 'a')]
    const box = mount(ItemFavouriteLists, { props: { itemId: 'a' } }).get('section.item-favourite-lists')
    expect(box.get('.title').text()).toBe('★ Favourite lists')
    expect(box.get('.title .star').text()).toBe('★')
    expect(box.findAll('li').map((li) => li.text())).toEqual(['Runes', 'Sorc', 'Trade'])
    expect(box.findAll('button')).toHaveLength(0)
  })

  it('suit les listes quand elles changent', async () => {
    favourites.lists = [list('Runes', 'a')]
    const w = mount(ItemFavouriteLists, { props: { itemId: 'a' } })
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'a')]
    await w.vm.$nextTick()
    expect(w.findAll('li').map((li) => li.text())).toEqual(['Runes', 'Sorc'])
  })

  it("n'apparaît pas pour un objet dans aucune liste", () => {
    favourites.lists = [list('Runes', 'a')]
    expect(mount(ItemFavouriteLists, { props: { itemId: 'z' } }).find('section').exists()).toBe(false)
  })

  it('titre dans la langue de l’interface', () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    favourites.lists = [list('Runes', 'a')]
    expect(mount(ItemFavouriteLists, { props: { itemId: 'a' } }).get('.title').text()).toBe('★ Listes de favoris')
  })
})
