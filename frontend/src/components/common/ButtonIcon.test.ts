/** @module-tag component */
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { BUFFER_ICON } from '../../moveBuffer'
import ButtonIcon, { type ButtonIconName } from './ButtonIcon.vue'

const drawn = (name: ButtonIconName) => {
  const w = mount(ButtonIcon, { props: { name } })
  return { icon: w, paths: w.findAll('path').map((p) => p.attributes('d')) }
}

describe('icon of a text button', () => {
  it.each([
    ['back', '1.6', ['M6 2.8L2.8 6L6 9.2M3.2 6H13V13H6.5']],
    ['move', '1.5', ['M1.8 5.5H6.2V10.5H1.8Z', 'M8.6 8H13.6M11.4 5.6L13.8 8L11.4 10.4']],
    ['addToList', '1.35', ['M8 2.8L9.6 6.3L13.4 6.7L10.5 9.4L11.4 13.1L8 11.1L4.6 13.1L5.5 9.4L2.6 6.7L6.4 6.3Z']],
    ['unfold', '1.5', ['M2 2.8H14M2 13.2H14', 'M8 5.8V10.2', 'M5.9 8.4L8 10.5L10.1 8.4']],
    ['fold', '1.5', ['M2 2.8H14M2 13.2H14', 'M8 10.2V5.8', 'M5.9 7.6L8 5.5L10.1 7.6']],
    ['backUp', '1.4', ['M2.2 2.2H11L13.8 5V13.8H2.2Z', 'M5 2.4V6H10V2.4M4.8 13.6V9.4H11.2V13.6']],
    ['openFolder', '1.4', ['M1.8 13V3H6L7.6 4.8H12.6V7', 'M1.8 13L4.2 7H15L12.6 13Z']],
  ] as const)('draws "%s" in thin lines with right angles', (name, width, lines) => {
    const { icon, paths } = drawn(name)
    expect(paths).toEqual(lines)
    expect(icon.classes()).toEqual(['button-icon'])
    expect(icon.attributes()).toMatchObject({
      viewBox: '0 0 16 16',
      'stroke-width': width,
      'stroke-linecap': 'square',
      'stroke-linejoin': 'miter',
    })
  })

  it.each([
    ['buffer', BUFFER_ICON],
    // the same tray, a cross instead of the arrow
    ['emptyBuffer', [...BUFFER_ICON.slice(0, 2), 'M8.8 3.6 15.2 10', 'M15.2 3.6 8.8 10']],
  ] as const)('draws "%s" with the rounded tray of the buffer, a little larger', (name, lines) => {
    const { icon, paths } = drawn(name)
    expect(paths).toEqual(lines)
    expect(icon.classes()).toEqual(['button-icon', 'tray'])
    expect(icon.attributes()).toMatchObject({
      viewBox: '0 0 24 24',
      'stroke-width': '1.9',
      'stroke-linecap': 'round',
      'stroke-linejoin': 'round',
    })
  })

  it('is decorative, in the colour of its button', () => {
    const { icon } = drawn('move')
    expect(icon.attributes()).toMatchObject({ 'aria-hidden': 'true', fill: 'none', stroke: 'currentColor' })
  })
})
