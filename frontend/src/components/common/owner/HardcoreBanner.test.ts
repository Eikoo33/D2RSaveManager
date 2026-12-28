/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../../api'
import { store } from '../../../store'
import HardcoreBanner from './HardcoreBanner.vue'

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('hardcore banner', () => {
  it('is a vector image named "Hardcore", with its tooltip', () => {
    const svg = mount(HardcoreBanner).get('svg.hc-banner')
    expect(svg.attributes('role')).toBe('img')
    expect(svg.attributes('aria-label')).toBe('Hardcore')
    expect(svg.get('title').text()).toBe('Hardcore')
    // red flag with a torn bottom, white skull in the middle
    expect(svg.get('.flag').attributes('fill')).toBe('#d42a1c')
    expect(svg.find('.skull').exists()).toBe(true)
  })

  it('carries the term of the game in French', () => {
    store.status = { language: 'fr' } as Status
    const svg = mount(HardcoreBanner).get('svg')
    expect(svg.attributes('aria-label')).toBe('Extrême')
    expect(svg.get('title').text()).toBe('Extrême')
  })
})
