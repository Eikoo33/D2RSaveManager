import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../api'
import { store } from '../store'
import HomonymBadge from './HomonymBadge.vue'

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe("badge d'un personnage présent dans plusieurs dossiers", () => {
  it('compte les exemplaires et nomme les autres dossiers, les personnages actifs comme dans la barre latérale', () => {
    const badge = mount(HomonymBadge, { props: { folders: ['', 'Mules'] } }).get('.badge.homonym')
    expect(badge.text()).toBe('⧉ 3 copies')
    expect(badge.attributes('title')).toBe('Also in: Active characters, Mules')
    expect(badge.attributes('role')).toBe('img')
    expect(badge.attributes('aria-label')).toBe('3 copies. Also in: Active characters, Mules')
  })

  it('en français', () => {
    store.status = { language: 'fr' } as Status
    const badge = mount(HomonymBadge, { props: { folders: ['Archives'] } }).get('.badge.homonym')
    expect(badge.text()).toBe('⧉ 2 exemplaires')
    expect(badge.attributes('title')).toBe('Aussi dans : Archives')
    expect(badge.attributes('aria-label')).toBe('2 exemplaires. Aussi dans : Archives')
  })
})
