/** @module-tag component */
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import ExternalIcon from './ExternalIcon.vue'

describe('external link icon', () => {
  it('draws the arrow in the colour of its link, decorative, and keeps the class given by the parent', () => {
    const w = mount(ExternalIcon, { attrs: { class: 'external' } })
    expect(w.element.tagName.toLowerCase()).toBe('svg')
    expect(w.attributes()).toMatchObject({ class: 'external', stroke: 'currentColor', 'aria-hidden': 'true' })
    expect(w.findAll('path')).toHaveLength(1)
  })
})
