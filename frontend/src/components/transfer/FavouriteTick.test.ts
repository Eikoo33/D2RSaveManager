/** @module-tag component */
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import PickMark from '../common/item-layout/PickMark.vue'
import FavouriteTick from './FavouriteTick.vue'

describe('FavouriteTick', () => {
  it('is a button named after its item, pressed with the tick of the grids once ticked', async () => {
    const w = mount(FavouriteTick, { props: { name: 'Venom Grip', ticked: false } })
    expect(w.element.tagName).toBe('BUTTON')
    expect(w.attributes()).toMatchObject({ type: 'button', 'aria-label': 'Venom Grip', 'aria-pressed': 'false' })
    expect(w.findComponent(PickMark).exists()).toBe(false)
    await w.setProps({ ticked: true })
    expect(w.attributes('aria-pressed')).toBe('true')
    expect(w.findComponent(PickMark).exists()).toBe(true)
  })
})
