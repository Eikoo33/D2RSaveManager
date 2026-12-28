/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { Status } from '../../../api'
import { store } from '../../../store'
import DuplicateMark from './DuplicateMark.vue'

beforeEach(() => {
  store.status = { language: 'en' } as Status
})

describe('mark of a duplicated identifier', () => {
  it('is a small "⧉", explained in a tooltip and to screen readers', () => {
    const mark = mount(DuplicateMark).get('.duplicate-mark')
    const text = 'Duplicated identifier: another item has the same game identifier (duplicated item).'
    expect(mark.text()).toBe('⧉')
    expect(mark.attributes('role')).toBe('img')
    expect(mark.attributes('title')).toBe(text)
    expect(mark.attributes('aria-label')).toBe(text)
  })

  it('in French', () => {
    store.status = { language: 'fr' } as Status
    const mark = mount(DuplicateMark).get('.duplicate-mark')
    const text = 'Identifiant en double : un autre objet porte le même identifiant du jeu (objet dupliqué).'
    expect(mark.attributes('title')).toBe(text)
    expect(mark.attributes('aria-label')).toBe(text)
  })
})
