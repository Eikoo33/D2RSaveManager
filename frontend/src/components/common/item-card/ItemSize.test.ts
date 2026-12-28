/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { DescribedItem, Status } from '../../../api'
import { store } from '../../../store'
import ItemSize from './ItemSize.vue'

const item = (invWidth: number | null, invHeight: number | null) => ({ invWidth, invHeight }) as DescribedItem

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('size of an item in the inventory', () => {
  it('shows the width and the height in cells', () => {
    expect(mount(ItemSize, { props: { item: item(2, 3) } }).text()).toBe('Inventory size: 2 × 3 cells')
  })

  it('is shown in the language of the interface', () => {
    store.status = { language: 'fr' } as Status
    expect(mount(ItemSize, { props: { item: item(1, 1) } }).text()).toBe("Taille dans l'inventaire : 1 × 1 cases")
  })

  it('shows nothing when a dimension is unknown', () => {
    expect(mount(ItemSize, { props: { item: item(null, 3) } }).find('.item-size').exists()).toBe(false)
    expect(mount(ItemSize, { props: { item: item(2, null) } }).find('.item-size').exists()).toBe(false)
  })
})
