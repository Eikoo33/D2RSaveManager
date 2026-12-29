/** @module-tag component */
import { mount, type VueWrapper } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, FavouriteList, ItemRecord, Status } from '../../../api'
import { favourites } from '../../../favourites'
import { store } from '../../../store'
import ItemFavouriteLists from './ItemFavouriteLists.vue'

/** list whose items each have a copy with this id */
const list = (name: string, ...ids: string[]): FavouriteList =>
  ({ name, entries: ids.map((id) => ({ id: `g${id}`, copies: [{ id } as ItemRecord] })) }) as FavouriteList

const SHAKO = { name: 'Shako', code: 'uap', category: 'helm' } as DescribedItem
const block = (itemId: string) => mount(ItemFavouriteLists, { props: { itemId, item: SHAKO } })

/** the count of the header: what is seen, then what a screen reader says */
const count = (w: VueWrapper) => [
  w.get('.card-band > .faint > [aria-hidden="true"]').text(),
  w.get('.card-band > .faint > .sr-only').text(),
]

/** names of the lists shown, in their order */
const names = (w: Pick<VueWrapper, 'findAll'>) => w.findAll('li button').map((b) => b.text())

beforeEach(() => {
  store.status = { language: 'en', itemLanguage: 'fr' } as Status
  favourites.lists = []
  store.openFavourites = null
})

describe('block of the favourite lists of an item, under its description', () => {
  it('names every list that holds the item, one line each and in their order, after its title', () => {
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'b', 'a'), list('Vide'), list('Runewords', 'a')]
    const box = block('a').get('section.item-favourite-lists')
    expect(box.get('.title').text()).toBe('Favourite lists')
    expect(names(box)).toEqual(['Runes', 'Sorc', 'Runewords'])
  })

  it.each([
    ['en', ['1 item', '2 items']],
    ['fr', ['1 objet', '2 objets']],
  ])('gives each list a line: a decorative star, its name, then its number of items (%s)', (language, sizes) => {
    store.status = { language, itemLanguage: 'en' } as Status
    favourites.lists = [list('Runes', 'a'), list('Vide'), list('Sorc', 'b', 'a')]
    const lines = block('a').findAll('ul.lists > li')
    expect(lines.map((li) => li.get('[aria-hidden="true"]').text())).toEqual(['★', '★'])
    expect(lines.map((li) => li.get('button.link').text())).toEqual(['Runes', 'Sorc'])
    expect(lines.map((li) => li.get('.size').text())).toEqual(sizes)
  })

  it('opens the favourites on the list clicked, among the lists of the item', async () => {
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'b', 'a')]
    const w = block('a')
    await w.findAll('li button.link')[1].trigger('click')
    expect(store.openFavourites).toEqual({ item: { id: 'a', item: SHAKO }, list: 'Sorc' })
  })

  it.each([
    ['en', '1 list', '2 lists'],
    ['fr', '1 liste', '2 listes'],
  ])('counts the lists in its title band, their lines under it (%s)', async (language, one, two) => {
    store.status = { language, itemLanguage: 'en' } as Status
    favourites.lists = [list('Runes', 'a')]
    const w = block('a')
    expect(count(w)).toEqual(['1', one])
    expect(w.findAll('.card-band + ul > li button').map((b) => b.text())).toEqual(['Runes'])
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'a')]
    await w.vm.$nextTick()
    expect(count(w)).toEqual(['2', two])
  })

  it('gives the whole name of a list on hover, since a long one is shortened', () => {
    favourites.lists = [list('Runes', 'a')]
    expect(block('a').get('li').attributes('title')).toBe('Runes')
  })

  it('follows the lists when they change', async () => {
    favourites.lists = [list('Runes', 'a')]
    const w = block('a')
    favourites.lists = [list('Runes', 'a'), list('Sorc', 'a')]
    await w.vm.$nextTick()
    expect(names(w)).toEqual(['Runes', 'Sorc'])
  })

  it('shows nothing for an item in no list, appears with its first list and disappears with its last one', async () => {
    favourites.lists = [list('Runes', 'a')]
    const w = block('z')
    const shown = () => w.find('section.item-favourite-lists').exists()
    expect(shown()).toBe(false)
    expect(w.text()).toBe('')
    favourites.lists = [list('Runes', 'a', 'z')]
    await w.vm.$nextTick()
    expect(shown()).toBe(true)
    expect(names(w)).toEqual(['Runes'])
    favourites.lists = [list('Runes', 'a')]
    await w.vm.$nextTick()
    expect(shown()).toBe(false)
  })

  it('has its title in the language of the interface', () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    favourites.lists = [list('Runes', 'a')]
    expect(block('a').get('.title').text()).toBe('Listes de favoris')
  })
})
