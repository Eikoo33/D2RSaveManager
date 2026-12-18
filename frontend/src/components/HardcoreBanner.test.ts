import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../api'
import { store } from '../store'
import HardcoreBanner from './HardcoreBanner.vue'

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('bandeau hardcore', () => {
  it('est une image vectorielle nommée « Hardcore », avec sa bulle', () => {
    const svg = mount(HardcoreBanner).get('svg.hc-banner')
    expect(svg.attributes('role')).toBe('img')
    expect(svg.attributes('aria-label')).toBe('Hardcore')
    expect(svg.get('title').text()).toBe('Hardcore')
    // drapeau rouge au bas déchiré, tête de mort blanche au milieu
    expect(svg.get('.flag').attributes('fill')).toBe('#d42a1c')
    expect(svg.find('.skull').exists()).toBe(true)
  })

  it('porte le terme du jeu en français', () => {
    store.status = { language: 'fr' } as Status
    const svg = mount(HardcoreBanner).get('svg')
    expect(svg.attributes('aria-label')).toBe('Extrême')
    expect(svg.get('title').text()).toBe('Extrême')
  })
})
