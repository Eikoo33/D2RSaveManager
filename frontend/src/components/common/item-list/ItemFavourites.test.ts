/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../../api'
import { OTHER } from '../../../favourites.fixture'
import { store } from '../../../store'
import ItemFavourites from './ItemFavourites.vue'

beforeEach(() => {
  store.status = { language: 'en' } as Status
  store.openFavourites = null
  Element.prototype.scrollIntoView = () => {}
})

describe('star of an item, tied to the shared lists', () => {
  it('opens the favourites on the lists of the item, given whole, from its menu, even when it is in none', async () => {
    const w = mount(ItemFavourites, { props: { item: OTHER } })
    await w.get('button.star').trigger('click')
    await w.get('button.manage').trigger('click')
    expect(store.openFavourites).toEqual({ item: { id: '/Eikar#cafebabe', item: OTHER.item } })
  })
})
