/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { FavouriteList, ItemRecord, Status } from '../../../api'
import { favourites } from '../../../favourites'
import { store } from '../../../store'
import FavouriteMark from './FavouriteMark.vue'

/** list in which each item has a copy with this id */
const list = (name: string, ...ids: string[]): FavouriteList =>
  ({ name, entries: ids.map((id) => ({ id: `g${id}`, copies: [{ id } as ItemRecord] })) }) as FavouriteList

beforeEach(() => {
  store.status = { language: 'en' } as Status
  favourites.lists = []
})

describe('mark of an item of a favourite list', () => {
  it('does not appear for an item in no list', () => {
    favourites.lists = [list('Runes', '/Azula#4')]
    expect(mount(FavouriteMark, { props: { itemId: '/Azula#5' } }).find('.favourite-mark').exists()).toBe(false)
  })

  it('is a small ★ that names its lists in a tooltip and to screen readers', () => {
    favourites.lists = [list('Runes', '/Azula#4'), list('Sorc', '/Bob#1', '/Azula#4'), list('Vide')]
    const mark = mount(FavouriteMark, { props: { itemId: '/Azula#4' } }).get('.favourite-mark')
    expect(mark.text()).toBe('★')
    expect(mark.attributes('title')).toBe('In: Runes, Sorc')
    expect(mark.attributes('aria-label')).toBe('In: Runes, Sorc')
    expect(mark.attributes('role')).toBe('img')
  })

  it('"Dans : …" in French', () => {
    store.status = { language: 'fr' } as Status
    favourites.lists = [list('Runes', '/Azula#4')]
    expect(mount(FavouriteMark, { props: { itemId: '/Azula#4' } }).get('.favourite-mark').attributes('title')).toBe(
      'Dans : Runes',
    )
  })

  it('follows the lists: appears when the item enters a list, disappears when it leaves it', async () => {
    const w = mount(FavouriteMark, { props: { itemId: '/Azula#4' } })
    expect(w.find('.favourite-mark').exists()).toBe(false)
    favourites.lists = [list('Runes', '/Azula#4')]
    await w.vm.$nextTick()
    expect(w.find('.favourite-mark').exists()).toBe(true)
    favourites.lists = [list('Runes')]
    await w.vm.$nextTick()
    expect(w.find('.favourite-mark').exists()).toBe(false)
  })

  it('for grouped copies, counts the ones that are in a list and names each list once', async () => {
    const copies = ['/Azula#4', '/Azula#5', '/Bob#1']
    const w = mount(FavouriteMark, { props: { itemId: copies } })
    expect(w.find('.favourite-mark').exists()).toBe(false)
    favourites.lists = [list('Runes', '/Azula#4', '/Bob#1'), list('Sorc', '/Bob#1'), list('Runewords', '/Carl#2')]
    await w.vm.$nextTick()
    const mark = w.get('.favourite-mark')
    expect(mark.text()).toBe('★×2')
    expect(mark.attributes('title')).toBe('In: Runes, Sorc')
  })
})
