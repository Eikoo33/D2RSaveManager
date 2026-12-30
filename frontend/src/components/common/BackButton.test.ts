/** @module-tag component */
import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import BackButton from './BackButton.vue'

it('is a small framed button: the arrow of a way back, decorative, then its text', async () => {
  const w = mount(BackButton, { attrs: { class: 'here' }, slots: { default: 'Summary' } })
  expect(w.element.tagName).toBe('BUTTON')
  expect(w.attributes('type')).toBe('button')
  expect(w.classes()).toEqual(['back', 'small', 'here'])
  expect(w.text()).toBe('Summary')
  const arrow = w.get('svg[aria-hidden="true"]')
  expect(w.element.firstElementChild).toBe(arrow.element)
  // two right angles: up from the lower line, then left to the point
  expect(arrow.get('path').attributes('d')).toBe('M6 2.8L2.8 6L6 9.2M3.2 6H13V13H6.5')
  await w.trigger('click')
  expect(w.emitted('click')).toHaveLength(1)
})
