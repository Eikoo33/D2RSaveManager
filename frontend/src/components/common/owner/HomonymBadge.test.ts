/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../../api'
import { store } from '../../../store'
import HomonymBadge from './HomonymBadge.vue'

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('badge of a character present in several folders', () => {
  it('counts the copies and names the other folders, the active characters as in the sidebar', () => {
    const badge = mount(HomonymBadge, { props: { folders: ['', 'Mules'] } }).get('.badge.homonym')
    expect(badge.text()).toBe('⧉ 3 copies')
    expect(badge.attributes('title')).toBe('Also in: Active characters, Mules')
    expect(badge.attributes('role')).toBe('img')
    expect(badge.attributes('aria-label')).toBe('3 copies. Also in: Active characters, Mules')
  })

  it('in French', () => {
    store.status = { language: 'fr' } as Status
    const badge = mount(HomonymBadge, { props: { folders: ['Archives'] } }).get('.badge.homonym')
    expect(badge.text()).toBe('⧉ 2 exemplaires')
    expect(badge.attributes('title')).toBe('Aussi dans : Archives')
    expect(badge.attributes('aria-label')).toBe('2 exemplaires. Aussi dans : Archives')
  })

  it('compact, shows its sign alone and keeps its tooltip and its full label', () => {
    const badge = mount(HomonymBadge, { props: { folders: ['Mules'], compact: true } }).get('.badge.homonym')
    expect(badge.text()).toBe('⧉')
    expect(badge.attributes('title')).toBe('Also in: Mules')
    expect(badge.attributes('aria-label')).toBe('2 copies. Also in: Mules')
  })
})
