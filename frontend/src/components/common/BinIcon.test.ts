/** @module-tag component */
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import BinIcon from './BinIcon.vue'

describe('bin icon', () => {
  it('draws the bin in the colour of its button, decorative, and keeps the class given by the parent', () => {
    const w = mount(BinIcon, { attrs: { class: 'icon' } })
    expect(w.element.tagName.toLowerCase()).toBe('svg')
    expect(w.attributes()).toMatchObject({ class: 'icon', stroke: 'currentColor', 'aria-hidden': 'true' })
    expect(w.findAll('path')).toHaveLength(1)
  })
})
