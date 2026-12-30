/** @module-tag component */
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import BinIcon from './BinIcon.vue'

describe('bin icon', () => {
  it('draws the bin in the colour of its button, decorative, and keeps the class given by the parent', () => {
    const w = mount(BinIcon, { attrs: { class: 'icon' } })
    expect(w.element.tagName.toLowerCase()).toBe('svg')
    expect(w.attributes()).toMatchObject({ class: 'icon', stroke: 'currentColor', 'aria-hidden': 'true' })
    expect(w.findAll('path').map((p) => p.attributes('d'))).toEqual([
      'M2.5 4h11M6 4V2.5h4V4M4 4l.8 9.5h6.4L12 4M6.8 6.5v4.5M9.2 6.5v4.5',
    ])
  })
})
